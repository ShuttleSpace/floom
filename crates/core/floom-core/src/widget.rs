// SPDX-License-Identifier: MIT
//! Declarative widget description contract.

use crate::compose::{Child, LayoutRequest};
use crate::context::{CreateContext, EventContext, PaintContext, SemanticsContext, UpdateContext};
use floom_types::ElementId;

/// High-level UI description. Implementations must not depend on concrete renderers.
///
/// `on_unimplemented` turns a bare "trait bound not satisfied" into a message at
/// the call site that expects a widget, naming what the value actually is.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a Floem `Widget`",
    label = "not a Floem `Widget`",
    note = "this value is not a widget and cannot be mounted into a host",
    note = "rebuild the subtree from `floom::prelude` widgets"
)]
pub trait Widget {
    fn create(&self, cx: &mut dyn CreateContext) -> ElementId;
    fn update(&mut self, cx: &mut dyn UpdateContext, id: ElementId);
    /// Children to mount underneath this widget's own element.
    ///
    /// Returning an empty list (the default) makes a leaf widget. Composites
    /// rebuild this list on demand and the tree owner diffs it by
    /// [`Child::key`], so only genuinely new slots construct a widget.
    fn children(&self) -> Vec<Child> {
        Vec::new()
    }
    /// Layout intent for *this* node's own box — chiefly how it arranges its
    /// children (flex direction, gap). `None` (the default) means "leaf / no
    /// container behaviour", and the tree owner falls back to what the parent
    /// supplied for sizing.
    ///
    /// Counterpart to [`Widget::children`]: that says *what* this widget
    /// contains, this says *how* it lays them out.
    fn layout_request(&self) -> Option<LayoutRequest> {
        None
    }

    /// Take over the part of `previous`'s state that outlives a rebuild.
    ///
    /// A hot reload rebuilds the tree from source, so every widget is new;
    /// editable state (field text, switch knob, scroll position) lives in the
    /// widget, the only one that knows which fields are state rather than
    /// configuration. The default carries nothing; `previous` may be a
    /// different widget type, in which case ignore it.
    fn carry_state(&mut self, _previous: &dyn crate::WidgetAny) {}
    /// What this widget declares it paints, for an inspector's Style readout.
    ///
    /// `None` (default) means the widget does not describe its own paint, so the
    /// readout shows nothing rather than guessing from the scene — a draw op
    /// cannot say which of several rects was the background. Computed with no
    /// renderer in the loop. See [`PaintStyle`](crate::PaintStyle).
    fn paint_style(&self) -> Option<crate::PaintStyle> {
        None
    }
    fn event(&mut self, cx: &mut dyn EventContext, id: ElementId) -> bool {
        let _ = (cx, id);
        false
    }
    fn paint(&self, cx: &mut dyn PaintContext, id: ElementId) {
        let _ = (cx, id);
    }
    /// The animation this widget wants the host to keep running on its own
    /// element, or `None` (the default).
    ///
    /// Declarative: a widget is borrowed out of the host on every call and has
    /// no handle, so the host owns the running state — starting on first
    /// appearance, leaving an unchanged declaration running, cancelling on
    /// removal. **One per element**: the flat scene has no group node with a
    /// composed transform (the gap that also keeps `Scale` from working).
    fn animation(&self) -> Option<crate::AnimationSpec> {
        None
    }
    /// The host finished an animation declared through [`Self::animation`].
    ///
    /// Default: nothing. Exists for the presence transition: unmount a subtree
    /// when its exit motion ends, or reach rest after its enter motion. Called
    /// at the top of a frame, before the update pass, so re-marking dirty here
    /// folds into the same frame. Re-arming sends this again on completion.
    fn animation_finished(&mut self, _cx: &mut dyn UpdateContext, _id: ElementId) {}
    /// The shape this widget's subtree is clipped to, in its own coordinates,
    /// or `None` (default) for "content may paint outside my box".
    ///
    /// Declared, not pushed at paint time: this host paints a **flat** scene in
    /// node order, so a widget's paint is not bracketed by its children's — the
    /// host resolves this against laid-out bounds and writes the markers around
    /// the whole subtree. Applies to the widget's own paint too.
    fn clip(&self) -> Option<floom_types::ClipShape> {
        None
    }

