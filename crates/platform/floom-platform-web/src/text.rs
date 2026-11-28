// SPDX-License-Identifier: MIT
//! The DOM half of text input: a real `<input>` / `<textarea>` over the canvas.
//!
//! Every other platform hosts a text field by handing the OS a native control
//! (`UITextField`, `EditText`, `NSTextField`, ArkUI `TextInput`). The browser's
//! equivalent is a form element positioned on top of the `<canvas>`: it is the
//! only thing in the page that owns an editing session, and therefore the only
//! thing that can give selection, caret movement, horizontal scrolling, IME
//! composition, the long-press/right-click menu, autofill and the soft keyboard
//! on a phone. A canvas-painted field would have to reimplement all of it.
//!
//! So the provider is thin on purpose: it owns element placement and the
//! text/selection round trip, and nothing else. The browser is the source of
//! truth for the value; Floom receives range edits computed from the previous
//! value it pushed in (`diff_range`), exactly like the Android and iOS adapters.
//!
//! Typing in the element raises no Floom input event, so the provider also
//! installs an `input` listener per field that calls [`crate::wake`] — the
//! browser counterpart of the Android redraw pump: without it the host only
//! drains the edit when the user next touches the canvas.

#![cfg(target_arch = "wasm32")]

use std::cell::RefCell;
use std::collections::HashMap;

use floom_native::{
    ClipSupport, InputModes, NativeCapabilities, NativeCompositionMode, NativeError, NativeSlot,
    NativeSnapshot, NativeState, NativeTextState, NativeViewKind, NativeViewProvider, TextEdit,
    TextSelection,
};
use floom_types::text_offsets::{byte_offset, diff_range};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{Element, HtmlElement};

/// One field: the element, its listener (kept alive with the field) and what
/// the host last told it, so an unchanged frame costs no DOM work.
struct Field {
    element: HtmlElement,
    /// Dropped with the field; dropping detaches the `input` listener.
    listener: Closure<dyn FnMut(web_sys::Event)>,
    multiline: bool,
    last: String,
    last_hint: String,
    last_place: Option<(i64, i64, i64, i64, bool, u32)>,
    last_enabled: Option<bool>,
}

/// Hosts DOM form elements for [`NativeViewKind::TextInput`] participants.
#[derive(Default)]
pub struct WebTextProvider {
    fields: RefCell<HashMap<(u32, u32), Field>>,
}

impl WebTextProvider {
    pub fn new() -> Self {
        Self::default()
    }

    fn value_of(element: &HtmlElement) -> String {
        reflect_string(element, "value").unwrap_or_default()
    }

    /// `(start, end)` in UTF-16 units, `None` when the element has no selection
    /// API (which would be a non-form element — not a case this provider makes).
    fn selection_of(element: &HtmlElement) -> Option<(i64, i64)> {
        let start = reflect_f64(element, "selectionStart")? as i64;
        let end = reflect_f64(element, "selectionEnd").unwrap_or(start as f64) as i64;
        Some((start, end))
    }
}

fn reflect(element: &Element, name: &str) -> Option<JsValue> {
    js_sys::Reflect::get(element, &JsValue::from_str(name)).ok()
}

fn reflect_string(element: &Element, name: &str) -> Option<String> {
    reflect(element, name)?.as_string()
}

fn reflect_f64(element: &Element, name: &str) -> Option<f64> {
    reflect(element, name)?.as_f64()
}

impl NativeViewProvider for WebTextProvider {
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
        if !matches!(kind, NativeViewKind::TextInput) {
            return Err(NativeError::Provider(
                "the web text provider hosts TextInput only".into(),
            ));
        }
        let document = web_sys::window()
            .and_then(|w| w.document())
            .ok_or_else(|| NativeError::Provider("no document on the web".into()))?;
        let element = document
            .create_element("input")
            .map_err(|e| NativeError::Provider(format!("create input element: {e:?}").into()))?
            .dyn_into::<HtmlElement>()
            .map_err(|_| NativeError::Provider("input is not an HtmlElement".into()))?;

