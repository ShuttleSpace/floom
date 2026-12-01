// SPDX-License-Identifier: MIT
//! OS-neutral platform contracts for Floom 2.0.
//!
//! Concrete backends (desktop/mobile/web) live in sibling crates and must not
//! leak into `floom-types` / `floom-scene` / widgets.
//!
//! The iOS, embedded and HarmonyOS adapters here are **stand-ins**: they carry
//! no OS or GPU dependency, so they live behind the `ios` / `embedded` /
//! `harmony` features to keep the default build the tiny OS-neutral ABI
//! (bitflags, floom-types and raw-window-handle). They are capability profiles
//! and contract doubles, not backends.
//!
//! The *real* backends are sibling crates: `floom-platform-ios` (a UIKit
//! staticlib) and `floom-platform-harmony` (an `ohos-rs`-style N-API cdylib
//! whose surface is an ArkUI XComponent `OHNativeWindow`). iOS and HarmonyOS
//! are full OSes — phone/tablet/PC — not embedded boards, so they own their
//! feature bundles and capability profiles in the facade. Real backends must
//! stay in sibling crates because this crate is what the gate holds to "no
//! concrete OS dependency".
//!
//! # Plugins
//!
//! [`register_plugin`] and [`plugin`] are the plugin seam. A plugin is a
//! link-time dependency whose native half is compiled into the binary by its own
//! `build.rs`; the registry holds its enable function, not its code, and
//! nothing crosses a serialization boundary. See [`plugins`] for why this is not
//! a Flutter-style method-channel registry.

mod capabilities;
mod event;
mod fake;
mod keymap;
mod plugins;
mod surface;
mod window;

// OS-free stand-in backends. Feature-gated so the default build is the bare
// ABI; see the crate docs for why they are not sibling crates (yet).
#[cfg(feature = "embedded")]
pub mod embedded;
#[cfg(feature = "harmony")]
pub mod harmony;
#[cfg(feature = "ios")]
pub mod ios;

pub use capabilities::{Capability, PlatformCapabilities};
pub use event::{PlatformEvent, PointerButton};
pub use fake::{FakePlatform, HostPlatform};
pub use floom_types::{DisplayInfo, Modifiers, Point, ScaleFactor, Size, SurfaceId, WindowId};
pub use keymap::KeyCode;
pub use plugins::{
    Plugin, PluginError, plugin, register_plugin, registered_plugins, table_accesses,
    unregister_plugin,
};
pub use surface::{Surface, SurfaceConfig, SurfaceTarget};
pub use window::{Window, WindowCommand, WindowConfig, WindowState};

use floom_types::PlatformId;

/// Top-level platform backend.
pub trait Platform {
    fn id(&self) -> PlatformId;
    fn capabilities(&self) -> PlatformCapabilities;
    fn create_window(&mut self, config: WindowConfig) -> WindowId;
    fn window(&self, id: WindowId) -> Option<&dyn Window>;
    fn window_mut(&mut self, id: WindowId) -> Option<&mut dyn Window>;
    fn poll_events(&mut self, out: &mut Vec<PlatformEvent>);
    fn request_frame(&mut self, window: WindowId);
    /// Optional frame clock reading (seconds since start).
    fn now_secs(&self) -> f64;

    /// Access the IME bridge for `window`, if the platform exposes one.
    ///
    /// Returns `None` for backends without input-method support, in which
    /// case the runner skips the caret-area handshake. The platform itself
    /// implements [`Ime`] (it owns the native text-input surface); this method
    /// is the door the runner uses to reach it without naming a concrete
    /// backend type.
    fn ime(&mut self, _window: WindowId) -> Option<&mut dyn Ime> {
        None
    }

    /// The accessibility adapter for this backend, if it has one.
    ///
    /// The runner hands every drained [`SemanticsDiff`] here. Backends without
    /// a native bridge return `None` — which is not the same as "no
    /// accessibility": the tree is still built and still diffed, so a host can
    /// attach an adapter later without touching the runner.
    fn accessibility(&mut self) -> Option<&mut dyn floom_accessibility::AccessibilityAdapter> {
        None
    }

    /// Actions an assistive client asked for since the last call.
    ///
    /// The OS addresses a semantic element, not a widget API: draining them
    /// here lets the runner deliver the same thing a click delivers, so a
    /// screen reader's press cannot drift from the pointer's. Empty for
    /// backends that resolve actions themselves.
    fn take_accessibility_actions(
        &mut self,
    ) -> Vec<(floom_types::ElementId, floom_accessibility::SemanticsAction)> {
        Vec::new()
    }

    /// Queue an action as if an assistive client had asked for it.
    ///
    /// A screen reader's press is not a click and does not arrive as one; it
    /// arrives here and is delivered by [`take_accessibility_actions`]. Exposing
    /// the same door to a driver is what lets a script prove the client path
    /// instead of proving the pointer twice.
    /// Reports whether this backend has that door at all.
    fn push_accessibility_action(
        &mut self,
        _element: floom_types::ElementId,
        _action: floom_accessibility::SemanticsAction,
    ) -> bool {
        false
    }

    /// The platform clipboard, when the backend has one.
    ///
    /// Same rule as [`Self::accessibility`]: `None` means "this backend cannot
    /// reach a desktop clipboard", not "the clipboard is empty".
    fn clipboard(&mut self) -> Option<&mut dyn Clipboard> {
        None
    }
}

/// Clipboard service (capability-gated).
pub trait Clipboard {
    fn get_text(&mut self) -> Option<String>;
    fn set_text(&mut self, text: &str) -> bool;
}

/// IME / text input bridge (capability-gated).
pub trait Ime {
    fn set_enabled(&mut self, window: WindowId, enabled: bool);
    fn set_cursor_area(&mut self, window: WindowId, origin: Point, size: Size);
}

// Runtime target detection (migrated from floom-platform-mobile).
pub mod mobile;
pub mod target_platform;
