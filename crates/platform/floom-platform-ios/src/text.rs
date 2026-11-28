// SPDX-License-Identifier: MIT
//! Text fields iOS hosts for Floom.
//!
//! The field is a platform `UITextField` (single line) or `UITextView`
//! (multiline) put in Floom's own view. UIKit composites a subview above the
//! host's pixels, so the system control draws, scrolls, clips and shows its
//! context menu, and Floom only carries the text in and the edits out.
//!
//! Every call here runs on the main thread: the host pumps Floom from a
//! `CADisplayLink`, which fires there, so UIKit's main-thread rule holds
//! without a hop.
//!
//! Floom counts text in UTF-8 bytes and UIKit in UTF-16 units; the conversions
//! live in [`floom_types::text_offsets`], and only byte offsets cross back.

use std::collections::HashMap;
use std::ffi::{CStr, CString};
use std::sync::Mutex;

use floom_native::{
    ClipSupport, InputModes, NativeCapabilities, NativeCompositionMode, NativeError, NativeSlot,
    NativeSnapshot, NativeState, NativeTextState, NativeViewKind, NativeViewProvider, TextEdit,
    TextSelection,
};
use floom_types::text_offsets::{byte_offset, diff_range, utf16_index};
use objc2::msg_send;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_core_foundation::{CGPoint, CGRect, CGSize};

/// The text colour Floom's painted field uses, as a UIKit colour.
const TEXT_RGB: (f64, f64, f64) = (
    0x1D as f64 / 255.0,
    0x1B as f64 / 255.0,
    0x20 as f64 / 255.0,
);

/// `UITextFieldViewMode.always`, so the padding spacer survives editing.
const LEFT_VIEW_ALWAYS: isize = 3;

/// One hosted field. `multiline` is tracked because UIKit uses two different
/// classes for the two shapes; changing it replaces the view.
struct Field {
    view: Retained<AnyObject>,
    multiline: bool,
    /// The text this provider last reported (or last pushed), so a frame with
    /// no change produces no edit.
    last: String,
    last_hint: String,
    last_enabled: Option<bool>,
    /// The frame and visibility last handed to UIKit, so a frame that moves
    /// nothing costs no call.
    last_place: Option<(f64, f64, f64, f64, bool)>,
}

/// Text fields this provider owns, keyed by the slot that asked for them.
#[derive(Default)]
pub struct IosTextProvider {
    fields: Mutex<HashMap<NativeSlot, Field>>,
}

impl IosTextProvider {
    pub fn new() -> Self {
        Self::default()
    }
}

/// An `NSString` from a Rust string, or `None` if it holds an interior NUL.
fn nsstring(text: &str) -> Option<Retained<AnyObject>> {
    let c = CString::new(text).ok()?;
    unsafe {
        let s: *mut AnyObject =
            msg_send![objc2::class!(NSString), stringWithUTF8String: c.as_ptr()];
        Retained::retain(s)
    }
}

/// The root view fields live in: Floom's own view, reached through the window
/// because the host never hands Rust a pointer to it.
fn root_view() -> Option<Retained<AnyObject>> {
    unsafe {
        let app: *mut AnyObject = msg_send![objc2::class!(UIApplication), sharedApplication];
        if app.is_null() {
            return None;
        }
        let mut window: *mut AnyObject = msg_send![app, keyWindow];
        if window.is_null() {
            let windows: *mut AnyObject = msg_send![app, windows];
            if windows.is_null() {
                return None;
            }
            window = msg_send![windows, firstObject];
        }
        if window.is_null() {
            return None;
        }
        let controller: *mut AnyObject = msg_send![window, rootViewController];
        if controller.is_null() {
            return None;
        }
        let view: *mut AnyObject = msg_send![controller, view];
        Retained::retain(view)
    }
}

