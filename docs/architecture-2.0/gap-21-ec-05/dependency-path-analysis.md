# EC-05 — Dependency Path Analysis

## 1. Method

The analyzer traversed the D-03 `cargo metadata --locked` resolve graph from workspace members and recorded, for every duplicate package record, one deterministic shortest path (BFS), all path contexts reachable to it, incoming parent/edge records, declared version constraints, and direct workspace-member edges. No Cargo resolver was run. Paths are static graph evidence, not proof that a package is built or executed.

Path contexts are labels inferred from the edges along some path: `normal`, `build`, `dev`, or `proc_macro`, combined with `+` when a path includes multiple kinds. A package can have several contexts. `Build incoming-edge` counts only direct incoming edges with `kind = build`; `build path-context` means a path contains a build edge. This distinction matters: `thiserror` is the only package with a direct build incoming edge, while more packages are reachable through build paths.

## 2. Path summary

| Workspace | Items | Multi-parent items | Single-parent items | Shortest path min | Shortest path max | Build path-context items | Proc-macro path-context items | Dev path-context items |
|---|---|---|---|---|---|---|---|---|
| Root | 74 | 29 | 45 | 1 | 7 | 8 | 5 | 43 |
| floom-ui | 10 | 3 | 7 | 2 | 5 | 0 | 2 | 10 |
| floom-editor | 60 | 29 | 31 | 1 | 8 | 11 | 3 | 26 |
| floom-plugins | 16 | 7 | 9 | 1 | 6 | 3 | 2 | 0 |

| Workspace | Path-context item counts (overlapping allowed) |
|---|---|
| Root | build: 7; build+dev: 7; build+dev+proc_macro_dependency: 1; build+proc_macro_dependency: 1; dev: 41; dev+proc_macro_dependency: 2; normal_only: 71; proc_macro_dependency: 5 |
| floom-ui | dev: 8; dev+proc_macro_dependency: 2; normal_only: 6; proc_macro_dependency: 2 |
| floom-editor | build: 9; build+proc_macro_dependency: 2; dev: 24; dev+proc_macro_dependency: 2; normal_only: 58; proc_macro_dependency: 3 |
| floom-plugins | build: 3; normal_only: 15; proc_macro_dependency: 2 |

All 160 items are reachable from a workspace member, have at least one incoming parent, and have at least one declared version requirement; no missing-path or unreachable record was found. Shortest paths are representative only: complete incoming edges and constraints are in `raw/duplicate-package-inventory.json`, and full path records are in `raw/dependency-paths.json`.

## 3. Build, proc-macro, and direct workspace-member edges

### Build incoming edges / build path contexts

| Workspace | Item ID | Package@version | Build incoming edge count | Build path contexts | Has build script | Is proc-macro |
|---|---|---|---|---|---|---|
| Root | EC05-ROOT-P02 | bitflags@2.11.0 | 0 | build; build+dev | False | False |
| Root | EC05-ROOT-P08 | foldhash@0.2.0 | 0 | build; build+dev | False | False |
| Root | EC05-ROOT-P13 | hashbrown@0.16.1 | 0 | build; build+dev | False | False |
| Root | EC05-ROOT-P32 | rustc-hash@1.1.0 | 0 | build; build+dev | False | False |
| Root | EC05-ROOT-P38 | syn@2.0.117 | 0 | build+dev+proc_macro_dependency; build+proc_macro_dependency | False | False |
| Root | EC05-ROOT-P41 | thiserror@2.0.18 | 1 | build; build+dev | True | False |
| Root | EC05-ROOT-P43 | thiserror-impl@2.0.18 | 0 | build; build+dev | False | True |
| Root | EC05-ROOT-P58 | windows-sys@0.61.2 | 0 | build; build+dev | False | False |
| floom-editor | EC05-EDITOR-P02 | bitflags@2.13.2 | 0 | build | False | False |
| floom-editor | EC05-EDITOR-P08 | foldhash@0.2.0 | 0 | build | False | False |
| floom-editor | EC05-EDITOR-P13 | hashbrown@0.16.1 | 0 | build | False | False |
| floom-editor | EC05-EDITOR-P14 | hashbrown@0.17.2 | 0 | build | False | False |
| floom-editor | EC05-EDITOR-P32 | rustc-hash@1.1.0 | 0 | build | False | False |
| floom-editor | EC05-EDITOR-P37 | syn@2.0.119 | 0 | build+proc_macro_dependency | False | False |
| floom-editor | EC05-EDITOR-P38 | syn@3.0.10 | 0 | build+proc_macro_dependency | False | False |
| floom-editor | EC05-EDITOR-P40 | thiserror@2.0.21 | 1 | build | True | False |
| floom-editor | EC05-EDITOR-P42 | thiserror-impl@2.0.21 | 0 | build | False | True |
| floom-editor | EC05-EDITOR-P53 | windows-link@0.2.1 | 0 | build | False | False |
| floom-editor | EC05-EDITOR-P60 | windows-sys@0.61.2 | 0 | build | False | False |
| floom-plugins | EC05-PLUGINS-P02 | getrandom@0.4.3 | 0 | build | True | False |
| floom-plugins | EC05-PLUGINS-P06 | r-efi@6.0.0 | 0 | build | False | False |
| floom-plugins | EC05-PLUGINS-P16 | windows-sys@0.61.2 | 0 | build | False | False |

Only `thiserror@2.0.18` (Root) and `thiserror@2.0.21` (`floom-editor`) have direct incoming `build` edges, both from `vello_shaders@0.7.0`. Other rows are build-path-context records; a build path is not a claim that the package executes during a build. Build-script and proc-macro presence is cross-referenced to EC-04 (see `coverage-matrix.md`); EC-04's controlled host check is not repeated here.

### Proc-macro / proc-macro path context

| Workspace | Item ID | Package@version | Is proc-macro | Build incoming edge count | Proc-macro path contexts |
|---|---|---|---|---|---|
| Root | EC05-ROOT-P08 | foldhash@0.2.0 | False | 0 | proc_macro_dependency |
| Root | EC05-ROOT-P13 | hashbrown@0.16.1 | False | 0 | proc_macro_dependency |
| Root | EC05-ROOT-P35 | siphasher@1.0.4 | False | 0 | proc_macro_dependency |
| Root | EC05-ROOT-P38 | syn@2.0.117 | False | 0 | build+dev+proc_macro_dependency; build+proc_macro_dependency; dev+proc_macro_dependency; proc_macro_dependency |
| Root | EC05-ROOT-P39 | syn@3.0.9 | False | 0 | dev+proc_macro_dependency; proc_macro_dependency |
| Root | EC05-ROOT-P42 | thiserror-impl@1.0.69 | True | 0 |  |
| Root | EC05-ROOT-P43 | thiserror-impl@2.0.18 | True | 0 |  |
| Root | EC05-ROOT-P48 | windows-implement@0.58.0 | True | 0 |  |
| Root | EC05-ROOT-P49 | windows-implement@0.60.2 | True | 0 |  |
| Root | EC05-ROOT-P50 | windows-interface@0.58.0 | True | 0 |  |
| Root | EC05-ROOT-P51 | windows-interface@0.59.3 | True | 0 |  |
| floom-ui | EC05-UI-P09 | syn@2.0.119 | False | 0 | dev+proc_macro_dependency; proc_macro_dependency |
| floom-ui | EC05-UI-P10 | syn@3.0.3 | False | 0 | dev+proc_macro_dependency; proc_macro_dependency |
| floom-editor | EC05-EDITOR-P14 | hashbrown@0.17.2 | False | 0 | proc_macro_dependency |
| floom-editor | EC05-EDITOR-P37 | syn@2.0.119 | False | 0 | build+proc_macro_dependency; dev+proc_macro_dependency; proc_macro_dependency |
| floom-editor | EC05-EDITOR-P38 | syn@3.0.10 | False | 0 | build+proc_macro_dependency; dev+proc_macro_dependency; proc_macro_dependency |
| floom-editor | EC05-EDITOR-P41 | thiserror-impl@1.0.69 | True | 0 |  |
| floom-editor | EC05-EDITOR-P42 | thiserror-impl@2.0.21 | True | 0 |  |
| floom-editor | EC05-EDITOR-P47 | windows-implement@0.58.0 | True | 0 |  |
| floom-editor | EC05-EDITOR-P48 | windows-implement@0.60.2 | True | 0 |  |
| floom-editor | EC05-EDITOR-P49 | windows-interface@0.58.0 | True | 0 |  |
| floom-editor | EC05-EDITOR-P50 | windows-interface@0.59.3 | True | 0 |  |
| floom-plugins | EC05-PLUGINS-P09 | syn@2.0.119 | False | 0 | proc_macro_dependency |
| floom-plugins | EC05-PLUGINS-P10 | syn@3.0.9 | False | 0 | proc_macro_dependency |
| floom-plugins | EC05-PLUGINS-P13 | thiserror-impl@1.0.69 | True | 0 |  |
| floom-plugins | EC05-PLUGINS-P14 | thiserror-impl@2.0.21 | True | 0 |  |

