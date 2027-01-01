# EC-05 — Duplicate Package Inventory

## 1. Method and definitions

This inventory was produced by read-only parsing of existing D-03 `cargo metadata --locked` outputs and the four controlled lockfiles. No Cargo command was run for EC-05. Each duplicate record has a stable trace ID `EC05-<WS>-Pnn`; each duplicate-name group has `EC05-<WS>-Gnn`. The raw file `raw/duplicate-package-inventory.json` records for every item: workspace, group ID, package name, version, Package ID, source, source category, manifest path, targets/roles, features, incoming edges, constraints, shortest path, and EC-01/EC-02/EC-03/EC-04 cross-references.

A **duplicate name group** is a set of two or more package records within one lockfile/metadata graph that share the same package name but differ by at least one of `(version, source)`. It is not a claim that the packages are redundant, unused, insecure, or removable. In particular:

- **Multi-version** means the same name appears at different versions.
- **Same-version, multiple-source** means the same name and version appear with different source identities (`source`/Package ID); `dpi@0.1.2` is the only such case in EC-05.
- **Extra records** are `records - 1` for a group. Across the four workspaces, 76 duplicate-name groups contain 160 records (84 extra records over one record per group). This is a count of package records, not a count of installations or build executions.

## 2. Reconciliation with lockfiles and D-03

| Workspace | D-03 multiversion names | EC-05 groups | EC-05 records | Lock dup groups | Lock dup records | Lock keys = metadata keys | Lock-only packages | Metadata-only packages |
|---|---|---|---|---|---|---|---|---|
| Root | 35 | 36 | 74 | 36 | 74 | True | [['floom-winit-ohos', '0.4.11', None]] | [] |
| floom-ui | 5 | 5 | 10 | 5 | 10 | True | [] | [] |
| floom-editor | 26 | 27 | 60 | 27 | 60 | True | [] | [] |
| floom-plugins | 8 | 8 | 16 | 8 | 16 | True | [] | [] |

Notes:

- All four lockfiles and metadata graphs agree on the duplicate key sets (`lock_duplicate_keys_equal_metadata: true`).
- Root has one lock-only package `floom-winit-ohos@0.4.11` that is outside the duplicate-name groups; it is not a duplicate. No metadata-only package exists.
- D-03's multiversion duplicate-name list contains 35 names for Root and 26 for `floom-editor`; EC-05 groups add `dpi@0.1.2` in each because it is a same-version, path-vs-registry source duplicate. `floom-ui` (5) and `floom-plugins` (8) match D-03 counts.

## 3. Group-level traceable inventory

Each row below is traceable to its item records in `raw/duplicate-package-inventory.json`; full per-item paths are in `dependency-path-analysis.md` and `raw/dependency-paths.json`. `Path contexts` are the kinds observed along at least one path from a workspace member (a path may contain several contexts).

