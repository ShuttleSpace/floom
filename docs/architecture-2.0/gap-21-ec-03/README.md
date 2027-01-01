# EC-03 — Dependency Source Provenance & Integrity Review

**Status:** `EC-03 COMPLETED / PARTIALLY VERIFIED`  
**Authorization:** Owner-authorized OD-05 / EC-03 on 2026-12-31; read-only review.  
**Controlled workspaces:** root, `crates/ecosystem/floom-ui`, `crates/ecosystem/floom-editor`, `crates/ecosystem/plugins` (the four D-01 workspaces).  
**Baseline:** branch `main`, HEAD `4bec0234eecf9409fd9121a37de61336c275375e`; D-03, D-04, EC-01 and EC-02 evidence are treated as existing historical evidence and were not modified.

## 1. Scope and method

EC-03 reconciles declared, locked, retrieved and local dependency sources for Registry, Git, Path and Vendor packages. It separates source identity, artifact integrity, upstream provenance, local modifications, security assessment and license compliance. A checksum, commit or tree match is **not** a security or license conclusion.

Baseline lockfile hashes (recorded before creating this directory in `raw/repository-baseline.json`):

| Workspace | Lockfile | Lock entries | SHA-256 |
|---|---|---:|---|
| root | `Cargo.lock` | 498 | `5516705366e67feec6f71ec7e803822fa80fe3dd50d0f07a6ec182704825654d` |
| flo-ui | `crates/ecosystem/floom-ui/Cargo.lock` | 133 | `4f7657087a29dc38ef0d60119cbcedd966abbad2c05eb5a68502f02fe7cafe26` |
| flo-editor | `crates/ecosystem/floom-editor/Cargo.lock` | 378 | `edb0f50d21a6b6328b07350fc19584cf69f26fd5886edb65086af391d0ab0afd` |
| plugins | `crates/ecosystem/plugins/Cargo.lock` | 271 | `1730aa9fef1943b607e01afb78c7fe105b76cf4a5ce2cc525f8ec2a9baae57e5` |

**Scope reconciliation note:** D-03 root metadata reports 72 path packages while the root lockfile reports 73. The additional lock entry is `floom-winit-ohos 0.4.11` at `crates/vendor/floom-winit-ohos/Cargo.toml` (the crate is declared in `Cargo.toml` as a frozen local path crate and is not a workspace member). EC-03 records this difference and uses the four lockfiles for dependency counts; it does not alter D-03 evidence.

### Source inventory and package-level status

Vendor packages are also path packages in the root/editor locks; the categories below count them once, under Vendor.

| Source category | Unique packages | Workspace lock occurrences | Package-level status |
|---|---:|---:|---|
| Registry | 688 | 1,096 | 688 `VERIFIED` |
| Git | 12 | 12 | 12 `VERIFIED` |
| Path (non-vendor) | 86 | 147 | 86 `VERIFIED` |
| Vendor (also path in root/editor locks) | 13 | 25 | 13 `PARTIALLY VERIFIED` |
| **Unique total / lock entries** | **799** | **1,280** | **786 `VERIFIED`, 13 `PARTIALLY VERIFIED`** |

**Findings-level statuses** (9 consolidated findings in `findings.md`): 5 `VERIFIED`, 2 `PARTIALLY VERIFIED`, 1 `NOT VERIFIED`, 1 `MISMATCH`. Package-level and finding-level statuses count different units; both are reported so that specific incomplete checks are not hidden by package success.

### Verification performed

- **Registry:** every locked Registry package (`688` unique packages across `442` crate names) was compared with its local Cargo cache `.crate` archive SHA-256 and with the official `https://index.crates.io/` checksum for the same name/version. All 688 cache archives matched the lockfile checksum (688/688), and all 688 versions matched the official index (442 names queried; 0 bad, 0 errors).
- **Git:** all `12` unique Git packages in the plugins lock resolve to `https://github.com/lapce/winit` at exact revision `133268de675a4fda70816d78a7a1435eb972fea1`. The GitHub API confirms the commit and tree; the local Cargo checkout HEAD and tree hash match the upstream commit/tree, and all 12 package manifests are present. Local checkout is clean except the untracked Cargo marker `.cargo-ok`.
- **Path:** all `99` unique path packages (`86` non-vendor + `13` vendor) have existing, tracked manifests inside this repository. All `99` path packages have empty `git status --porcelain` at the baseline HEAD; no missing or external paths were found. Ignored/generated artifacts exist in 5 path directories (18 entries); they are listed in `raw/path-inventory.json` and are excluded from tracked-source provenance. In particular `crates/vendor/floom-winit-ohos/Cargo.lock` and `target/` are ignored/untracked.
- **Vendor:** `floem-winit` (12 packages) was compared against upstream `lapce/winit` commit `133268de675a4fda70816d78a7a1435eb972fea1` and its fetched tarball; local/upstream file counts, additions, removals and modified files were recorded, with formatting-only changes separated from substantive/other changes. `floom-winit-ohos` (1 package) was compared with published crate `tgui-winit-ohos 0.4.11` (checksum matches the official index), with its GitHub VCS metadata and a fetched GitHub commit tarball also inspected.

