# EC-03 Coverage Matrix

## Workspaces × source categories

Counts are lockfile package entries in each controlled workspace. Vendor entries are also path entries in root/editor locks; they are shown under Vendor to avoid double-counting in the total. Unique totals are de-duplicated across workspaces.

| Workspace | Registry | Git | Path (non-vendor) | Vendor (path) | Total lock entries |
|---|---:|---:|---:|---:|---:|
| root | 425 | 0 | 60 | 13 | 498 |
| flo-ui | 104 | 0 | 29 | 0 | 133 |
| flo-editor | 337 | 0 | 29 | 12 | 378 |
| plugins | 230 | 12 | 29 | 0 | 271 |
| **Unique across workspaces** | **688** | **12** | **86** | **13** | **799 unique / 1,280 entries** |

D-03 root metadata path count is 72; the root lock has 73 due to `floom-winit-ohos 0.4.11` at `crates/vendor/floom-winit-ohos/Cargo.toml`, included as a root Vendor/Path package. No historical D-03 evidence was changed.

## Category coverage and status

| Source category | Unique packages | Coverage | Package-level status | Findings |
|---|---:|---|---|---|
| Registry | 688 | all four locks; all 688 cache archives SHA-256 matched lock checksum; 442 crate names / 688 versions matched official crates.io index | `VERIFIED` | `EC03-F-01` |
| Git | 12 | all plugins lock packages; exact revision `133268de...` exists upstream; local Cargo checkout HEAD/tree match; all 12 manifests present | `VERIFIED` | `EC03-F-02` |
| Path (non-vendor) | 86 | all four workspaces; 86/86 manifests exist, tracked, inside repo, clean at baseline HEAD | `VERIFIED` | `EC03-F-03` |
| Vendor | 13 | 12 `floem-winit` packages compared with upstream commit/tarball; 1 `floom-winit-ohos` package compared with published crate and GitHub VCS | `PARTIALLY VERIFIED` | `EC03-F-04`–`EC03-F-09` |

## Workspace coverage detail

| Workspace | Registry | Git | Path (non-vendor) | Vendor |
|---|---|---|---|---|
| root | 425/425 checksum + index `VERIFIED` | N/A (no Git lock entries; vendor patch resolves `winit` to path) | 60/60 `VERIFIED` | 13/13 `PARTIALLY VERIFIED` (upstream crate/commit base verified; local delta/VCS checks partial) |
| flo-ui | 104/104 `VERIFIED` | N/A (no Git lock entries; patch resolves to path) | 29/29 `VERIFIED` | N/A (no vendor path entries) |
| flo-editor | 337/337 `VERIFIED` | N/A (no Git lock entries; patch resolves to path) | 29/29 `VERIFIED` | 12/12 `PARTIALLY VERIFIED` (`floem-winit` base verified; delta docs incomplete) |
| plugins | 230/230 `VERIFIED` | 12/12 `VERIFIED` | 29/29 `VERIFIED` | N/A (no vendor path entries) |

## Finding-level status counts

| Status | Count | Findings |
|---|---:|---|
| `VERIFIED` | 5 | `EC03-F-01`, `EC03-F-02`, `EC03-F-03`, `EC03-F-04`, `EC03-F-06` |
| `PARTIALLY VERIFIED` | 2 | `EC03-F-05`, `EC03-F-09` |
| `NOT VERIFIED` | 1 | `EC03-F-07` |
| `MISMATCH` | 1 | `EC03-F-08` |
| **Total findings** | **9** | |

## Package-level status counts (unique packages)

| Status | Count | Packages |
|---|---:|---|
| `VERIFIED` | 786 | 688 Registry + 12 Git + 86 non-vendor Path |
| `PARTIALLY VERIFIED` | 13 | 12 `floem-winit` + 1 `floom-winit-ohos` Vendor packages |
| `NOT VERIFIED` | 0 | — |
| `MISMATCH` | 0 | — (specific vendor documentation mismatch is findings-level `EC03-F-08`) |
| **Total unique packages** | **799** | |

## Coverage gaps and evidence boundaries

- Registry: no fresh `static.crates.io` archive download was performed; existing local Cargo cache archives were checked against lock checksums and the official sparse index.
- Git: exact commit/tree checked through GitHub API and local Cargo checkout; no independent second clone.
- Vendor: exact clean upstream VCS revision for `tgui-winit-ohos 0.4.11` not verified; local delta rationale/authorship incomplete; ignored/generated artifacts and local ignored `Cargo.lock` not content-verified.
- Path: tracked source clean; 18 ignored/generated entries across 5 directories are outside tracked source provenance.
- No security, vulnerability, license compliance or maliciousness assessment is made by EC-03; EC-01/EC-02 remain separate evidence.
