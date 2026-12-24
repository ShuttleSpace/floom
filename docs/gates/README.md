<!-- SPDX-License-Identifier: MIT -->
<!-- SPDX-FileCopyrightText: The Floem Authors -->
# Platform gates

One file per platform: `macos.md`, `linux.md`, `windows.md`, `android.md`, `ios.md`, `ohos.md`.
Every row is a question a user would ask, and every row's evidence cell names a command, a log
line or a file — "it compiles" is not a gate result.

## Status values

The values actually used in the ledgers, so a reader does not have to infer them:

| Value | Means |
|---|---|
| `pass` | Something was run on this platform and the output is quoted in the evidence cell: a device/emulator run, an AX client readback, a browser, a synthesised input. |
| `partial` | Part of the item is proved and part is not, and the cell says which half. `/tmp` harnesses and unit tests are `partial` unless the row is about the code path itself. |
| `device-gated` | Nothing on this platform has been run, usually for lack of hardware or a driver. The cell records what *is* known (compile-clean, verified on a deputy) and what would close it. |
| `fail` | The capability does not exist for this platform in the current tree, so no run can close it — the row needs code first. |
| `n/a` | The item does not apply to this platform. |

`device-gated` is not a quiet `pass`. A platform whose rows are mostly `device-gated` is untested,
and `docs/release-policy.md` is where the words `tested` / `compile-tested` are spent.

## What blocks a release claim

A platform may be called tested on real hardware only when no row in its file is `fail` and the rows that back the claim are `pass` with dated evidence. The narrower `tested` claims in `docs/release-policy.md` are per target and per script (for example `aarch64-apple-ios-sim` via `scripts/manual/ios-smoke.sh`), and those stand on their own runs. As of 2026-11-29 iOS is short of the platform-wide claim: its item 5 (file pick) is `fail`, because `floom-plugin-file-dialog` refuses on `ios` (`crates/ecosystem/plugins/floom-plugin-file-dialog/src/lib.rs:149`).

## Housekeeping this file records

- 2026-11-29 — every 2.x path quoted by the ledgers was checked against the 3.x tree.
  `crates/floom/*` → `crates/app/floom/*`, `crates/floom-app/*` → `crates/app/floom-app/*`,
  `crates/floom-platform-desktop/*` → `crates/platform/floom-platform-desktop/*`,
  `crates/floom-{text,widgets}/*` → `crates/widgets/*`, `crates/floom-renderer-*/*` →
  `crates/render/*`, `crates/floom-accessibility/*` → `crates/core/floom-accessibility/*`.
  Where a cited file does not exist in 3.x at all (`crates/floom/src/event/dispatch.rs`,
  `crates/floom-platform-desktop/src/ime/`, `crates/floom/src/platform/ios_file.rs`,
  `crates/floom/src/platform/ohos_bridge.rs`), the cell now says so instead of pointing at a
  path nobody can open. No verdict was changed by the path repair; the one verdict that moved
  (iOS item 5, `device-gated` → `fail`) moved because the capability genuinely is not there.
