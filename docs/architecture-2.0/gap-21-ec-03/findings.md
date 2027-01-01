# EC-03 — Consolidated Findings

**Status definitions:** `VERIFIED` = sufficient reproducible evidence supports the specific check; `PARTIALLY VERIFIED` = some evidence exists but relevant checks remain incomplete; `NOT VERIFIED` = evidence is missing, inaccessible or insufficient; `MISMATCH` = observed source identity or integrity conflicts with the expected reference; `NOT APPLICABLE` = check genuinely does not apply. `UNKNOWN` is not promoted to `VERIFIED`. Checksum/commit/tree matches do not prove security, license compliance or absence of malicious code.

**Summary:** 9 findings — 5 `VERIFIED`, 2 `PARTIALLY VERIFIED`, 1 `NOT VERIFIED`, 1 `MISMATCH`. Package-level unique-source assessment: 786 `VERIFIED` (688 Registry + 12 Git + 86 non-vendor Path) and 13 `PARTIALLY VERIFIED` (Vendor); 0 package-level `NOT VERIFIED` or `MISMATCH`, while specific vendor checks below carry those statuses.

---

## EC03-F-01 — Registry archive integrity and official index reconciliation

- **Affected workspace and package:** all four workspaces; 688 unique Registry packages across 442 crate names (root 425, flo-ui 104, flo-editor 337, plugins 230 lock occurrences).
- **Source category:** Registry.
- **Expected source identity:** locked `registry+https://github.com/rust-lang/crates.io-index` name/version/checksum, with checksum also in official crates.io sparse index.
- **Observed source identity:** every unique package's local Cargo cache `.crate` archive exists and SHA-256 equals the lock checksum (688/688); official sparse index fetched for 442 names confirms all 688 versions with matching checksum, 0 bad, 0 errors.
- **Verification procedure:** parsed all four lockfiles; hashed cache archives under `~/.cargo/registry/cache/rsproxy.cn-e3de039b2554c837`; compared with lock checksums; queried `https://index.crates.io/<prefix>/<name>` for each unique crate name and compared all locked version checksums.
- **Evidence references:** `raw/registry-verification.tsv`, `raw/registry-verification-summary.json`, `raw/registry-index-results.json`, `raw/source-counts.json`.
- **Status:** `VERIFIED`.
- **Limitations:** existing local cache archives were used; no fresh `static.crates.io` archive download was repeated. Cache/mirror acquisition history not audited. Checksum matches do not establish absence of malicious code or license compliance.
- **Recommended next governance step (not authorization to remediate):** retain this check as repeatable release evidence; if required, separately authorize fresh artifact retrieval from the registry.

## EC03-F-02 — Git dependency pinned revision, tree and local checkout

- **Affected workspace and package:** plugins workspace; 12 unique Git packages (`dpi`, `floem-winit`, `floem-winit-android`, `floem-winit-appkit`, `floem-winit-common`, `floem-winit-core`, `floem-winit-orbital`, `floem-winit-uikit`, `floem-winit-wayland`, `floem-winit-web`, `floem-winit-win32`, `floem-winit-x11`). Root/flo-ui/flo-editor resolve the corresponding vendor paths via patch and have no Git lock entries.
- **Source category:** Git.
- **Expected source identity:** `git+https://github.com/lapce/winit?rev=133268de675a4fda70816d78a7a1435eb972fea1#133268de675a4fda70816d78a7a1435eb972fea1`, commit tree `a15beaea5911712d5e2bab1d9473ad84585ebc1d`.
- **Observed source identity:** GitHub API confirms commit exists, tree `a15beaea5911712d5e2bab1d9473ad84585ebc1d`, date `2025-10-09T10:51:23Z`; local Cargo checkout `~/.cargo/git/checkouts/winit-8836e04ddbb588c2/133268d` has HEAD equal to the pinned revision and tree equal to the upstream tree; all 12 package manifests exist; local checkout clean except untracked `.cargo-ok`.
- **Verification procedure:** parsed lockfiles and source strings; checked GitHub commit API; ran `git rev-parse HEAD` and `git rev-parse HEAD^{tree}` in the Cargo checkout; matched package manifests; inspected status. No fetch/pull/checkout/reset performed.
- **Evidence references:** `raw/git-verification.json`, `raw/source-counts.json`.
- **Status:** `VERIFIED`.
- **Limitations:** upstream metadata checked via GitHub API (full API payload not archived); existing Cargo checkout used, not a second fresh clone; source identity/integrity only, not security or build reproducibility. No mutable branch/tag was substituted.
- **Recommended next governance step (not authorization to remediate):** keep exact revision/tree comparison in release evidence; a separately authorized follow-up may add an independent fresh clone.

