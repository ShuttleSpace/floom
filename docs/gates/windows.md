<!-- SPDX-License-Identifier: MIT -->
<!-- SPDX-FileCopyrightText: The Floem Authors -->
# Gate: Windows

| # | Item | Status | Evidence |
|---|------|--------|----------|
| 1 | Official example starts + basic interaction | device-gated: desktop native-view bridge Phase 16.2 incomplete; no Windows machine in CI; verified headless on Linux+macOS deputy | CI has no Windows runner for the full test suite (`build` job covers `cargo build` on `windows-latest`) |
| 2 | IME Latin + one CJK | device-gated: winit IME layer + composition bridge incomplete on Win32; verified headlessly on Linux/macOS deputy | `crates/platform/floom-platform-desktop/src/winit_backend.rs` (the 2.x `ime/` directory is gone) |
| 3 | a11y label + Default action | **partial**: `accesskit_windows` adapter attached to the `HWND` on window creation (2026-11-24, `crates/platform/floom-platform-desktop/src/accessibility/windows.rs`), tree pushed on change, UIA `Click` queued and dispatched as `SemanticsAction::Activate`; **no Narrator/UIA-client verification** — the claim is "attached", not "read back" | `crates/platform/floom-platform-desktop/src/winit_backend.rs` `create_window_now`; `crates/platform/floom-platform-desktop/src/accessibility/windows.rs` |
| 4 | Clipboard read/write | device-gated: cross-platform clipboard trait stubbed; Windows `OpenClipboard`/`GetClipboardData` adapter not yet wired | `crates/platform/floom-platform-desktop/src/clipboard.rs` |
| 5 | File pick / share-open as applicable | device-gated: the dialog lives in `crates/ecosystem/plugins/floom-plugin-file-dialog` (its Windows arm exists; `SUPPORTED` is true on `windows`), but nothing on Windows has driven it — the macOS arm was the only one exercised (`docs/gates/macos.md` item 5). The 2.x "no dialog trait exists" note is stale: `Capability::FILE_DIALOG` was deleted when the plugin took the job (`docs/plugins.md` §8.3) | `crates/ecosystem/plugins/floom-plugin-file-dialog/src/lib.rs` (`dialog_arms!` at :145) |
| 6 | Safe area insets | n/a | desktop |
| 7 | Focus + basic keyboard nav | device-gated: no Windows IME/focus bridge; keyboard dispatch path verified headlessly on macOS/Linux | `crates/app/floom-app/src/runner.rs` (`crates/floom/src/event/dispatch.rs` was a 2.x path) |
| 8 | CI/target compile | device-gated: `windows-latest` build runner covers `cargo build`; `cargo test` on Windows requires native-view completion | `.github/workflows/ci-core.yml` |

## Sign-off

- Spot-check date:
- Environment (device/simulator):
- Reviewer:
