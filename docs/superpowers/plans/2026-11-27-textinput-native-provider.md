# TextInput native provider — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Spec:** `floom/docs/api/native-text-input.md`

- Keep `floom_widgets::TextInput` as the only public text-input widget; do not add a second widget type.
- Preserve `TextInput::new`, `with_text`, `placeholder`, `style`, `on_change(Fn(String))`; add only `multiline(bool)`.
- Native provider is the source of truth when granted; framework-painted fallback stays unchanged when refused.
- All text offsets are UTF-8 byte offsets on grapheme-cluster boundaries.
- C plugin ABI v1 stays unchanged in this version.
- First platform adapter is OpenHarmony; other platforms keep the fallback.
- Code, comments and commits in English; user-facing docs under `docs/` in Chinese.
- `scripts/gate.sh` is the real gate; CI green alone is not product proof.

## Task 1: Text edit types and native request state

**Files:**
- Modify: `crates/core/floom-types/src/native.rs`
- Modify: `crates/core/floom-types/src/lib.rs`
- Modify: `crates/core/floom-core/src/native.rs`
- Modify: `crates/core/floom-core/src/lib.rs`
- Test: inline `#[cfg(test)] mod tests` in `crates/core/floom-core/src/native.rs`

**Interfaces:**
- Consumes: `NativeRequest { kind, modes, input, key }` in `crates/core/floom-core/src/native.rs:28`.
- Produces: `TextSelection { anchor: usize, focus: usize }`, `NativeTextState { value: String, selection: TextSelection, placeholder: String, multiline: bool, enabled: bool }`, `TextEdit { range: Range<usize>, insert: String, selection: TextSelection }`, `NativeRequest::with_text(mut self, state: NativeTextState) -> Self`, re-exported from `floom_types` and `floom_core`.

- [ ] **Step 1: Write failing tests in `crates/core/floom-core/src/native.rs`**

  Add tests:
  - `native_request_with_text_sets_kind_and_state`: call `NativeRequest::new(NativeViewKind::TextInput).with_text(state)`, assert `request.kind == NativeViewKind::TextInput`, `request.text.as_ref().unwrap().value == "汉字"`, `request.text.as_ref().unwrap().multiline == true`.
  - `native_request_without_text_has_no_text_state`: assert `NativeRequest::new(NativeViewKind::Map).text.is_none()`.

- [ ] **Step 2: Implement the types**

  Add the three structs to `crates/core/floom-types/src/native.rs`; derive `Clone, Debug, PartialEq, Eq`; re-export them from `crates/core/floom-types/src/lib.rs` and `crates/core/floom-core/src/lib.rs`. Add `pub text: Option<NativeTextState>` to `NativeRequest` and the `with_text` builder in `crates/core/floom-core/src/native.rs`.

- [ ] **Step 3: Verify**

  Run `cargo test -p floom-core native_request`. Expected: 2 tests pass.

- [ ] **Step 4: Commit**

  `git commit -m "feat(core): describe native text input state"`

## Task 2: Provider capability and text-edit commands

**Files:**
- Modify: `crates/native/floom-native/src/abi.rs`
- Modify: `crates/native/floom-native/src/fake.rs`
- Modify: `crates/native/floom-native/src/controller.rs`
- Modify: `crates/native/floom-native-ffi/src/provider.rs`
- Modify: `crates/ecosystem/plugins/floom-plugin-camera/src/android.rs`
- Modify: `crates/ecosystem/plugins/floom-plugin-camera/src/web.rs`
- Modify: `examples/floom-native-plugin/src/main.rs`
- Test: `crates/native/floom-native/tests/contract.rs`, `crates/native/floom-native/tests/negotiation.rs`, inline tests in `crates/native/floom-native/src/abi.rs`

**Interfaces:**
- Consumes: `NativeTextState`, `TextEdit` from Task 1.
- Produces: `NativeCapabilities::text_input: bool`; `trait NativeViewProvider { fn set_text_input(&mut self, slot: NativeSlot, state: &NativeTextState) {} fn take_text_edits(&mut self) -> Vec<TextEdit> { Vec::new() } }`; `NativeCommand::SetTextInput { slot, state }`; `FakeNativeProvider::queue_text_edits(Vec<TextEdit>)`; `FakeNativeProvider::text_inputs() -> Vec<(NativeSlot, NativeTextState)>`.

- [ ] **Step 1: Write failing tests in `crates/native/floom-native/tests/contract.rs`**

  Add:
  - `provider_receives_text_state`: register `FakeNativeProvider`, bind a slot, call `controller.set_text_input(slot, &state)`, assert `provider.text_inputs()` contains `(slot, state)`.
  - `provider_text_edits_are_drained`: call `provider.queue_text_edits(vec![edit])`, assert `controller.take_text_edits() == vec![edit]` then `controller.take_text_edits().is_empty()`.
  - `text_input_capability_is_required`: with `NativeCapabilities { text_input: false, ..FakeNativeProvider::default().capabilities() }`, assert `WidgetHost::grant` refuses a `NativeRequest` whose `kind` is `NativeViewKind::TextInput` and whose `text` is `Some(_)`.

