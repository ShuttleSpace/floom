<!-- SPDX-License-Identifier: MIT -->
# M-01-PREP — Certification Bootstrap Readiness

**Status: READ-ONLY READINESS PACKAGE.** No certification matrix, Provider registration, real
certification record, loader, parser, runtime Registry, or product code change results from this
round. C-03 is not started. M-01 is not started. The Owner decides what, if anything, comes next.

## 1. Baseline

| Item | Value |
|---|---|
| Repository | `floom` |
| Branch | `main` |
| HEAD | `b5619b4122d5533500abeab246e46b64ef43c27f` |
| Upstream ref | `main...github/main` |
| Root `Cargo.lock` | `5516705366e67feec6f71ec7e803822fa80fe3dd50d0f07a6ec182704825654d` (unchanged before/after) |
| Toolchain | `cargo`/`rustc` 1.99.1 via explicit toolchain PATH (`rust-toolchain.toml`) |

This round is D-GIT FINALIZATION + M-01-PREP. The governance side (`d-git-owner-decision-record.md`,
`gap-21-errata/`) and the readiness side (this directory) are separate deliverables; neither changes
GAP-21 Findings, Technical Coverage, or Remediation status.

## 2. What was done

| Stage | Deliverable | Result |
|---|---|---|
| 0 | `docs/architecture-2.0/d-git-owner-decision-record.md` | D-GIT-01…06 recorded; `759f1294` cumulative ratification with the 9-file-vs-317-file fact preserved |
| 1 | `targeted-verification-results.md` | `cargo fmt` / `clippy` / `test` on `floom-platform` **all exit 0**; 63 tests + 1 doctest |
| 2 | `docs/architecture-2.0/gap-21-errata/EC-04-build-dependency-edge-count.md` | declared 92 (30/3/23/36), resolved 87 (28/3/21/35); raw JSON untouched |
| 3 | `provider-inventory.md` | 10 backends, 5 text providers, 3 clipboard, 3 accessibility candidates; every one audited for evidence |
| 4 | `initial-record-candidate.md` | `desktop_macos` × `clipboard` × `nspasteboard` at `Present` + `Pending` — **not** `Supported` |
| 5 | `matrix-governance-proposal.md` | single authoritative TSV, 5 roles, lifecycle, no loader |
| 6 | `first-consumer-proposal.md` | `TuiPlatform::set_text` is the only real non-test consumer |
| 7 | `c03-gate-assessment.md` | G1 **NOT**, G2 **PARTIAL**, G3 **PARTIAL**, G4 **NOT**, G5 **PARTIAL**, G6 **NOT** |
| 8 | `owner-decisions-required.md` | OD-M01-1 … OD-M01-7 with options, recommendation, default |

## 3. Headline answers

1. **D-GIT-01…06 landed as a decision record**, not as a Git operation. No commit, push, fetch, reset,
   clean, checkout, or restore was run. Gitee is frozen; GitHub remains the working baseline.
2. **C-01/C-02 pass on the current baseline** — reproduced here, not quoted: 44 lib + 11 certification +
   7 contracts + 1 window_control = 63 tests, plus 1 doctest, 0 failed, lockfile byte-identical.
3. **EC-04 errata is written**; `declared_build_dependency_edges = 4` is the *workspace count*, not an
   edge total; the generator is gone and the exact mechanism stays **UNKNOWN**.
4. **Provider candidates: 10 backends, 11 named candidates** (5 text, 3 clipboard, 3 accessibility).
   None is registered, none is approved.
5. **First record candidate** is `desktop_macos` × `clipboard` × `nspasteboard`, `Present` + `Pending`.
   `Supported` is explicitly not recommended: no approved reviewer, no approved Provider ID, and the
   device row predates this baseline.
6. **Matrix governance** proposes one file, five roles, append-only revisions, no runtime Registry.
7. **First consumer** is `TuiPlatform` clipboard — because the desktop app has *no* clipboard consumer
   at all (`Platform::clipboard()` has zero non-test callers).
8. **C-03 gate: 0 of 6 satisfied** (two partial). M-01 is **not** yet eligible to apply: G1, G3, G4
   each need an Owner decision first.

## 4. Not authorized / not done

- No certification matrix file (`docs/architecture-2.0/certification/` does not exist).
- No Provider registered; `provider_ids.real_ids_approved` is still `[]`.
- No real `CertificationRecord`; no `Supported` conclusion anywhere.
- No loader, parser, database, or runtime Registry.
- No product code, public API, `Cargo.toml`, `Cargo.lock`, Vendor, `build.rs`, proc-macro, build-dependency,
  camera/webview native build chain, CI, Cargo config, or supply-chain policy change.
- No GAP-21 Finding or Advisory modified; no risk acceptance; no Finding closed.
- No full-repo gate, no cross-platform target build, no native SDK build, no benchmark, no PoC.
- No Git commit / push / fetch / pull / merge / rebase.

## 5. Files

| File | Purpose |
|---|---|
| `README.md` | This overview, baseline, headline answers, boundaries |
| `targeted-verification-results.md` | C-01/C-02 commands, exit codes, test inventory on this HEAD |
| `provider-inventory.md` | Real Provider candidates with code location, tests, device evidence, gaps |
| `initial-record-candidate.md` | First-record tuple, evidence, recommended `Present` + `Pending` |
| `matrix-governance-proposal.md` | Authority, ownership, lifecycle, governance, future CI duty |
| `first-consumer-proposal.md` | Consumer choice, identity sources, Missing/Found/Conflict/Deprecated/Drift behaviour |
| `c03-gate-assessment.md` | Six gates with status and evidence; M-01 vs C-03 prerequisites |
| `owner-decisions-required.md` | OD-M01-1…7: options, recommendation, default, authorization need |
| `raw/baseline.json` | Machine-readable baseline, lock hashes, worktree state |
| `raw/provider-inventory.json` | Machine-readable candidates with evidence pointers |
| `raw/evidence-reference-index.json` | Citation index (path, section, hash) |
| `raw/decision-matrix.json` | Machine-readable OD-M01-1…7 |
| `raw/evidence-manifest.sha256` | SHA-256 of every file in this package and the governance outputs |

## 6. Stop point

The package stops here. The Owner's next step is `owner-decisions-required.md`; nothing in this
directory authorizes implementation, record creation, or a Git operation.
