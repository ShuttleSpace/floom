# EC-04 — Build-script Inventory

## 1. Method and inputs

- Input metadata: existing D-03 `raw/root-metadata.out`, `raw/ui-metadata.out`, `raw/editor-metadata.out`, and `raw/plugins-metadata.out` (read-only), produced by `cargo metadata --locked`.
- Lockfiles at EC-04 baseline match the D-03 hashes recorded in `raw/baseline.json`; no lockfile changed.
- For each locked package in each workspace graph, the inventory records package target kinds (`custom-build`, `proc-macro`), source kind, manifest path, `build.rs` path where present, byte length, line count, and SHA-256; duplicates across workspaces are de-duplicated by `(name, version, source)`.
- The full per-package inventory is in `raw/build-script-inventory.json`; this file is the human-readable summary.

## 2. Workspace counts

| Workspace | Metadata packages | Workspace members | Workspace-member build scripts | All build-script packages (workspace + external) | Proc-macro packages |
|---|---:|---:|---:|---:|---:|
| Root | 497 | 51 | 0 | 77 | 32 |
| `floom-ui` | 133 | 9 | 0 | 20 | 5 |
| `floom-editor` | 378 | 4 | 0 | 58 | 23 |
| `floom-plugins` | 271 | 22 | 22 | 62 | 18 |
| **Unique across workspaces** | — | — | **22** | **142 packages / 94 names** | **52 packages / 35 names** |

Notes:
- Counts per workspace include package occurrences; the unique total de-duplicates by `(name, version, source)`. Workspace-member build scripts are exactly the 22 plugins in `floom-plugins`; Root, `floom-ui`, and `floom-editor` have no workspace-member build script.
- Five packages occur in both the build-script and proc-macro sets: `jni-macros` 0.22.4 and 0.22.5, `paste` 1.0.15, `rustversion` 1.0.22 and 1.0.23.
- All 52 proc-macro packages come from Registry sources. Build-script source kinds among the 142 unique packages: 118 Registry, 22 Path (the plugin workspace members), 1 Git (`floem-winit` in the plugins graph), 1 Vendor (`floem-winit` in the Root/editor graphs).

## 3. `floom-plugins` workspace build scripts (22/22 members)

Each of the following workspace members has a `build.rs` target:

`floom-plugin-background-work`, `floom-plugin-battery`, `floom-plugin-camera`, `floom-plugin-connectivity`, `floom-plugin-device-info`, `floom-plugin-file-dialog`, `floom-plugin-local-auth`, `floom-plugin-location`, `floom-plugin-mdns`, `floom-plugin-network-info`, `floom-plugin-notifications`, `floom-plugin-open-url`, `floom-plugin-package-info`, `floom-plugin-paths`, `floom-plugin-prefs`, `floom-plugin-secure-storage`, `floom-plugin-sensors`, `floom-plugin-share`, `floom-plugin-tray`, `floom-plugin-vibration`, `floom-plugin-wakelock`, and `floom-plugin-webview`.

The plugin workspace also resolves 40 external build-script packages (62 total package occurrences in that workspace). The 22 workspace-member scripts are domain-local Path packages; the other 120 build-script packages across all four workspaces are external.

## 4. What this inventory proves and does not prove

**Supported facts:**
- The build-script package set, names, versions, sources, workspace membership, and `build.rs` presence/hash/size/line count are recorded from the D-03 locked graphs.
- Every recorded `build.rs` exists. Source-level classes and flags in `raw/build-script-inventory.json` are scan outputs, not execution results.
- Only `floom-plugins` has workspace-member build scripts; the other three workspaces introduce build-script packages only through external dependencies.

**Not established:**
- Existence of a build script does not establish malicious behavior, a vulnerability, or a risk level.
- The inventory does not establish which target-conditional code paths execute on any platform.
- The proc-macro count is metadata membership, not an invocation trace or semantic review.
- No claim is made about build scripts outside the four locked graphs.

## 5. Raw evidence references

- `raw/baseline.json`
- `raw/build-script-inventory.json`
- D-03 read-only metadata inputs: `docs/architecture-2.0/gap-21-d03/raw/{root,ui,editor,plugins}-metadata.out`
