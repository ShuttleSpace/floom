// SPDX-License-Identifier: MIT
//! ArkUI text-field host for native composition participants.
//!
//! The XComponent owns Floom's pixels, so a Floom-painted field cannot host an
//! OS keyboard, selection menu or emoji face. A `TextInput` widget asks for a
//! native participant; this provider turns that request into commands ArkUI
//! turns into `TextInput`/`TextArea`. Edits come back as byte ranges, never as
//! whole-value appends.

use std::borrow::Cow;
use std::collections::HashMap;
use std::ffi::{CString, c_char};
use std::sync::{Mutex, OnceLock};

use floom_native::{
    ClipSupport, InputModes, NativeCapabilities, NativeCompositionMode, NativeError, NativeSlot,
    NativeSnapshot, NativeState, NativeTextState, NativeViewKind, NativeViewProvider, TextEdit,
    TextSelection,
};
use serde_json::{Value, json};

const MAX_EDIT_BYTES: usize = 64 * 1024;

/// One ArkUI view the host currently needs, keyed by slot id.
#[derive(Clone)]
struct HostView {
    generation: u32,
    rect: (f64, f64, f64, f64),
    state: NativeTextState,
    pending_value: Option<String>,
    visible: bool,
}

static TEXT_VIEWS: OnceLock<Mutex<HashMap<u32, HostView>>> = OnceLock::new();

fn views() -> &'static Mutex<HashMap<u32, HostView>> {
    TEXT_VIEWS.get_or_init(|| Mutex::new(HashMap::new()))
}
static TEXT_COMMANDS: Mutex<Vec<Value>> = Mutex::new(Vec::new());
static TEXT_EDITS: Mutex<Vec<(u32, TextEdit)>> = Mutex::new(Vec::new());

fn slot_id(slot: NativeSlot) -> u32 {
    slot.id.index() as u32
}

fn push_command(command: Value) {
    if let Ok(mut commands) = TEXT_COMMANDS.lock() {
        commands.push(command);
    }
}

fn view_command(kind: &str, id: u32, view: &HostView) -> Value {
    json!({
        "kind": kind,
        "slot": id,
        "generation": view.generation,
        "x": view.rect.0,
        "y": view.rect.1,
        "width": view.rect.2,
        "height": view.rect.3,
        "value": view.state.value,
        "selection": {
            "anchor": view.state.selection.anchor,
            "focus": view.state.selection.focus,
        },
        "placeholder": view.state.placeholder,
        "multiline": view.state.multiline,
        "enabled": view.state.enabled,
        "visible": view.visible,
    })
}

/// The provider installed on OpenHarmony. All of its state lives in the
/// process-wide command queues so the N-API bridge can reach it from the ArkTS
/// thread without borrowing the frame loop's host.
pub struct HarmonyTextProvider;

impl HarmonyTextProvider {
    pub fn new() -> Self {
        Self
    }
}

impl Default for HarmonyTextProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl NativeViewProvider for HarmonyTextProvider {
    fn capabilities(&self) -> NativeCapabilities {
        NativeCapabilities {
            modes: Cow::Borrowed(&[NativeCompositionMode::Overlay]),
            snapshot: false,
            input: InputModes::ALL,
            focusable: true,
            clip: ClipSupport::Platform,
            text_input: true,
        }
    }

    fn create(&mut self, slot: NativeSlot, kind: NativeViewKind) -> Result<(), NativeError> {
        if kind != NativeViewKind::TextInput {
            return Err(NativeError::Unsupported("text fields only"));
        }
        let id = slot_id(slot);
        let view = HostView {
            generation: slot.generation,
            rect: (0.0, 0.0, 0.0, 0.0),
            state: NativeTextState {
                value: String::new(),
                selection: TextSelection {
                    anchor: 0,
                    focus: 0,
                },
                placeholder: String::new(),
                multiline: false,
                enabled: true,
            },
            pending_value: None,
            visible: false,
        };
        push_command(view_command("create", id, &view));
        if let Ok(mut views) = views().lock() {
            views.insert(id, view);
        }
        Ok(())
    }

    fn destroy(&mut self, slot: NativeSlot) {
        let id = slot_id(slot);
        if let Ok(mut views) = views().lock() {
            views.remove(&id);
        }
        push_command(json!({ "kind": "destroy", "slot": id }));
    }

