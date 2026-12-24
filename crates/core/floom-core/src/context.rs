// SPDX-License-Identifier: MIT
//! Context objects passed into widget lifecycle methods.

use std::sync::{Arc, Mutex};

use floom_types::{
    Brush, Color, ElementId, Event, Filter, FontWeight, Point, Rect, ResourceId, Shadow, Size,
    StyledText,
};

/// Context available while creating an element from a widget.
pub trait CreateContext {
    fn alloc_child(&mut self) -> ElementId;
}

/// Context available during reactive/property updates.
///
/// Carries the same overlay door as [`EventContext`] because a composite can be
/// driven by state rather than by an event: a `Dialog` sees `present` flip in
/// [`crate::Widget::update`], where there is no pointer or key to react to, and
/// still has to be able to ask the host to mount its surface.
pub trait UpdateContext {
    fn mark_dirty(&mut self, id: ElementId);
    /// The children declared by `id` changed; rebuild that subtree.
    ///
    /// Requires [`crate::Widget::children`] to be consulted again, so it is
    /// strictly more expensive than a repaint. See [`crate::compose`].
    fn mark_children_dirty(&mut self, id: ElementId);
    /// The *layout* `id` asked for changed; re-run layout before painting.
    ///
    /// A widget whose `layout_request` moves (padding, inset, intrinsic size)
    /// must call this, not just [`Self::mark_dirty`]: `WidgetHost::frame` runs
    /// layout only when layout is dirty, so a repaint alone redraws into the
    /// previous frame's geometry. Not defaulted — no honest fallback exists.
    fn mark_layout_dirty(&mut self, id: ElementId);

    /// The union of `id`'s mounted descendants' boxes, relative to `id`'s own
    /// box, or `None` if the host cannot say.
    ///
    /// A widget's `layout_request` says what it *wants*; the size of what it
    /// contains lives in the host. A scrolling container needs it to clamp its
    /// offset to `content - viewport`. Measured on the *unscrolled* layout
    /// (a size moving with the offset would be self-referential), relative to
    /// `id`'s own box. Defaults to `None` for hosts that do not lay out; zero
    /// would be indistinguishable from genuinely empty.
    fn content_size(&mut self, id: ElementId) -> Option<Size> {
        let _ = id;
        None
    }

    /// Layout box of the node being updated, in viewport coordinates.
    ///
    /// This is the *previous* frame's box — a widget is updated before layout
    /// runs — which is exactly right for anchoring an overlay to a control that
    /// already exists (`Select`'s list has nowhere to go otherwise). Defaults to
    /// an empty rect for update contexts that carry no geometry.
    fn bounds(&self) -> Rect {
        Rect::ZERO
    }

    /// The host viewport, for a composite whose overlay spans the whole window
    /// (a modal dialog's scrim, a bottom sheet's column).
    ///
    /// Defaults to an empty rect, which a caller should read as "no viewport
    /// knowledge" and not as a zero-sized window.
    fn viewport(&self) -> Rect {
        Rect::ZERO
    }

    /// Asks the host to move keyboard focus to `id`.
    ///
    /// State-driven twin of [`EventContext::request_focus`], for focus as a
    /// consequence of what mounted rather than a click. Applied after the
    /// update pass; no-op for hosts without a focus manager.
    fn request_focus(&mut self, id: ElementId) {
        let _ = id;
    }

    /// Reports the on-screen rectangle the IME composition caret occupies, so
    /// the runner can anchor the OS input-method popup above the right glyph.
    ///
    /// The state-driven twin of [`EventContext::set_ime_cursor_area`]: a caret
    /// that moved without an event (an edit from a toolbar button, a programmatic
    /// selection) still has to re-anchor the popup. `Some(rect)` while a
    /// composition is open; `None` once it ends.
    fn set_ime_cursor_area(&mut self, area: Option<Rect>) {
        let _ = area;
    }

    /// Asks the host to place `request.content` above the whole tree.
    ///
    /// The state-driven twin of [`EventContext::open_overlay`]; the same rules
    /// apply. Returns `false` when the host has no overlay support, and a
    /// composite must have a fallback for that — otherwise flipping `present`
    /// on a headless host would mount nothing at all.
    fn open_overlay(&mut self, request: crate::OverlayRequest) -> bool {
        let _ = request;
        false
    }

