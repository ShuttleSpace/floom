// SPDX-License-Identifier: MIT
//! Text fields macOS hosts for Floom.
//!
//! The field is a platform `NSTextField` (single line) or `NSTextView`
//! (multiline) added to the window's content view. AppKit composites a subview
//! above the host's pixels, so the system control draws, clips, scrolls to the
//! caret and shows its context menu, and Floom only carries the text in and the
//! edits out.
//!
//! Every call here runs on the main thread: the desktop run loop pumps Floom
//! from the AppKit thread, so AppKit's main-thread rule holds without a hop.
//!
//! Floom counts text in UTF-8 bytes and AppKit in UTF-16 units; the conversions
//! live in [`floom_types::text_offsets`], and only byte offsets cross back.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

use floom_native::{
    ClipSupport, DeviceRect, InputModes, NativeCapabilities, NativeCompositionMode, NativeError,
    NativeSlot, NativeSnapshot, NativeState, NativeTextState, NativeViewKind, NativeViewProvider,
    TextEdit, TextSelection,
};
use floom_types::text_offsets::{byte_offset, diff_range};
use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSBorderType, NSColor, NSFont, NSScrollView, NSTextField, NSTextInputClient, NSTextView, NSView,
};
use objc2_foundation::{NSPoint, NSRange, NSRect, NSSize, NSString};

use crate::native_appkit::NativeParent;

/// How many fields exist, so the run loop knows whether to keep polling.
///
/// A field's content changes on AppKit's thread without raising a winit event,
/// so the loop has to wake up on its own while one is alive. Counting is enough:
/// the interval is a constant and the answer is only ever "zero or not".
static LIVE: AtomicUsize = AtomicUsize::new(0);

/// Whether any text field is mounted right now.
pub fn live_fields() -> usize {
    LIVE.load(Ordering::Relaxed)
}

/// One participant's field, plus what was last pushed into it.
struct Field {
    view: FieldView,
    /// The last text the framework described. Edits are the diff from it.
    last: String,
    last_hint: String,
    last_place: Option<(i32, i32, u32, u32, bool)>,
    /// The last placement the framework asked for, so a swapped-in view can be
    /// put on it without waiting for the participant to move.
    last_state: Option<NativeState>,
    attached: bool,
    /// Focus arrived before the view reached a window. A view with no window
    /// cannot become the first responder, so the request is replayed once the
    /// view is attached — otherwise a framework that focuses on its first frame
    /// asks exactly one frame too early.
    wants_focus: bool,
}

enum FieldView {
    Single(Retained<NSTextField>),
    /// A text view lives in a scroll view: that pair is what gives a multiline
    /// field its fixed box and its scrolling, and it is the shape AppKit itself
    /// hands out for editable long text.
    Multi {
        scroll: Retained<NSScrollView>,
        text: Retained<NSTextView>,
    },
}

impl FieldView {
    fn as_view(&self) -> &NSView {
        match self {
            Self::Single(field) => field,
            Self::Multi { scroll, .. } => scroll,
        }
    }

    /// The responder that takes typing: a field, or the text view inside its
    /// scroll view.
    fn responder(&self) -> &NSView {
        match self {
            Self::Single(field) => field,
            Self::Multi { text, .. } => text,
        }
    }

    fn text(&self) -> String {
        match self {
            // While a field is being edited its live text lives in the field
            // editor, not in `stringValue`: reading the property mid-keystroke
            // hands back a half-updated string, which reports an edit that never
            // happened and merges whole words into one.
            Self::Single(field) => match field.currentEditor() {
                Some(editor) => editor.string().to_string(),
                None => field.stringValue().to_string(),
            },
            Self::Multi { text, .. } => text.string().to_string(),
        }
    }

    fn set_text(&self, value: &str) {
        let string = NSString::from_str(value);
        match self {
            // A field that is being edited keeps its live text in the shared
            // field editor, and [`Self::text`] reads it from there. Setting only
            // `stringValue` leaves that copy stale, so the next read reports the
            // stale text as an edit and the host overwrites what this call just
            // wrote: a driven `type` then lands and vanishes a frame later.
            Self::Single(field) => {
                field.setStringValue(&string);
                if let Some(editor) = field.currentEditor() {
                    editor.setString(&string);
                }
            }
            Self::Multi { text, .. } => text.setString(&string),
        }
    }