- [ ] **Step 2: Extend the provider trait**

  In `crates/native/floom-native/src/abi.rs`, add `text_input` to `NativeCapabilities`, `Default`, and all existing struct literals. Add the two default trait methods with no-op bodies. Add forwarding methods on `NativeViewController<P>` and `Box<dyn NativeViewProvider>`. Add no-op implementations only where a provider cannot do text input.

- [ ] **Step 3: Extend the fake provider**

  In `crates/native/floom-native/src/fake.rs`, add `NativeCommand::SetTextInput`, `queued_text_edits: Vec<TextEdit>`, the two accessors from Interfaces, and the trait method bodies. Update `FakeNativeProvider::new()` to set `text_input: true`.

- [ ] **Step 4: Verify**

  Run `cargo test -p floom-native`. Expected: all tests pass, including the three new ones.

- [ ] **Step 5: Commit**

  `git commit -m "feat(native): carry text input state and range edits"`

## Task 3: Host dispatch and IME arbitration

**Files:**
- Modify: `crates/app/floom-app/src/lib.rs`
- Modify: `crates/app/floom-app/src/runner.rs`
- Test: `crates/app/floom-app/tests/native.rs`

**Interfaces:**
- Consumes: `NativeRequest.text`, `NativeViewProvider::set_text_input`, `take_text_edits` from Tasks 1–2.
- Produces: `WidgetHost::take_native_text_edits(&mut self) -> Vec<TextEdit>`; `WidgetHost::native_text_focused(&self) -> bool`; `Runner` applies edits to the shared buffer before framework `ImeCommit` handling.

- [ ] **Step 1: Write failing tests in `crates/app/floom-app/tests/native.rs`**

  Add:
  - `host_sends_text_state_to_granted_text_input`: mount a `TextInput` with `.multiline(true)` and a registered fake provider, pump one frame, assert `provider.text_inputs()` contains the widget's value, selection and `multiline == true`.
  - `host_applies_range_edit_and_preserves_on_change`: queue `TextEdit { range: 0..0, insert: "汉".into(), selection: TextSelection { anchor: 3, focus: 3 } }`, pump one frame, assert buffer becomes `"汉abc"` and the `on_change` callback received `"汉abc"`.
  - `native_text_focus_suppresses_framework_ime`: focus the native participant, pump one frame, assert `host.native_text_focused()` and an `ImeCommit { text: "x" }` does not append to the buffer.

- [ ] **Step 2: Dispatch text state**

  In `crates/app/floom-app/src/lib.rs`, extend `grant` at :5006 so a `TextInput` request is granted only when the provider declares `text_input: true`; extend the native participant update path near `participant_states` / `take_native_captures` so each granted `TextInput` request calls `provider.set_text_input(slot, &state)`. Keep geometry `apply` unchanged. Add `take_native_text_edits` that drains all registered providers.

- [ ] **Step 3: Apply edits in the runner**

  In `crates/app/floom-app/src/runner.rs`, before the existing `ImeCommit` branch at :439, drain native text edits, validate each range against `text.len()` and UTF-8 boundaries, apply via `String::replace_range`, set the widget caret from `selection.focus`, update `last_seen`, and invoke the widget's `on_change`. Reject invalid edits with a debug assertion and ignore them in release. Keep the `ImeCommit` branch unchanged for non-native fields.

- [ ] **Step 4: Verify**

  Run `cargo test -p floom-app --test native`. Expected: all tests pass.

- [ ] **Step 5: Commit**

  `git commit -m "feat(app): route native text edits into TextInput"`

## Task 4: TextInput widget integration

**Files:**
- Modify: `crates/widgets/floom-widgets/src/text_input.rs`
- Modify: `examples/floom-ohos/src/lib.rs`
- Test: inline `#[cfg(test)] mod tests` in `crates/widgets/floom-widgets/src/text_input.rs`

**Interfaces:**
- Consumes: `NativeRequest::with_text` from Task 1; host grant/refuse from Task 3.
- Produces: `TextInput::multiline(self, enabled: bool) -> Self`; granted `TextInput` skips its own text/caret paint; refused keeps current paint path.

- [ ] **Step 1: Write failing tests in `crates/widgets/floom-widgets/src/text_input.rs`**

  Add:
  - `text_input_requests_native_provider`: pump a test context with a recording `PaintContext`, assert `request_native` got `NativeViewKind::TextInput` and `request.text.unwrap().multiline == true`.
  - `text_input_paints_when_native_refused`: with grant refused, assert the existing paint calls still happen.
  - `text_input_does_not_paint_when_native_granted`: with grant granted, assert no glyph/caret paint is issued.

