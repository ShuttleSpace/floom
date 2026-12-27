---
name: B4 plugin comment compression completed — slop bar ≤8 lines per block
description: All `//!`/`///`/`//` blocks under crates/ecosystem/plugins reduced to ≤8 lines each; zero blocks exceed the threshold. Same bar as B1–B3 (facade/core traits/layout/render/platform layers).
type: lesson
---

**Why**: Plugin crates carried 390-line build.rs JNI scripts and long `//!` intros that repeated what the code already says. The bar is "one glance at a glance" — each comment names a real boundary (provider ABI vs plugin ABI, native half per platform, FFI contract, refusal reason).

**How it was done**: `tidy(path, blocks)` in `/tmp/tidy.py` — apply `(start, end, replacement)` replacements bottom-up; assert every line in range is a comment or blank; assert range ends with newline. Ran a sequence of scripts (`/tmp/b4_*.py`), re-scanning after each, until zero blocks exceeded 8 lines. Retained: SAFETY notes, code fences, `shortcut:` markers, `Capability::FILE_DIALOG` links, platform refusal reasons, doc tables, public API item presence.

**Result**: commit `64bcd82a`, 101 files changed, +554 / −2211 (pure comments, no code logic change). Verification: fmt ok; `cargo test --doc -p floom --all-features --offline` ok; `check-gate-parity.sh` ok; `check-rustdoc-examples.sh` ok; `check-gate-paths.sh` ok; `check-public-api.sh` ok (3052 entries match baseline); plugin workspace `cargo clippy --workspace --all-targets --all-features -- --deny warnings` exit=0.

**Recorded in**: `docs/progress.md` §4 (状态表新增行), `.work/STATUS.md` updated.