    /// Whether an input method is composing right now.
    ///
    /// Composition text lives in the field before it is committed, so treating
    /// it as content would push half-typed Pinyin into the framework with every
    /// keystroke and lose it again when the IME rewrites its marked range. The
    /// edit is reported once, after the IME commits.
    fn has_marked_text(&self) -> bool {
        match self {
            Self::Single(field) => field.currentEditor().is_some_and(|editor| {
                // `hasMarkedText` is declared `BOOL`; `msg_send!` checks the
                // type code at runtime and this one wants `bool`.
                let marked: bool = unsafe { objc2::msg_send![&*editor, hasMarkedText] };
                marked
            }),
            Self::Multi { text, .. } => text.hasMarkedText(),
        }
    }

    fn set_placeholder(&self, hint: &str) {
        if let Self::Single(field) = self {
            field.setPlaceholderString(Some(&NSString::from_str(hint)));
        }
    }

    fn set_enabled(&self, enabled: bool) {
        match self {
            Self::Single(field) => {
                field.setEditable(enabled);
                field.setSelectable(enabled);
            }
            Self::Multi { text, .. } => text.setEditable(enabled),
        }
    }

    /// The selection in UTF-16 units, or `None` when the field is not editing.
    fn selected_units(&self) -> Option<(usize, usize)> {
        match self {
            // A field only has an editor while it is being edited; without one
            // the caret is at the end of the text.
            Self::Single(field) => field
                .currentEditor()
                .map(|editor| range_units(editor.selectedRange())),
            Self::Multi { text, .. } => Some(range_units(text.selectedRange())),
        }
    }

    fn set_selection(&self, start_units: usize, end_units: usize) {
        let range = NSRange::new(start_units, end_units.saturating_sub(start_units));
        match self {
            Self::Single(field) => {
                if let Some(editor) = field.currentEditor() {
                    editor.setSelectedRange(range);
                }
            }
            Self::Multi { text, .. } => text.setSelectedRange(range),
        }
    }

    fn become_first_responder(&self) {
        let view = self.responder();
        if let Some(window) = view.window() {
            window.makeFirstResponder(Some(view.as_ref()));
        }
    }

    fn clear_first_responder(&self) {
        let view = self.responder();
        if let Some(window) = view.window() {
            let _ = window.makeFirstResponder(None);
        }
    }
}

fn range_units(range: NSRange) -> (usize, usize) {
    (range.location, range.location + range.length)
}

/// Floom's text control on macOS.
///
/// Created once per window and registered with the SDK's host, so an app that
/// just asks for a `TextInput` gets the platform field without wiring anything.
pub struct MacTextProvider {
    parent: NativeParent,
    fields: RefCell<HashMap<NativeSlot, Field>>,
}

// SAFETY: every method runs on AppKit's main thread — the desktop run loop owns
// the host and calls the provider from the same thread it drains AppKit on.
// The `RefCell` never crosses a thread, and the `Send` claim is only there
// because the registry stores providers behind one trait object.
unsafe impl Send for MacTextProvider {}

impl MacTextProvider {
    /// Wrap the window's content view. Must be called on the main thread.
    pub fn new(parent: NativeParent) -> Self {
        Self {
            parent,
            fields: RefCell::new(HashMap::new()),
        }
    }