### Direct workspace-member edges

| Workspace | Item ID | Package@version | Direct workspace-member parent(s) | Source |
|---|---|---|---|---|
| Root | EC05-ROOT-P02 | bitflags@2.11.0 | floom-accessibility@0.2.0, floom-platform@0.2.0, floom-runtime-core@0.2.0, floom-style@0.2.0 | registry |
| Root | EC05-ROOT-P06 | dpi@0.1.2 | floom-ui-events-winit@0.2.0 | registry |
| Root | EC05-ROOT-P17 | jni@0.22.4 | floom-platform-android@0.2.0 | registry |
| Root | EC05-ROOT-P21 | objc2@0.6.4 | floom-platform-desktop@0.2.0, floom-platform-ios@0.2.0 | registry |
| Root | EC05-ROOT-P23 | objc2-app-kit@0.3.2 | floom-platform-desktop@0.2.0 | registry |
| Root | EC05-ROOT-P25 | objc2-foundation@0.3.2 | floom-platform-desktop@0.2.0 | registry |
| Root | EC05-ROOT-P33 | rustc-hash@2.1.1 | floom-text@0.2.0 | registry |
| Root | EC05-ROOT-P58 | windows-sys@0.61.2 | floom-platform-desktop@0.2.0 | registry |
| floom-editor | EC05-EDITOR-P02 | bitflags@2.13.2 | floom-editor@0.1.0 | registry |
| floom-plugins | EC05-PLUGINS-P16 | windows-sys@0.61.2 | floom-plugin-file-dialog@0.2.0, floom-plugin-open-url@0.2.0, floom-plugin-secure-storage@0.2.0, floom-plugin-tray@0.2.0, floom-plugin-wakelock@0.2.0 | registry |

## 4. Multi-source and multi-version path observations

- `dpi@0.1.2` is the only same-version multiple-source duplicate in Root and Editor: the vendor path identity is `crates/vendor/floem-winit/dpi` (Path), while the registry identity is from crates.io. Root's path example: `floom-platform-android@0.2.0 -> floem-winit@25.10.0 -> dpi@0.1.2` (Path, 2 edges); its registry example: `floom-ui-events-winit@0.2.0 -> dpi@0.1.2` (Registry, 1 edge). Editor similarly has a Path path through `editor -> floom -> floom-platform-desktop -> floem-winit -> dpi` and a Registry path through `floom-editor -> ui-events -> dpi`.
- Plugins has no within-workspace `dpi` duplicate group, but its `dpi` occurrence is from Git `winit` rev `133268de675a4fda70816d78a7a1435eb972fea1`; the cross-workspace comparison records the source-category difference. Contents/equivalence are not checked.
- Root/Editor/Plugins have version-split pairs such as `syn` (2.x/3.x), `thiserror`/`thiserror-impl` (1.x/2.x), `windows-sys` (0.45/0.59/0.61.2 in Root; 0.101/0.59/0.61.2 in Editor; 0.59/0.61.2 in Plugins), and font crates in UI/Editor. Version constraints and paths are recorded per item; no claim is made that these splits are necessary or removable.
- `floom-plugins` direct workspace-member edge example: `windows-sys@0.61.2` is directly required by `floom-plugin-file-dialog`, `floom-plugin-open-url`, `floom-plugin-secure-storage`, `floom-plugin-tray`, and `floom-plugin-wakelock`; its other version `0.59.0` is reached through the floem/winit graph.

## 5. Per-item shortest-path trace

The following tables list every duplicate item (`160` records). Each row is traceable by `item_id`; the full raw record includes Package ID, source, incoming edges, declared constraints, and feature/target fields.

### Root