    /// Asks the host to close the overlay identified by `handle`.
    ///
    /// Returns whether the handle named an open overlay; `false` covers both
    /// "no such overlay" and "host has no overlays", which a caller treats the
    /// same way — the reference it held is dead either way.
    fn close_overlay(&mut self, handle: crate::OverlayHandle) -> bool {
        let _ = handle;
        false
    }

    /// Asks the host to put a native view in this node's box.
    ///
    /// State-driven twin of the overlay door: the host owns the participant's
    /// lifetime (outliving its creation frame, slot rebinding, single destroy),
    /// so a widget states the request each `update()`. Re-stating is free;
    /// changing [`NativeRequest::key`](crate::NativeRequest::key) asks for a
    /// different slot in a virtualized list. On
    /// [`NativeGrant::Refused`](crate::NativeGrant::Refused), decide what to draw
    /// instead — showing nothing turns "supported" into an empty rectangle.
    fn request_native(&mut self, request: &crate::NativeRequest) -> crate::NativeGrant {
        let _ = request;
        crate::NativeGrant::Refused
    }

    /// Bind the shared buffer a native text field edits, for the participant
    /// this node was just granted.
    ///
    /// The request carries the value to display; the host also needs the
    /// buffer to apply range edits without going back through a key event.
    fn bind_native_text(&mut self, buffer: Arc<Mutex<String>>) {
        let _ = buffer;
    }

    /// Selection last reported by a native text field, if one owns focus.
    fn native_text_selection(&self) -> Option<floom_types::TextSelection> {
        None
    }

    /// The texture this node's participant has been frozen into, if any.
    ///
    /// No windowing API can animate a live native view along a curve (let alone
    /// fade or scale it), so a transition freezes it into this texture and the
    /// framework paints that — the only way a participant follows a page
    /// transition. `Some` means the live view is hidden and this image belongs
    /// in the box; ignoring it leaves a hole for the transition (failure mode
    /// D11). Defaults to `None`.
    fn native_snapshot(&self) -> Option<crate::NativeSnapshot> {
        None
    }
}

/// Pointer/keyboard routing context.
pub trait EventContext {
    fn target(&self) -> ElementId;
    /// Layout bounds of the element receiving the event.
    ///
    /// Required so controls can turn a pointer position into a value without
    /// caching their own geometry.
    fn bounds(&self) -> Rect;
    fn cursor_position(&self) -> Option<Point>;
    /// The rectangle the host's content is visible in — the window, for a
    /// desktop host.
    ///
    /// Needed to place something *outside* the widget (a context menu near the
    /// right edge cannot learn the window edge from [`Self::bounds`]).
    ///
    /// Defaults to [`Rect::ZERO`] = "host cannot say"; treat empty as unknown
    /// and fall back to placing at the cursor.
    fn viewport(&self) -> Rect {
        Rect::ZERO
    }
    /// The event currently being dispatched.
    ///
    /// Required rather than optional: this context only exists *during*
    /// dispatch, so there is always a payload.
    fn event(&self) -> Event;
    /// Asks the host to move keyboard focus to `id`.
    ///
    /// Defaults to a no-op for hosts without a focus manager.
    fn request_focus(&mut self, id: ElementId) {
        let _ = id;
    }

    /// Asks the host to capture the pointer for `id` until the next button
    /// release.
    ///
    /// While captured, all pointer events including moves and `Up` route to
    /// `id`, so a drag past the widget's edge still ends cleanly — without it,
    /// an off-widget release leaves the widget stuck in its pressed state.
    /// Defaults to a no-op for hosts without capture.
    fn request_pointer_capture(&mut self, id: ElementId) {
        let _ = id;
    }

    /// Asks the host to scroll this widget's subtree by `offset`.
    ///
    /// Recorded and applied once `event` returns (the widget is borrowed out
    /// of the host). Applies to `target` and its descendants only, keeping
    /// scroll containers independent; no-op for hosts without scrolling.
    fn request_scroll(&mut self, offset: crate::ScrollOffset) {
        let _ = offset;
    }

    /// The same answer [`UpdateContext::content_size`] gives, on the path a
    /// wheel arrives by.
    ///
    /// [`UpdateContext::content_size`] on the wheel path: a scrolling container
    /// clamps against this extent. Defaults to `None` for hosts that do not lay
    /// out (zero would be indistinguishable from empty).
    fn content_size(&mut self, id: ElementId) -> Option<Size> {
        let _ = id;
        None
    }