    fn make_view(&self, mtm: MainThreadMarker, multiline: bool) -> FieldView {
        if multiline {
            let scroll = NSTextView::scrollableTextView(mtm);
            // A scroll view draws nothing by default, so a multiline field would
            // be an invisible box on a white window. The bezel is what AppKit
            // gives a text area, and the scroller is what makes long text
            // obviously scrollable.
            scroll.setBorderType(NSBorderType::BezelBorder);
            scroll.setHasVerticalScroller(true);
            let text = scroll
                .documentView()
                .and_then(|view| view.downcast::<NSTextView>().ok())
                .expect("a scrollable text view holds a text view");
            let white = NSColor::whiteColor();
            let black = NSColor::blackColor();
            let font = NSFont::systemFontOfSize(14.0);
            text.setEditable(true);
            text.setRichText(false);
            text.setDrawsBackground(true);
            text.setBackgroundColor(&white);
            text.setTextColor(Some(&black));
            text.setFont(Some(&font));
            FieldView::Multi { scroll, text }
        } else {
            let field = NSTextField::initWithFrame(NSTextField::alloc(mtm), NSRect::default());
            let white = NSColor::whiteColor();
            let black = NSColor::blackColor();
            let font = NSFont::systemFontOfSize(14.0);
            field.setBezeled(true);
            field.setDrawsBackground(true);
            field.setBackgroundColor(Some(&white));
            field.setTextColor(Some(&black));
            field.setFont(Some(&font));
            field.setEditable(true);
            field.setSelectable(true);
            field.setUsesSingleLineMode(true);
            // `usesSingleLineMode` alone still wraps: the cell decides, and a
            // wrapping cell turns a one-line field into two lines of text. A
            // single-line field clips instead of growing.
            if let Some(cell) = field.cell() {
                cell.setWraps(false);
                cell.setScrollable(true);
            }
            FieldView::Single(field)
        }
    }

    /// Put the field on the framework's pixel rect.
    ///
    /// The framework's rects are top-left logical; AppKit reads a frame in the
    /// parent's own coordinate system, so a non-flipped parent mirrors the
    /// origin rather than the size.
    fn place(&self, field: &mut Field, state: NativeState) {
        let rect = state.rect;
        let key = (
            rect.x0.round() as i32,
            rect.y0.round() as i32,
            rect.width().round() as u32,
            rect.height().round() as u32,
            state.visible,
        );
        if field.last_place == Some(key) {
            return;
        }
        field.last_place = Some(key);

        let (parent_width, parent_height) = self.parent.extent();
        let y = if self.parent.is_flipped() {
            rect.y0
        } else {
            parent_height - rect.y0 - rect.height()
        };
        let frame = NSRect::new(
            NSPoint::new(rect.x0, y),
            NSSize::new(rect.width(), rect.height()),
        );
        let view = field.view.as_view();
        view.setFrame(frame);
        view.setHidden(!state.visible);
        if !field.attached {
            self.parent.view().addSubview(view);
            field.attached = true;
        }
        if field.wants_focus {
            field.view.become_first_responder();
        }
        let _ = parent_width;
    }
}

impl NativeViewProvider for MacTextProvider {
    fn capabilities(&self) -> NativeCapabilities {
        NativeCapabilities {
            modes: std::borrow::Cow::Borrowed(&[NativeCompositionMode::Overlay]),
            snapshot: false,
            input: InputModes::ALL,
            focusable: true,
            clip: ClipSupport::Platform,
            text_input: true,
        }
    }

    fn create(&mut self, slot: NativeSlot, kind: NativeViewKind) -> Result<(), NativeError> {
        if kind != NativeViewKind::TextInput {
            return Err(NativeError::Unsupported("only text fields"));
        }
        // The multiline flag only arrives with the first text state, so the
        // initial view is single line and `set_text_input` swaps it if needed.
        let mtm = MainThreadMarker::new().ok_or(NativeError::Unsupported("not the main thread"))?;
        let view = self.make_view(mtm, false);
        self.fields.borrow_mut().insert(
            slot,
            Field {
                view,
                last: String::new(),
                last_hint: String::new(),
                last_place: None,
                last_state: None,
                attached: false,
                wants_focus: false,
            },
        );
        LIVE.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }

    fn destroy(&mut self, slot: NativeSlot) {
        if let Some(field) = self.fields.borrow_mut().remove(&slot) {
            if field.attached {
                field.view.as_view().removeFromSuperview();
            }
            LIVE.fetch_sub(1, Ordering::Relaxed);
        }
    }