| Item ID | Package@version | Source category | Path contexts | Target expression(s) | Shortest path from a workspace member | Declared constraints | Incoming parents |
|---|---|---|---|---|---|---|---|
| EC05-ROOT-P01 | bitflags@1.3.2 | registry | dev; normal_only | — | floom-renderer-vello@0.2.0 -> vello@0.7.0 -> png@0.17.16 -> bitflags@1.3.2 | 1 | 1 |
| EC05-ROOT-P02 | bitflags@2.11.0 | registry | build; build+dev; dev; normal_only | — | floom-accessibility@0.2.0 -> bitflags@2.11.0 | 61 | 58 |
| EC05-ROOT-P03 | block2@0.5.1 | registry | normal_only | — | floom-platform-desktop@0.2.0 -> accesskit_macos@0.26.3 -> objc2-app-kit@0.2.2 -> block2@0.5.1 | 6 | 6 |
| EC05-ROOT-P04 | block2@0.6.2 | registry | dev; normal_only | cfg(target_vendor = "apple") | floom-platform-desktop@0.2.0 -> objc2-foundation@0.3.2 -> block2@0.6.2 | 4 | 4 |
| EC05-ROOT-P05 | dpi@0.1.2 | path | normal_only | — | floom-platform-android@0.2.0 -> floem-winit@25.10.0 -> dpi@0.1.2 | 10 | 10 |
| EC05-ROOT-P06 | dpi@0.1.2 | registry | normal_only | — | floom-ui-events-winit@0.2.0 -> dpi@0.1.2 | 2 | 2 |
| EC05-ROOT-P07 | foldhash@0.1.5 | registry | dev; normal_only | — | floom-renderer-vello@0.2.0 -> vello@0.7.0 -> wgpu@27.0.1 -> wgpu-hal@27.0.4 -> gpu-descriptor@0.3.2 -> hashbrown@0.15.5 -> foldhash@0.1.5 | 1 | 1 |
| EC05-ROOT-P08 | foldhash@0.2.0 | registry | build; build+dev; dev; normal_only; proc_macro_dependency | — | floom-platform-desktop@0.2.0 -> accesskit_macos@0.26.3 -> hashbrown@0.16.1 -> foldhash@0.2.0 | 1 | 1 |
| EC05-ROOT-P09 | font-types@0.10.1 | registry | dev; normal_only | — | floom-text@0.2.0 -> fontique@0.7.0 -> read-fonts@0.35.0 -> font-types@0.10.1 | 1 | 1 |
| EC05-ROOT-P10 | font-types@0.11.0 | registry | dev; normal_only | — | floom-renderer-vello@0.2.0 -> vello@0.7.0 -> skrifa@0.40.0 -> read-fonts@0.37.0 -> font-types@0.11.0 | 1 | 1 |
| EC05-ROOT-P11 | hashbrown@0.14.5 | registry | normal_only | — | floom-tsx@0.2.0 -> swc_common@24.0.0 -> swc_atoms@10.0.0 -> hstr@4.0.3 -> hashbrown@0.14.5 | 1 | 1 |
| EC05-ROOT-P12 | hashbrown@0.15.5 | registry | dev; normal_only | — | floom-renderer-vello@0.2.0 -> vello@0.7.0 -> wgpu@27.0.1 -> wgpu-hal@27.0.4 -> gpu-descriptor@0.3.2 -> hashbrown@0.15.5 | 1 | 1 |
| EC05-ROOT-P13 | hashbrown@0.16.1 | registry | build; build+dev; dev; normal_only; proc_macro_dependency | — | floom-platform-desktop@0.2.0 -> accesskit_macos@0.26.3 -> hashbrown@0.16.1 | 10 | 10 |
| EC05-ROOT-P14 | itertools@0.13.0 | registry | dev | — | floom-accessibility@0.2.0 -> criterion@0.8.2 -> itertools@0.13.0 | 2 | 2 |
| EC05-ROOT-P15 | itertools@0.14.0 | registry | normal_only | — | floom-showcase@0.2.0 -> floom-editor@0.1.0 -> itertools@0.14.0 | 1 | 1 |
| EC05-ROOT-P16 | jni@0.21.1 | registry | normal_only | — | floom-platform-android@0.2.0 -> floem-winit@25.10.0 -> floem-winit-android@25.10.0 -> android-activity@0.6.0 -> jni@0.21.1 | 1 | 1 |
| EC05-ROOT-P17 | jni@0.22.4 | registry | normal_only | cfg(target_os = "android") | floom-platform-android@0.2.0 -> jni@0.22.4 | 1 | 1 |
| EC05-ROOT-P18 | jni-sys@0.3.0 | registry | dev; normal_only | — | floom-platform-android@0.2.0 -> ndk@0.9.0 -> jni-sys@0.3.0 | 4 | 4 |
| EC05-ROOT-P19 | jni-sys@0.4.1 | registry | normal_only | — | floom-platform-android@0.2.0 -> jni@0.22.4 -> jni-sys@0.4.1 | 1 | 1 |
| EC05-ROOT-P20 | objc2@0.5.3 | registry | normal_only | — | floom-platform-desktop@0.2.0 -> accesskit_macos@0.26.3 -> objc2@0.5.3 | 8 | 8 |
| EC05-ROOT-P21 | objc2@0.6.4 | registry | dev; normal_only | cfg(target_os = "ios"); cfg(target_os = "macos"); cfg(target_vendor = "apple") | floom-platform-desktop@0.2.0 -> objc2@0.6.4 | 12 | 12 |
| EC05-ROOT-P22 | objc2-app-kit@0.2.2 | registry | normal_only | — | floom-platform-desktop@0.2.0 -> accesskit_macos@0.26.3 -> objc2-app-kit@0.2.2 | 1 | 1 |
| EC05-ROOT-P23 | objc2-app-kit@0.3.2 | registry | normal_only | cfg(target_os = "macos"); cfg(target_vendor = "apple") | floom-platform-desktop@0.2.0 -> objc2-app-kit@0.3.2 | 2 | 2 |
| EC05-ROOT-P24 | objc2-foundation@0.2.2 | registry | normal_only | — | floom-platform-desktop@0.2.0 -> accesskit_macos@0.26.3 -> objc2-foundation@0.2.2 | 6 | 6 |
| EC05-ROOT-P25 | objc2-foundation@0.3.2 | registry | dev; normal_only | cfg(target_os = "macos"); cfg(target_vendor = "apple") | floom-platform-desktop@0.2.0 -> objc2-foundation@0.3.2 | 6 | 6 |
| EC05-ROOT-P26 | png@0.17.16 | registry | dev; normal_only | — | floom-renderer-vello@0.2.0 -> vello@0.7.0 -> png@0.17.16 | 1 | 1 |
| EC05-ROOT-P27 | png@0.18.1 | registry | dev; normal_only | — | floom-app@0.2.0 -> image@0.25.9 -> png@0.18.1 | 1 | 1 |
| EC05-ROOT-P28 | read-fonts@0.35.0 | registry | dev; normal_only | — | floom-text@0.2.0 -> fontique@0.7.0 -> read-fonts@0.35.0 | 3 | 3 |
| EC05-ROOT-P29 | read-fonts@0.37.0 | registry | dev; normal_only | — | floom-renderer-vello@0.2.0 -> vello@0.7.0 -> skrifa@0.40.0 -> read-fonts@0.37.0 | 1 | 1 |
| EC05-ROOT-P30 | redox_syscall@0.5.18 | registry | dev; normal_only | cfg(target_os = "redox") | floom-signal@0.2.0 -> parking_lot@0.12.5 -> parking_lot_core@0.9.12 -> redox_syscall@0.5.18 | 2 | 2 |
| EC05-ROOT-P31 | redox_syscall@0.9.1 | registry | normal_only | — | floom-platform-android@0.2.0 -> floem-winit@25.10.0 -> floem-winit-orbital@25.10.0 -> orbclient@0.3.50 -> libredox@0.1.19 -> redox_syscall@0.9.1 | 1 | 1 |
| EC05-ROOT-P32 | rustc-hash@1.1.0 | registry | build; build+dev; dev; normal_only | — | floom-renderer-vello@0.2.0 -> vello@0.7.0 -> vello_shaders@0.7.0 -> naga@27.0.3 -> rustc-hash@1.1.0 | 2 | 2 |
| EC05-ROOT-P33 | rustc-hash@2.1.1 | registry | dev; normal_only | — | floom-text@0.2.0 -> rustc-hash@2.1.1 | 5 | 5 |
| EC05-ROOT-P34 | siphasher@0.3.11 | registry | normal_only | — | floom-tsx@0.2.0 -> swc_common@24.0.0 -> siphasher@0.3.11 | 1 | 1 |
| EC05-ROOT-P35 | siphasher@1.0.4 | registry | normal_only; proc_macro_dependency | — | floom-tsx@0.2.0 -> swc_ecma_ast@27.0.0 -> phf@0.11.3 -> phf_shared@0.11.3 -> siphasher@1.0.4 | 1 | 1 |
| EC05-ROOT-P36 | skrifa@0.37.0 | registry | dev; normal_only | — | floom-renderer-software@0.2.0 -> swash@0.2.6 -> skrifa@0.37.0 | 2 | 2 |
| EC05-ROOT-P37 | skrifa@0.40.0 | registry | dev; normal_only | — | floom-renderer-vello@0.2.0 -> vello@0.7.0 -> skrifa@0.40.0 | 2 | 2 |
| EC05-ROOT-P38 | syn@2.0.117 | registry | build+dev+proc_macro_dependency; build+proc_macro_dependency; dev+proc_macro_dependency; proc_macro_dependency | — | floom-gallery@0.2.0 -> serde@1.0.228 -> serde_derive@1.0.228 -> syn@2.0.117 | 25 | 22 |
| EC05-ROOT-P39 | syn@3.0.9 | registry | dev+proc_macro_dependency; proc_macro_dependency | — | floom-text@0.2.0 -> fontique@0.7.0 -> icu_locale_core@2.1.1 -> zerovec@0.11.5 -> zerovec-derive@0.11.7 -> syn@3.0.9 | 4 | 4 |
| EC05-ROOT-P40 | thiserror@1.0.69 | registry | dev; normal_only | — | floom-platform-android@0.2.0 -> ndk@0.9.0 -> thiserror@1.0.69 | 4 | 4 |
| EC05-ROOT-P41 | thiserror@2.0.18 | registry | build; build+dev; dev; normal_only | — | floom-platform-android@0.2.0 -> jni@0.22.4 -> thiserror@2.0.18 | 8 | 8 |
| EC05-ROOT-P42 | thiserror-impl@1.0.69 | registry | dev; normal_only | — | floom-platform-android@0.2.0 -> ndk@0.9.0 -> thiserror@1.0.69 -> thiserror-impl@1.0.69 | 1 | 1 |
| EC05-ROOT-P43 | thiserror-impl@2.0.18 | registry | build; build+dev; dev; normal_only | — | floom-platform-android@0.2.0 -> jni@0.22.4 -> thiserror@2.0.18 -> thiserror-impl@2.0.18 | 1 | 1 |
| EC05-ROOT-P44 | windows@0.58.0 | registry | dev; normal_only | cfg(target_os = "windows"); cfg(windows) | floom-text@0.2.0 -> fontique@0.7.0 -> windows@0.58.0 | 3 | 3 |
| EC05-ROOT-P45 | windows@0.62.2 | registry | normal_only | — | floom-platform-desktop@0.2.0 -> accesskit_windows@0.34.0 -> windows@0.62.2 | 1 | 1 |
| EC05-ROOT-P46 | windows-core@0.58.0 | registry | dev; normal_only | cfg(target_os = "windows"); cfg(windows) | floom-text@0.2.0 -> fontique@0.7.0 -> windows-core@0.58.0 | 3 | 3 |
| EC05-ROOT-P47 | windows-core@0.62.2 | registry | normal_only | — | floom-platform-desktop@0.2.0 -> accesskit_windows@0.34.0 -> windows-core@0.62.2 | 5 | 5 |
| EC05-ROOT-P48 | windows-implement@0.58.0 | registry | dev; normal_only | — | floom-text@0.2.0 -> fontique@0.7.0 -> windows-core@0.58.0 -> windows-implement@0.58.0 | 1 | 1 |
| EC05-ROOT-P49 | windows-implement@0.60.2 | registry | normal_only | — | floom-platform-desktop@0.2.0 -> accesskit_windows@0.34.0 -> windows-core@0.62.2 -> windows-implement@0.60.2 | 1 | 1 |
| EC05-ROOT-P50 | windows-interface@0.58.0 | registry | dev; normal_only | — | floom-text@0.2.0 -> fontique@0.7.0 -> windows-core@0.58.0 -> windows-interface@0.58.0 | 1 | 1 |
| EC05-ROOT-P51 | windows-interface@0.59.3 | registry | normal_only | — | floom-platform-desktop@0.2.0 -> accesskit_windows@0.34.0 -> windows-core@0.62.2 -> windows-interface@0.59.3 | 1 | 1 |
| EC05-ROOT-P52 | windows-result@0.2.0 | registry | dev; normal_only | — | floom-text@0.2.0 -> fontique@0.7.0 -> windows-core@0.58.0 -> windows-result@0.2.0 | 2 | 2 |
| EC05-ROOT-P53 | windows-result@0.4.1 | registry | normal_only | — | floom-platform-desktop@0.2.0 -> accesskit_windows@0.34.0 -> windows-core@0.62.2 -> windows-result@0.4.1 | 1 | 1 |
| EC05-ROOT-P54 | windows-strings@0.1.0 | registry | dev; normal_only | — | floom-text@0.2.0 -> fontique@0.7.0 -> windows-core@0.58.0 -> windows-strings@0.1.0 | 1 | 1 |
| EC05-ROOT-P55 | windows-strings@0.5.1 | registry | normal_only | — | floom-platform-desktop@0.2.0 -> accesskit_windows@0.34.0 -> windows-core@0.62.2 -> windows-strings@0.5.1 | 1 | 1 |
| EC05-ROOT-P56 | windows-sys@0.45.0 | registry | normal_only | cfg(windows) | floom-platform-android@0.2.0 -> floem-winit@25.10.0 -> floem-winit-android@25.10.0 -> android-activity@0.6.0 -> jni@0.21.1 -> windows-sys@0.45.0 | 1 | 1 |
| EC05-ROOT-P57 | windows-sys@0.59.0 | registry | normal_only | — | floom-platform-android@0.2.0 -> floem-winit@25.10.0 -> floem-winit-win32@25.10.0 -> windows-sys@0.59.0 | 1 | 1 |
| EC05-ROOT-P58 | windows-sys@0.61.2 | registry | build; build+dev; dev; normal_only | arm64ec-pc-windows-msvc; cfg(all(windows, not(target_arch = "arm64ec"))); cfg(target_os = "windows"); cfg(windows) | floom-platform-desktop@0.2.0 -> windows-sys@0.61.2 | 7 | 6 |
| EC05-ROOT-P59 | windows-targets@0.42.2 | registry | normal_only | cfg(not(windows_raw_dylib)) | floom-platform-android@0.2.0 -> floem-winit@25.10.0 -> floem-winit-android@25.10.0 -> android-activity@0.6.0 -> jni@0.21.1 -> windows-sys@0.45.0 -> windows-targets@0.42.2 | 1 | 1 |
| EC05-ROOT-P60 | windows-targets@0.52.6 | registry | dev; normal_only | — | floom-text@0.2.0 -> fontique@0.7.0 -> windows-core@0.58.0 -> windows-targets@0.52.6 | 5 | 5 |
| EC05-ROOT-P61 | windows_aarch64_gnullvm@0.42.2 | registry | normal_only | aarch64-pc-windows-gnullvm | floom-platform-android@0.2.0 -> floem-winit@25.10.0 -> floem-winit-android@25.10.0 -> android-activity@0.6.0 -> jni@0.21.1 -> windows-sys@0.45.0 -> windows-targets@0.42.2 -> windows_aarch64_gnullvm@0.42.2 | 1 | 1 |
| EC05-ROOT-P62 | windows_aarch64_gnullvm@0.52.6 | registry | dev; normal_only | aarch64-pc-windows-gnullvm | floom-text@0.2.0 -> fontique@0.7.0 -> windows-core@0.58.0 -> windows-targets@0.52.6 -> windows_aarch64_gnullvm@0.52.6 | 1 | 1 |
| EC05-ROOT-P63 | windows_aarch64_msvc@0.42.2 | registry | normal_only | aarch64-pc-windows-msvc; aarch64-uwp-windows-msvc | floom-platform-android@0.2.0 -> floem-winit@25.10.0 -> floem-winit-android@25.10.0 -> android-activity@0.6.0 -> jni@0.21.1 -> windows-sys@0.45.0 -> windows-targets@0.42.2 -> windows_aarch64_msvc@0.42.2 | 2 | 1 |
| EC05-ROOT-P64 | windows_aarch64_msvc@0.52.6 | registry | dev; normal_only | cfg(all(target_arch = "aarch64", target_env = "msvc", not(windows_raw_dylib))) | floom-text@0.2.0 -> fontique@0.7.0 -> windows-core@0.58.0 -> windows-targets@0.52.6 -> windows_aarch64_msvc@0.52.6 | 1 | 1 |
| EC05-ROOT-P65 | windows_i686_gnu@0.42.2 | registry | normal_only | i686-pc-windows-gnu; i686-uwp-windows-gnu | floom-platform-android@0.2.0 -> floem-winit@25.10.0 -> floem-winit-android@25.10.0 -> android-activity@0.6.0 -> jni@0.21.1 -> windows-sys@0.45.0 -> windows-targets@0.42.2 -> windows_i686_gnu@0.42.2 | 2 | 1 |
| EC05-ROOT-P66 | windows_i686_gnu@0.52.6 | registry | dev; normal_only | cfg(all(target_arch = "x86", target_env = "gnu", not(target_abi = "llvm"), not(windows_raw_dylib))) | floom-text@0.2.0 -> fontique@0.7.0 -> windows-core@0.58.0 -> windows-targets@0.52.6 -> windows_i686_gnu@0.52.6 | 1 | 1 |
| EC05-ROOT-P67 | windows_i686_msvc@0.42.2 | registry | normal_only | i686-pc-windows-msvc; i686-uwp-windows-msvc | floom-platform-android@0.2.0 -> floem-winit@25.10.0 -> floem-winit-android@25.10.0 -> android-activity@0.6.0 -> jni@0.21.1 -> windows-sys@0.45.0 -> windows-targets@0.42.2 -> windows_i686_msvc@0.42.2 | 2 | 1 |
| EC05-ROOT-P68 | windows_i686_msvc@0.52.6 | registry | dev; normal_only | cfg(all(target_arch = "x86", target_env = "msvc", not(windows_raw_dylib))) | floom-text@0.2.0 -> fontique@0.7.0 -> windows-core@0.58.0 -> windows-targets@0.52.6 -> windows_i686_msvc@0.52.6 | 1 | 1 |
| EC05-ROOT-P69 | windows_x86_64_gnu@0.42.2 | registry | normal_only | x86_64-pc-windows-gnu; x86_64-uwp-windows-gnu | floom-platform-android@0.2.0 -> floem-winit@25.10.0 -> floem-winit-android@25.10.0 -> android-activity@0.6.0 -> jni@0.21.1 -> windows-sys@0.45.0 -> windows-targets@0.42.2 -> windows_x86_64_gnu@0.42.2 | 2 | 1 |
| EC05-ROOT-P70 | windows_x86_64_gnu@0.52.6 | registry | dev; normal_only | cfg(all(target_arch = "x86_64", target_env = "gnu", not(target_abi = "llvm"), not(windows_raw_dylib))) | floom-text@0.2.0 -> fontique@0.7.0 -> windows-core@0.58.0 -> windows-targets@0.52.6 -> windows_x86_64_gnu@0.52.6 | 1 | 1 |
| EC05-ROOT-P71 | windows_x86_64_gnullvm@0.42.2 | registry | normal_only | x86_64-pc-windows-gnullvm | floom-platform-android@0.2.0 -> floem-winit@25.10.0 -> floem-winit-android@25.10.0 -> android-activity@0.6.0 -> jni@0.21.1 -> windows-sys@0.45.0 -> windows-targets@0.42.2 -> windows_x86_64_gnullvm@0.42.2 | 1 | 1 |
| EC05-ROOT-P72 | windows_x86_64_gnullvm@0.52.6 | registry | dev; normal_only | x86_64-pc-windows-gnullvm | floom-text@0.2.0 -> fontique@0.7.0 -> windows-core@0.58.0 -> windows-targets@0.52.6 -> windows_x86_64_gnullvm@0.52.6 | 1 | 1 |
| EC05-ROOT-P73 | windows_x86_64_msvc@0.42.2 | registry | normal_only | x86_64-pc-windows-msvc; x86_64-uwp-windows-msvc | floom-platform-android@0.2.0 -> floem-winit@25.10.0 -> floem-winit-android@25.10.0 -> android-activity@0.6.0 -> jni@0.21.1 -> windows-sys@0.45.0 -> windows-targets@0.42.2 -> windows_x86_64_msvc@0.42.2 | 2 | 1 |
| EC05-ROOT-P74 | windows_x86_64_msvc@0.52.6 | registry | dev; normal_only | cfg(all(any(target_arch = "x86_64", target_arch = "arm64ec"), target_env = "msvc", not(windows_raw_dylib))) | floom-text@0.2.0 -> fontique@0.7.0 -> windows-core@0.58.0 -> windows-targets@0.52.6 -> windows_x86_64_msvc@0.52.6 | 1 | 1 |
### floom-ui

