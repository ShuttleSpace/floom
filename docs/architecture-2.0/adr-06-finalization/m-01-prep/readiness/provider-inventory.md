<!-- SPDX-License-Identifier: MIT -->
# M-01-PREP Stage 1 — Real Provider Inventory

**Status: READ-ONLY INVENTORY.** No Provider is registered, no ID is approved, no certification
record is created. Every candidate below is a *proposal for later review*, not a fact of record.

## 1. Method and its limits

Inventory was built by reading source and existing device evidence, not by trusting names.

| Considered | Why it is not evidence |
|---|---|
| Crate name (`floom-platform-ios`, …) | Says a backend exists, not that a capability works |
| Cargo feature name (`ios`, `harmony`, …) | Compile-time selection only |
| `PlatformBackend::name()` (`"desktop (winit + vello)"`) | Diagnostic string — `platform.rs:91-96` says so explicitly |
| `PlatformCapabilities` bit set | Runtime claim; `capabilities.rs` module doc calls a wrong bit "worse than a missing bit" |
| Runtime `PlatformId` (`3:1`, `11:1`, …) | Implementation identity, `NOT_AUTHORITATIVE` per OR-05 `raw/source-mapping.json` |

What *is* evidence: a source location that implements the behaviour, a test that exercises it, and a
device run recorded in `docs/gates/*.md`.

## 2. Backends (10, including the no-backend fallback)

| Backend | Source | Canonical platform candidate | Runtime `PlatformId` | Capability preset |
|---|---|---|---|---|
| `DesktopBackend` | `crates/app/floom/src/platform.rs:443` | `desktop_{macos,linux,windows}` by compile target | `3:1` (`winit_backend.rs:326`) | `desktop_default()` |
| `DesktopSoftwareBackend` | `platform.rs:532` | same | `3:1` | `desktop_default()` |
| `TuiBackend` | `platform.rs:630` | `tui` | `40:1` (`floom-platform-tui/src/lib.rs:60`) | `tui_default()` |
| `EmbeddedBackend` | `platform.rs:694` | `embedded` | `30:1` (`floom-platform-embedded/src/lib.rs:41`) | `embedded_default()` |
| `IosBackend` | `platform.rs:768` | `ios` | `11:1` (`IOS_PLATFORM_ID`) | `ios_default()` |
| `HarmonyBackend` | `platform.rs:1049` | `ohos` | `12:1` (`HARMONY_PLATFORM_ID`) | `harmony_default()` |
| `OhosWinitBackend` | `crates/app/floom/src/platform/ohos_winit.rs:311` | `ohos` | `12:1` | `floom_platform_harmony::capabilities()` |
| `WebBackend` | `platform.rs:1233` | `web` | `20:1` (`floom-platform-web/src/lib.rs:75,122`) | `web_default(detect_webgpu())` |
| `AndroidBackend` | `platform.rs:1306` | `android` | `10:1` (`floom-platform-android/src/android.rs:231`) | `android_default()` |
| `NoBackend` | `platform.rs:239` | none (fail closed) | — | `default()` (empty) |

`DesktopPlatform` (`crates/platform/floom-platform-desktop/src/lib.rs:217`) carries its own `2:1`
ID. It is a platform implementation, not an app backend, and is not a certification identity.

## 3. Provider candidates

### 3.1 Native text providers (the only registered provider kind today)

Registration sites: `crates/app/floom/src/platform.rs:341` (desktop), `:895` (iOS), `:1256` (web);
`WidgetHost::register_native_provider` is `crates/app/floom-app/src/lib.rs:3981`.

| Candidate ID (proposed) | Platform | Source | Behaviour | Tests | Device evidence | Missing evidence | First record? |
|---|---|---|---|---|---|---|---|
| `mac-text-field` | `desktop_macos` | `crates/platform/floom-platform-desktop/src/text.rs:206` `MacTextProvider` | `NSTextField`/`NSTextView` participant; reads `currentEditor()`; `set_text` writes both copies | 2 in-module tests; `tests/accessibility.rs` 8, `tests/lifecycle.rs` 3 | `docs/gates/macos.md` items 1,2,4 pass; field editor + menu evidence in `docs/gates/macos.md` and memory lessons | Per-capability device row for IME *into a native field* on a fresh build | No (see §4) |
| `ios-text-field` | `ios` | `crates/platform/floom-platform-ios/src/text.rs:58` `IosTextProvider` | `UITextField`/`UITextView`; `insertText:` path | none in-module | `docs/gates/ios.md` item 2 **partial** | Soft-keyboard IME composition not driven (`idb` attaches hardware keyboard) | No |
| `android-text-field` | `android` | `crates/platform/floom-platform-android/src/text.rs:72` `AndroidTextProvider` | One `TYPE_APPLICATION_PANEL` window per activity holding all fields; redraw pump thread | none in-module | `docs/gates/android.md` items 1,2,7 pass | IME composition on a real IME (only `input text` used) | No |
| `harmony-text-field` | `ohos` | `crates/platform/floom-platform-harmony/src/text.rs:76` `HarmonyTextProvider` | ArkUI field; whole-value commit converted to ranges | none in-module | `docs/gates/ohos.md` item 2 pass | Emoji entry, system long-press menu | No |
| `web-text-field` | `web` | `crates/platform/floom-platform-web/src/text.rs:52` `WebTextProvider` | DOM `<input>`/`<textarea>` over `<canvas>` | probe only (headless Chrome, recorded in memory lesson) | none in `docs/gates/` | No browser device row at all | No |

