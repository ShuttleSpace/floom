<!-- SPDX-License-Identifier: MIT -->
# Consumer Alignment — Real macOS Clipboard Consumer

**Status: NO CONSUMER COMMITTED; NO OPT-IN API EXISTS (G5/G6 NOT MET).**

## 1. Correction to M-01-PREP

M-01-PREP `readiness/first-consumer-proposal.md` §2 and §4 claimed:

- "There is no product code that calls `platform::require` or `platform::supports`."
- "The only non-test, non-diagnostic consumer in the tree is the TUI clipboard write."
- "The desktop app has no clipboard consumer: `Platform::clipboard()` ... is never called from
  `crates/app/` or `crates/widgets/`."
- It recommended `TuiPlatform::set_text` (`crates/platform/floom-platform-tui/src/lib.rs:179`) as
  the first consumer.

**This is incorrect on the current tree** for the desktop clipboard claim:

- `crates/app/floom-app/src/drive.rs:340`:
  `pub fn clipboard_get(&mut self) -> Option<String> { self.platform.clipboard()?.get_text() }`
- `crates/app/floom-app/src/drive.rs:345`:
  `pub fn clipboard_set(&mut self, text: &str) -> bool { match self.platform.clipboard() { Some(clipboard) => clipboard.set_text(text), None => false } }`
- Reached from `crates/app/floom-app/src/drive/server.rs:225-229` (`Request::ClipboardGet` /
  `Request::ClipboardSet`); `pub mod drive;` is a normal module of `floom-app` (`lib.rs:16`).
- `Platform::clipboard()` is declared at `crates/platform/floom-platform/src/lib.rs:118-122`; on
  desktop macOS `WinitPlatform::clipboard()` returns `Some(self)`
  (`crates/platform/floom-platform-desktop/src/winit_backend.rs:831-833`), implemented by the
  `NSPasteboard` adapter (`clipboard.rs`).
- `examples/floom-macos/src/main.rs:131-139` also uses the clipboard probe through
  `floom_platform::{Clipboard, ...}` directly.

`TuiPlatform::set_text` is a real consumer of `PlatformCapabilities::supports(Capability::CLIPBOARD)`
but its platform is `tui` (`PlatformId 40:1`, `floom-platform-tui/src/lib.rs:60`), so it **must not**
be used as the consumer for the `desktop_macos` × `clipboard` × `nspasteboard` record.

## 2. Platform × Capability × Provider alignment

| Field | First record candidate | Real consumer path |
|---|---|---|
| Platform | `desktop_macos` | `WinitPlatform` on macOS (`winit_backend.rs`) |
| Capability | `clipboard` | OS clipboard read/write |
| Provider | `nspasteboard` (pending approval) | `NSPasteboard` adapter in `clipboard.rs` |
| Consumer | — | `Driver::clipboard_get`/`clipboard_set` via `Request::ClipboardGet/Set` in `drive/server.rs` (diagnostic/driver surface), and the `examples/floom-macos` probe |

The triple matches the drive channel's macOS path: it calls `self.platform.clipboard()` on the
running desktop backend. **But** the drive channel does not consult `PlatformCapabilities` /
`Capability::CLIPBOARD` at all, and it is a driver surface rather than a product feature; no owner has
committed to consuming an opt-in certification view.

## 3. Gate consequence

- **G5 real consumer designated: NOT MET.** A candidate path is identified, but "designated" requires
  a named product caller/platform path whose owner commits to the opt-in view and states its scope
  (`c03-readiness-criteria.md` condition 5). None exists.
- **G6 opt-in API / test scope: NOT MET.** No loader/adapter/API signature or record-slice source is
  approved; C-01 `CertificationRecord`/C-02 `query_certification` exist
  (`crates/platform/floom-platform/src/certification.rs:83-139`) but no consumer wiring exists.
- No product API or consumer code was modified by this round.

## 4. Correction suggestion

Record an erratum for M-01-PREP `first-consumer-proposal.md`: the desktop clipboard consumer exists
in the drive channel; `TuiPlatform` is not a substitute because its platform identity is `tui`.
