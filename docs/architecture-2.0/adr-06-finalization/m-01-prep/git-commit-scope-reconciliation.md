# Git Commit Scope Reconciliation — Stage 0

**Status: STOPPED AT STAGE 0 — OUT-OF-SCOPE COMMIT CONTENT FOUND.**
Per the M-01-PREP task instruction, subsequent stages (certification authority inventory, Provider inventory, initial-record candidate, matrix governance, consumer selection, gate assessment) were **not performed** after this finding. No commit correction, reset, amend, checkout, clean, or history rewrite was attempted.

## 1. Commit identity and baseline

| Field | Value |
|---|---|
| Commit | `759f1294e2383a673f60f32ac2989a08f6d849e4` |
| Parent | `4bec0234eecf9409fd9121a37de61336c275375e` |
| Author | `humphrey <dang8080@qq.com>` |
| Author date | `2027-01-01T22:28:52+08:00` |
| Committer | `humphrey <dang8080@qq.com>` |
| Commit date | `2027-01-01T22:28:52+08:00` |
| Subject | `governance: finalize ADR-06 and GAP-21 review evidence` |
| Branch at check | `main` |
| HEAD at check | `759f1294e2383a673f60f32ac2989a08f6d849e4` |
| Parent-to-commit count | `1` |
| Working tree at Stage 0 start | clean (`git status --short` empty; `## main...github/main`) |
| Local `github/main` ref | resolves to `759f1294e2383a673f60f32ac2989a08f6d849e4` |
| Local divergence (`github/main...HEAD`) | `0 0` |
| Reflog | `759f1294` is the top entry (`HEAD@{2027-01-01 22:28:52 +0800}: commit: ...`), immediately followed by `4bec0234` `2026-12-31 13:43:06 +0800`; no reset/rebase entry visible |

**Remote limitation:** no network operation was performed. The local `github/main` ref resolving to the same SHA does not prove the remote repository received the commit; remote state is unverified.

## 2. Commit file inventory and diff scope

Commit totals from `git diff-tree --no-commit-id --name-status -r 759f1294`:

- **326 files changed:** 324 additions (`A`), 2 modifications (`M`).
- Diffstat: **210,243 insertions, 1 deletion**.
- Per-file status and numstat are preserved verbatim in:
  - `raw/commit-759f1294.name-status.txt`
  - `raw/commit-759f1294.numstat.txt`

The complete 326-file list was inspected by path/status/numstat, and added files are whole-file additions (new file content); the two modified tracked files were inspected with `git diff 759f1294^ 759f1294 -- ...`.

### 2.1 In-scope: `or-06/` — 9 files, all additions

These are the only files under `docs/architecture-2.0/adr-06-finalization/or-06/`:

1. `docs/architecture-2.0/adr-06-finalization/or-06/README.md` (+41)
2. `.../or-06/adr-06-final-amendment.md` (+22)
3. `.../or-06/c03-gate-status.md` (+36)
4. `.../or-06/capability-mapping-verification.md` (+35)
5. `.../or-06/owner-decision-record.md` (+54)
6. `.../or-06/raw/evidence-manifest.sha256` (+34)
7. `.../or-06/raw/verification-results.json` (+80)
8. `.../or-06/schema-v1-freeze-record.md` (+39)
9. `.../or-06/unresolved-items.md` (+45)

### 2.2 Out-of-scope — 317 files

The commit is **not** limited to `or-06/`. It includes all previously accumulated working-tree changes and historical evidence:

| Path class | Files | Status / diff summary |
|---|---:|---|
| `crates/platform/floom-platform/src/certification.rs` | 1 | added, +313 |
| `crates/platform/floom-platform/src/lib.rs` | 1 | modified, +6 (adds `mod certification;` and 9 public re-exports) |
| `crates/platform/floom-platform/tests/certification.rs` | 1 | added, +389 |
| `docs/progress.md` | 1 | modified, +3 / −1 (C-01/C-02 rows and next step) |
| `docs/architecture-2.0/adr-06-finalization/` excluding `or-06/` | 18 | added: finalization proposal/decision docs and 10 `or-05/` files (6 docs + 4 raw) |
| `docs/architecture-2.0/gap-21-d03/` | 58 | added historical evidence |
| `docs/architecture-2.0/gap-21-d04/` | 7 | added historical evidence |
| `docs/architecture-2.0/gap-21-ec-01/` | 85 | added historical evidence |
| `docs/architecture-2.0/gap-21-ec-02/` | 52 | added historical evidence |
| `docs/architecture-2.0/gap-21-ec-03/` | 17 | added historical evidence |
| `docs/architecture-2.0/gap-21-ec-04/` | 17 | added historical evidence |
| `docs/architecture-2.0/gap-21-ec-05/` | 13 | added historical evidence |
| `docs/architecture-2.0/gap-21-ec-06/` | 15 | added historical evidence |
| `docs/architecture-2.0/gap-21-owner-review/` | 23 | added historical evidence |
| `docs/architecture-2.0/poc-adr06-a-02/` | 8 | added historical evidence |
| **Total out-of-scope** | **317** | **324 A / 2 M total minus 9 in-scope additions** |

Exact modified-file diffs inspected:

- `crates/platform/floom-platform/src/lib.rs`:
  - added `mod certification;` in the module list;
  - added `pub use certification::{CertificationError, CertificationLookup, CertificationRecord, CertificationState, CertificationStatus, DeclaredSupport, ImplementationEvidence, ReviewRecord, TransitionRecord, query_certification};`.
- `docs/progress.md`:
  - added rows `C-01 Core 能力认证事实模型` and `C-02 平台能力只读查询` with test results;
  - changed next-step line to wait for C-02 Owner Review.

No other tracked file was modified; all other changes are newly added files.

## 3. Scope finding

**Finding S0-1 — CONFIRMED OUT-OF-SCOPE COMMIT CONTENT.**
The Stage 0 expected scope is only `docs/architecture-2.0/adr-06-finalization/or-06/`. The actual commit contains only 9 files in that directory and **317 files outside it**, including:

- C-01/C-02 product source, test, and facade export changes (`crates/platform/floom-platform/...`);
- `docs/progress.md`;
- OR-04/OR-05 finalization proposals and raw evidence;
- all GAP-21 D-03/D-04/EC-01–EC-06/owner-review historical evidence;
- POC-ADR06-A-02 evidence.

The commit object itself is valid and its contents match the then-current working tree; that is separate from whether the **content scope** is authorized. The original OR-06 task scope only permitted adding `or-06/` files and did not authorize committing unrelated C-01/C-02 or historical evidence. The later short user instruction `git 提交推送` was followed by this commit, but it did not specify an expanded file-scope authorization; whether it authorized all 317 out-of-scope files is an Owner decision, not established by this reconciliation.

## 4. Action taken

- Did not modify the commit, its parent, branch, reflog, index, or any tracked file.
- Did not run `reset`, `amend`, `rebase`, `clean`, `checkout`, or `restore`.
- Did not run any Stage 1–6 inventory, scan, build, test, or source change.
- Added only this Stage 0 report and the two raw commit-inventory files under `docs/architecture-2.0/adr-06-finalization/m-01-prep/`.
- Did not create any Certification Matrix, Provider ID registration, real CertificationRecord, or Supported conclusion.
- Did not use network; remote receipt is not claimed.

**Waiting for Owner decision on the out-of-scope commit before any further M-01-PREP work.**