- [ ] **Step 2: Add `multiline` and native request**

  Add `multiline: bool` to `TextInput`, default `false`, and the `multiline(bool)` builder. In `impl Widget for TextInput::update`, call `cx.request_native(&NativeRequest::new(NativeViewKind::TextInput).with_text(...))` with the current buffer, caret as both selection endpoints, placeholder, multiline and enabled. In `paint`, return early only when the grant is `Granted`.

- [ ] **Step 3: Update the OHOS example**

  In `examples/floom-ohos/src/lib.rs`, keep `TextInput::new(...)` unchanged and add `.multiline(false)` only where needed to exercise the new API. Do not add a new widget.

- [ ] **Step 4: Verify**

  Run `cargo test -p floom-widgets text_input`. Expected: all tests pass.

- [ ] **Step 5: Commit**

  `git commit -m "feat(widgets): let TextInput use a native provider"`

## Task 5: OpenHarmony provider and ArkTS host

**Files:**
- Modify: `crates/platform/floom-platform-harmony/src/lib.rs`
- Modify: `tests/floom-ohos-demo/entry/src/main/cpp/bridge.cpp`
- Modify: `tests/floom-ohos-demo/entry/src/main/cpp/include/napi_bridge.h`
- Modify: `tests/floom-ohos-demo/entry/src/main/ets/pages/Index.ets`
- Modify: `tests/floom-ohos-demo/entry/src/main/ets/pages/Index.d.ts`
- Test: inline tests in `crates/platform/floom-platform-harmony/src/lib.rs`

**Interfaces:**
- Consumes: `NativeViewProvider` text methods from Task 2, host dispatch from Task 3.
- Produces: `floom_harmony_take_text_edits() -> Vec<TextEdit>` and N-API exports `nativeTextInit`, `nativeTextSet`, `nativeTextFocus`, `nativeTextBlur`, `nativeTextDestroy`; ArkTS `FloomTextHost` component that binds slots to native `TextInput` / `TextArea`.

- [ ] **Step 1: Write failing tests in `crates/platform/floom-platform-harmony/src/lib.rs`**

  Add:
  - `harmony_text_edits_are_taken_once`: push two `TextEdit`s through the bridge queue, assert `floom_harmony_take_text_edits()` returns them in order and a second call returns empty.
  - `harmony_text_edit_rejects_out_of_bounds_range`: assert an edit with `range.end > value.len()` is dropped by the bridge validation.

- [ ] **Step 2: Implement the Rust/N-API bridge**

  Add a thread-safe queue of `TextEdit`s and the functions in Interfaces. Register a provider implementation with `NativeViewKind::TextInput` and `NativeCapabilities::text_input = true`. Keep the existing `floom_harmony_text_input` path for legacy IME commits; route native edits to the new queue.

- [ ] **Step 3: Implement the ArkTS host**

  Replace the demo-local fixed `TextInput`/`TextArea` overlay in `Index.ets` with a reusable `FloomTextHost` component driven by slot id, value, selection, placeholder, multiline and rect from the native provider. `onChange` computes `rangeBefore`/`rangeAfter`/`oldContent` and calls the native edit export instead of forwarding the whole value.

- [ ] **Step 4: Verify on device**

  Build with `DEVECO_SDK_HOME=/Applications/DevEco-Studio.app/Contents/sdk /Applications/DevEco-Studio.app/Contents/tools/hvigor/bin/hvigorw --no-daemon clean assembleHap`, then `bash sign.sh` and `hdc -t 127.0.0.1:5557 install -r floom-signed.hap`. In hilog, verify edits are reported as ranges, not whole-value appends. Capture screenshots for delete, emoji/symbols, single-line overflow, multiline wrap/scroll and long-press context menu.

- [ ] **Step 5: Commit**

  `git commit -m "feat(ohos): host TextInput through native provider"`

## Task 6: Close the ledger

**Files:**
- Modify: `docs/api/text-input-limits.md`
- Modify: `docs/progress.md`
- Test: `scripts/gate.sh`

- [ ] **Step 1: Update docs**

  In `docs/api/text-input-limits.md`, state that native-provider platforms now delegate clipping/scrolling/caret/context menu to OS controls and that fallback limitations remain only where no provider exists. In `docs/progress.md`, record the SDK-level API and OHOS device evidence.

- [ ] **Step 2: Run the gate**

  Run `scripts/gate.sh`. Expected: all checks pass. Do not claim completion from CI alone.

- [ ] **Step 3: Commit**

  `git commit -m "docs: record native TextInput provider"`

## Self-review

- Every task produces or consumes concrete names from the spec.
- No new public widget type is introduced.
- Existing public `TextInput` methods are preserved.
- C ABI v1 is untouched.
- Device proof is in Task 5; gate proof is in Task 6.