| Group ID | Package | Versions | Source categories | Item IDs (records) | Records | Target-cond. items | Build-edge items | Direct ws-member items | Path contexts | Classification / D-03 note |
|---|---|---|---|---|---|---|---|---|---|---|
| EC05-ROOT-G01 | bitflags | 1.3.2; 2.11.0 | registry | EC05-ROOT-P01; EC05-ROOT-P02 | 2 | 0 | 0 | 1 | build; build+dev; dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-ROOT-G02 | block2 | 0.5.1; 0.6.2 | registry | EC05-ROOT-P03; EC05-ROOT-P04 | 2 | 1 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-ROOT-G03 | dpi | 0.1.2 | path; registry | EC05-ROOT-P05; EC05-ROOT-P06 | 2 | 0 | 0 | 1 | normal_only | same version, multiple sources — not in D-03 multiversion list; same-version source divergence |
| EC05-ROOT-G04 | foldhash | 0.1.5; 0.2.0 | registry | EC05-ROOT-P07; EC05-ROOT-P08 | 2 | 0 | 0 | 0 | build; build+dev; dev; normal_only; proc_macro_dependency | multi-version — D-03 multiversion listed |
| EC05-ROOT-G05 | font-types | 0.10.1; 0.11.0 | registry | EC05-ROOT-P09; EC05-ROOT-P10 | 2 | 0 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-ROOT-G06 | hashbrown | 0.14.5; 0.15.5; 0.16.1 | registry | EC05-ROOT-P11; EC05-ROOT-P12; EC05-ROOT-P13 | 3 | 0 | 0 | 0 | build; build+dev; dev; normal_only; proc_macro_dependency | multi-version — D-03 multiversion listed |
| EC05-ROOT-G07 | itertools | 0.13.0; 0.14.0 | registry | EC05-ROOT-P14; EC05-ROOT-P15 | 2 | 0 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-ROOT-G08 | jni | 0.21.1; 0.22.4 | registry | EC05-ROOT-P16; EC05-ROOT-P17 | 2 | 1 | 0 | 1 | normal_only | multi-version — D-03 multiversion listed |
| EC05-ROOT-G09 | jni-sys | 0.3.0; 0.4.1 | registry | EC05-ROOT-P18; EC05-ROOT-P19 | 2 | 0 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-ROOT-G10 | objc2 | 0.5.3; 0.6.4 | registry | EC05-ROOT-P20; EC05-ROOT-P21 | 2 | 1 | 0 | 1 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-ROOT-G11 | objc2-app-kit | 0.2.2; 0.3.2 | registry | EC05-ROOT-P22; EC05-ROOT-P23 | 2 | 1 | 0 | 1 | normal_only | multi-version — D-03 multiversion listed |
| EC05-ROOT-G12 | objc2-foundation | 0.2.2; 0.3.2 | registry | EC05-ROOT-P24; EC05-ROOT-P25 | 2 | 1 | 0 | 1 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-ROOT-G13 | png | 0.17.16; 0.18.1 | registry | EC05-ROOT-P26; EC05-ROOT-P27 | 2 | 0 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-ROOT-G14 | read-fonts | 0.35.0; 0.37.0 | registry | EC05-ROOT-P28; EC05-ROOT-P29 | 2 | 0 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-ROOT-G15 | redox_syscall | 0.5.18; 0.9.1 | registry | EC05-ROOT-P30; EC05-ROOT-P31 | 2 | 1 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-ROOT-G16 | rustc-hash | 1.1.0; 2.1.1 | registry | EC05-ROOT-P32; EC05-ROOT-P33 | 2 | 0 | 0 | 1 | build; build+dev; dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-ROOT-G17 | siphasher | 0.3.11; 1.0.4 | registry | EC05-ROOT-P34; EC05-ROOT-P35 | 2 | 0 | 0 | 0 | normal_only; proc_macro_dependency | multi-version — D-03 multiversion listed |
| EC05-ROOT-G18 | skrifa | 0.37.0; 0.40.0 | registry | EC05-ROOT-P36; EC05-ROOT-P37 | 2 | 0 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-ROOT-G19 | syn | 2.0.117; 3.0.9 | registry | EC05-ROOT-P38; EC05-ROOT-P39 | 2 | 0 | 0 | 0 | build+dev+proc_macro_dependency; build+proc_macro_dependency; dev+proc_macro_dependency; proc_macro_dependency | multi-version — D-03 multiversion listed |
| EC05-ROOT-G20 | thiserror | 1.0.69; 2.0.18 | registry | EC05-ROOT-P40; EC05-ROOT-P41 | 2 | 0 | 1 | 0 | build; build+dev; dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-ROOT-G21 | thiserror-impl | 1.0.69; 2.0.18 | registry | EC05-ROOT-P42; EC05-ROOT-P43 | 2 | 0 | 0 | 0 | build; build+dev; dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-ROOT-G22 | windows | 0.58.0; 0.62.2 | registry | EC05-ROOT-P44; EC05-ROOT-P45 | 2 | 1 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-ROOT-G23 | windows-core | 0.58.0; 0.62.2 | registry | EC05-ROOT-P46; EC05-ROOT-P47 | 2 | 1 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-ROOT-G24 | windows-implement | 0.58.0; 0.60.2 | registry | EC05-ROOT-P48; EC05-ROOT-P49 | 2 | 0 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-ROOT-G25 | windows-interface | 0.58.0; 0.59.3 | registry | EC05-ROOT-P50; EC05-ROOT-P51 | 2 | 0 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-ROOT-G26 | windows-result | 0.2.0; 0.4.1 | registry | EC05-ROOT-P52; EC05-ROOT-P53 | 2 | 0 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-ROOT-G27 | windows-strings | 0.1.0; 0.5.1 | registry | EC05-ROOT-P54; EC05-ROOT-P55 | 2 | 0 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-ROOT-G28 | windows-sys | 0.45.0; 0.59.0; 0.61.2 | registry | EC05-ROOT-P56; EC05-ROOT-P57; EC05-ROOT-P58 | 3 | 2 | 0 | 1 | build; build+dev; dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-ROOT-G29 | windows-targets | 0.42.2; 0.52.6 | registry | EC05-ROOT-P59; EC05-ROOT-P60 | 2 | 1 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-ROOT-G30 | windows_aarch64_gnullvm | 0.42.2; 0.52.6 | registry | EC05-ROOT-P61; EC05-ROOT-P62 | 2 | 2 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-ROOT-G31 | windows_aarch64_msvc | 0.42.2; 0.52.6 | registry | EC05-ROOT-P63; EC05-ROOT-P64 | 2 | 2 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-ROOT-G32 | windows_i686_gnu | 0.42.2; 0.52.6 | registry | EC05-ROOT-P65; EC05-ROOT-P66 | 2 | 2 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-ROOT-G33 | windows_i686_msvc | 0.42.2; 0.52.6 | registry | EC05-ROOT-P67; EC05-ROOT-P68 | 2 | 2 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-ROOT-G34 | windows_x86_64_gnu | 0.42.2; 0.52.6 | registry | EC05-ROOT-P69; EC05-ROOT-P70 | 2 | 2 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-ROOT-G35 | windows_x86_64_gnullvm | 0.42.2; 0.52.6 | registry | EC05-ROOT-P71; EC05-ROOT-P72 | 2 | 2 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-ROOT-G36 | windows_x86_64_msvc | 0.42.2; 0.52.6 | registry | EC05-ROOT-P73; EC05-ROOT-P74 | 2 | 2 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-UI-G01 | font-types | 0.10.1; 0.12.2 | registry | EC05-UI-P01; EC05-UI-P02 | 2 | 0 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-UI-G02 | miniz_oxide | 0.8.9; 0.9.1 | registry | EC05-UI-P03; EC05-UI-P04 | 2 | 0 | 0 | 0 | dev | multi-version — D-03 multiversion listed |
| EC05-UI-G03 | read-fonts | 0.35.0; 0.41.0 | registry | EC05-UI-P05; EC05-UI-P06 | 2 | 0 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-UI-G04 | skrifa | 0.37.0; 0.44.0 | registry | EC05-UI-P07; EC05-UI-P08 | 2 | 0 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-UI-G05 | syn | 2.0.119; 3.0.3 | registry | EC05-UI-P09; EC05-UI-P10 | 2 | 0 | 0 | 0 | dev+proc_macro_dependency; proc_macro_dependency | multi-version — D-03 multiversion listed |
| EC05-EDITOR-G01 | bitflags | 1.3.2; 2.13.2 | registry | EC05-EDITOR-P01; EC05-EDITOR-P02 | 2 | 0 | 0 | 1 | build; dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-EDITOR-G02 | block2 | 0.5.1; 0.6.2 | registry | EC05-EDITOR-P03; EC05-EDITOR-P04 | 2 | 1 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-EDITOR-G03 | dpi | 0.1.2 | path; registry | EC05-EDITOR-P05; EC05-EDITOR-P06 | 2 | 0 | 0 | 0 | normal_only | same version, multiple sources — not in D-03 multiversion list; same-version source divergence |
| EC05-EDITOR-G04 | foldhash | 0.1.5; 0.2.0 | registry | EC05-EDITOR-P07; EC05-EDITOR-P08 | 2 | 0 | 0 | 0 | build; dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-EDITOR-G05 | font-types | 0.10.1; 0.11.3; 0.12.7 | registry | EC05-EDITOR-P09; EC05-EDITOR-P10; EC05-EDITOR-P11 | 3 | 0 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-EDITOR-G06 | hashbrown | 0.15.5; 0.16.1; 0.17.2 | registry | EC05-EDITOR-P12; EC05-EDITOR-P13; EC05-EDITOR-P14 | 3 | 0 | 0 | 0 | build; dev; normal_only; proc_macro_dependency | multi-version — D-03 multiversion listed |
| EC05-EDITOR-G07 | jni-sys | 0.3.1; 0.4.1 | registry | EC05-EDITOR-P15; EC05-EDITOR-P16 | 2 | 0 | 0 | 0 | normal_only | multi-version — D-03 multiversion listed |
| EC05-EDITOR-G08 | miniz_oxide | 0.8.9; 0.9.1 | registry | EC05-EDITOR-P17; EC05-EDITOR-P18 | 2 | 0 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-EDITOR-G09 | objc2 | 0.5.3; 0.6.5 | registry | EC05-EDITOR-P19; EC05-EDITOR-P20 | 2 | 1 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-EDITOR-G10 | objc2-app-kit | 0.2.2; 0.3.2 | registry | EC05-EDITOR-P21; EC05-EDITOR-P22 | 2 | 1 | 0 | 0 | normal_only | multi-version — D-03 multiversion listed |
| EC05-EDITOR-G11 | objc2-foundation | 0.2.2; 0.3.2 | registry | EC05-EDITOR-P23; EC05-EDITOR-P24 | 2 | 1 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-EDITOR-G12 | png | 0.17.16; 0.18.1 | registry | EC05-EDITOR-P25; EC05-EDITOR-P26 | 2 | 0 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-EDITOR-G13 | read-fonts | 0.35.0; 0.37.0; 0.47.0 | registry | EC05-EDITOR-P27; EC05-EDITOR-P28; EC05-EDITOR-P29 | 3 | 0 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-EDITOR-G14 | redox_syscall | 0.5.18; 0.9.5 | registry | EC05-EDITOR-P30; EC05-EDITOR-P31 | 2 | 1 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-EDITOR-G15 | rustc-hash | 1.1.0; 2.1.5 | registry | EC05-EDITOR-P32; EC05-EDITOR-P33 | 2 | 0 | 0 | 0 | build; dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-EDITOR-G16 | skrifa | 0.37.0; 0.40.0; 0.50.0 | registry | EC05-EDITOR-P34; EC05-EDITOR-P35; EC05-EDITOR-P36 | 3 | 0 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-EDITOR-G17 | syn | 2.0.119; 3.0.10 | registry | EC05-EDITOR-P37; EC05-EDITOR-P38 | 2 | 0 | 0 | 0 | build+proc_macro_dependency; dev+proc_macro_dependency; proc_macro_dependency | multi-version — D-03 multiversion listed |
| EC05-EDITOR-G18 | thiserror | 1.0.69; 2.0.21 | registry | EC05-EDITOR-P39; EC05-EDITOR-P40 | 2 | 0 | 1 | 0 | build; normal_only | multi-version — D-03 multiversion listed |
| EC05-EDITOR-G19 | thiserror-impl | 1.0.69; 2.0.21 | registry | EC05-EDITOR-P41; EC05-EDITOR-P42 | 2 | 0 | 0 | 0 | build; normal_only | multi-version — D-03 multiversion listed |
| EC05-EDITOR-G20 | windows | 0.58.0; 0.62.2 | registry | EC05-EDITOR-P43; EC05-EDITOR-P44 | 2 | 1 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-EDITOR-G21 | windows-core | 0.58.0; 0.62.2 | registry | EC05-EDITOR-P45; EC05-EDITOR-P46 | 2 | 1 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-EDITOR-G22 | windows-implement | 0.58.0; 0.60.2 | registry | EC05-EDITOR-P47; EC05-EDITOR-P48 | 2 | 0 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-EDITOR-G23 | windows-interface | 0.58.0; 0.59.3 | registry | EC05-EDITOR-P49; EC05-EDITOR-P50 | 2 | 0 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-EDITOR-G24 | windows-link | 0.100.0; 0.101.0; 0.2.1 | registry | EC05-EDITOR-P51; EC05-EDITOR-P52; EC05-EDITOR-P53 | 3 | 2 | 0 | 0 | build; dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-EDITOR-G25 | windows-result | 0.2.0; 0.4.1 | registry | EC05-EDITOR-P54; EC05-EDITOR-P55 | 2 | 0 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-EDITOR-G26 | windows-strings | 0.1.0; 0.5.1 | registry | EC05-EDITOR-P56; EC05-EDITOR-P57 | 2 | 0 | 0 | 0 | dev; normal_only | multi-version — D-03 multiversion listed |
| EC05-EDITOR-G27 | windows-sys | 0.101.0; 0.59.0; 0.61.2 | registry | EC05-EDITOR-P58; EC05-EDITOR-P59; EC05-EDITOR-P60 | 3 | 2 | 0 | 0 | build; normal_only | multi-version — D-03 multiversion listed |
| EC05-PLUGINS-G01 | getrandom | 0.3.4; 0.4.3 | registry | EC05-PLUGINS-P01; EC05-PLUGINS-P02 | 2 | 1 | 0 | 0 | build; normal_only | multi-version — D-03 multiversion listed |
| EC05-PLUGINS-G02 | jni-sys | 0.3.1; 0.4.1 | registry | EC05-PLUGINS-P03; EC05-PLUGINS-P04 | 2 | 0 | 0 | 0 | normal_only | multi-version — D-03 multiversion listed |
| EC05-PLUGINS-G03 | r-efi | 5.3.0; 6.0.0 | registry | EC05-PLUGINS-P05; EC05-PLUGINS-P06 | 2 | 2 | 0 | 0 | build; normal_only | multi-version — D-03 multiversion listed |
| EC05-PLUGINS-G04 | redox_syscall | 0.5.18; 0.9.5 | registry | EC05-PLUGINS-P07; EC05-PLUGINS-P08 | 2 | 0 | 0 | 0 | normal_only | multi-version — D-03 multiversion listed |
| EC05-PLUGINS-G05 | syn | 2.0.119; 3.0.9 | registry | EC05-PLUGINS-P09; EC05-PLUGINS-P10 | 2 | 0 | 0 | 0 | normal_only; proc_macro_dependency | multi-version — D-03 multiversion listed |
| EC05-PLUGINS-G06 | thiserror | 1.0.69; 2.0.21 | registry | EC05-PLUGINS-P11; EC05-PLUGINS-P12 | 2 | 0 | 0 | 0 | normal_only | multi-version — D-03 multiversion listed |
| EC05-PLUGINS-G07 | thiserror-impl | 1.0.69; 2.0.21 | registry | EC05-PLUGINS-P13; EC05-PLUGINS-P14 | 2 | 0 | 0 | 0 | normal_only | multi-version — D-03 multiversion listed |
| EC05-PLUGINS-G08 | windows-sys | 0.59.0; 0.61.2 | registry | EC05-PLUGINS-P15; EC05-PLUGINS-P16 | 2 | 1 | 0 | 1 | build; normal_only | multi-version — D-03 multiversion listed |

## 4. Cross-workspace identity summary

- Duplicate-name union: **40 names**.
- Names appearing in more than one workspace: **39**; names appearing in only one workspace: `r-efi` (Plugins).
- Names with version differences across workspaces: **38**.
- Source-category differences across workspaces: **1** (`dpi`; Root/Editor path+registry, Plugins Git pin).
- Shared `(name, version, source)` identities: **64**; among those, **7** have differing resolved default feature sets: `getrandom@0.3.4`, `objc2-app-kit@0.3.2`, `objc2-foundation@0.3.2`, `syn@2.0.119`, `syn@3.0.9`, `windows@0.58.0`, `windows-sys@0.61.2`.
- The cross-workspace list uses all occurrences of names in the union, including a workspace where that name appears only once; it is a comparison view, not a statement that every occurrence is duplicated within its own workspace.

## 5. Limitations

Lock/metadata identity and counts are verified facts of the supplied locked evidence. They do not establish that a package is actually built, linked, executed, reachable on a target, or legally/security-compatible. Source equivalence for `dpi` is not established. No remediation is implied.