| Item ID | Package@version | Source category | Path contexts | Target expression(s) | Shortest path from a workspace member | Declared constraints | Incoming parents |
|---|---|---|---|---|---|---|---|
| EC05-UI-P01 | font-types@0.10.1 | registry | dev; normal_only | — | floom-core-theme@0.1.0 -> parley@0.7.0 -> fontique@0.7.0 -> read-fonts@0.35.0 -> font-types@0.10.1 | 1 | 1 |
| EC05-UI-P02 | font-types@0.12.2 | registry | dev; normal_only | — | floom-core-theme@0.1.0 -> parley@0.7.0 -> swash@0.2.10 -> skrifa@0.44.0 -> read-fonts@0.41.0 -> font-types@0.12.2 | 1 | 1 |
| EC05-UI-P03 | miniz_oxide@0.8.9 | registry | dev | — | floom-material@0.2.0 -> floom-app@0.2.0 -> image@0.25.10 -> png@0.18.1 -> miniz_oxide@0.8.9 | 1 | 1 |
| EC05-UI-P04 | miniz_oxide@0.9.1 | registry | dev | — | floom-material@0.2.0 -> floom-app@0.2.0 -> image@0.25.10 -> png@0.18.1 -> flate2@1.1.10 -> miniz_oxide@0.9.1 | 1 | 1 |
| EC05-UI-P05 | read-fonts@0.35.0 | registry | dev; normal_only | — | floom-core-theme@0.1.0 -> parley@0.7.0 -> fontique@0.7.0 -> read-fonts@0.35.0 | 3 | 3 |
| EC05-UI-P06 | read-fonts@0.41.0 | registry | dev; normal_only | — | floom-core-theme@0.1.0 -> parley@0.7.0 -> swash@0.2.10 -> skrifa@0.44.0 -> read-fonts@0.41.0 | 1 | 1 |
| EC05-UI-P07 | skrifa@0.37.0 | registry | dev; normal_only | — | floom-core-theme@0.1.0 -> parley@0.7.0 -> skrifa@0.37.0 | 1 | 1 |
| EC05-UI-P08 | skrifa@0.44.0 | registry | dev; normal_only | — | floom-core-theme@0.1.0 -> parley@0.7.0 -> swash@0.2.10 -> skrifa@0.44.0 | 1 | 1 |
| EC05-UI-P09 | syn@2.0.119 | registry | dev+proc_macro_dependency; proc_macro_dependency | — | floom-core-theme@0.1.0 -> parley@0.7.0 -> fontique@0.7.0 -> bytemuck@1.25.2 -> bytemuck_derive@1.11.0 -> syn@2.0.119 | 3 | 3 |
| EC05-UI-P10 | syn@3.0.3 | registry | dev+proc_macro_dependency; proc_macro_dependency | — | floom-core-theme@0.1.0 -> peniko@0.6.1 -> serde@1.0.229 -> serde_derive@1.0.229 -> syn@3.0.3 | 2 | 2 |
### floom-editor

