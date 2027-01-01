# EC-05 — Duplicate Dependency Context Review

**Status:** `EC-05 COMPLETED / PARTIALLY VERIFIED`  
**GAP-21:** `OPEN` — Technical Coverage `NOT VERIFIED`; Remediation `NOT AUTHORIZED`.  
**Review type:** read-only, static context review of duplicate dependencies identified in D-03. No Cargo resolution/update, build, test, benchmark, install, network, dependency deduplication, source change, or historical evidence modification was performed.

## 1. Baseline and scope

Baseline was captured before creating this directory; see `raw/baseline.json`.

| Item | Recorded value |
|---|---|
| Repository | `/Users/humphrey/Project/Rust/floom/floom` |
| Branch / HEAD | `main` / `4bec0234eecf9409fd9121a37de61336c275375e` |
| Baseline time (UTC) | `2027-01-01T09:22:24Z` |
| Controlled workspaces | Root, `floom-ui`, `floom-editor`, `floom-plugins` |
| Root `Cargo.lock` SHA-256 | `5516705366e67feec6f71ec7e803822fa80fe3dd50d0f07a6ec182704825654d` |
| `floom-ui/Cargo.lock` SHA-256 | `4f7657087a29dc38ef0d60119cbcedd966abbad2c05eb5a68502f02fe7cafe26` |
| `floom-editor/Cargo.lock` SHA-256 | `edb0f50d21a6b6328b07350fc19584cf69f26fd5886edb65086af391d0ab0afd` |
| `floom-plugins/Cargo.lock` SHA-256 | `1730aa9fef1943b607e01afb78c7fe105b76cf4a5ce2cc525f8ec2a9baae57e5` |
| Pre-existing untracked evidence | `gap-21-d03`, `gap-21-d04`, `gap-21-ec-01`, `gap-21-ec-02`, `gap-21-ec-03`, `gap-21-ec-04` (read-only, not modified) |
| EC-05 directory at baseline | absent (`ec05_directory_exists_at_baseline: false`) |

Scope follows D-01/D-03: the four controlled workspaces and the duplicate package records already present in their four lockfiles and D-03 metadata/resolve evidence. Historical EC-01–EC-04 evidence is used only as read-only cross-reference. No dependency was added, removed, upgraded, downgraded, deduplicated, or re-resolved.

## 2. Deliverables

- `duplicate-package-inventory.md` — definitions, reconciliation with D-03, and a traceable group-level inventory for all duplicate package names.
- `target-context-analysis.md` — target/cfg-conditioned duplicate items, conditions observed, and the limits of static target evidence.
- `feature-context-analysis.md` — resolved/default-resolution feature differences, declared-feature differences, and all-features/target gaps.
- `dependency-path-analysis.md` — per-item shortest paths, path contexts, build/proc-macro/dev context, direct workspace-member edges, and the `dpi` source divergence.
- `findings.md` — six consolidated EC-05 findings with D-02 fields and D-03 DUP mapping.
- `coverage-matrix.md` — workspace × check coverage, D-03 DUP evidence status mapping, and remaining gaps.
- `raw/` — baseline, duplicate-package inventory, target/feature context, dependency paths, verification procedure, and SHA-256 manifest.

## 3. Key results

### 3.1 Duplicate inventory

| Workspace | Metadata pkgs | Members | Dup name groups | Dup records | Multi-version groups | Diff-source groups | Target-cond. items | Build incoming-edge items | Proc-macro items | Build-script items |
|---|---|---|---|---|---|---|---|---|---|---|
| Root | 497 | 51 | 36 | 74 | 35 | 1 | 25 | 1 | 6 | 18 |
| floom-ui | 133 | 9 | 5 | 10 | 5 | 0 | 0 | 0 | 0 | 0 |
| floom-editor | 378 | 4 | 27 | 60 | 26 | 1 | 11 | 1 | 6 | 4 |
| floom-plugins | 271 | 22 | 8 | 16 | 8 | 0 | 4 | 0 | 2 | 5 |

Totals across the four workspaces: **76 duplicate-name group occurrences**, **160 duplicate package records**, **40 unique duplicate names**. Root has 36 groups (D-03 listed 35 multi-version names); `floom-editor` has 27 (D-03 listed 26); `floom-ui` has 5; `floom-plugins` has 8. The count differences are accounted for by `dpi@0.1.2`: Root and `floom-editor` each have the same name and version from **two sources** (`path` vendor and `registry`), while D-03's `--duplicates` tables counted multi-version names only. All four lockfiles reproduce the metadata duplicate key sets (`lock_duplicate_keys_equal_metadata: true`); Root has one lock-only non-duplicate package `floom-winit-ohos@0.4.11`.