    fn apply(&mut self, slot: NativeSlot, state: NativeState) {
        let mut fields = self.fields.borrow_mut();
        if let Some(field) = fields.get_mut(&slot) {
            field.last_state = Some(state);
            self.place(field, state);
        }
    }

    fn focus(&mut self, slot: NativeSlot) {
        if let Some(field) = self.fields.borrow_mut().get_mut(&slot) {
            field.wants_focus = true;
            field.view.become_first_responder();
        }
    }

    fn blur(&mut self, slot: NativeSlot) {
        if let Some(field) = self.fields.borrow_mut().get_mut(&slot) {
            field.wants_focus = false;
            field.view.clear_first_responder();
        }
    }

    fn snapshot(&mut self, _slot: NativeSlot) -> Option<NativeSnapshot> {
        None
    }

    fn restore(&mut self, _slot: NativeSlot) {}

    fn set_text_input(&mut self, slot: NativeSlot, state: &NativeTextState) {
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        let mut fields = self.fields.borrow_mut();
        let Some(field) = fields.get_mut(&slot) else {
            return;
        };
        // Single line and multiline are different AppKit classes, so a change
        // in the flag is a different control, not a property of this one.
        let wants_multi = state.multiline;
        let is_multi = matches!(field.view, FieldView::Multi { .. });
        if wants_multi != is_multi {
            let view = self.make_view(mtm, wants_multi);
            if field.attached {
                field.view.as_view().removeFromSuperview();
                let parent = self.parent.view();
                parent.addSubview(view.as_view());
            }
            field.view = view;
            // A swapped-in view has never been placed: without this the new
            // control keeps a zero frame until the participant happens to move.
            field.last_place = None;
            if let Some(state) = field.last_state {
                self.place(field, state);
            }
        }

        if field.last != state.value {
            field.view.set_text(&state.value);
            let (start, end) = units_in_text(&state.value, &state.selection);
            field.view.set_selection(start, end);
            field.last = state.value.clone();
        }
        if field.last_hint != state.placeholder {
            field.view.set_placeholder(&state.placeholder);
            field.last_hint = state.placeholder.clone();
        }
        if !state.enabled {
            field.view.set_enabled(false);
        }
    }

    fn take_text_edits(&mut self, slot: NativeSlot) -> Vec<TextEdit> {
        let mut fields = self.fields.borrow_mut();
        let Some(field) = fields.get_mut(&slot) else {
            return Vec::new();
        };
        if field.view.has_marked_text() {
            return Vec::new();
        }
        let current = field.view.text();
        if current == field.last {
            return Vec::new();
        }
        let (range, insert) = diff_range(&field.last, &current);
        let (start_units, end_units) = field
            .view
            .selected_units()
            .unwrap_or((current.len(), current.len()));
        let selection = TextSelection {
            anchor: byte_offset(&current, start_units as i32),
            focus: byte_offset(&current, end_units as i32),
        };
        field.last = current;
        vec![TextEdit {
            range,
            insert,
            selection,
        }]
    }
}

/// Floom's byte offsets, expressed as the UTF-16 units AppKit counts in.
fn units_in_text(text: &str, selection: &TextSelection) -> (usize, usize) {
    (
        units_in(text, selection.anchor),
        units_in(text, selection.focus),
    )
}

fn units_in(text: &str, byte: usize) -> usize {
    let byte = byte.min(text.len());
    text.get(..byte)
        .map(|head| head.encode_utf16().count())
        .unwrap_or(0)
}

/// The device rect a field paints into, for tests and for logging.
pub fn device_rect(state: NativeState) -> DeviceRect {
    state.device_rect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_offsets_count_utf16_and_survive_cjk() {
        assert_eq!(units_in("abc", 3), 3);
        assert_eq!(units_in("汉字", 3), 1);
        assert_eq!(units_in("汉字", 6), 2);
        // An emoji is one scalar but two UTF-16 units.
        assert_eq!(units_in("😀a", 4), 2);
        assert_eq!(units_in("😀a", 5), 3);
    }

    #[test]
    fn unit_offsets_clamp_past_the_end() {
        assert_eq!(units_in("ab", 99), 2);
    }
}