## EC03-F-03 — Non-vendor path dependency provenance

- **Affected workspace and package:** all four workspaces; 86 unique non-vendor path packages (root 60, flo-ui 29, flo-editor 29, plugins 29 lock occurrences; 147 occurrences total).
- **Source category:** Path.
- **Expected source identity:** local path inside this repository, tracked by Git at baseline HEAD `4bec0234eecf9409fd9121a37de61336c275375e`.
- **Observed source identity:** all 86 manifests exist, are tracked and inside the repository; all path package directories have empty `git status --porcelain`; no missing, external or untracked source paths. (All 99 path packages including vendor also satisfy manifest exists/tracked/clean status.)
- **Verification procedure:** collected D-03 metadata path packages for four workspaces, added lock-only `floom-winit-ohos` root path, checked manifest existence and `git ls-files --error-unmatch`, and checked `git status --porcelain --untracked-files=all`; separately recorded ignored entries.
- **Evidence references:** `raw/path-inventory.json`, `raw/source-counts.json`, `raw/repository-baseline.json`.
- **Status:** `VERIFIED` (tracked non-vendor path source provenance).
- **Limitations:** 5 path directories contain 18 ignored/generated artifact entries (including `floom-winit-ohos/Cargo.lock`, `target/`, plugin/dsl fixtures and ohos build outputs); ignored artifacts were identified but not content-verified and are outside tracked-source provenance. Local source trust/security not assessed. D-03 root metadata count 72 vs root lock 73 is explicitly reconciled (the extra path package is `floom-winit-ohos`).
- **Recommended next governance step (not authorization to remediate):** retain path inventory and ignored-artifact list; separately decide policy if ignored generated artifacts require provenance checks.

## EC03-F-04 — `floem-winit` upstream base identity and archive

- **Affected workspace and package:** root and flo-editor vendor path packages; 12 unique packages under `crates/vendor/floem-winit` (`dpi` 0.1.2 + 11 `floem-winit*` 25.10.0 packages).
- **Source category:** Vendor (also Path in root/editor locks).
- **Expected source identity:** upstream `lapce/winit` commit `133268de675a4fda70816d78a7a1435eb972fea1`, tree `a15beaea5911712d5e2bab1d9473ad84585ebc1d`.
- **Observed source identity:** GitHub commit exists; fetched tarball from `https://codeload.github.com/lapce/winit/tar.gz/133268de675a4fda70816d78a7a1435eb972fea1` has SHA-256 `c8df8a8bc22096025071b5e1cf75337c063d0c25f30fa2f36244fa931e3d9815`; upstream archive has 298 entries, local tree 301 entries (301 vs 298 includes tracked `.cargo-ok` and 2 project-added entries; 24 common files modified). Local files are based on the pinned upstream tree.
- **Verification procedure:** checked GitHub commit/tree metadata; downloaded upstream tarball to external temp; compared file hashes/symlink targets across trees; recorded local-only, upstream-only and modified files; classified formatting-only vs substantive by normalized text comparison for candidate files.
- **Evidence references:** `raw/vendor-verification.json`, `raw/path-inventory.json`.
- **Status:** `VERIFIED` (upstream base identity/archive and local base relationship).
- **Limitations:** file-level comparison proves source differences, not authorship or intent; local tree is a fork, not byte-identical; NOTICE/README completeness is a separate mismatch (`EC03-F-08`).
- **Recommended next governance step (not authorization to remediate):** maintain pinned upstream reference and delta ledger under separate vendor governance.

## EC03-F-05 — `floem-winit` local delta completeness

