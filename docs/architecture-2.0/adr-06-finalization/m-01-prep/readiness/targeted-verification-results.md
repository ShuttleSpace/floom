<!-- SPDX-License-Identifier: MIT -->
# Targeted Verification — C-01 / C-02 on the current baseline

**Status: PASSED.** Re-run on this baseline rather than quoted from an earlier report.

## 1. Baseline

| Item | Value |
|---|---|
| Branch / HEAD | `main` / `b5619b4122d5533500abeab246e46b64ef43c27f` |
| Toolchain | `cargo 1.99.1 (5f94df478 2026-08-27)`, `rustc 1.99.1 (58cf8f9c3 2026-10-13)` |
| Toolchain source | explicit `PATH=/Users/humphrey/.rustup/toolchains/1.99.1-aarch64-apple-darwin/bin`, `RUSTC`/`RUSTDOC` unset |
| `Cargo.lock` before | `5516705366e67feec6f71ec7e803822fa80fe3dd50d0f07a6ec182704825654d` |
| `Cargo.lock` after | `5516705366e67feec6f71ec7e803822fa80fe3dd50d0f07a6ec182704825654d` (unchanged) |
| Worktree before/after | clean (`## main...github/main`), no tracked change |

The shell's default `cargo`/`rustc` report 1.100.1; the pinned 1.99.1 was selected explicitly, matching
`rust-toolchain.toml`. Both satisfy the workspace `rust-version`.

## 2. Commands and results

### 2.1 Formatting

```
cargo fmt -p floom-platform -- --check
```
Exit **0**. No output beyond the pre-existing cargo-config warning
(`both /Users/humphrey/.cargo/config and /Users/humphrey/.cargo/config.toml exist`), which is an
environment notice unrelated to the crate.

### 2.2 Lints

```
cargo clippy -p floom-platform --all-targets --offline --locked -- -D warnings
```
Exit **0**, `Finished dev profile`. `--offline --locked` means no dependency resolution, no download,
no lockfile write.

### 2.3 Tests

```
cargo test -p floom-platform --offline --locked
```
Exit **0**. Test inventory actually executed:

| Target | Tests | Result |
|---|---|---|
| `unittests src/lib.rs` | 44 | ok |
| `tests/certification.rs` | 11 | ok |
| `tests/contracts.rs` | 7 | ok |
| `tests/window_control.rs` | 1 | ok |
| **Total** | **63** | **0 failed, 0 ignored** |
| `Doc-tests floom_platform` | 1 | ok |

63 tests + 1 doctest matches the figure `docs/progress.md` records for C-02, so the earlier claim is
now reproduced rather than inherited. The C-01 figure in the same table (58 tests + 1 doctest) is a
snapshot from before the 5 certification tests were added; 58 is a subset of the current 63 and is not
a contradiction.

Certification tests observed passing:

```
initial_record_keeps_both_dimensions_and_its_review
only_supported_certification_is_declared_supported
query_matches_all_three_identity_fields
query_missing_or_mismatched_identity_is_not_supported
invalid_review_is_rejected_without_changing_state
incomplete_records_are_rejected_before_query
missing_or_stub_evidence_cannot_be_supported
pending_needs_recheck_and_unsupported_never_project_to_supported
reviewed_transition_keeps_history_and_can_recertify
```

## 3. What was not run

- No full-repository gate (`scripts/gate.sh`), no other crate's tests, no cross-platform target build,
  no native SDK build, no benchmark, no PoC.
- No dependency operation of any kind; the lockfile hash is identical before and after.

## 4. What this proves and does not prove

**Proves:** the C-01 `CertificationRecord` state model and the C-02 `query_certification` exact-match
lookup behave as specified on the current baseline, including the rejection paths (incomplete record,
invalid state pairing, unchanged transition, duplicate-tuple conflict).

**Does not prove:** that any platform Provider is certified. There is no certification matrix, no
approved Provider ID, and no reviewed record anywhere in the tree. A green `cargo test` over a data
model says nothing about whether macOS can paste, iOS can pick a file, or Android can render.