| Item ID | Package@version | Source category | Path contexts | Target expression(s) | Shortest path from a workspace member | Declared constraints | Incoming parents |
|---|---|---|---|---|---|---|---|
| EC05-EDITOR-P01 | bitflags@1.3.2 | registry | normal_only | — | editor@0.1.0 -> floom@0.2.0 -> floom-renderer-vello@0.2.0 -> vello@0.7.0 -> png@0.17.16 -> bitflags@1.3.2 | 1 | 1 |
| EC05-EDITOR-P02 | bitflags@2.13.2 | registry | build; dev; normal_only | — | floom-editor@0.1.0 -> bitflags@2.13.2 | 59 | 56 |
| EC05-EDITOR-P03 | block2@0.5.1 | registry | normal_only | — | editor@0.1.0 -> floom@0.2.0 -> floom-platform-desktop@0.2.0 -> accesskit_macos@0.26.3 -> objc2-app-kit@0.2.2 -> block2@0.5.1 | 6 | 6 |
| EC05-EDITOR-P04 | block2@0.6.2 | registry | dev; normal_only | cfg(target_vendor = "apple") | editor@0.1.0 -> floom@0.2.0 -> floom-platform-desktop@0.2.0 -> objc2-foundation@0.3.2 -> block2@0.6.2 | 4 | 4 |
| EC05-EDITOR-P05 | dpi@0.1.2 | path | normal_only | — | editor@0.1.0 -> floom@0.2.0 -> floom-platform-desktop@0.2.0 -> floem-winit@25.10.0 -> dpi@0.1.2 | 10 | 10 |
| EC05-EDITOR-P06 | dpi@0.1.2 | registry | normal_only | — | floom-editor@0.1.0 -> ui-events@0.3.0 -> dpi@0.1.2 | 1 | 1 |
| EC05-EDITOR-P07 | foldhash@0.1.5 | registry | normal_only | — | editor@0.1.0 -> floom@0.2.0 -> floom-renderer-vello@0.2.0 -> vello@0.7.0 -> wgpu@27.0.1 -> wgpu-hal@27.0.4 -> gpu-descriptor@0.3.2 -> hashbrown@0.15.5 -> foldhash@0.1.5 | 1 | 1 |
| EC05-EDITOR-P08 | foldhash@0.2.0 | registry | build; dev; normal_only | — | ide@0.1.0 -> floom-text@0.2.0 -> fontique@0.7.0 -> hashbrown@0.16.1 -> foldhash@0.2.0 | 2 | 2 |
| EC05-EDITOR-P09 | font-types@0.10.1 | registry | dev; normal_only | — | ide@0.1.0 -> floom-text@0.2.0 -> fontique@0.7.0 -> read-fonts@0.35.0 -> font-types@0.10.1 | 1 | 1 |
| EC05-EDITOR-P10 | font-types@0.11.3 | registry | normal_only | — | editor@0.1.0 -> floom@0.2.0 -> floom-renderer-vello@0.2.0 -> vello@0.7.0 -> skrifa@0.40.0 -> read-fonts@0.37.0 -> font-types@0.11.3 | 1 | 1 |
| EC05-EDITOR-P11 | font-types@0.12.7 | registry | dev; normal_only | — | ide@0.1.0 -> floom-renderer-software@0.2.0 -> swash@0.2.11 -> skrifa@0.50.0 -> read-fonts@0.47.0 -> font-types@0.12.7 | 1 | 1 |
| EC05-EDITOR-P12 | hashbrown@0.15.5 | registry | normal_only | — | editor@0.1.0 -> floom@0.2.0 -> floom-renderer-vello@0.2.0 -> vello@0.7.0 -> wgpu@27.0.1 -> wgpu-hal@27.0.4 -> gpu-descriptor@0.3.2 -> hashbrown@0.15.5 | 1 | 1 |
| EC05-EDITOR-P13 | hashbrown@0.16.1 | registry | build; dev; normal_only | — | ide@0.1.0 -> floom-text@0.2.0 -> fontique@0.7.0 -> hashbrown@0.16.1 | 9 | 9 |
| EC05-EDITOR-P14 | hashbrown@0.17.2 | registry | build; normal_only; proc_macro_dependency | — | editor@0.1.0 -> floom@0.2.0 -> floom-renderer-vello@0.2.0 -> vello@0.7.0 -> vello_shaders@0.7.0 -> naga@27.0.3 -> indexmap@2.15.0 -> hashbrown@0.17.2 | 1 | 1 |
| EC05-EDITOR-P15 | jni-sys@0.3.1 | registry | normal_only | — | editor@0.1.0 -> floom@0.2.0 -> floom-platform-desktop@0.2.0 -> floem-winit@25.10.0 -> floem-winit-android@25.10.0 -> ndk@0.9.0 -> jni-sys@0.3.1 | 2 | 2 |
| EC05-EDITOR-P16 | jni-sys@0.4.1 | registry | normal_only | — | editor@0.1.0 -> floom@0.2.0 -> floom-platform-desktop@0.2.0 -> floem-winit@25.10.0 -> floem-winit-android@25.10.0 -> android-activity@0.6.2 -> jni@0.22.5 -> jni-sys@0.4.1 | 2 | 2 |
| EC05-EDITOR-P17 | miniz_oxide@0.8.9 | registry | dev; normal_only | — | ide@0.1.0 -> floom-app@0.2.0 -> image@0.25.10 -> png@0.18.1 -> miniz_oxide@0.8.9 | 2 | 1 |
| EC05-EDITOR-P18 | miniz_oxide@0.9.1 | registry | dev; normal_only | — | ide@0.1.0 -> floom-app@0.2.0 -> image@0.25.10 -> png@0.18.1 -> flate2@1.1.11 -> miniz_oxide@0.9.1 | 1 | 1 |
| EC05-EDITOR-P19 | objc2@0.5.3 | registry | normal_only | — | editor@0.1.0 -> floom@0.2.0 -> floom-platform-desktop@0.2.0 -> accesskit_macos@0.26.3 -> objc2@0.5.3 | 8 | 8 |
| EC05-EDITOR-P20 | objc2@0.6.5 | registry | dev; normal_only | cfg(target_os = "macos"); cfg(target_vendor = "apple") | editor@0.1.0 -> floom@0.2.0 -> floom-platform-desktop@0.2.0 -> objc2@0.6.5 | 11 | 11 |
| EC05-EDITOR-P21 | objc2-app-kit@0.2.2 | registry | normal_only | — | editor@0.1.0 -> floom@0.2.0 -> floom-platform-desktop@0.2.0 -> accesskit_macos@0.26.3 -> objc2-app-kit@0.2.2 | 1 | 1 |
| EC05-EDITOR-P22 | objc2-app-kit@0.3.2 | registry | normal_only | cfg(target_os = "macos"); cfg(target_vendor = "apple") | editor@0.1.0 -> floom@0.2.0 -> floom-platform-desktop@0.2.0 -> objc2-app-kit@0.3.2 | 2 | 2 |
| EC05-EDITOR-P23 | objc2-foundation@0.2.2 | registry | normal_only | — | editor@0.1.0 -> floom@0.2.0 -> floom-platform-desktop@0.2.0 -> accesskit_macos@0.26.3 -> objc2-foundation@0.2.2 | 6 | 6 |
| EC05-EDITOR-P24 | objc2-foundation@0.3.2 | registry | dev; normal_only | cfg(target_os = "macos"); cfg(target_vendor = "apple") | editor@0.1.0 -> floom@0.2.0 -> floom-platform-desktop@0.2.0 -> objc2-foundation@0.3.2 | 6 | 6 |
| EC05-EDITOR-P25 | png@0.17.16 | registry | normal_only | — | editor@0.1.0 -> floom@0.2.0 -> floom-renderer-vello@0.2.0 -> vello@0.7.0 -> png@0.17.16 | 1 | 1 |
| EC05-EDITOR-P26 | png@0.18.1 | registry | dev; normal_only | — | ide@0.1.0 -> floom-app@0.2.0 -> image@0.25.10 -> png@0.18.1 | 1 | 1 |
| EC05-EDITOR-P27 | read-fonts@0.35.0 | registry | dev; normal_only | — | ide@0.1.0 -> floom-text@0.2.0 -> fontique@0.7.0 -> read-fonts@0.35.0 | 3 | 3 |
| EC05-EDITOR-P28 | read-fonts@0.37.0 | registry | normal_only | — | editor@0.1.0 -> floom@0.2.0 -> floom-renderer-vello@0.2.0 -> vello@0.7.0 -> skrifa@0.40.0 -> read-fonts@0.37.0 | 1 | 1 |
| EC05-EDITOR-P29 | read-fonts@0.47.0 | registry | dev; normal_only | — | ide@0.1.0 -> floom-renderer-software@0.2.0 -> swash@0.2.11 -> skrifa@0.50.0 -> read-fonts@0.47.0 | 1 | 1 |
| EC05-EDITOR-P30 | redox_syscall@0.5.18 | registry | dev; normal_only | cfg(target_os = "redox") | editor@0.1.0 -> floom@0.2.0 -> floom-signal@0.2.0 -> parking_lot@0.12.5 -> parking_lot_core@0.9.12 -> redox_syscall@0.5.18 | 2 | 2 |
| EC05-EDITOR-P31 | redox_syscall@0.9.5 | registry | normal_only | — | editor@0.1.0 -> floom@0.2.0 -> floom-platform-desktop@0.2.0 -> floem-winit@25.10.0 -> floem-winit-orbital@25.10.0 -> orbclient@0.3.55 -> libredox@0.1.25 -> redox_syscall@0.9.5 | 1 | 1 |
| EC05-EDITOR-P32 | rustc-hash@1.1.0 | registry | build; normal_only | — | editor@0.1.0 -> floom@0.2.0 -> floom-renderer-vello@0.2.0 -> vello@0.7.0 -> vello_shaders@0.7.0 -> naga@27.0.3 -> rustc-hash@1.1.0 | 2 | 2 |
| EC05-EDITOR-P33 | rustc-hash@2.1.5 | registry | dev; normal_only | — | ide@0.1.0 -> floom-text@0.2.0 -> rustc-hash@2.1.5 | 1 | 1 |
| EC05-EDITOR-P34 | skrifa@0.37.0 | registry | dev; normal_only | — | ide@0.1.0 -> floom-text@0.2.0 -> parley@0.7.0 -> skrifa@0.37.0 | 1 | 1 |
| EC05-EDITOR-P35 | skrifa@0.40.0 | registry | normal_only | — | editor@0.1.0 -> floom@0.2.0 -> floom-renderer-vello@0.2.0 -> vello@0.7.0 -> skrifa@0.40.0 | 2 | 2 |
| EC05-EDITOR-P36 | skrifa@0.50.0 | registry | dev; normal_only | — | ide@0.1.0 -> floom-renderer-software@0.2.0 -> swash@0.2.11 -> skrifa@0.50.0 | 1 | 1 |
| EC05-EDITOR-P37 | syn@2.0.119 | registry | build+proc_macro_dependency; dev+proc_macro_dependency; proc_macro_dependency | — | floom-editor@0.1.0 -> strum_macros@0.28.0 -> syn@2.0.119 | 9 | 7 |
| EC05-EDITOR-P38 | syn@3.0.10 | registry | build+proc_macro_dependency; dev+proc_macro_dependency; proc_macro_dependency | — | floom-editor@0.1.0 -> serde@1.0.230 -> serde_derive@1.0.230 -> syn@3.0.10 | 11 | 11 |
| EC05-EDITOR-P39 | thiserror@1.0.69 | registry | normal_only | — | editor@0.1.0 -> floom@0.2.0 -> floom-platform-desktop@0.2.0 -> floem-winit@25.10.0 -> floem-winit-android@25.10.0 -> ndk@0.9.0 -> thiserror@1.0.69 | 2 | 2 |
| EC05-EDITOR-P40 | thiserror@2.0.21 | registry | build; normal_only | — | editor@0.1.0 -> floom@0.2.0 -> floom-renderer-vello@0.2.0 -> vello@0.7.0 -> thiserror@2.0.21 | 9 | 9 |
| EC05-EDITOR-P41 | thiserror-impl@1.0.69 | registry | normal_only | — | editor@0.1.0 -> floom@0.2.0 -> floom-platform-desktop@0.2.0 -> floem-winit@25.10.0 -> floem-winit-android@25.10.0 -> ndk@0.9.0 -> thiserror@1.0.69 -> thiserror-impl@1.0.69 | 1 | 1 |
| EC05-EDITOR-P42 | thiserror-impl@2.0.21 | registry | build; normal_only | — | editor@0.1.0 -> floom@0.2.0 -> floom-renderer-vello@0.2.0 -> vello@0.7.0 -> thiserror@2.0.21 -> thiserror-impl@2.0.21 | 1 | 1 |
| EC05-EDITOR-P43 | windows@0.58.0 | registry | dev; normal_only | cfg(target_os = "windows"); cfg(windows) | ide@0.1.0 -> floom-text@0.2.0 -> fontique@0.7.0 -> windows@0.58.0 | 3 | 3 |
| EC05-EDITOR-P44 | windows@0.62.2 | registry | normal_only | — | editor@0.1.0 -> floom@0.2.0 -> floom-platform-desktop@0.2.0 -> accesskit_windows@0.34.0 -> windows@0.62.2 | 1 | 1 |
| EC05-EDITOR-P45 | windows-core@0.58.0 | registry | dev; normal_only | cfg(target_os = "windows"); cfg(windows) | ide@0.1.0 -> floom-text@0.2.0 -> fontique@0.7.0 -> windows-core@0.58.0 | 3 | 3 |
| EC05-EDITOR-P46 | windows-core@0.62.2 | registry | normal_only | — | editor@0.1.0 -> floom@0.2.0 -> floom-platform-desktop@0.2.0 -> accesskit_windows@0.34.0 -> windows-core@0.62.2 | 5 | 5 |
| EC05-EDITOR-P47 | windows-implement@0.58.0 | registry | dev; normal_only | — | ide@0.1.0 -> floom-text@0.2.0 -> fontique@0.7.0 -> windows-core@0.58.0 -> windows-implement@0.58.0 | 1 | 1 |
| EC05-EDITOR-P48 | windows-implement@0.60.2 | registry | normal_only | — | editor@0.1.0 -> floom@0.2.0 -> floom-platform-desktop@0.2.0 -> accesskit_windows@0.34.0 -> windows-core@0.62.2 -> windows-implement@0.60.2 | 1 | 1 |
| EC05-EDITOR-P49 | windows-interface@0.58.0 | registry | dev; normal_only | — | ide@0.1.0 -> floom-text@0.2.0 -> fontique@0.7.0 -> windows-core@0.58.0 -> windows-interface@0.58.0 | 1 | 1 |
| EC05-EDITOR-P50 | windows-interface@0.59.3 | registry | normal_only | — | editor@0.1.0 -> floom@0.2.0 -> floom-platform-desktop@0.2.0 -> accesskit_windows@0.34.0 -> windows-core@0.62.2 -> windows-interface@0.59.3 | 1 | 1 |
| EC05-EDITOR-P51 | windows-link@0.100.0 | registry | normal_only | cfg(windows) | editor@0.1.0 -> floom@0.2.0 -> floom-platform-desktop@0.2.0 -> floem-winit@25.10.0 -> floem-winit-android@25.10.0 -> android-activity@0.6.2 -> jni@0.22.5 -> windows-link@0.100.0 | 1 | 1 |
| EC05-EDITOR-P52 | windows-link@0.101.0 | registry | normal_only | — | editor@0.1.0 -> floom@0.2.0 -> floom-platform-desktop@0.2.0 -> floem-winit@25.10.0 -> rustix@1.1.7 -> windows-sys@0.101.0 -> windows-link@0.101.0 | 1 | 1 |
| EC05-EDITOR-P53 | windows-link@0.2.1 | registry | build; dev; normal_only | cfg(windows) | editor@0.1.0 -> floom@0.2.0 -> floom-platform-desktop@0.2.0 -> windows-sys@0.61.2 -> windows-link@0.2.1 | 10 | 10 |
| EC05-EDITOR-P54 | windows-result@0.2.0 | registry | dev; normal_only | — | ide@0.1.0 -> floom-text@0.2.0 -> fontique@0.7.0 -> windows-core@0.58.0 -> windows-result@0.2.0 | 2 | 2 |
| EC05-EDITOR-P55 | windows-result@0.4.1 | registry | normal_only | — | editor@0.1.0 -> floom@0.2.0 -> floom-platform-desktop@0.2.0 -> accesskit_windows@0.34.0 -> windows-core@0.62.2 -> windows-result@0.4.1 | 1 | 1 |
| EC05-EDITOR-P56 | windows-strings@0.1.0 | registry | dev; normal_only | — | ide@0.1.0 -> floom-text@0.2.0 -> fontique@0.7.0 -> windows-core@0.58.0 -> windows-strings@0.1.0 | 1 | 1 |
| EC05-EDITOR-P57 | windows-strings@0.5.1 | registry | normal_only | — | editor@0.1.0 -> floom@0.2.0 -> floom-platform-desktop@0.2.0 -> accesskit_windows@0.34.0 -> windows-core@0.62.2 -> windows-strings@0.5.1 | 1 | 1 |
| EC05-EDITOR-P58 | windows-sys@0.101.0 | registry | normal_only | cfg(windows) | editor@0.1.0 -> floom@0.2.0 -> floom-platform-desktop@0.2.0 -> floem-winit@25.10.0 -> rustix@1.1.7 -> windows-sys@0.101.0 | 2 | 2 |
| EC05-EDITOR-P59 | windows-sys@0.59.0 | registry | normal_only | — | editor@0.1.0 -> floom@0.2.0 -> floom-platform-desktop@0.2.0 -> floem-winit@25.10.0 -> floem-winit-win32@25.10.0 -> windows-sys@0.59.0 | 1 | 1 |
| EC05-EDITOR-P60 | windows-sys@0.61.2 | registry | build; normal_only | cfg(target_os = "windows"); cfg(windows) | editor@0.1.0 -> floom@0.2.0 -> floom-platform-desktop@0.2.0 -> windows-sys@0.61.2 | 3 | 3 |
### floom-plugins