        // `position: fixed` with explicit viewport coordinates: the host hands
        // over window-space rects, so no ancestor's scroll offset can shift it.
        let style = element.style();
        let _ = style.set_property("position", "fixed");
        let _ = style.set_property("box-sizing", "border-box");
        let _ = style.set_property("margin", "0");
        let _ = style.set_property("padding", "8px 12px");
        let _ = style.set_property("border", "1px solid #1D1B20");
        let _ = style.set_property("border-radius", "4px");
        let _ = style.set_property("background-color", "#FFFFFF");
        let _ = style.set_property("color", "#1D1B20");
        let _ = style.set_property("font", "16px sans-serif");
        let _ = style.set_property("display", "none");
        let _ = element.set_attribute("type", "text");
        let _ = element.set_attribute("autocomplete", "off");
        let _ = element.set_attribute("spellcheck", "false");

        // Typing here is not a Floom input event; the listener is what turns it
        // into a frame.
        let listener = Closure::wrap(Box::new(move |_event: web_sys::Event| {
            crate::wake();
        }) as Box<dyn FnMut(web_sys::Event)>);
        let _ = element.add_event_listener_with_callback(
            "input",
            listener.as_ref().unchecked_ref::<js_sys::Function>(),
        );

        let body = document
            .body()
            .ok_or_else(|| NativeError::Provider("document has no body".into()))?;
        body.append_child(&element)
            .map_err(|e| NativeError::Provider(format!("append the field: {e:?}").into()))?;