- **Affected workspace and package:** root and flo-editor; 12 packages under `crates/vendor/floem-winit`.
- **Source category:** Vendor.
- **Expected source identity:** pinned upstream commit/tree plus fully documented project-specific local modifications.
- **Observed source identity:** local tree has 24 modified common files (14 formatting-only; 10 substantive/other), 2 project-added entries (`NOTICE.md`, `winit-uikit/src/app_delegate.rs`) plus tracked `.cargo-ok`. Substantive extras include Android keycode handling, UIKit scene/app-delegate, Web event-loop re-entrancy fix and temporary diagnostic logs, Cargo edits and iOS export. File-level delta is enumerated, but full rationale/authorship is not documented consistently in the repository.
- **Verification procedure:** file-level hash comparison against fetched upstream tarball; normalized whitespace+comma comparison to separate formatting-only; inspected non-format diffs and vendor NOTICE/README.
- **Evidence references:** `raw/vendor-verification.json` (including per-file SHA-256 and classification), `crates/vendor/floem-winit/NOTICE.md` (existing file, read-only).
- **Status:** `PARTIALLY VERIFIED`.
- **Limitations:** comparison cannot establish who made each change or whether all intentional patches are captured; temporary diagnostic logs are present in vendored Web source. No upstream security conclusion.
- **Recommended next governance step (not authorization to remediate):** Owner decision on whether a separate vendor-delta reconciliation/approval activity should document rationale and remove/retain diagnostic code.

## EC03-F-06 — `floom-winit-ohos` published crate identity and integrity

- **Affected workspace and package:** root lock path package `floom-winit-ohos 0.4.11` at `crates/vendor/floom-winit-ohos` (frozen, declared in root manifest; not a workspace member; nothing in workspace depends on it).
- **Source category:** Vendor (also Path in root lock).
- **Expected source identity:** published crate `tgui-winit-ohos 0.4.11` from crates.io, official checksum `5af92abcbd0be886ac0ccadcfefa3134dd2fc0d1524535b9d5e176d55426a7e7`.
- **Observed source identity:** fetched crate archive has SHA-256 `5af92abcbd0be886ac0ccadcfefa3134dd2fc0d1524535b9d5e176d55426a7e7`, matching official index; upstream published archive has 16 files. Local tracked tree has 14 files, plus ignored untracked `Cargo.lock` and `target/`.
- **Verification procedure:** fetched `https://static.crates.io/crates/tgui-winit-ohos/tgui-winit-ohos-0.4.11.crate` to external temp; hashed archive; compared with official index checksum; compared local tracked files and upstream archive file hashes.
- **Evidence references:** `raw/vendor-verification.json`, `raw/path-inventory.json`.
- **Status:** `VERIFIED` (published crate identity/checksum).
- **Limitations:** the published crate is the exact strongest upstream reference; it does not identify a clean VCS tree (`EC03-F-07`), and local modifications/ignored `Cargo.lock` are separate findings. Checksum match is not a security review.
- **Recommended next governance step (not authorization to remediate):** preserve published crate checksum/reference in vendor evidence.

## EC03-F-07 — `floom-winit-ohos` exact clean VCS revision

- **Affected workspace and package:** root path package `floom-winit-ohos 0.4.11`.
- **Source category:** Vendor.
- **Expected source identity:** a clean upstream Git commit/tag whose source matches the published `tgui-winit-ohos 0.4.11` crate.
- **Observed source identity:** `.cargo_vcs_info.json` in the published crate names commit `5ade05c042e0139693d80d31c4d8fd823aa41674` with `"dirty": true`; GitHub API confirms the commit exists in `taoyuan11/tgui-winit-ohos` with tree `c156212d4c9a2f0dbe57251bbe1c91d37d6a0432`, but the fetched GitHub commit tarball differs from the published crate (4 crate-only files, 8 modified files, 0 git-only files), and no `0.4.11` tag was found.
- **Verification procedure:** inspected published crate `.cargo_vcs_info.json`; checked GitHub commit API; fetched GitHub commit tarball to external temp and compared file hashes with published crate; listed GitHub tags/default branch.
- **Evidence references:** `raw/vendor-verification.json` (`floom_winit_ohos`, including `crate_vs_git_tree_differences`), `raw/vendor-verification.json` upstream crate/tarball SHA-256 fields.
- **Status:** `NOT VERIFIED`.
- **Limitations:** `"dirty": true` is consistent with the named commit not reproducing the published crate; no clean revision was found. The review did not substitute a different revision or guess.
- **Recommended next governance step (not authorization to remediate):** treat the published crate archive as the authoritative artifact reference; Owner may separately investigate whether a clean upstream revision exists.

