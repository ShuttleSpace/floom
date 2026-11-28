// SPDX-License-Identifier: MIT
//! Text fields Android hosts for Floom.
//!
//! The field is a platform `EditText` in a panel window above Floom's surface,
//! owned by `dev.floom.android.FloomTextField` (the Java half in this crate's
//! `android/src/main/java`). That class is the one that touches views: adding a
//! window needs a `Looper`, and Floom's loop runs on its own thread, so it posts
//! every mutation to the activity and mirrors the text and selection into
//! fields this side can read from any thread.
//!
//! Floom counts text in UTF-8 bytes and Java in UTF-16 units; the conversions
//! live in [`crate::text_offsets`], and only the byte offsets cross back.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use crate::text_offsets::{byte_offset, diff_range, utf16_index};
use floom_native::{
    ClipSupport, InputModes, NativeCapabilities, NativeCompositionMode, NativeError, NativeSlot,
    NativeState, NativeTextState, NativeViewKind, NativeViewProvider, TextEdit, TextSelection,
};
use jni::objects::{Global, JObject, JString, JValue};
use jni::sys::jint;

use crate::jni::{self as jni_helpers, JniExt, obj};

/// `dev.floom.android.FloomTextField`, the Java half of this provider.
/// One hosted field per slot.
struct Field {
    /// The Java `FloomTextField` for this slot.
    handle: Global<JObject<'static>>,
    /// The text this provider last reported (or last pushed), so a frame with
    /// no change costs one read and produces no edit.
    last: String,
    /// The hint, single-line flag and enabled flag currently set on the view,
    /// because each of them is a UI-thread call worth skipping when unchanged.
    last_hint: String,
    last_multiline: Option<bool>,
    last_enabled: Option<bool>,
    /// The box and visibility last handed to the window, so a frame that moves
    /// nothing costs no UI-thread call.
    last_place: Option<(jint, jint, jint, jint, bool)>,
}

/// Fields alive right now, so the watcher below knows whether to ask for frames.
static LIVE: AtomicUsize = AtomicUsize::new(0);

/// Ask for a frame while any field exists.
///
/// The user's keystroke goes to the `EditText`, not to Floom: there is no winit
/// event, and the loop is asleep in `ControlFlow::Wait`. Without this, the edit
/// waits for the next touch. One thread for the whole process, started with the
/// first field; it costs one redraw request per 50 ms and nothing else.
fn watch() {
    static STARTED: OnceLock<()> = OnceLock::new();
    STARTED.get_or_init(|| {
        std::thread::spawn(|| {
            loop {
                std::thread::sleep(Duration::from_millis(50));
                if LIVE.load(Ordering::Relaxed) > 0 {
                    crate::android::request_redraw();
                }
            }
        });
    });
}

/// Text fields the platform owns, keyed by the slot that asked for them.
#[derive(Default)]
pub struct AndroidTextProvider {
    fields: Mutex<HashMap<NativeSlot, Field>>,
}

impl AndroidTextProvider {
    pub fn new() -> Self {
        Self::default()
    }
}

/// `Rect` (logical px) → whole device pixels, using the scale the host put on
/// the state (the same number the renderer binds with).
fn device_rect(state: NativeState) -> (jint, jint, jint, jint) {
    let r = state.device_rect();
    (r.x as jint, r.y as jint, r.width as jint, r.height as jint)
}

/// Place the field's window, in Floom's content-relative device pixels.
fn place(
    field: &Field,
    x: jint,
    y: jint,
    width: jint,
    height: jint,
    visible: bool,
) -> Result<(), String> {
    jni_helpers::with_env(|env| {
        let handle = env.new_local_ref(field.handle.as_obj()).e()?;
        env.call_method(
            &handle,
            jni::jni_str!("place"),
            jni::jni_sig!("(IIIIZ)V"),
            &[
                JValue::Int(x),
                JValue::Int(y),
                JValue::Int(width),
                JValue::Int(height),
                JValue::Bool(visible),
            ],
        )
        .e()?;
        Ok(())
    })
}