        self.fields.borrow_mut().insert(
            (slot.generation, slot.id.index()),
            Field {
                element,
                listener,
                multiline: false,
                last: String::new(),
                last_hint: String::new(),
                last_place: None,
                last_enabled: None,
            },
        );
        Ok(())
    }

    fn destroy(&mut self, slot: NativeSlot) {
        // `remove()` is enough: it detaches the element, and dropping the field
        // drops the listener with it.
        if let Some(field) = self
            .fields
            .borrow_mut()
            .remove(&(slot.generation, slot.id.index()))
        {
            field.element.remove();
        }
    }

    fn apply(&mut self, slot: NativeSlot, state: NativeState) {
        let mut fields = self.fields.borrow_mut();
        let Some(field) = fields.get_mut(&(slot.generation, slot.id.index())) else {
            return;
        };
        // Rects cross in logical units, which is CSS pixels.
        let place = (
            state.rect.x0.round() as i64,
            state.rect.y0.round() as i64,
            (state.rect.x1 - state.rect.x0).round() as i64,
            (state.rect.y1 - state.rect.y0).round() as i64,
            state.visible,
            state.z,
        );
        if field.last_place == Some(place) {
            return;
        }
        field.last_place = Some(place);
        let style = field.element.style();
        let _ = style.set_property("left", &format!("{}px", place.0));
        let _ = style.set_property("top", &format!("{}px", place.1));
        let _ = style.set_property("width", &format!("{}px", place.2));
        let _ = style.set_property("height", &format!("{}px", place.3));
        let _ = style.set_property("z-index", &place.5.to_string());
        let _ = style.set_property("display", if place.4 { "block" } else { "none" });
    }

    fn focus(&mut self, slot: NativeSlot) {
        if let Some(field) = self
            .fields
            .borrow()
            .get(&(slot.generation, slot.id.index()))
        {
            let _ = field.element.focus();
        }
    }

    fn blur(&mut self, slot: NativeSlot) {
        if let Some(field) = self
            .fields
            .borrow()
            .get(&(slot.generation, slot.id.index()))
        {
            let _ = field.element.blur();
        }
    }

    fn snapshot(&mut self, _slot: NativeSlot) -> Option<NativeSnapshot> {
        None
    }

    fn restore(&mut self, _slot: NativeSlot) {}

    fn set_text_input(&mut self, slot: NativeSlot, state: &NativeTextState) {
        let mut fields = self.fields.borrow_mut();
        let Some(field) = fields.get_mut(&(slot.generation, slot.id.index())) else {
            return;
        };

        if field.multiline != state.multiline {
            // `<input>` cannot wrap and `<textarea>` always can: the element
            // type is the single-line/multiline switch, so a change rebuilds
            // it rather than trying to fake one with the other.
            let document = web_sys::window().and_then(|w| w.document());
            let tag = if state.multiline { "textarea" } else { "input" };
            if let Some(document) = document {
                if let Ok(created) = document.create_element(tag) {
                    if let Ok(created) = created.dyn_into::<HtmlElement>() {
                        let old = std::mem::replace(&mut field.element, created);
                        if let Some(parent) = old.parent_node() {
                            let _ = parent.replace_child(&field.element, &old).map(|_| ());
                        }
                        field.multiline = state.multiline;
                        field.last_place = None;
                        let style = field.element.style();
                        let _ = style.set_property("position", "fixed");
                        let _ = style.set_property("box-sizing", "border-box");
                        let _ = style.set_property("margin", "0");
                        let _ = style.set_property("padding", "8px 12px");
                        let _ = style.set_property("border", "1px solid #1D1B20");
                        let _ = style.set_property("border-radius", "4px");
                        let _ = style.set_property("background-color", "#FFFFFF");
                        let _ = style.set_property("color", "#1D1B20");
                        let _ = style.set_property("font", "16px sans-serif");
                        let _ = style.set_property("display", "none");
                        let _ = field.element.add_event_listener_with_callback(
                            "input",
                            field.listener.as_ref().unchecked_ref::<js_sys::Function>(),
                        );
                    }
                }
            }
        }

        let _ = field.element.set_attribute(
            "placeholder",
            if state.placeholder.is_empty() {
                ""
            } else {
                state.placeholder.as_str()
            },
        );
        if field.last_hint != state.placeholder {
            field.last_hint = state.placeholder.clone();
        }
        if field.last_enabled != Some(state.enabled) {
            field.last_enabled = Some(state.enabled);
            if state.enabled {
                let _ = field.element.remove_attribute("disabled");
            } else {
                let _ = field.element.set_attribute("disabled", "");
            }
        }

        // Only write when it differs: assigning `value` mid-composition would
        // drop the IME's marked text and move the caret to the end.
        if Self::value_of(&field.element) != state.value {
            let _ = js_sys::Reflect::set(
                &field.element,
                &JsValue::from_str("value"),
                &JsValue::from_str(&state.value),
            );
        }
        // The selection crosses in UTF-8 bytes; the DOM counts UTF-16 units.
        if let Some((start, end)) = Self::selection_of(&field.element) {
            let have = (
                byte_offset(&state.value, start.max(0) as i32),
                byte_offset(&state.value, end.max(0) as i32),
            );
            let want = (state.selection.anchor, state.selection.focus);
            if have != want {
                set_selection(&field.element, &state.value, want);
            }
        }
        field.last = state.value.clone();
    }

    fn take_text_edits(&mut self, slot: NativeSlot) -> Vec<TextEdit> {
        let mut fields = self.fields.borrow_mut();
        let Some(field) = fields.get_mut(&(slot.generation, slot.id.index())) else {
            return Vec::new();
        };
        let current = Self::value_of(&field.element);
        if current == field.last {
            return Vec::new();
        }
        let previous = std::mem::replace(&mut field.last, current.clone());
        let (range, insert) = diff_range(&previous, &current);
        let (start, end) = Self::selection_of(&field.element).unwrap_or((0, 0));
        let selection = TextSelection {
            anchor: byte_offset(&current, start.max(0) as i32),
            focus: byte_offset(&current, end.max(0) as i32),
        };
        field.last = current;
        vec![TextEdit {
            range,
            insert,
            selection,
        }]
    }
}

/// Put the caret/selection at `(anchor, focus)`, both UTF-8 byte offsets.
fn set_selection(element: &HtmlElement, text: &str, (anchor, focus): (usize, usize)) {
    let units = |byte: usize| -> u32 {
        text.get(..byte.min(text.len()))
            .map(|prefix| prefix.encode_utf16().count() as u32)
            .unwrap_or(0)
    };
    let _ = js_sys::Reflect::set(
        element,
        &JsValue::from_str("selectionStart"),
        &JsValue::from_f64(f64::from(units(anchor))),
    );
    let _ = js_sys::Reflect::set(
        element,
        &JsValue::from_str("selectionEnd"),
        &JsValue::from_f64(f64::from(units(focus))),
    );
}