/// Build the platform control. `multiline` picks the class, because UIKit has
/// no single view that is both.
fn new_view(multiline: bool) -> Option<Retained<AnyObject>> {
    let zero = CGRect {
        origin: CGPoint { x: 0.0, y: 0.0 },
        size: CGSize {
            width: 0.0,
            height: 0.0,
        },
    };
    unsafe {
        let allocated: *mut AnyObject = if multiline {
            msg_send![objc2::class!(UITextView), alloc]
        } else {
            msg_send![objc2::class!(UITextField), alloc]
        };
        let view: *mut AnyObject = msg_send![allocated, initWithFrame: zero];
        let view = Retained::from_raw(view)?;

        let white: *mut AnyObject = msg_send![objc2::class!(UIColor), whiteColor];
        let dark: *mut AnyObject = msg_send![
            objc2::class!(UIColor),
            colorWithRed: TEXT_RGB.0,
            green: TEXT_RGB.1,
            blue: TEXT_RGB.2,
            alpha: 1.0f64
        ];
        let font: *mut AnyObject = msg_send![objc2::class!(UIFont), systemFontOfSize: 16.0f64];
        let layer: *mut AnyObject = msg_send![&*view, layer];
        let _: () = msg_send![&*view, setBackgroundColor: white];
        let _: () = msg_send![&*view, setTextColor: dark];
        let _: () = msg_send![&*view, setFont: font];
        let _: () = msg_send![layer, setCornerRadius: 4.0f64];
        let _: () = msg_send![&*view, setClipsToBounds: true];

        if multiline {
            // A text view has no border style, so its own tint is the frame:
            // Floom's canvas is white and an untinted field would vanish.
            let sunken: *mut AnyObject =
                msg_send![objc2::class!(UIColor), colorWithWhite: 0.95f64, alpha: 1.0f64];
            let _: () = msg_send![&*view, setBackgroundColor: sunken];
            let _: () = msg_send![&*view, setScrollEnabled: true];
            let _: () = msg_send![&*view, setEditable: true];
        } else {
            // `UITextBorderStyleLine`: the control draws its own box, which is
            // the cheapest visible frame that needs no layer colour.
            let _: () = msg_send![&*view, setBorderStyle: 1isize];
            let spacer: *mut AnyObject = msg_send![objc2::class!(UIView), alloc];
            let spacer_frame = CGRect {
                origin: CGPoint { x: 0.0, y: 0.0 },
                size: CGSize {
                    width: 12.0,
                    height: 1.0,
                },
            };
            let spacer: *mut AnyObject = msg_send![spacer, initWithFrame: spacer_frame];
            let _: () = msg_send![&*view, setLeftView: spacer];
            let _: () = msg_send![&*view, setLeftViewMode: LEFT_VIEW_ALWAYS];
            let _: () = msg_send![spacer, release];
        }
        let _: () = msg_send![&*view, setUserInteractionEnabled: true];
        Some(view)
    }
}

/// Put the field in Floom's view if it is not there yet.
fn attach(field: &Field) -> Result<(), String> {
    unsafe {
        let parent: *mut AnyObject = msg_send![&*field.view, superview];
        if !parent.is_null() {
            return Ok(());
        }
    }
    let root = root_view().ok_or("no root view")?;
    unsafe {
        let _: () = msg_send![&*root, addSubview: &*field.view];
    }
    Ok(())
}

fn place(field: &Field, x: f64, y: f64, width: f64, height: f64, visible: bool) {
    attach(field).unwrap_or_else(|err| log_once(&format!("cannot place a text field: {err}")));
    unsafe {
        let frame = CGRect {
            origin: CGPoint { x, y },
            size: CGSize { width, height },
        };
        let _: () = msg_send![&*field.view, setFrame: frame];
        let _: () = msg_send![&*field.view, setHidden: !visible];
    }
}

fn configure(field: &Field, hint: &str, enabled: bool) {
    unsafe {
        // `UITextView` has no placeholder property; a multiline field shows its
        // hint only until the first keystroke, which for an empty field is the
        // common case either way.
        if !field.multiline
            && let Some(text) = nsstring(hint)
        {
            let _: () = msg_send![&*field.view, setPlaceholder: &*text];
        }
        let _: () = msg_send![&*field.view, setUserInteractionEnabled: enabled];
    }
}