    /// Whether this widget will ask [`UpdateContext::content_size`]. Declared,
    /// not inferred, so the host can skip the subtree walk on other nodes —
    /// doing it for every parent on every frame would charge a 100k-node tree
    /// for a measurement only scrolling containers need (`tests/allocation.rs`
    /// budgets 8 allocations on a settled frame).
    ///
    /// A `true` answer must be honest; `false` while asking costs an extra walk
    /// but is not a correctness bug. Default `false`.
    fn needs_content_size(&self) -> bool {
        false
    }
    /// The filter this widget's **whole subtree** is drawn through, or `None`
    /// (default).
    ///
    /// Declared, not pushed at paint time: a filter must see the composite of
    /// the subtree, so blurring inside `paint` would leave children's ink sharp
    /// over a blurred background; the host brackets the subtree instead.
    /// Content filter (Compose's `Modifier.blur`); filtering what sits *behind*
    /// the widget is [`crate::PaintContext::backdrop_filter`].
    fn filter(&self) -> Option<floom_types::Filter> {
        None
    }
    fn semantics(&self, cx: &mut dyn SemanticsContext, id: ElementId) {
        let _ = (cx, id);
    }
    /// An overlay this widget asked for is now open, under `handle`.
    ///
    /// The opener needs the handle to close it (a `Select` clicked again, a
    /// dialog whose owner is torn down) and cannot get it from
    /// [`EventContext::open_overlay`], which opens only after the requesting
    /// event finishes dispatching. The content gets the handle from its factory.
    ///
    /// [`EventContext::open_overlay`]: crate::EventContext::open_overlay
    fn overlay_opened(
        &mut self,
        cx: &mut dyn UpdateContext,
        id: ElementId,
        handle: crate::OverlayHandle,
    ) {
        let _ = (cx, id, handle);
    }
    /// An overlay this widget opened has closed; `content` is its content,
    /// handed back so the opener can read whatever it accumulated.
    ///
    /// The content owns the outcome (it is what the user acted on) and the
    /// opener owns the consequence (it owns the state being changed); the host
    /// remembers the asker and pairs them back up. Always called — by content,
    /// opener, or host teardown — so a cached handle must be cleared here.
    fn overlay_closed(
        &mut self,
        cx: &mut dyn UpdateContext,
        id: ElementId,
        handle: crate::OverlayHandle,
        content: Box<dyn crate::WidgetAny>,
    ) {
        let _ = (cx, id, handle, content);
    }
    /// The host moved keyboard focus onto this widget, or took it off.
    ///
    /// A widget painting a focus ring needs this; the default ignores it.
    /// Replaces a host downcast list (`downcast_mut::<Button>()`), which had to
    /// know every focusable control — a new one compiled and mounted but painted
    /// no ring, with nothing failing. Same shape as
    /// [`overlay_opened`](crate::Widget::overlay_opened) /
    /// [`overlay_closed`](crate::Widget::overlay_closed).
    fn set_focused(&mut self, focused: bool) {
        let _ = focused;
    }
    /// The pointer shape to show while this widget is under the pointer.
    /// Default: [`CursorStyle::Default`](floom_types::CursorStyle::Default).
    ///
    /// A property of what kind of thing a widget is, not of a design system —
    /// a button is a pointer under Material, Cupertino and Fluent alike. Do not
    /// add a `cursor` field to any style or a `.cursor()` widget builder.
    fn cursor(&self) -> floom_types::CursorStyle {
        floom_types::CursorStyle::Default
    }
}
