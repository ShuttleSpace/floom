// SPDX-License-Identifier: MIT
//! macOS side of the desktop accessibility bridge.
//!
//! Hands the retained semantics frame to `NSAccessibility` through
//! `accesskit_macos`. The action handler runs on the main thread inside
//! AppKit's call, but the widget tree lives one layer up, so actions are queued
//! and drained on the next poll — the same shape the Android side uses for its
//! `AccessibilityNodeProvider`.
//!
//! The view is winit's own `NSView` subclass, which knows nothing about
//! accessibility, so the bridge has to install the methods itself: that is what
//! `SubclassingAdapter` does, and it is the only reason this module does not use
//! the plain `Adapter`. The plain one assumes the view already answers
//! `accessibilityChildren`, which winit's does not — with it, AppKit never asks
//! for the tree at all and the window exposes its title bar and nothing else.

use std::cell::RefCell;
use std::rc::Rc;

use accesskit::{ActionHandler, ActionRequest, ActivationHandler, TreeUpdate};

use super::ActionQueue;

/// Queues AppKit's actions for the next poll.
struct Queue(ActionQueue);

impl ActionHandler for Queue {
    fn do_action(&mut self, request: ActionRequest) {
        if let Ok(mut queue) = self.0.lock() {
            queue.push(request);
        }
    }
}

/// Hands AppKit the tree the first time it asks for one.
///
/// AppKit asks when an assistive client starts reading — which can be long
/// after the frame that produced the tree, and on a different call stack. The
/// latest tree is therefore kept here rather than being pushed blindly: an
/// update handed to an inactive adapter is dropped, and the client that
/// activates it would see an empty window.
struct Activation {
    latest: Rc<RefCell<Option<TreeUpdate>>>,
}

impl ActivationHandler for Activation {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        self.latest.borrow().clone()
    }
}

/// One window's `NSAccessibility` adapter.
pub struct MacBridge {
    adapter: accesskit_macos::SubclassingAdapter,
    /// The last tree pushed, kept for [`Activation::request_initial_tree`].
    latest: Rc<RefCell<Option<TreeUpdate>>>,
}

impl MacBridge {
    /// Build an adapter over `view`, an `NSView` the caller owns.
    ///
    /// Must be called on the main thread, before the view is shown: the
    /// adapter changes the view's class to one that answers AppKit's
    /// accessibility methods.
    ///
    /// # Safety
    ///
    /// `view` must be a live `NSView` that remains alive while this adapter
    /// exists.
    pub unsafe fn attach(view: *mut std::ffi::c_void, actions: ActionQueue) -> Self {
        let latest: Rc<RefCell<Option<TreeUpdate>>> = Rc::new(RefCell::new(None));
        // SAFETY: the caller passes a live `NSView` from winit's window handle,
        // on the main thread, and keeps the window alive while this adapter
        // exists.
        let adapter = unsafe {
            accesskit_macos::SubclassingAdapter::new(
                view,
                Activation {
                    latest: Rc::clone(&latest),
                },
                Queue(actions),
            )
        };
        Self { adapter, latest }
    }

    /// Hand `update` to AppKit, or keep it for the client that activates us.
    pub fn push(&mut self, update: accesskit::TreeUpdate) {
        *self.latest.borrow_mut() = Some(update.clone());
        if let Some(events) = self.adapter.update_if_active(|| update) {
            events.raise();
        }
    }
}

/// The `NSView` a winit window draws into.
pub fn ns_view(window: &dyn winit::window::Window) -> Option<*mut std::ffi::c_void> {
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let handle = window.window_handle().ok()?;
    match handle.as_raw() {
        RawWindowHandle::AppKit(appkit) => Some(appkit.ns_view.as_ptr()),
        _ => None,
    }
}