### 3.2 Target and feature context

| Workspace | Target-conditioned groups | Target-conditioned items | Groups with differing resolved feature sets |
|---|---|---|---|
| Root | 17 | 25 | 16 |
| floom-ui | 0 | 0 | 2 |
| floom-editor | 9 | 11 | 17 |
| floom-plugins | 3 | 4 | 5 |

- **40 duplicate items** are target-conditioned by at least one target expression observed on an incoming metadata edge: Root 25, `floom-editor` 11, `floom-plugins` 4, `floom-ui` 0. Conditions include Apple/macOS/iOS, Android, Redox, Windows/Windows targets, and UEFI/`r-efi`; exact expressions are in `target-context-analysis.md` and raw JSON.
- **Feature evidence is partial:** D-03 provides one default metadata resolution per workspace. Resolved feature sets differ for 40 group occurrences across the four workspaces (Root 16, UI 2, Editor 17, Plugins 5). There is **no all-features or per-target feature resolution** in the existing evidence; absence of a feature in the recorded resolution is not proof it is unavailable or unused.

### 3.3 Path, build, proc-macro, and source context

- All 160 duplicate records are reachable from a workspace member, all have at least one declared version requirement, and no duplicate record has zero incoming parents. Shortest-path lengths range from 1 to 8 edges; full per-item paths are in `dependency-path-analysis.md` and `raw/dependency-paths.json`.
- Direct workspace-member incoming edges exist for 8 Root items, 0 UI items, 1 Editor item, and 1 Plugins item. Build-edge incoming items are `thiserror@2.0.18` (Root, via `vello_shaders@0.7.0`) and `thiserror@2.0.21` (Editor, via the same parent). Build-script and proc-macro duplicate items are cross-referenced to EC-04 in `coverage-matrix.md`.
- Cross-workspace: **40 names** appear in the duplicate-name union; **39** occur in more than one workspace, **38** have version differences across workspaces, and **1** (`dpi`) has a source-category difference. There are **64 shared `(name, version, source)` identities**, of which **7** have differing resolved feature sets. Occurrences for this cross-workspace view include packages whose name is duplicated in another workspace even when it is not duplicated in that workspace (see `all_occurrences_warning` in raw JSON).
- `dpi@0.1.2`: Root and Editor each resolve both a `path` copy (`crates/vendor/floem-winit/dpi`) and a `registry` copy; Plugins resolves `dpi` from a pinned Git `winit` revision (`133268de675a4fda70816d78a7a1435eb972fea1`). The three source identities were not compared for content, API, or behavior.

## 4. Evidence status and limits

- **Static and bounded:** duplicate name/version/source identity, declared target expressions, default metadata resolved features, shortest paths, path kinds, constraints, and cross-references are recorded with traceable IDs. No Cargo resolution, build, test, install, or network action was executed for EC-05.
- **Partial:** target activation, all-features/per-target feature activation, actual build inclusion, and runtime behavior remain unverified. No target was built; host/all-target `cargo tree` files from D-03 are supporting context, not execution evidence. `floom-ui` has no target-conditioned duplicate item in metadata, but that does not prove anything about its runtime features or dependencies.
- **Unverified:** whether any duplicate has security or license impact; whether the multiple versions or sources are compatible; whether build scripts/proc-macros execute; and whether any version can be unified without product impact. EC-01 advisory scan coverage is incomplete (yanked scan and non-registry gaps) and all EC-02 license compliance checks remain `NOT VERIFIED`; EC-03/EC-04 evidence is cited only as cross-reference.
- No historical finding was rewritten. No risk acceptance, waiver, remediation, or downgrade is implied.

## 5. Completion and cleanup

All temporary analysis scripts and outputs were kept outside the repository under `/tmp/ec05/`; formal evidence was copied into `raw/`, the manifest was generated, and `/tmp/ec05/` was removed. The repository contains only the new `docs/architecture-2.0/gap-21-ec-05/` directory above the pre-existing untracked historical evidence. Lockfile SHA-256 values were rechecked after the work and remained unchanged. No commit or push was made. EC-05 stops for Owner Review.