/// Push the authoritative value and caret, given in UTF-8 bytes.
fn set_value(field: &Field, value: &str, selection: &TextSelection) {
    let Some(text) = nsstring(value) else {
        return;
    };
    unsafe {
        let _: () = msg_send![&*field.view, setText: &*text];
        set_selection(
            &field.view,
            utf16_index(value, selection.anchor),
            utf16_index(value, selection.focus),
        );
    }
}

fn set_selection(view: &AnyObject, start: usize, end: usize) {
    unsafe {
        let begin: *mut AnyObject = msg_send![view, beginningOfDocument];
        if begin.is_null() {
            return;
        }
        let from: *mut AnyObject =
            msg_send![view, positionFromPosition: begin, offset: start as isize];
        let to: *mut AnyObject = msg_send![view, positionFromPosition: begin, offset: end as isize];
        if from.is_null() || to.is_null() {
            return;
        }
        let range: *mut AnyObject = msg_send![view, textRangeFromPosition: from, toPosition: to];
        if range.is_null() {
            return;
        }
        let _: () = msg_send![view, setSelectedTextRange: range];
    }
}

fn view_text(view: &AnyObject) -> Option<String> {
    unsafe {
        let text: *mut AnyObject = msg_send![view, text];
        if text.is_null() {
            return Some(String::new());
        }
        let utf8: *const std::ffi::c_char = msg_send![text, UTF8String];
        if utf8.is_null() {
            return None;
        }
        Some(CStr::from_ptr(utf8).to_string_lossy().into_owned())
    }
}

/// The caret, in UTF-8 bytes. `None` means UIKit has no selection to report.
fn view_selection(view: &AnyObject, text: &str) -> Option<TextSelection> {
    unsafe {
        let begin: *mut AnyObject = msg_send![view, beginningOfDocument];
        let range: *mut AnyObject = msg_send![view, selectedTextRange];
        if begin.is_null() || range.is_null() {
            return None;
        }
        let start: *mut AnyObject = msg_send![range, start];
        let end: *mut AnyObject = msg_send![range, end];
        if start.is_null() || end.is_null() {
            return None;
        }
        let anchor: isize = msg_send![view, offsetFromPosition: begin, toPosition: start];
        let focus: isize = msg_send![view, offsetFromPosition: begin, toPosition: end];
        Some(TextSelection {
            anchor: byte_offset(text, anchor as i32),
            focus: byte_offset(text, focus as i32),
        })
    }
}

fn log_once(err: &str) {
    static REPORTED: Mutex<Option<String>> = Mutex::new(None);
    let Ok(mut reported) = REPORTED.lock() else {
        return;
    };
    if reported.as_deref() == Some(err) {
        return;
    }
    eprintln!("floom-ios: {err}");
    *reported = Some(err.to_owned());
}