Detailed methods, per-package evidence and limitations are in the category documents and `raw/`.

## 2. Findings requiring Owner attention

Full records, including affected workspace/package, expected vs observed identity, procedure, evidence references, status, limitations and optional next governance steps, are in [`findings.md`](findings.md).

| Finding | Subject | Status | Why it matters |
|---|---|---|---|
| `EC03-F-01` | Registry archive integrity and official index reconciliation (688 packages) | `VERIFIED` | All locked checksums match cache and official index; not a security audit. |
| `EC03-F-02` | Git pinned revision/tree and local checkout (12 packages) | `VERIFIED` | Exact revision verified; no branch/tag substitution. |
| `EC03-F-03` | Non-vendor path provenance (86 packages) | `VERIFIED` | Tracked paths at HEAD, clean; ignored artifacts separately listed. |
| `EC03-F-04` | `floem-winit` upstream base identity/archive (12 packages) | `VERIFIED` | Upstream commit/tree and tarball exist; local tree is a fork. |
| `EC03-F-05` | `floem-winit` local delta completeness | `PARTIALLY VERIFIED` | 24 modified + 2 added files; file-level delta known, but rationale/authorship for extra changes is not documented completely. |
| `EC03-F-06` | `floom-winit-ohos` published crate identity/integrity | `VERIFIED` | Published `0.4.11` archive matches official checksum. |
| `EC03-F-07` | `floom-winit-ohos` exact clean VCS revision | `NOT VERIFIED` | `.cargo_vcs_info.json` says commit `5ade05...` with `dirty: true`; GitHub commit exists but its tree differs from the published crate in 8 files. |
| `EC03-F-08` | Vendor local-delta documentation accuracy (both vendor trees) | `MISMATCH` | NOTICE/README statements understate observed substantive local changes. |
| `EC03-F-09` | `floom-winit-ohos` local delta and ignored `Cargo.lock` | `PARTIALLY VERIFIED` | Substantive local changes beyond "two renames, no logic change"; ignored untracked `Cargo.lock` exists. |

No dependency is classified as malicious. Incomplete provenance is not a maliciousness finding. EC-03 makes no remediation, dependency upgrade/downgrade/removal, policy change, build, test, benchmark, plugin build, PoC, commit, push or branch change.

## 3. Blocked checks and limitations

- **Registry:** archives were verified from the existing local Cargo cache (`~/.cargo/registry/cache/rsproxy.cn-e3de039b2554c837`); no fresh archive was downloaded from `static.crates.io` in this review. Official sparse-index metadata was fetched for 442 crate names and matched all 688 versions. The mirror cache's own upstream retrieval history was not audited. Checksum matches do not prove absence of malicious code.
- **Git:** commit identity and tree were checked against GitHub API metadata and the local Cargo checkout; the review did not perform a separate full clone into a fresh directory. The checked tree is the exact locked revision; no newer revision was substituted.
- **Vendor — `floem-winit`:** upstream commit/tree and tarball are verified, but the reasons/authorship for all local differences are not fully documented in the repository. The NOTICE claim "Otherwise byte-identical to upstream 133268de" is contradicted by 24 modified files (including substantive Android, UIKit, Web, Cargo and diagnostic changes), beyond the documented `set_on_open_url` delta.
- **Vendor — `floom-winit-ohos`:** the published `tgui-winit-ohos 0.4.11` crate is the strongest exact upstream reference and its checksum is verified. The `.cargo_vcs_info.json` names commit `5ade05c042e0139693d80d31c4d8fd823aa41674` with `"dirty": true`; that commit exists in `taoyuan11/tgui-winit-ohos`, but the GitHub tree is not byte-identical to the published crate (4 crate-only files, 8 modified files, no git-only files), and no clean tag/revision identifying the exact crate source was found. Local ignored/untracked `Cargo.lock` and `target/` were not provenance-verified.
- **Vendor — documentation:** `floem-winit` NOTICE claims "Otherwise byte-identical to upstream 133268de"; observed differences include substantive changes and diagnostic logs. `floom-winit-ohos` NOTICE claims "Two renames, no logic change"; observed local changes include a non-`Send` runtime handoff, event-loop redraw handshake changes, extra re-exports and event-loop proxy state.
- **Path:** ignored generated artifacts in 5 directories (18 entries) were identified but their contents were not verified as source provenance; they remain untracked/ignored or repository fixtures outside the tracked path provenance checks.
- **Assessment boundaries:** EC-01 advisory results and EC-02 license evidence are separate; EC-03 does not upgrade their conclusions. Source identity/integrity results are independent of security and license compliance.

