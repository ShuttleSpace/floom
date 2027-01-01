# EC-03B — Git Dependency Provenance and Integrity

**Finding:** `EC03-F-02` — `VERIFIED`.  
**Scope:** all Git-source packages in the four controlled lockfiles.

## Inventory and declarations

Only the plugins workspace lockfile has Git-source packages: **12 unique packages** (`dpi` 0.1.2 and 11 `floem-winit*` packages at 25.10.0), all with locked source:

```
git+https://github.com/lapce/winit?rev=133268de675a4fda70816d78a7a1435eb972fea1#133268de675a4fda70816d78a7a1435eb972fea1
```

The packages are: `dpi`, `floem-winit`, `floem-winit-android`, `floem-winit-appkit`, `floem-winit-common`, `floem-winit-core`, `floem-winit-orbital`, `floem-winit-uikit`, `floem-winit-wayland`, `floem-winit-web`, `floem-winit-win32`, `floem-winit-x11`.

Related declaration context (not double-counted; path resolutions are covered in EC-03C/EC-03D):

- Root `Cargo.toml` declares `winit` from `https://github.com/lapce/winit` at revision `133268de675a4fda70816d78a7a1435eb972fea1`; root `[patch."https://github.com/lapce/winit"]` redirects `floem-winit`, `floem-winit-core` and `dpi` to `crates/vendor/floem-winit/*`, so root's lock records those as path packages.
- flo-ui and flo-editor use the same patch mapping to `../../vendor/floem-winit/*`; their locks contain path packages, not Git packages.
- The frozen local path crate `crates/vendor/floom-winit-ohos/Cargo.toml` declares `floem-winit-core` and `dpi` from the same `lapce/winit` Git revision; its package is a path package in the root lock and is discussed in EC-03D. Its local ignored `Cargo.lock` is not part of tracked provenance.
- No Git dependency uses a mutable branch or tag in the locked source; the lock pins the 40-character commit revision.

## Verification procedure

1. Parsed all four lockfiles and grouped Git packages by `(name, version, source)`.
2. Parsed the exact revision from the lock source and checked the GitHub API commit endpoint:
   `https://api.github.com/repos/lapce/winit/commits/133268de675a4fda70816d78a7a1435eb972fea1`.
3. Located the local Cargo Git checkout (`~/.cargo/git/checkouts/winit-8836e04ddbb588c2/133268d`), ran `git rev-parse HEAD` and `git rev-parse HEAD^{tree}`, and compared both with the GitHub API commit and tree.
4. Verified each of the 12 package manifests exists inside the checkout and recorded the repository's working-tree status.
5. Did not fetch, pull, reset, checkout or modify the checkout. No newer revision was substituted.

## Results

| Check | Result |
|---|---:|
| Unique Git packages in lockfiles | 12 |
| Workspace occurrences | plugins 12; root/UI/editor 0 |
| Locked revision | `133268de675a4fda70816d78a7a1435eb972fea1` |
| Upstream repository | `https://github.com/lapce/winit` |
| GitHub API commit exists | yes |
| Upstream commit tree | `a15beaea5911712d5e2bab1d9473ad84585ebc1d` |
| Local checkout HEAD matches locked revision | 12 / 12 (same checkout) |
| Local checkout tree matches upstream commit tree | yes |
| Local checkout status | clean except untracked Cargo marker `.cargo-ok` |
| Package manifests present in checkout | 12 / 12 |
| Branch/tag or revision substitution | none |

Commit metadata observed from the GitHub API: commit date `2025-10-09T10:51:23Z`; parents `262a8c661e4e1e782410a5903564e0a66c3c095e` and `10f21090ced99d45370607148167ec88622fe2d0`; tree `a15beaea5911712d5e2bab1d9473ad84585ebc1d`.

Per-package rows (including local manifest path and match result) are in `raw/git-verification.json`.

## Limitations

- Upstream commit existence/metadata was checked through the GitHub REST API; API responses were not stored as full raw payloads, but the compared commit/tree identifiers and URLs are recorded.
- The local Cargo checkout is an existing cache checkout; the review did not create a second independent clone. Its HEAD and tree hash match the upstream commit tree and all 12 package manifests were located.
- This verifies source identity and tree integrity, not security, license compliance, build reproducibility or absence of malicious code.

**Recommended next governance step (not authorization for remediation):** retain the exact revision/tree comparison in future release evidence; if stronger supply-chain assurance is required, an Owner-authorized follow-up may perform an independent fresh clone and verify the same commit/tree.
