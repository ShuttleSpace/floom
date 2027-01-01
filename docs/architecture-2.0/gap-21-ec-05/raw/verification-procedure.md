# EC-05 — Verification Procedure

This file records the read-only procedure used for EC-05. All temporary scripts and intermediate outputs lived outside the repository under `/tmp/ec05/`; formal JSON evidence was copied into `raw/`. No Cargo command, dependency resolution, download, install, build, test, benchmark, PoC, source change, manifest change, lockfile change, Cargo configuration change, or historical evidence modification was performed. The EC-05 directory was absent at baseline; `/tmp/ec05/baseline.json` records the pre-EC-05 state.

## 1. Baseline

- Record branch, HEAD, `git status --porcelain --untracked-files=all`, lockfile paths and SHA-256 values, and the pre-existing untracked evidence directories before creating EC-05; output is `raw/baseline.json`.
- Baseline values: branch `main`, HEAD `4bec0234eecf9409fd9121a37de61336c275375e`, recorded `2027-01-01T09:22:24Z`, repository `/Users/humphrey/Project/Rust/floom/floom`.
- Lockfile SHA-256 baseline:
  - Root `Cargo.lock`: `5516705366e67feec6f71ec7e803822fa80fe3dd50d0f07a6ec182704825654d`
  - `crates/ecosystem/floom-ui/Cargo.lock`: `4f7657087a29dc38ef0d60119cbcedd966abbad2c05eb5a68502f02fe7cafe26`
  - `crates/ecosystem/floom-editor/Cargo.lock`: `edb0f50d21a6b6328b07350fc19584cf69f26fd5886edb65086af391d0ab0afd`
  - `crates/ecosystem/plugins/Cargo.lock`: `1730aa9fef1943b607e01afb78c7fe105b76cf4a5ce2cc525f8ec2a9baae57e5`
- Pre-existing untracked directories observed: `gap-21-d03`, `gap-21-d04`, `gap-21-ec-01`, `gap-21-ec-02`, `gap-21-ec-03`, `gap-21-ec-04`.

## 2. Inputs and read-only parsing

- D-03 metadata outputs: `docs/architecture-2.0/gap-21-d03/raw/{root,ui,editor,plugins}-metadata.out`, plus `analysis-summary.json` and `raw/{root,ui,editor,plugins}-tree-duplicates*.out` for supporting context.
- Four locked `Cargo.lock` files listed above.
- EC-02 package evidence: `docs/architecture-2.0/gap-21-ec-02/raw/analysis/ec02-packages.json` (cross-reference only).
- EC-04 inventories: `docs/architecture-2.0/gap-21-ec-04/raw/build-script-inventory.json` and related records (cross-reference only).
- A standalone Python parser under `/tmp/ec05/analyze.py` read only those files and normalized existing metadata `packages`, `resolve.nodes`, and `dependencies` entries. It did not invoke Cargo or any network/install/build tool. It emitted:
  - `raw/duplicate-package-inventory.json`
  - `raw/target-feature-context.json`
  - `raw/dependency-paths.json`
- Analyzer operations: group by workspace and package name; distinguish versions and source identities; read default-resolve features and manifest feature tables; collect incoming edge target expressions and kinds (`normal`/`build`/`dev`); compute shortest paths from workspace members by BFS; collect declared constraints and direct workspace-member edges; compare group/workspace identities; join existing EC-01/EC-02/EC-03/EC-04 metadata by `(name, version, source)` where present. No Cargo resolver or feature resolver was run.

## 3. Result verification

- Reconciliation checked metadata duplicate key sets against each workspace's `Cargo.lock`; Root's one lock-only non-duplicate package (`floom-winit-ohos@0.4.11`) was recorded. All four `lock_duplicate_keys_equal_metadata` results are true.
- Re-ran the analyzer after correcting the EC-01 cross-reference status text to match EC-01 continuation 01 (`PARTIALLY VERIFIED`; no new EC-01 execution was performed); output JSONs in `raw/` are the regenerated files.
- Verified all 160 duplicate items have a resolve node, incoming parent(s), declared constraints, and a reachable shortest path.
- Verified group/item counts and cross-workspace counts from the generated JSON; generated `raw/evidence-manifest.sha256` over all EC-05 files except the manifest itself.
- Rechecked lockfile SHA-256 values after all documentation work; all equal the baseline values above. Rechecked working tree: only pre-existing untracked evidence directories plus the new `gap-21-ec-05` directory are untracked; no tracked file changed.

## 4. Limits recorded with the evidence

No target build, target-specific feature resolution, all-features resolution, dependency execution, native SDK build, PoC, vulnerability scan, or license compliance determination was performed. Target expressions and default-resolved features are static metadata facts, not execution facts. Historical D-03 DUP findings and EC-01–EC-04 evidence remain unmodified. No commit, push, fetch, pull, merge, or rebase was run.

## 5. Cleanup

After copying formal JSON files and generating documentation and `raw/evidence-manifest.sha256`, remove `/tmp/ec05/` (temporary analyzer, summaries, logs, and intermediate outputs). No temporary artifacts remain in the repository; only formal EC-05 evidence is retained.