    /// Asks the host to place `request.content` above the whole tree.
    ///
    /// Returns whether a host accepted it; a widget must check, or it will
    /// report a popup as open that nothing paints. The overlay opens *after*
    /// this event finishes dispatching, so its handle is valid only for
    /// [`EventContext::close_overlay`] until the command queue drains.
    fn open_overlay(&mut self, request: crate::OverlayRequest) -> bool {
        let _ = request;
        false
    }

    /// Asks the host to close the overlay identified by `handle`.
    ///
    /// Returns whether the handle named an open overlay. Defaults to `false`,
    /// so a widget can treat "not a host that knows this overlay" the same as
    /// "already closed" and drop its own reference either way.
    fn close_overlay(&mut self, handle: crate::OverlayHandle) -> bool {
        let _ = handle;
        false
    }

    /// Reports the on-screen rectangle the IME composition caret occupies, so
    /// the runner can anchor the OS input-method popup above the right glyph.
    ///
    /// `Some(rect)` while a composition is open; `None` once it ends (or if the
    /// widget is not a text input). Defaults to a no-op for hosts that do not
    /// surface composition geometry — the runner only reads it on IME events
    /// and falls back to no caret-area handshake.
    fn set_ime_cursor_area(&mut self, area: Option<Rect>) {
        let _ = area;
    }
}

/// Paint recording context — emits geometry only; no GPU types.
pub trait PaintContext {
    /// Layout bounds of the element being painted, in logical pixels.
    fn bounds(&self) -> Rect;

    /// Solid, axis-aligned rectangle.
    fn fill_rect(&mut self, rect: Rect, color: Color);

    /// A rectangle filled with a [`Brush`] — a gradient where the design asks
    /// for one, [`Brush::Solid`] in the common case.
    ///
    /// Widget-facing half of the gradient gap (A3); brush coordinates are
    /// absolute logical px, so a gradient does not rescale with its rect.
    ///
    /// Default: a backend without per-pixel brush support samples the centre
    /// colour instead of dropping the shape.
    fn fill_rect_brush(&mut self, rect: Rect, brush: &Brush) {
        self.fill_rect(rect, brush.sample(rect.center()));
    }

    /// Rectangle with uniformly rounded corners.
    ///
    /// Backends without a rounded-rect primitive may fall back to `fill_rect`;
    /// the default implementation does exactly that.
    fn fill_rounded_rect(&mut self, rect: Rect, radius: f32, color: Color) {
        let _ = radius;
        self.fill_rect(rect, color);
    }

    /// Rounded rectangle filled with a [`Brush`]. See
    /// [`PaintContext::fill_rect_brush`] for what the brush's own coordinates
    /// mean and why the default paints one representative colour.
    fn fill_rounded_rect_brush(&mut self, rect: Rect, radius: f32, brush: &Brush) {
        self.fill_rounded_rect(rect, radius, brush.sample(rect.center()));
    }

    /// Draws `shadow` behind `rect`: the rect's own silhouette, blurred and
    /// offset, composited *before* the caller draws anything on top of it.
    ///
    /// Separate from fill so the caller orders shadow before the shape and the
    /// backend reports how much blur it can do. Defaults to nothing — inventing
    /// a hard rectangle would be worse than no shadow.
    fn draw_shadow(&mut self, rect: Rect, radius: f32, shadow: &Shadow) {
        let _ = (rect, radius, shadow);
    }

    /// Filters the pixels **already drawn** inside `rect` — the backdrop half
    /// of the filter vocabulary, and the frosted-glass case.
    ///
    /// Filtering a *subtree* is [`crate::Widget::filter`], bracketed by the
    /// host; this op is for pixels already behind, which no bracket expresses.
    /// Defaults to nothing — do not paint a translucent panel and call it frost.
    fn backdrop_filter(&mut self, rect: Rect, filter: &Filter) {
        let _ = (rect, filter);
    }

    /// Runs a caller-supplied WGSL fragment shader over this element's box —
    /// the widget-facing half of the custom-shader gap (A5).
    ///
    /// The shader replaces this element's ink over one normalised coordinate
    /// space plus caller scalars; see [`floom_types::Shader`] for uniforms.
    /// Defaults to nothing: a backend with no GPU pipeline cannot honestly
    /// approximate an arbitrary fragment (software counts `shaders_skipped`).
    fn draw_shader(&mut self, shader: &floom_types::Shader) {
        let _ = shader;
    }

