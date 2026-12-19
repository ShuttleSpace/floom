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
use std::time::{SystemTime, UNIX_EPOCH};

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

    /// The host frame this bundle was observed on. Zero means no frame has
    /// been published yet; a transport reports it verbatim instead of inventing
    /// a frame number.
    fn frame_id(&self) -> u64 {
        0
    }

    /// Host clock at publication, in nanoseconds since the Unix epoch.
    fn timestamp_ns(&self) -> u64 {
        0
    }

    /// Names of snapshot fields that changed after `frame_id`.
    ///
    /// `None` means a full snapshot is required (no history, or the frame is
    /// older than the retained delta window). `Some(vec![])` means the frame is
    /// current and no body needs to be resent.
    fn changed_since(&self, _frame_id: u64) -> Option<Vec<&'static str>> {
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
    cell: Arc<Mutex<HostCell>>,
}

#[derive(Debug, Clone, Default)]
struct HostCell {
    snapshots: HostSnapshots,
    frame_id: u64,
    timestamp_ns: u64,
    /// Bounded recent field-change masks, one per published frame transition.
    changes: VecDeque<(u64, u8)>,
}

const DELTA_HISTORY_FRAMES: usize = 64;
const SNAPSHOT_FIELDS: [&str; 7] = [
    "tree",
    "styles",
    "layout",
    "scene",
    "performance",
    "console",
    "screenshot",
];

fn changed_mask(old: &HostSnapshots, new: &HostSnapshots) -> u8 {
    let values = [
        old.tree != new.tree,
        old.styles != new.styles,
        old.layout != new.layout,
        old.scene != new.scene,
        old.performance != new.performance,
        old.console != new.console,
        old.screenshot != new.screenshot,
    ];
    values.iter().enumerate().fold(
        0u8,
        |mask, (index, changed)| {
            if *changed { mask | (1 << index) } else { mask }
        },
    )
}

fn mask_names(mask: u8) -> Vec<&'static str> {
    SNAPSHOT_FIELDS
        .iter()
        .enumerate()
        .filter_map(|(index, name)| (mask & (1 << index) != 0).then_some(*name))
        .collect()
}

fn now_ns() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| u64::try_from(elapsed.as_nanos()).unwrap_or(u64::MAX))
        .unwrap_or(0)
}

impl SnapshotHost {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_snapshots(snapshots: HostSnapshots) -> Self {
        Self {
            cell: Arc::new(Mutex::new(HostCell {
                snapshots,
                frame_id: 1,
                timestamp_ns: now_ns(),
                changes: VecDeque::new(),
            })),
        }
    }

    fn record_change(current: &mut HostCell, mask: u8, frame_id: u64) {
        current.changes.push_back((frame_id, mask));
        while current.changes.len() > DELTA_HISTORY_FRAMES {
            current.changes.pop_front();
        }
    }

    /// Replace the bundle atomically as seen by a transport refresh.
    pub fn publish(&self, snapshots: HostSnapshots) {
        if let Ok(mut current) = self.cell.lock() {
            let mask = changed_mask(&current.snapshots, &snapshots);
            let frame_id = current.frame_id.saturating_add(1);
            current.snapshots = snapshots;
            current.frame_id = frame_id;
            current.timestamp_ns = now_ns();
            Self::record_change(&mut current, mask, frame_id);
        }
    }

    /// Publish one observed frame with its id and host time.
    pub fn publish_frame(&self, frame_id: u64, timestamp_ns: u64, snapshots: HostSnapshots) {
        if let Ok(mut current) = self.cell.lock() {
            let mask = changed_mask(&current.snapshots, &snapshots);
            current.snapshots = snapshots;
            current.frame_id = frame_id;
            current.timestamp_ns = timestamp_ns;
            Self::record_change(&mut current, mask, frame_id);
        }
    }

    /// Mutate the bundle for a host that only wants to update one field.
    pub fn update(&self, edit: impl FnOnce(&mut HostSnapshots)) {
        if let Ok(mut current) = self.cell.lock() {
            let before = current.snapshots.clone();
            edit(&mut current.snapshots);
            let mask = changed_mask(&before, &current.snapshots);
            let frame_id = current.frame_id.saturating_add(1);
            current.frame_id = frame_id;
            current.timestamp_ns = now_ns();
            Self::record_change(&mut current, mask, frame_id);
        }
    }

    /// The field names changed after `frame_id`, or `None` when the host's
    /// bounded delta window no longer covers that frame.
    pub fn changed_since(&self, frame_id: u64) -> Option<Vec<&'static str>> {
        let current = self.cell.lock().ok()?;
        if current.frame_id == 0 || frame_id > current.frame_id {
            return None;
        }
        if frame_id == current.frame_id {
            return Some(Vec::new());
        }
        let oldest = current.changes.front()?.0;
        if frame_id.saturating_add(1) < oldest {
            return None;
        }
        let mask = current
            .changes
            .iter()
            .filter(|(frame, _)| *frame > frame_id)
            .fold(0u8, |mask, (_, change)| mask | *change);
        Some(mask_names(mask))
    }

    pub fn current(&self) -> HostSnapshots {
        self.cell
            .lock()
            .map(|current| current.snapshots.clone())
            .unwrap_or_default()
    }

    pub fn frame_id(&self) -> u64 {
        self.cell
            .lock()
            .map(|current| current.frame_id)
            .unwrap_or(0)
    }

    pub fn timestamp_ns(&self) -> u64 {
        self.cell
            .lock()
            .map(|current| current.timestamp_ns)
            .unwrap_or(0)
    }
}

impl HostAdapter for SnapshotHost {
    fn tree(&self) -> Option<TreeSnapshot> {
        self.cell
            .lock()
            .ok()
            .and_then(|current| current.snapshots.tree.clone())
    }

    fn styles(&self) -> Option<StyleSnapshot> {
        self.cell
            .lock()
            .ok()
            .and_then(|current| current.snapshots.styles.clone())
    }

    fn layout(&self) -> Option<LayoutSnapshot> {
        self.cell
            .lock()
            .ok()
            .and_then(|current| current.snapshots.layout.clone())
    }

    fn scene(&self) -> Option<SceneLines> {
        self.cell
            .lock()
            .ok()
            .and_then(|current| current.snapshots.scene.clone())
    }

    fn performance(&self) -> Option<PerformanceSnapshot> {
        self.cell
            .lock()
            .ok()
            .and_then(|current| current.snapshots.performance.clone())
    }

    fn console(&self) -> Option<ConsoleSnapshot> {
        self.cell
            .lock()
            .ok()
            .and_then(|current| current.snapshots.console.clone())
    }

    fn screenshot(&self) -> Option<ScreenshotSnapshot> {
        self.cell
            .lock()
            .ok()
            .and_then(|current| current.snapshots.screenshot.clone())
    }

    fn frame_id(&self) -> u64 {
        self.frame_id()
    }

    fn timestamp_ns(&self) -> u64 {
        self.timestamp_ns()
    }

    fn changed_since(&self, frame_id: u64) -> Option<Vec<&'static str>> {
        SnapshotHost::changed_since(self, frame_id)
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