    fn apply(&mut self, slot: NativeSlot, state: NativeState) {
        let id = slot_id(slot);
        let rect = (
            state.rect.x0,
            state.rect.y0,
            state.rect.x1 - state.rect.x0,
            state.rect.y1 - state.rect.y0,
        );
        let Ok(mut views) = views().lock() else {
            return;
        };
        let Some(view) = views.get_mut(&id) else {
            return;
        };
        if view.rect == rect && view.visible == state.visible && view.generation == slot.generation
        {
            return;
        }
        view.rect = rect;
        view.visible = state.visible;
        view.generation = slot.generation;
        push_command(view_command("layout", id, view));
    }

    fn focus(&mut self, slot: NativeSlot) {
        push_command(json!({ "kind": "focus", "slot": slot_id(slot) }));
    }

    fn blur(&mut self, slot: NativeSlot) {
        push_command(json!({ "kind": "blur", "slot": slot_id(slot) }));
    }

    fn snapshot(&mut self, _slot: NativeSlot) -> Option<NativeSnapshot> {
        None
    }

    fn restore(&mut self, _slot: NativeSlot) {}

    fn set_text_input(&mut self, slot: NativeSlot, state: &NativeTextState) {
        let id = slot_id(slot);
        let Ok(mut views) = views().lock() else {
            return;
        };
        let Some(view) = views.get_mut(&id) else {
            return;
        };
        if view.state == *state {
            return;
        }
        view.state = state.clone();
        view.pending_value = None;
        push_command(view_command("set", id, view));
    }

    fn take_text_edits(&mut self, slot: NativeSlot) -> Vec<TextEdit> {
        take_text_edits(slot_id(slot))
    }
}

/// Drain the edits ArkUI reported for one slot since the last frame.
///
/// Edits for other fields stay queued: ArkUI can report into a field the
/// framework no longer holds focus on, and draining those would drop them.
pub fn take_text_edits(slot: u32) -> Vec<TextEdit> {
    TEXT_EDITS
        .lock()
        .map(|mut edits| {
            let mut kept = Vec::with_capacity(edits.len());
            let mut taken = Vec::new();
            for (queued, edit) in edits.drain(..) {
                if queued == slot {
                    taken.push(edit);
                } else {
                    kept.push((queued, edit));
                }
            }
            *edits = kept;
            taken
        })
        .unwrap_or_default()
}

/// Drain the commands ArkUI needs to apply to its text views, as JSON.
#[unsafe(no_mangle)]
pub extern "C" fn floom_harmony_take_text_commands_json() -> *mut c_char {
    let commands = TEXT_COMMANDS
        .lock()
        .map(|mut commands| std::mem::take(&mut *commands))
        .unwrap_or_default();
    let json = serde_json::to_string(&commands).unwrap_or_else(|_| "[]".to_string());
    CString::new(json).unwrap_or_default().into_raw()
}

/// Free a string returned by [`floom_harmony_take_text_commands_json`].
///
/// # Safety
/// `ptr` must come from that function and must not be used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn floom_harmony_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        drop(unsafe { CString::from_raw(ptr) });
    }
}

/// Report one range edit from ArkUI.
///
/// Offsets are UTF-8 byte offsets into the state last sent to the slot; ArkUI
/// converts its UTF-16 offsets before calling this.
///
/// # Safety
/// `insert_ptr` must be valid for `insert_len` bytes when `insert_len > 0`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn floom_harmony_text_edit(
    slot: u32,
    start: usize,
    end: usize,
    insert_ptr: *const u8,
    insert_len: usize,
    caret: usize,
) -> bool {
    if insert_len > MAX_EDIT_BYTES || (insert_len > 0 && insert_ptr.is_null()) {
        return false;
    }
    let insert_bytes = unsafe { std::slice::from_raw_parts(insert_ptr, insert_len) };
    let Ok(insert) = std::str::from_utf8(insert_bytes) else {
        return false;
    };
    let Ok(mut views) = views().lock() else {
        return false;
    };
    let Some(view) = views.get_mut(&slot) else {
        return false;
    };
    let value = view.pending_value.as_deref().unwrap_or(&view.state.value);
    if start > end || end > value.len() {
        return false;
    }
    if !value.is_char_boundary(start) || !value.is_char_boundary(end) {
        return false;
    }
    let mut updated = String::with_capacity(value.len() + insert.len());
    updated.push_str(&value[..start]);
    updated.push_str(insert);
    updated.push_str(&value[end..]);
    if caret > updated.len() || !updated.is_char_boundary(caret) {
        return false;
    }
    view.pending_value = Some(updated);
    drop(views);
    if let Ok(mut edits) = TEXT_EDITS.lock() {
        edits.push((
            slot,
            TextEdit {
                range: start..end,
                insert: insert.to_string(),
                selection: TextSelection {
                    anchor: caret,
                    focus: caret,
                },
            },
        ));
    }
    true
}