    /// A single run of text. `size` is the font size in logical pixels.
    /// Multi-paragraph shaped text goes through `floom-text`.
    /// `weight` is part of this signature so a glyph cache keyed on
    /// `(text, size)` cannot silently return regular ink for `Medium`.
    fn fill_text(
        &mut self,
        origin: Point,
        text: &str,
        size: f32,
        weight: FontWeight,
        color: Color,
    ) {
        let _ = (origin, text, size, weight, color);
    }

    /// A run of text in a caller-chosen family.
    ///
    /// The family is a *request*, not a guarantee: a backend that cannot
    /// resolve it falls back to the same stack the default face uses, so a
    /// caller can name a font the device may not ship without risking blank
    /// text. It is a separate op rather than a parameter on
    /// [`Self::fill_text`] because the default forwards to it, which keeps
    /// every existing backend correct without it having to know about fonts.
    fn fill_text_in(
        &mut self,
        origin: Point,
        text: &str,
        size: f32,
        weight: FontWeight,
        color: Color,
        family: &floom_types::FontFamily,
    ) {
        let _ = family;
        self.fill_text(origin, text, size, weight, color);
    }

    /// Text described in *ranges* rather than as one string.
    ///
    /// [`StyledText`] — text, base style and differing ranges — shaped by the
    /// host so the editor lays out with the same description it paints with
    /// and the caret lands on the pixels. Unlike [`Self::fill_text`], the host
    /// does not re-wrap it. Defaults to a no-op.
    fn fill_styled_text(&mut self, origin: Point, styled: &StyledText) {
        let _ = (origin, styled);
    }

    /// Fills an arbitrary vector path.
    ///
    /// Paths are in absolute logical coordinates, not tied to the element's
    /// box. Defaults to a no-op rather than guessing a bounding box.
    fn fill_path(&mut self, path: &floom_types::Path, color: Color) {
        let _ = (path, color);
    }

    /// Strokes an arbitrary vector path: the outline drawn as a band of
    /// `stroke.width` centred on the path.
    ///
    /// Separate from [`PaintContext::fill_path`] because the two answer
    /// different questions — a fill is "what is inside this shape", a stroke is
    /// "trace this shape" — and a caller that wants both calls both, in that
    /// order. Defaults to a no-op.
    fn stroke_path(&mut self, path: &floom_types::Path, stroke: &floom_types::Stroke) {
        let _ = (path, stroke);
    }

    /// Fills an arbitrary vector path with a [`Brush`].
    ///
    /// The same trade as [`PaintContext::fill_rect_brush`], and the one that
    /// lets a self-drawn chart paint its area with a ramp rather than a flat
    /// colour. Defaults to the representative colour.
    fn fill_path_brush(&mut self, path: &floom_types::Path, brush: &Brush) {
        self.fill_path(path, brush.sample(path.bounds().center()));
    }

    /// An already-registered image resource drawn into `bounds`.
    fn draw_image(&mut self, bounds: Rect, image: ResourceId) {
        let _ = (bounds, image);
    }

    /// This frame's value from the animation running on this element.
    ///
    /// The other half of [`crate::Widget::animation`]: the sampled scalar for
    /// widgets animating *part* of themselves (a progress sweep, a caret blink)
    /// rather than translating the whole element. `None` means settled state.
    fn animation_value(&self) -> Option<f64> {
        None
    }
}

/// Accessibility / semantics emission context.
pub trait SemanticsContext {
    /// Bounds of the element semantics are being emitted for.
    fn bounds(&self) -> Rect;
    fn set_label(&mut self, label: &str);
    fn set_bounds(&mut self, bounds: Rect);
    fn size_hint(&self) -> Size;
    /// Declares what kind of thing this element is.
    ///
    /// A name alone leaves a self-drawn canvas indistinguishable from decorative
    /// noise to a screen reader. Default is
    /// [`SemanticsRole::None`](crate::SemanticsRole::None) (publish nothing); a
    /// widget drawing something worth describing declares its role.
    fn set_role(&mut self, role: crate::SemanticsRole) {
        let _ = role;
    }
}