### 3.2 Clipboard

| Candidate ID (proposed) | Platform | Source | Behaviour | Tests | Device evidence |
|---|---|---|---|---|---|
| `desktop-nspasteboard` | `desktop_macos` | `crates/platform/floom-platform-desktop/src/clipboard.rs:43,49,56,62,70` | `NSPasteboard` read/write, private pasteboard in tests | 6 in-module tests (`text_round_trips_through_the_pasteboard`, `an_empty_pasteboard_reads_as_no_text`, …) | `docs/gates/macos.md` item 4 **pass**, including a *cross-process* read by the driver |
| `tui-osc52` | `tui` | `crates/platform/floom-platform-tui/src/lib.rs:179` | OSC 52 write; refuses when bit absent | in-module | none |
| `android-jni-clipboard` | `android` | `crates/platform/floom-platform-android/src/android.rs:494` | JNI `ClipboardManager`; bit set where it exists | none in-module | `docs/gates/android.md` item 4 pass |

Desktop Linux/Windows clipboard is a stub (`clipboard.rs:161,250,266` return `None`/`false`);
`desktop_capabilities` only sets `CLIPBOARD` under `cfg!(target_os = "macos")`
(`crates/platform/floom-platform-desktop/src/native.rs:490-492`).

### 3.3 Accessibility

| Candidate ID (proposed) | Platform | Source | Device evidence |
|---|---|---|---|
| `macos-accesskit` | `desktop_macos` | `crates/platform/floom-platform-desktop/src/accessibility.rs:81` `DesktopAccessibilityAdapter` | `docs/gates/macos.md` item 3 **pass** — `System Events` reads the tree and `AXPress` runs `on_click` |
| `ios-uikit-a11y` | `ios` | `crates/platform/floom-platform-ios/src/accessibility.rs:123` `IosAccessibility` | `docs/gates/ios.md` item 3 **partial** — label readable, VO press not driven |
| `android-a11y` | `android` | `crates/platform/floom-platform-android/src/accessibility.rs:147` `AndroidAccessibility` | `docs/gates/android.md` item 3 **pass** |

`Capability::ACCESSIBILITY` is still **not** set by any preset — `capabilities.rs:17` table row says
"none of them yet". The adapters exist; the bit does not follow them. That is a live inconsistency
to be decided, not a certified fact.

### 3.4 Windowing / software render / GPU

Every backend implements window creation, so `windowing` has ten implementations and no single
Provider ID can name it without becoming a lie. `software_render` is claimed by every preset except
the empty one. `webgpu` is claimed by `android_default()` unconditionally and by `web_default(true)`
from `detect_webgpu()`, while the app-level `WebBackend` passes a literal `true`
(`crates/app/floom/src/platform.rs:1243` — comment: "claim it optimistically"). That is an
optimistic claim, not evidence, and is **not** a certification candidate.

## 4. Why no text provider is the first record

Every text provider lacks one half of the pair a certification record needs:

- **macOS** has the strongest device evidence but its IME row was driven through the *winit* IME path
  (`docs/gates/macos.md` item 2), while the native-field path is evidenced by memory lessons and the
  provider's own tests — not by a gate row written against `MacTextProvider`.
- **iOS** is `partial` on both rows that matter.
- **Android** passes but only with `input text` injection, not a real IME.
- **HarmonyOS** passes with a whole-value commit bridge, which is a known-lossy seam.
- **Web** has no gate row.

Recording any of them as `Supported` today would be the exact failure `capabilities.rs` warns about:
a bit that promises more than the code does. See `initial-record-candidate.md` for the one candidate
that does not have this problem.