## 4. Completion report

1. **Scope actually covered:** all four controlled Rust workspaces, all lockfile source categories (Registry, Git, Path, Vendor), using D-03/EC-01/EC-02 as baseline. Lock entries: 498 root, 133 flo-ui, 378 flo-editor, 271 plugins; 799 unique source packages after de-duplication. The root lock-only `floom-winit-ohos` path entry is explicitly reconciled against D-03's 72-package root metadata.
2. **Counts by source category and workspace:** see table in §1 and `coverage-matrix.md`. Lock dependencies: root `425 registry / 0 git / 60 non-vendor path / 13 vendor`; flo-ui `104 / 0 / 29 / 0`; flo-editor `337 / 0 / 29 / 12`; plugins `230 / 12 / 29 / 0`.
3. **Verified / Partially Verified / Not Verified / Mismatch counts:** package-level unique: `786 VERIFIED`, `13 PARTIALLY VERIFIED`, `0 NOT VERIFIED`, `0 MISMATCH` (total 799). Findings-level: `5 VERIFIED`, `2 PARTIALLY VERIFIED`, `1 NOT VERIFIED`, `1 MISMATCH` (total 9). See `findings.md`.
4. **Findings requiring Owner attention:** `EC03-F-05`, `EC03-F-06` (verified), `EC03-F-07` (exact clean VCS revision not verified), `EC03-F-08` (documentation mismatch), `EC03-F-09` (local delta/ignored lockfile). No maliciousness classification; no remediation performed.
5. **Checks blocked by missing evidence or unavailable references:** fresh `static.crates.io` archive retrieval was not repeated (local cache + official index evidence used); exact clean VCS revision for `tgui-winit-ohos 0.4.11` was not established (commit exists but tree differs and `.cargo_vcs_info.json` is dirty); vendor delta authorship/rationale and contents of ignored generated artifacts were not verified. See `raw/verification-procedure.md` for reproducible procedures.
6. **Exact evidence directory and file inventory:** `docs/architecture-2.0/gap-21-ec-03/` containing `README.md`, `registry-provenance.md`, `git-provenance.md`, `path-provenance.md`, `vendor-provenance.md`, `findings.md`, `coverage-matrix.md`, and `raw/` files: `repository-baseline.json`, `source-counts.json`, `registry-verification.tsv`, `registry-verification-summary.json`, `registry-index-results.json`, `git-verification.json`, `path-inventory.json`, `vendor-verification.json`, `verification-procedure.md`, `evidence-manifest.sha256`. The manifest lists SHA-256 hashes for all other EC-03 files.
7. **Lockfile hash comparison:** all four lockfile hashes at completion match the baseline in `raw/repository-baseline.json`; no `Cargo.toml`, `Cargo.lock`, Cargo configuration or source file was edited.
8. **Final repository state:** branch `main`, HEAD `4bec0234eecf9409fd9121a37de61336c275375e`; final working-tree status is recorded after cleanup in the completion message and consists only of the existing untracked D-03/D-04/EC-01/EC-02 evidence plus the new untracked `docs/architecture-2.0/gap-21-ec-03/` directory; no existing project files were modified. All temporary downloads, extracted trees and intermediate files under `/tmp/ec03*` were removed; no temporary artifacts remain in the repository.
9. **Explicit confirmation:** no remediation, dependency change, Cargo build/test/benchmark, native plugin build, PoC, script/CI change, commit, push, fetch/pull/merge/rebase or branch change was performed. Temporary upstream retrieval used only external temporary directories. EC-03 does not claim overall GAP-21 closure and does not authorize subsequent work.

**Conclusion:** `EC-03 COMPLETED / PARTIALLY VERIFIED`.
