# EC-03 — Reproducible Verification Procedure

This file records the read-only procedures used; no temporary script or downloaded cache is retained in the repository. Commands were run from the repository root with no Cargo build, lockfile update or Git write operation.

## 1. Baseline and lock hashes

- Record `git rev-parse --abbrev-ref HEAD`, `git rev-parse HEAD`, `git status --short`.
- Hash the four lockfiles with SHA-256:
  - `Cargo.lock`
  - `crates/ecosystem/floom-ui/Cargo.lock`
  - `crates/ecosystem/floom-editor/Cargo.lock`
  - `crates/ecosystem/plugins/Cargo.lock`
- Record the hashes in `raw/repository-baseline.json`; do not alter lockfiles or existing untracked D-03/D-04/EC-01/EC-02 evidence.

## 2. Registry reconciliation

- Parse each lockfile as TOML; select `[[package]]` entries with `source` starting `registry+`.
- De-duplicate by `(name, version, checksum)` and record workspace memberships.
- For each unique package, locate `<name>-<version>.crate` under `~/.cargo/registry/cache/` (observed mirror cache `rsproxy.cn-e3de039b2554c837`), compute SHA-256, compare to the lock `checksum`.
- For each unique crate name (442), fetch `https://index.crates.io/<prefix>/<name>` (sparse-index path: 1-char `1/<name>`, 2-char `2/<name>`, 3-char `3/<first>/<name>`, longer `<first2>/<next2>/<name>`) and compare each locked version's checksum with the index entry. Record URL, HTTP status, version count, bad/missing versions; do not retain full raw response bodies beyond the recorded summary.
- Output: `registry-verification.tsv` (688 unique-package rows), `registry-verification-summary.json`, `registry-index-results.json`.

## 3. Git reconciliation

- Parse lock `source` strings matching `git+...rev=<sha>#<sha>`.
- Query `https://api.github.com/repos/<owner>/<repo>/commits/<sha>` for the exact revision; record commit tree, date and parents.
- Locate the local Cargo checkout under `~/.cargo/git/checkouts/<repo-hash>/<short-rev>` and run `git rev-parse HEAD`, `git rev-parse HEAD^{tree}`, `git status --short`; compare HEAD/tree with the upstream commit/tree.
- Locate each locked package's `Cargo.toml` inside the checkout (parse `[package].name`); do not fetch, reset, checkout or modify the checkout.
- Output: `git-verification.json`.

## 4. Path provenance

- Collect path-source packages from D-03 metadata outputs (root, flo-ui, flo-editor, plugins) and add the root-lock-only `floom-winit-ohos` package so the lockfile union is covered.
- For each manifest path: verify existence inside repository; `git ls-files --error-unmatch <manifest>`; `git status --porcelain --untracked-files=all -- <dir>`; `git status --ignored --short --untracked-files=normal -- <dir>`.
- Record package/version, manifest path, directory, workspaces, vendor flag, tracking, status and ignored entries.
- Output: `path-inventory.json`, `source-counts.json`.

## 5. Vendor comparison

### `crates/vendor/floem-winit`

- Upstream reference: `lapce/winit` commit `133268de675a4fda70816d78a7a1435eb972fea1`; verify via GitHub API; fetch the pinned commit tarball into an external temp directory and hash it.
- Walk the upstream extracted tree and local vendor tree; record every regular file's SHA-256 and every symlink's target (skip `.git` metadata; include tracked `.cargo-ok` marker).
- Compare sets: local-only, upstream-only, common modified. Classify modified candidates as formatting-only if removing whitespace/commas makes local and upstream content equal; inspect remaining differences individually and record per-file hashes.
- Output: `vendor-verification.json` (`floem_winit`).

### `crates/vendor/floom-winit-ohos`

- Upstream exact artifact: published crate `https://static.crates.io/crates/tgui-winit-ohos/tgui-winit-ohos-0.4.11.crate`; fetch into external temp directory, hash archive, compare with official crates.io index checksum.
- Read published crate `.cargo_vcs_info.json` (commit + dirty flag); query GitHub API for that commit; fetch GitHub commit tarball into external temp and compare file hashes with published crate and local tracked files (`git ls-files` local package).
- Record local-only, upstream-only, modified tracked files, ignored local artifacts (`git status --ignored`) and crate-vs-Git differences.
- Output: `vendor-verification.json` (`floom_winit_ohos`).

## 6. Cleanup and final checks

- Remove external temp downloads, extracted trees, intermediate scripts and caches created for EC-03 (`/tmp/ec03*` in this review).
- Recompute the four lockfile SHA-256 values and compare to `raw/repository-baseline.json`.
- Run `git status --short` and confirm only existing untracked evidence and the new EC-03 directory are present; confirm no tracked project files changed.
- Generate `raw/evidence-manifest.sha256` over EC-03 files (excluding the manifest itself) after all documentation is final.
