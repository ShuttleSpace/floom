// SPDX-License-Identifier: MIT
//! Host adapters for the standalone devtools.
//!
//! The in-process panel can borrow the live tree directly. A standalone
//! frontend cannot: it runs behind an independent transport with no access to
//! the host's arena. [`HostAdapter`] is the seam between them. The host
//! publishes protocol snapshots through [`SnapshotHost`] once per frame and
//! the transport reads a consistent bundle without borrowing application
//! state.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use floom_inspector::{
    ConsoleEntry, ConsoleSnapshot, LayoutSnapshot, PerformanceSnapshot, ProtocolVersion,
    SceneLines, ScreenshotSnapshot, SourceLocation, StyleSnapshot, TreeSnapshot,
};

/// The one bundle a standalone transport serves for a refresh.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HostSnapshots {
    pub tree: Option<TreeSnapshot>,
    pub styles: Option<StyleSnapshot>,
    pub layout: Option<LayoutSnapshot>,
    pub scene: Option<SceneLines>,
    pub performance: Option<PerformanceSnapshot>,
    pub console: Option<ConsoleSnapshot>,
    pub screenshot: Option<ScreenshotSnapshot>,
}

impl HostSnapshots {
    /// Serialize the bundle as one JSON object. Missing data stays `null` so a
    /// frontend can tell "not published" from an empty snapshot.
    pub fn to_json(&self) -> String {
        serde_json::json!({
            "tree": &self.tree,
            "styles": &self.styles,
            "layout": &self.layout,
            "scene": &self.scene,
            "performance": &self.performance,
            "console": &self.console,
            "screenshot": &self.screenshot,
        })
        .to_string()
    }
}

/// The host-facing seam for standalone devtools.
///
/// Every method defaults to `None` so an adapter only publishes the data its
/// host actually has; a missing capability is reported as missing rather than
/// synthesized.
pub trait HostAdapter: Send + Sync {
    fn tree(&self) -> Option<TreeSnapshot> {
        None
    }

    fn styles(&self) -> Option<StyleSnapshot> {
        None
    }

    fn layout(&self) -> Option<LayoutSnapshot> {
        None
    }

    fn scene(&self) -> Option<SceneLines> {
        None
    }

    fn performance(&self) -> Option<PerformanceSnapshot> {
        None
    }

    fn console(&self) -> Option<ConsoleSnapshot> {
        None
    }

    fn screenshot(&self) -> Option<ScreenshotSnapshot> {
        None
    }

    /// One consistent refresh for transports and tests.
    fn snapshots(&self) -> HostSnapshots {
        HostSnapshots {
            tree: self.tree(),
            styles: self.styles(),
            layout: self.layout(),
            scene: self.scene(),
            performance: self.performance(),
            console: self.console(),
            screenshot: self.screenshot(),
        }
    }
}

/// A shared snapshot cell a host updates once per frame.
///
/// Clones point at the same cell, so the frame loop keeps its handle while the
/// transport thread owns another clone.
#[derive(Debug, Clone, Default)]
pub struct SnapshotHost {
    snapshots: Arc<Mutex<HostSnapshots>>,
}

impl SnapshotHost {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_snapshots(snapshots: HostSnapshots) -> Self {
        Self {
            snapshots: Arc::new(Mutex::new(snapshots)),
        }
    }

    /// Replace the bundle atomically as seen by a transport refresh.
    pub fn publish(&self, snapshots: HostSnapshots) {
        if let Ok(mut current) = self.snapshots.lock() {
            *current = snapshots;
        }
    }

    /// Mutate the bundle for a host that only wants to update one field.
    pub fn update(&self, edit: impl FnOnce(&mut HostSnapshots)) {
        if let Ok(mut current) = self.snapshots.lock() {
            edit(&mut current);
        }
    }

    pub fn current(&self) -> HostSnapshots {
        self.snapshots
            .lock()
            .map(|snapshots| snapshots.clone())
            .unwrap_or_default()
    }
}

impl HostAdapter for SnapshotHost {
    fn tree(&self) -> Option<TreeSnapshot> {
        self.snapshots
            .lock()
            .ok()
            .and_then(|snapshots| snapshots.tree.clone())
    }

    fn styles(&self) -> Option<StyleSnapshot> {
        self.snapshots
            .lock()
            .ok()
            .and_then(|snapshots| snapshots.styles.clone())
    }

    fn layout(&self) -> Option<LayoutSnapshot> {
        self.snapshots
            .lock()
            .ok()
            .and_then(|snapshots| snapshots.layout.clone())
    }

    fn scene(&self) -> Option<SceneLines> {
        self.snapshots
            .lock()
            .ok()
            .and_then(|snapshots| snapshots.scene.clone())
    }

    fn performance(&self) -> Option<PerformanceSnapshot> {
        self.snapshots
            .lock()
            .ok()
            .and_then(|snapshots| snapshots.performance.clone())
    }

    fn console(&self) -> Option<ConsoleSnapshot> {
        self.snapshots
            .lock()
            .ok()
            .and_then(|snapshots| snapshots.console.clone())
    }

    fn screenshot(&self) -> Option<ScreenshotSnapshot> {
        self.snapshots
            .lock()
            .ok()
            .and_then(|snapshots| snapshots.screenshot.clone())
    }

    fn snapshots(&self) -> HostSnapshots {
        self.current()
    }
}

/// A bounded host-side console buffer that produces protocol snapshots.
#[derive(Debug, Clone)]
pub struct ConsoleLog {
    capacity: usize,
    entries: Arc<Mutex<VecDeque<ConsoleEntry>>>,
}

impl ConsoleLog {
    pub fn new(capacity: usize) -> Self {
        let capacity = capacity.max(1);
        Self {
            capacity,
            entries: Arc::new(Mutex::new(VecDeque::with_capacity(capacity))),
        }
    }

    pub fn push(
        &self,
        level: &str,
        message: impl Into<String>,
        source: Option<SourceLocation>,
        time_ns: u64,
    ) {
        if let Ok(mut entries) = self.entries.lock() {
            while entries.len() >= self.capacity {
                entries.pop_front();
            }
            entries.push_back(ConsoleEntry {
                level: level.to_string(),
                message: message.into(),
                source,
                time_ns,
            });
        }
    }

    pub fn snapshot(&self) -> ConsoleSnapshot {
        let entries = self
            .entries
            .lock()
            .map(|entries| entries.iter().cloned().collect())
            .unwrap_or_default();
        ConsoleSnapshot {
            version: ProtocolVersion::current(),
            entries,
        }
    }
}