/// Set the hint, the single-line flag and the enabled flag in one UI-thread job.
fn configure(field: &Field, hint: &str, multiline: bool, enabled: bool) -> Result<(), String> {
    jni_helpers::with_env(|env| {
        let handle = env.new_local_ref(field.handle.as_obj()).e()?;
        let hint = env.new_string(hint).map(JObject::from).e()?;
        env.call_method(
            &handle,
            jni::jni_str!("configure"),
            jni::jni_sig!("(Ljava/lang/String;ZZ)V"),
            &[obj(&hint), JValue::Bool(multiline), JValue::Bool(enabled)],
        )
        .e()?;
        Ok(())
    })
}

/// Push the authoritative value and caret, in UTF-16 units.
fn set_value(field: &Field, value: &str, start: usize, end: usize) -> Result<(), String> {
    jni_helpers::with_env(|env| {
        let handle = env.new_local_ref(field.handle.as_obj()).e()?;
        let value = env.new_string(value).map(JObject::from).e()?;
        env.call_method(
            &handle,
            jni::jni_str!("setValue"),
            jni::jni_sig!("(Ljava/lang/String;II)V"),
            &[
                obj(&value),
                JValue::Int(start as jint),
                JValue::Int(end as jint),
            ],
        )
        .e()?;
        Ok(())
    })
}

/// The text the user typed, as of the last UI-thread change.
fn read_text(field: &Field) -> Result<String, String> {
    jni_helpers::with_env(|env| {
        let handle = env.new_local_ref(field.handle.as_obj()).e()?;
        let value = env
            .call_method(
                &handle,
                jni::jni_str!("text"),
                jni::jni_sig!("()Ljava/lang/String;"),
                &[],
            )
            .e()?;
        let value = value.l().e()?;
        let value: JString = env.cast_local::<JString>(value).e()?;
        value.try_to_string(env).e()
    })
}

fn log_once(err: &str) {
    static REPORTED: Mutex<Option<String>> = Mutex::new(None);
    let Ok(mut reported) = REPORTED.lock() else {
        return;
    };
    if reported.as_deref() == Some(err) {
        return;
    }
    eprintln!("floom-android: {err}");
    *reported = Some(err.to_owned());
}