| Item ID | Package@version | Source category | Path contexts | Target expression(s) | Shortest path from a workspace member | Declared constraints | Incoming parents |
|---|---|---|---|---|---|---|---|
| EC05-PLUGINS-P01 | getrandom@0.3.4 | registry | normal_only | — | floom-plugin-background-work@0.2.0 -> floom-platform-android@0.2.0 -> floem-winit@25.10.0 -> floem-winit-wayland@25.10.0 -> ahash@0.8.12 -> getrandom@0.3.4 | 1 | 1 |
| EC05-PLUGINS-P02 | getrandom@0.4.3 | registry | build; normal_only | cfg(any(unix, windows, target_os = "wasi")); cfg(windows) | floom-plugin-background-work@0.2.0 -> cc@1.10.0 -> jobserver@0.1.35 -> getrandom@0.4.3 | 2 | 2 |
| EC05-PLUGINS-P03 | jni-sys@0.3.1 | registry | normal_only | — | floom-plugin-background-work@0.2.0 -> floom-platform-android@0.2.0 -> ndk@0.9.0 -> jni-sys@0.3.1 | 2 | 2 |
| EC05-PLUGINS-P04 | jni-sys@0.4.1 | registry | normal_only | — | floom-plugin-background-work@0.2.0 -> jni@0.22.4 -> jni-sys@0.4.1 | 2 | 2 |
| EC05-PLUGINS-P05 | r-efi@5.3.0 | registry | normal_only | cfg(all(target_os = "uefi", getrandom_backend = "efi_rng")) | floom-plugin-background-work@0.2.0 -> floom-platform-android@0.2.0 -> floem-winit@25.10.0 -> floem-winit-wayland@25.10.0 -> ahash@0.8.12 -> getrandom@0.3.4 -> r-efi@5.3.0 | 1 | 1 |
| EC05-PLUGINS-P06 | r-efi@6.0.0 | registry | build; normal_only | cfg(all(target_os = "uefi", getrandom_backend = "efi_rng")) | floom-plugin-background-work@0.2.0 -> cc@1.10.0 -> jobserver@0.1.35 -> getrandom@0.4.3 -> r-efi@6.0.0 | 1 | 1 |
| EC05-PLUGINS-P07 | redox_syscall@0.5.18 | registry | normal_only | — | floom-plugin-background-work@0.2.0 -> floom-platform-android@0.2.0 -> floem-winit@25.10.0 -> floem-winit-orbital@25.10.0 -> redox_syscall@0.5.18 | 1 | 1 |
| EC05-PLUGINS-P08 | redox_syscall@0.9.5 | registry | normal_only | — | floom-plugin-paths@0.2.0 -> dirs@6.0.0 -> dirs-sys@0.5.0 -> redox_users@0.5.3 -> libredox@0.1.25 -> redox_syscall@0.9.5 | 1 | 1 |
| EC05-PLUGINS-P09 | syn@2.0.119 | registry | proc_macro_dependency | — | floom-plugin-background-work@0.2.0 -> jni@0.22.4 -> jni-macros@0.22.4 -> syn@2.0.119 | 8 | 8 |
| EC05-PLUGINS-P10 | syn@3.0.9 | registry | normal_only; proc_macro_dependency | — | floom-plugin-tray@0.2.0 -> serde@1.0.229 -> serde_derive@1.0.229 -> syn@3.0.9 | 9 | 9 |
| EC05-PLUGINS-P11 | thiserror@1.0.69 | registry | normal_only | — | floom-plugin-background-work@0.2.0 -> floom-platform-android@0.2.0 -> ndk@0.9.0 -> thiserror@1.0.69 | 1 | 1 |
| EC05-PLUGINS-P12 | thiserror@2.0.21 | registry | normal_only | — | floom-plugin-background-work@0.2.0 -> jni@0.22.4 -> thiserror@2.0.21 | 4 | 4 |
| EC05-PLUGINS-P13 | thiserror-impl@1.0.69 | registry | normal_only | — | floom-plugin-background-work@0.2.0 -> floom-platform-android@0.2.0 -> ndk@0.9.0 -> thiserror@1.0.69 -> thiserror-impl@1.0.69 | 1 | 1 |
| EC05-PLUGINS-P14 | thiserror-impl@2.0.21 | registry | normal_only | — | floom-plugin-background-work@0.2.0 -> jni@0.22.4 -> thiserror@2.0.21 -> thiserror-impl@2.0.21 | 1 | 1 |
| EC05-PLUGINS-P15 | windows-sys@0.59.0 | registry | normal_only | — | floom-plugin-background-work@0.2.0 -> floom-platform-android@0.2.0 -> floem-winit@25.10.0 -> floem-winit-win32@25.10.0 -> windows-sys@0.59.0 | 1 | 1 |
| EC05-PLUGINS-P16 | windows-sys@0.61.2 | registry | build; normal_only | cfg(target_os = "windows"); cfg(windows) | floom-plugin-file-dialog@0.2.0 -> windows-sys@0.61.2 | 19 | 19 |


## 6. Limits

Paths are graph-derived from metadata and can include dev-only, target-conditional, or otherwise non-host paths. The analyzer does not prove path necessity, actual target selection, compilation, runtime presence, or absence of other paths (only one shortest path is shown per item, while incoming edges are retained in raw JSON). No build/test/Cargo resolution was performed for EC-05.
