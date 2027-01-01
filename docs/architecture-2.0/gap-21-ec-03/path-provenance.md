# EC-03C — Path Dependency Provenance and Integrity

**Finding:** `EC03-F-03` — `VERIFIED` for tracked non-vendor path dependencies.  
**Scope:** all Path-source packages in the four controlled lockfiles (`source` absent), including vendor path packages for completeness; vendor upstream comparison is in `vendor-provenance.md`.

## Inventory

| Workspace | Path lock packages | Non-vendor | Vendor path |
|---|---:|---:|---:|
| root | 73 | 60 | 13 |
| flo-ui | 29 | 29 | 0 |
| flo-editor | 41 | 29 | 12 |
| plugins | 29 | 29 | 0 |
| **Unique path packages** | **99** | **86** | **13** |

Root metadata from D-03 lists 72 path packages; the root `Cargo.lock` has 73. The difference is the root path package `floom-winit-ohos 0.4.11` at `crates/vendor/floom-winit-ohos/Cargo.toml`, declared in the root manifest but not a workspace member. D-03 raw metadata was not modified; EC-03 records this reconciliation explicitly. Unique counts of 86 non-vendor and 13 vendor path packages reflect de-duplication across workspaces.

## Procedure

1. Collected path-source packages from the D-03 metadata outputs for root, flo-ui, flo-editor and plugins, converting manifest paths to repository-relative paths.
2. Added the lock-only `floom-winit-ohos` root path package from the root lock and manifest so the lockfile scope is complete.
3. For every package, checked that the manifest exists inside the repository and is tracked with `git ls-files --error-unmatch`.
4. Ran `git status --porcelain --untracked-files=all -- <package-directory>` for each package directory at baseline HEAD.
5. Ran `git status --ignored --short --untracked-files=normal -- <package-directory>` to identify ignored/generated artifacts, and recorded them separately from tracked source.
6. Did not modify, normalize, clean or delete any path source or generated artifact.

## Results

| Check | Result |
|---|---:|
| Unique path packages | 99 |
| Non-vendor / vendor | 86 / 13 |
| Manifest exists inside repository | 99 / 99 |
| Manifest tracked by Git | 99 / 99 |
| External path packages | 0 |
| Missing path packages | 0 |
| Path packages with nonempty tracked/working-tree `git status` | 0 |
| Path directories with ignored generated artifacts | 5 |
| Ignored generated artifact entries recorded | 18 |

Every non-vendor path package (86 unique) resolves to a tracked local path in this repository at baseline HEAD `4bec0234eecf9409fd9121a37de61336c275375e`, with no local working-tree changes. No path source was untracked, missing or external to the repository. All `99` path package manifests, including the 13 vendor manifests, are tracked and clean.

### Ignored/generated artifacts under path directories

These entries are ignored by Git and were identified but not treated as tracked source provenance:

| Path package directory | Ignored entries |
|---|---|
| `crates/app/floom-cli` | `fixtures/` |
| `crates/ecosystem/plugins/floom-plugin-file-dialog` | `example/Cargo.lock`, `example/target/` |
| `crates/frontend/floom-dsl` | `tests/fixtures/` |
| `crates/vendor/floom-winit-ohos` | `Cargo.lock`, `target/` |
| `examples/floom-ohos` | 12 entries under `ohos-demo/`: `.hvigor/`, `entry/.cxx/`, `entry/build/`, `entry/libs/`, `entry/src/main/cpp/libs/`, `floom-signed.hap`, `floom_screen.jpeg`, `floom_screen2.jpeg`, `floom_screen3.jpeg`, `floom_screen4.jpeg`, `node_modules/`, `signing/` |

The complete per-package ignored list and workspace memberships are in `raw/path-inventory.json`. The ignored `crates/vendor/floom-winit-ohos/Cargo.lock` is also called out in `EC03-F-09`; the vendor source comparison is in `vendor-provenance.md`.

## Assessment

- **Declared source:** local path in this repository (manifest paths above).
- **Observed source:** all manifests exist, are tracked, are inside the repository, and have clean status at the baseline HEAD; owning repository is this Git repository, commit `4bec0234eecf9409fd9121a37de61336c275375e`.
- **Status:** `VERIFIED` for path existence, tracking, owning repository/commit and absence of working-tree modifications for tracked non-vendor path packages.
- **Generated/untracked distinction:** 18 ignored/generated entries were identified in five directories. They are out of tracked source provenance; their content was not verified in EC-03. No untracked non-ignored path source files were found.
- **Evidence references:** `raw/path-inventory.json`, `raw/source-counts.json`, `raw/repository-baseline.json`.

## Findings

- `EC03-F-03` (`VERIFIED`): non-vendor path dependencies are tracked and clean in this repository at the recorded HEAD.
- Vendor path packages: see `EC03-F-04` through `EC03-F-09` and `vendor-provenance.md`; they are source-tracked but local-delta/VCS documentation is partially verified or mismatched.
- `EC03-F-09` notes the ignored/untracked `crates/vendor/floom-winit-ohos/Cargo.lock` and `target/` in the vendor path package.

## Limitations

- Path provenance is tied to the local repository and baseline HEAD; it does not establish that local source is trustworthy, review-complete or free of malicious code.
- Ignored artifacts (targets, build outputs, fixtures, screenshots, generated `Cargo.lock`) were identified but not content-verified and are not part of the tracked source identity assessment.
- Vendor path packages resolve to this repository's path entries but carry upstream-derived content; they are assessed separately in `vendor-provenance.md` and are not considered `VERIFIED` on the basis of being tracked alone.

**Recommended next governance step (not authorization for remediation):** keep the path inventory and ignored-artifact list in release evidence; if ignored generated files need provenance assurance, establish a separate Owner-authorized policy/check rather than normalizing sources here.