## EC03-F-08 — Vendor local-delta documentation accuracy

- **Affected workspace and package:** `crates/vendor/floem-winit` (12 packages) and `crates/vendor/floom-winit-ohos` (1 package).
- **Source category:** Vendor.
- **Expected source identity:** vendor NOTICE/README records accurately identify all local modifications relative to the upstream reference.
- **Observed source identity:** `floem-winit/NOTICE.md` says local changes are limited to `set_on_open_url`/share cold-start and "Otherwise byte-identical to upstream 133268de"; observed local tree has 24 modified files including substantive Android/UIKit/Web/Cargo/diagnostic changes and project-added `app_delegate.rs`. `floom-winit-ohos/NOTICE.md` says "Two renames, no logic change"; observed tracked modifications include substantive `Cargo.toml`, `src/event_loop.rs`, `src/ffi.rs`, `src/lib.rs` changes (non-Send `Handoff`/`runtime_new_take`, redraw handshake, event-loop proxy/re-exports, dependency rewiring) plus ignored untracked `Cargo.lock`.
- **Verification procedure:** read existing NOTICE/README files; compared local file trees with upstream tarball/published crate; inspected substantive diffs.
- **Evidence references:** `raw/vendor-verification.json`; existing `crates/vendor/floem-winit/NOTICE.md`, `crates/vendor/floom-winit-ohos/NOTICE.md`, `crates/vendor/README.md`.
- **Status:** `MISMATCH`.
- **Limitations:** this is a documentation/provenance-claim mismatch, not evidence that local source is malicious or that upstream identity is unknown; file-level comparison does not prove intent.
- **Recommended next governance step (not authorization to remediate):** Owner-authorized follow-up to reconcile vendor documentation and delta records.

## EC03-F-09 — `floom-winit-ohos` local delta and ignored `Cargo.lock`

- **Affected workspace and package:** root path package `floom-winit-ohos 0.4.11`.
- **Source category:** Vendor (also Path).
- **Expected source identity:** published `tgui-winit-ohos 0.4.11` crate plus documented local fork delta; generated local artifacts either absent or provenance-recorded.
- **Observed source identity:** local tracked tree has 14 files vs 16 upstream; local-only `NOTICE.md`, `patch/README.md`, `patch/retarget-to-floem-winit-core.patch`; upstream-only `.cargo_vcs_info.json`, `.serena/.gitignore`, `.serena/project.yml`, `Cargo.lock`, `Cargo.toml.orig`; 6 modified tracked files (`Cargo.toml`, `src/event_loop.rs`, `src/ffi.rs`, `src/keycodes.rs`, `src/lib.rs`, `src/log.rs`), of which four are substantive changes beyond renames. Local ignored/untracked `Cargo.lock` (and `target/`) exists; local `Cargo.lock` content was not verified. NOTICE says "Two renames, no logic change", contradicted by substantive changes.
- **Verification procedure:** compared `git ls-files` local tracked files and ignored status against extracted published crate file hashes; inspected diffs; recorded ignored entries via `git status --ignored`.
- **Evidence references:** `raw/vendor-verification.json` (`floom_winit_ohos`), `raw/path-inventory.json` (ignored entries).
- **Status:** `PARTIALLY VERIFIED`.
- **Limitations:** local delta is enumerated at file level but rationale/authorship not documented; ignored `Cargo.lock`/`target/` are outside tracked source provenance; no security assessment.
- **Recommended next governance step (not authorization to remediate):** Owner decision on documenting the local fork delta and handling the ignored local lockfile/target artifacts.