impl NativeViewProvider for AndroidTextProvider {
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
            return Err(NativeError::Unsupported(
                "Android text field: not a text input",
            ));
        }
        let handle = jni_helpers::with_env(|env| {
            let activity = jni_helpers::activity(env)?;
            // `find_class` from a native thread goes through the system loader,
            // which cannot see the app's dex; the activity's loader can.
            let class = jni_helpers::app_class(env, "dev.floom.android.FloomTextField")?;
            let field = env
                .call_static_method(
                    &class,
                    jni::jni_str!("create"),
                    jni::jni_sig!("(Landroid/app/Activity;I)Ldev/floom/android/FloomTextField;"),
                    &[obj(&activity), JValue::Int(slot.id.index() as jint)],
                )
                .e()?;
            let field = field.l().e()?;
            env.new_global_ref(&field).e()
        })
        .map_err(|err| {
            eprintln!("floom-android: cannot create a text field: {err}");
            NativeError::Unsupported("Android text field: cannot create a FloomTextField")
        })?;
        eprintln!("floom-android: text field created slot={}", slot.id.index());
        LIVE.fetch_add(1, Ordering::Relaxed);
        watch();
        let mut fields = self
            .fields
            .lock()
            .map_err(|_| NativeError::Unsupported("poisoned"))?;
        fields.insert(
            slot,
            Field {
                handle,
                last: String::new(),
                last_hint: String::new(),
                last_multiline: None,
                last_enabled: None,
                last_place: None,
            },
        );
        Ok(())
    }

    fn destroy(&mut self, slot: NativeSlot) {
        let Ok(mut fields) = self.fields.lock() else {
            return;
        };
        let Some(field) = fields.remove(&slot) else {
            return;
        };
        LIVE.fetch_sub(1, Ordering::Relaxed);
        LIVE.fetch_sub(1, Ordering::Relaxed);
        // The window goes first: a panel left attached keeps drawing over the
        // activity after its slot was recycled.
        if let Err(err) = jni_helpers::with_env(|env| {
            let handle = env.new_local_ref(field.handle.as_obj()).e()?;
            env.call_method(&handle, jni::jni_str!("destroy"), jni::jni_sig!("()V"), &[])
                .e()?;
            Ok(())
        }) {
            log_once(&format!("cannot destroy a text field: {err}"));
        }
    }

    fn apply(&mut self, slot: NativeSlot, state: NativeState) {
        let Ok(mut fields) = self.fields.lock() else {
            return;
        };
        let Some(field) = fields.get_mut(&slot) else {
            return;
        };
        let (x, y, width, height) = device_rect(state);
        let wanted = (x, y, width, height, state.visible);
        if field.last_place == Some(wanted) {
            return;
        }
        if let Err(err) = place(field, x, y, width, height, state.visible) {
            log_once(&format!("cannot place a text field: {err}"));
            return;
        }
        field.last_place = Some(wanted);
    }

    fn focus(&mut self, slot: NativeSlot) {
        let Ok(fields) = self.fields.lock() else {
            return;
        };
        let Some(field) = fields.get(&slot) else {
            return;
        };
        if let Err(err) = jni_helpers::with_env(|env| {
            let handle = env.new_local_ref(field.handle.as_obj()).e()?;
            env.call_method(
                &handle,
                jni::jni_str!("focusField"),
                jni::jni_sig!("()V"),
                &[],
            )
            .e()?;
            Ok(())
        }) {
            log_once(&format!("cannot focus a text field: {err}"));
        }
    }

    fn blur(&mut self, slot: NativeSlot) {
        let Ok(fields) = self.fields.lock() else {
            return;
        };
        let Some(field) = fields.get(&slot) else {
            return;
        };
        if let Err(err) = jni_helpers::with_env(|env| {
            let handle = env.new_local_ref(field.handle.as_obj()).e()?;
            env.call_method(
                &handle,
                jni::jni_str!("blurField"),
                jni::jni_sig!("()V"),
                &[],
            )
            .e()?;
            Ok(())
        }) {
            log_once(&format!("cannot blur a text field: {err}"));
        }
    }

    fn snapshot(&mut self, _slot: NativeSlot) -> Option<floom_native::NativeSnapshot> {
        None
    }

    fn restore(&mut self, _slot: NativeSlot) {}

    fn set_text_input(&mut self, slot: NativeSlot, state: &NativeTextState) {
        let Ok(mut fields) = self.fields.lock() else {
            return;
        };
        let Some(field) = fields.get_mut(&slot) else {
            return;
        };
        if field.last_hint != state.placeholder
            || field.last_multiline != Some(state.multiline)
            || field.last_enabled != Some(state.enabled)
        {
            if let Err(err) = configure(field, &state.placeholder, state.multiline, state.enabled) {
                log_once(&format!("cannot configure a text field: {err}"));
                return;
            }
            field.last_hint = state.placeholder.clone();
            field.last_multiline = Some(state.multiline);
            field.last_enabled = Some(state.enabled);
        }
        if field.last == state.value {
            return;
        }
        let start = utf16_index(&state.value, state.selection.anchor);
        let end = utf16_index(&state.value, state.selection.focus);
        if let Err(err) = set_value(field, &state.value, start, end) {
            log_once(&format!("cannot set a text field's value: {err}"));
            return;
        }
        eprintln!(
            "floom-android: text set slot={} value={:?} selection={}..{}",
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
        let Ok(text) = read_text(field) else {
            return Vec::new();
        };
        if text == field.last {
            return Vec::new();
        }
        let (range, insert) = diff_range(&field.last, &text);
        let selection = selection_of(field, &text);
        eprintln!(
            "floom-android: text edit slot={} range={}..{} insert={:?} caret={}",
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

/// The field's caret, in UTF-8 bytes; `-1` from Java means "at the end".
fn selection_of(field: &Field, text: &str) -> TextSelection {
    let (start, end) = jni_helpers::with_env(|env| {
        let handle = env.new_local_ref(field.handle.as_obj()).e()?;
        let start = env
            .call_method(
                &handle,
                jni::jni_str!("selectionStart"),
                jni::jni_sig!("()I"),
                &[],
            )
            .e()?
            .i()
            .e()?;
        let end = env
            .call_method(
                &handle,
                jni::jni_str!("selectionEnd"),
                jni::jni_sig!("()I"),
                &[],
            )
            .e()?
            .i()
            .e()?;
        Ok((start, end))
    })
    .unwrap_or((-1, -1));
    TextSelection {
        anchor: if start < 0 {
            text.len()
        } else {
            byte_offset(text, start)
        },
        focus: if end < 0 {
            text.len()
        } else {
            byte_offset(text, end)
        },
    }
}