impl NativeViewProvider for IosTextProvider {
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
            return Err(NativeError::Unsupported("iOS text field: not a text input"));
        }
        let view = new_view(false).ok_or(NativeError::Unsupported(
            "iOS text field: cannot create a UITextField",
        ))?;
        let mut fields = self
            .fields
            .lock()
            .map_err(|_| NativeError::Unsupported("poisoned"))?;
        fields.insert(
            slot,
            Field {
                view,
                multiline: false,
                last: String::new(),
                last_hint: String::new(),
                last_enabled: None,
                last_place: None,
            },
        );
        eprintln!("floom-ios: text field created slot={}", slot.id.index());
        Ok(())
    }

    fn destroy(&mut self, slot: NativeSlot) {
        let Ok(mut fields) = self.fields.lock() else {
            return;
        };
        let Some(field) = fields.remove(&slot) else {
            return;
        };
        // Detach first: a field left in the hierarchy keeps taking touches
        // after its slot was recycled.
        unsafe {
            let _: () = msg_send![&*field.view, removeFromSuperview];
        }
    }

    fn apply(&mut self, slot: NativeSlot, state: NativeState) {
        let Ok(mut fields) = self.fields.lock() else {
            return;
        };
        let Some(field) = fields.get_mut(&slot) else {
            return;
        };
        let wanted = (
            state.rect.x0,
            state.rect.y0,
            state.rect.width(),
            state.rect.height(),
            state.visible,
        );
        if field.last_place == Some(wanted) {
            return;
        }
        place(field, wanted.0, wanted.1, wanted.2, wanted.3, wanted.4);
        field.last_place = Some(wanted);
    }

    fn focus(&mut self, slot: NativeSlot) {
        let Ok(fields) = self.fields.lock() else {
            return;
        };
        let Some(field) = fields.get(&slot) else {
            return;
        };
        unsafe {
            let became: bool = msg_send![&*field.view, becomeFirstResponder];
            eprintln!(
                "floom-ios: text focus slot={} became={became}",
                slot.id.index()
            );
        }
    }

    /// UIKit composites the field itself; a snapshot is not what this provider
    /// is for, and claiming one would make the host drop the real view.
    fn snapshot(&mut self, _slot: NativeSlot) -> Option<NativeSnapshot> {
        None
    }

    fn restore(&mut self, _slot: NativeSlot) {}

    fn blur(&mut self, slot: NativeSlot) {
        let Ok(fields) = self.fields.lock() else {
            return;
        };
        let Some(field) = fields.get(&slot) else {
            return;
        };
        unsafe {
            // Returns `BOOL`: declaring it `()` makes `msg_send!` compare type
            // codes and panic at runtime instead of compiling away.
            let _: bool = msg_send![&*field.view, resignFirstResponder];
        }
    }

    fn set_text_input(&mut self, slot: NativeSlot, state: &NativeTextState) {
        let Ok(mut fields) = self.fields.lock() else {
            return;
        };
        let Some(field) = fields.get_mut(&slot) else {
            return;
        };
        // UIKit has no view that is both a single-line and a multiline field.
        if field.multiline != state.multiline {
            let Some(view) = new_view(state.multiline) else {
                log_once("cannot switch a text field to multiline");
                return;
            };
            unsafe {
                let _: () = msg_send![&*field.view, removeFromSuperview];
                let frame: CGRect = msg_send![&*field.view, frame];
                let _: () = msg_send![&*view, setFrame: frame];
            }
            field.view = view;
            field.multiline = state.multiline;
            field.last_hint.clear();
            field.last_enabled = None;
            field.last_place = None;
        }
        if field.last_hint != state.placeholder || field.last_enabled != Some(state.enabled) {
            configure(field, &state.placeholder, state.enabled);
            field.last_hint = state.placeholder.clone();
            field.last_enabled = Some(state.enabled);
        }
        if field.last == state.value {
            return;
        }
        set_value(field, &state.value, &state.selection);
        eprintln!(
            "floom-ios: text set slot={} value={:?} selection={}..{}",
            slot.id.index(),
            state.value,
            state.selection.anchor,
            state.selection.focus
        );
        field.last = state.value.clone();
    }

    fn take_text_edits(&mut self, slot: NativeSlot) -> Vec<TextEdit> {
        let Ok(mut fields) = self.fields.lock() else {
            return Vec::new();
        };
        let Some(field) = fields.get_mut(&slot) else {
            return Vec::new();
        };
        let Some(text) = view_text(&field.view) else {
            return Vec::new();
        };
        if text == field.last {
            return Vec::new();
        }
        let (range, insert) = diff_range(&field.last, &text);
        let selection = view_selection(&field.view, &text).unwrap_or(TextSelection {
            anchor: text.len(),
            focus: text.len(),
        });
        eprintln!(
            "floom-ios: text edit slot={} range={}..{} insert={:?} caret={}",
            slot.id.index(),
            range.start,
            range.end,
            insert,
            selection.focus
        );
        field.last = text;
        vec![TextEdit {
            range,
            insert,
            selection,
        }]
    }
}
