// SPDX-License-Identifier: MIT
//! A reusable component preview host and deterministic golden-fixture registry.
//!
//! Each [`ComponentDescriptor`] names a real Floom widget fixture, its editable
//! controls, viewport, source snippet, and API documentation entry. Rendering
//! goes through [`PreviewHost`] into either the software reference renderer or
//! the web renderer, and returns pixels, scene/semantics fingerprints, and the
//! presenter's capability flags. It never starts a user business app and does
//! not depend on one.

use std::fmt;

pub mod catalog;
mod fixtures;
mod host;
mod render;
pub mod server;
pub mod stories;

pub use catalog::{
    ComponentDescriptor, ControlKind, ControlOption, ControlSpec, DesignSystemChoice,
    PreviewEnvironment, PreviewRenderer, PreviewValues, PreviewViewport, ThemeMode, catalog,
    catalog_ids,
};
pub use host::PreviewHost;
pub use stories::{Story, StorySnapshot, stories, story};

/// Renderer features each preview reports rather than approximating.
pub use floom_renderer::RendererCapabilities;
use floom_snapshot::{SceneSnapshot, SemanticsSnapshot};

/// One rendered preview: deterministic pixels plus scene, semantics, and
/// renderer-capability evidence.
#[derive(Debug, Clone)]
pub struct PreviewFrame {
    pub id: String,
    pub environment: PreviewEnvironment,
    pub width: u32,
    pub height: u32,
    /// Row-major RGBA8 at the physical pixel size.
    pub pixels: Vec<u8>,
    /// FNV-1a fingerprint of `pixels` (dimensions included).
    pub pixel_hash: String,
    /// Scene snapshot of the mounted real component.
    pub scene: SceneSnapshot,
    /// Semantics snapshot of the mounted real component.
    pub semantics: SemanticsSnapshot,
    pub capabilities: RendererCapabilities,
    pub diagnostics: Vec<String>,
}

/// Errors from selecting, validating, or rendering a preview.
#[derive(Debug)]
pub enum GalleryError {
    UnknownComponent(String),
    UnsupportedRenderer {
        component: &'static str,
        renderer: PreviewRenderer,
    },
    InvalidScale(f64),
    InvalidProperty {
        key: String,
        reason: String,
    },
    Render(String),
    Png(String),
    Io(std::io::Error),
}

impl fmt::Display for GalleryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownComponent(id) => write!(f, "unknown component `{id}`"),
            Self::UnsupportedRenderer {
                component,
                renderer,
            } => write!(
                f,
                "component `{component}` has no fixture for renderer `{}`",
                renderer.id()
            ),
            Self::InvalidScale(scale) => write!(
                f,
                "invalid preview scale {scale}; expected a finite value in 0.25..=4.0"
            ),
            Self::InvalidProperty { key, reason } => {
                write!(f, "invalid property `{key}`: {reason}")
            }
            Self::Render(message) => write!(f, "preview render failed: {message}"),
            Self::Png(message) => write!(f, "PNG encoding failed: {message}"),
            Self::Io(error) => write!(f, "gallery I/O failed: {error}"),
        }
    }
}

impl std::error::Error for GalleryError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<std::io::Error> for GalleryError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<floom_snapshot::PngError> for GalleryError {
    fn from(error: floom_snapshot::PngError) -> Self {
        Self::Png(error.to_string())
    }
}
