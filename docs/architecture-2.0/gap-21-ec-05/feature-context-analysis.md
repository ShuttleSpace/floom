# EC-05 — Feature Context Analysis

## 1. Evidence basis and rule

Feature facts come from D-03 `cargo metadata --locked` resolve-node `features` lists and package manifest feature tables. This is **one recorded default resolution per workspace**; EC-05 did not run `cargo metadata --all-features`, a per-target resolution, or any build. Therefore:

- `resolved_features` records features present in that default resolve graph; it is not an all-features inventory.
- An empty `resolved_features` list does not prove the package has no features, only that none were recorded in that resolve.
- Presence of the literal feature name `default` in resolved features is recorded as `default_feature_enabled`; it is a metadata observation, not a general proof that all default features are enabled or disabled. `default_feature_definition` records the package's declared default feature list where available.
- Differences among declared feature names, default definitions, or resolved lists show that contexts differ; they do not establish incompatibility, vulnerability, or a safe unification.

## 2. Workspace feature summary

| Workspace | Duplicate items | Resolved-feature-diff groups | Items with empty resolved features | Groups where literal `default` presence differs | Groups where default definition differs | Groups where declared feature names differ |
|---|---|---|---|---|---|---|
| Root | 74 | 16 | 30 | 10 | 6 | 13 |
| floom-ui | 10 | 2 | 0 | 0 | 1 | 1 |
| floom-editor | 60 | 17 | 17 | 11 | 6 | 14 |
| floom-plugins | 16 | 5 | 7 | 2 | 2 | 5 |

No duplicate item has a missing resolve node (`resolve_node_present` true for all 160 items). Root/Editor/Plugins have items with empty resolved feature lists; `floom-ui` has none empty. No all-features or target-specific feature resolution exists in D-03, so all-features/target feature activation is `NOT VERIFIED`.

## 3. Group-level resolved-feature differences

These are groups where duplicate records do not share the same recorded resolved feature list. Raw JSON contains the full feature-name lists for each item.

| Workspace | Group ID | Package | Versions (resolved feature count) | Item IDs |
|---|---|---|---|---|
| Root | EC05-ROOT-G01 | bitflags | 1.3.2 (1 feat); 2.11.0 (1 feat) | EC05-ROOT-P01, EC05-ROOT-P02 |
| Root | EC05-ROOT-G02 | block2 | 0.5.1 (2 feat); 0.6.2 (3 feat) | EC05-ROOT-P03, EC05-ROOT-P04 |
| Root | EC05-ROOT-G03 | dpi | 0.1.2 (2 feat); 0.1.2 (1 feat) | EC05-ROOT-P05, EC05-ROOT-P06 |
| Root | EC05-ROOT-G06 | hashbrown | 0.14.5 (4 feat); 0.15.5 (1 feat); 0.16.1 (6 feat) | EC05-ROOT-P11, EC05-ROOT-P12, EC05-ROOT-P13 |
| Root | EC05-ROOT-G10 | objc2 | 0.5.3 (3 feat); 0.6.4 (4 feat) | EC05-ROOT-P20, EC05-ROOT-P21 |
| Root | EC05-ROOT-G11 | objc2-app-kit | 0.2.2 (13 feat); 0.3.2 (38 feat) | EC05-ROOT-P22, EC05-ROOT-P23 |
| Root | EC05-ROOT-G12 | objc2-foundation | 0.2.2 (23 feat); 0.3.2 (47 feat) | EC05-ROOT-P24, EC05-ROOT-P25 |
| Root | EC05-ROOT-G14 | read-fonts | 0.35.0 (2 feat); 0.37.0 (1 feat) | EC05-ROOT-P28, EC05-ROOT-P29 |
| Root | EC05-ROOT-G16 | rustc-hash | 1.1.0 (0 feat); 2.1.1 (2 feat) | EC05-ROOT-P32, EC05-ROOT-P33 |
| Root | EC05-ROOT-G18 | skrifa | 0.37.0 (1 feat); 0.40.0 (2 feat) | EC05-ROOT-P36, EC05-ROOT-P37 |
| Root | EC05-ROOT-G19 | syn | 2.0.117 (11 feat); 3.0.9 (9 feat) | EC05-ROOT-P38, EC05-ROOT-P39 |
| Root | EC05-ROOT-G20 | thiserror | 1.0.69 (0 feat); 2.0.18 (2 feat) | EC05-ROOT-P40, EC05-ROOT-P41 |
| Root | EC05-ROOT-G22 | windows | 0.58.0 (26 feat); 0.62.2 (17 feat) | EC05-ROOT-P44, EC05-ROOT-P45 |
| Root | EC05-ROOT-G26 | windows-result | 0.2.0 (2 feat); 0.4.1 (1 feat) | EC05-ROOT-P52, EC05-ROOT-P53 |
| Root | EC05-ROOT-G27 | windows-strings | 0.1.0 (2 feat); 0.5.1 (1 feat) | EC05-ROOT-P54, EC05-ROOT-P55 |
| Root | EC05-ROOT-G28 | windows-sys | 0.45.0 (3 feat); 0.59.0 (32 feat); 0.61.2 (24 feat) | EC05-ROOT-P56, EC05-ROOT-P57, EC05-ROOT-P58 |
| floom-ui | EC05-UI-G03 | read-fonts | 0.35.0 (2 feat); 0.41.0 (1 feat) | EC05-UI-P05, EC05-UI-P06 |
| floom-ui | EC05-UI-G05 | syn | 2.0.119 (7 feat); 3.0.3 (6 feat) | EC05-UI-P09, EC05-UI-P10 |
| floom-editor | EC05-EDITOR-G01 | bitflags | 1.3.2 (1 feat); 2.13.2 (1 feat) | EC05-EDITOR-P01, EC05-EDITOR-P02 |
| floom-editor | EC05-EDITOR-G02 | block2 | 0.5.1 (2 feat); 0.6.2 (3 feat) | EC05-EDITOR-P03, EC05-EDITOR-P04 |
| floom-editor | EC05-EDITOR-G03 | dpi | 0.1.2 (2 feat); 0.1.2 (1 feat) | EC05-EDITOR-P05, EC05-EDITOR-P06 |
| floom-editor | EC05-EDITOR-G06 | hashbrown | 0.15.5 (1 feat); 0.16.1 (6 feat); 0.17.2 (0 feat) | EC05-EDITOR-P12, EC05-EDITOR-P13, EC05-EDITOR-P14 |
| floom-editor | EC05-EDITOR-G07 | jni-sys | 0.3.1 (1 feat); 0.4.1 (0 feat) | EC05-EDITOR-P15, EC05-EDITOR-P16 |
| floom-editor | EC05-EDITOR-G09 | objc2 | 0.5.3 (3 feat); 0.6.5 (4 feat) | EC05-EDITOR-P19, EC05-EDITOR-P20 |
| floom-editor | EC05-EDITOR-G10 | objc2-app-kit | 0.2.2 (13 feat); 0.3.2 (38 feat) | EC05-EDITOR-P21, EC05-EDITOR-P22 |
| floom-editor | EC05-EDITOR-G11 | objc2-foundation | 0.2.2 (23 feat); 0.3.2 (47 feat) | EC05-EDITOR-P23, EC05-EDITOR-P24 |
| floom-editor | EC05-EDITOR-G13 | read-fonts | 0.35.0 (2 feat); 0.37.0 (1 feat); 0.47.0 (1 feat) | EC05-EDITOR-P27, EC05-EDITOR-P28, EC05-EDITOR-P29 |
| floom-editor | EC05-EDITOR-G15 | rustc-hash | 1.1.0 (0 feat); 2.1.5 (2 feat) | EC05-EDITOR-P32, EC05-EDITOR-P33 |
| floom-editor | EC05-EDITOR-G16 | skrifa | 0.37.0 (1 feat); 0.40.0 (2 feat); 0.50.0 (1 feat) | EC05-EDITOR-P34, EC05-EDITOR-P35, EC05-EDITOR-P36 |
| floom-editor | EC05-EDITOR-G17 | syn | 2.0.119 (8 feat); 3.0.10 (11 feat) | EC05-EDITOR-P37, EC05-EDITOR-P38 |
| floom-editor | EC05-EDITOR-G18 | thiserror | 1.0.69 (0 feat); 2.0.21 (2 feat) | EC05-EDITOR-P39, EC05-EDITOR-P40 |
| floom-editor | EC05-EDITOR-G20 | windows | 0.58.0 (26 feat); 0.62.2 (17 feat) | EC05-EDITOR-P43, EC05-EDITOR-P44 |
| floom-editor | EC05-EDITOR-G25 | windows-result | 0.2.0 (2 feat); 0.4.1 (1 feat) | EC05-EDITOR-P54, EC05-EDITOR-P55 |
| floom-editor | EC05-EDITOR-G26 | windows-strings | 0.1.0 (2 feat); 0.5.1 (1 feat) | EC05-EDITOR-P56, EC05-EDITOR-P57 |
| floom-editor | EC05-EDITOR-G27 | windows-sys | 0.101.0 (17 feat); 0.59.0 (32 feat); 0.61.2 (13 feat) | EC05-EDITOR-P58, EC05-EDITOR-P59, EC05-EDITOR-P60 |
| floom-plugins | EC05-PLUGINS-G01 | getrandom | 0.3.4 (0 feat); 0.4.3 (1 feat) | EC05-PLUGINS-P01, EC05-PLUGINS-P02 |
| floom-plugins | EC05-PLUGINS-G02 | jni-sys | 0.3.1 (1 feat); 0.4.1 (0 feat) | EC05-PLUGINS-P03, EC05-PLUGINS-P04 |
| floom-plugins | EC05-PLUGINS-G05 | syn | 2.0.119 (9 feat); 3.0.9 (11 feat) | EC05-PLUGINS-P09, EC05-PLUGINS-P10 |
| floom-plugins | EC05-PLUGINS-G06 | thiserror | 1.0.69 (0 feat); 2.0.21 (2 feat) | EC05-PLUGINS-P11, EC05-PLUGINS-P12 |
| floom-plugins | EC05-PLUGINS-G08 | windows-sys | 0.59.0 (32 feat); 0.61.2 (40 feat) | EC05-PLUGINS-P15, EC05-PLUGINS-P16 |

Representative observations from the records:

- `bitflags`: Root/Editor `1.3.2` records `default`; `2.11.0`/`2.13.2` records `std`; UI resolves only `2.13.1`.
- `syn`: Root/UI/Editor/Plugins resolve both 2.x and 3.x variants with substantially different feature sets (e.g. `full`/`visit`/`visit-mut` differences); raw JSON lists each set.
- `windows`/`windows-sys`/`objc2*`: feature sets differ heavily by version and platform; they are conditional context, not evidence of a conflict.
- `dpi@0.1.2`: Root/Editor path and registry records differ (`default`, `std` vs `std`), while their source identities also differ.
- `hashbrown@0.17.2` (Editor) and `thiserror@1.0.69` (Root/Editor/Plugins) are among records with empty resolved feature lists; do not interpret this as “no features exist.”

## 4. Cross-workspace shared-identity feature differences

Among 64 shared `(name, version, source)` identities, 7 have workspace-dependent default resolved feature sets:

| Identity | Workspaces | Resolved feature counts by workspace | Source |
|---|---|---|---|
| getrandom@0.3.4 | root, floom-plugins | root: 1, floom-plugins: 0 | registry+https://github.com/rust-lang/crates.io-index |
| objc2-app-kit@0.3.2 | root, floom-editor, floom-plugins | root: 38, floom-editor: 38, floom-plugins: 37 | registry+https://github.com/rust-lang/crates.io-index |
| objc2-foundation@0.3.2 | root, floom-ui, floom-editor, floom-plugins | root: 47, floom-ui: 6, floom-editor: 47, floom-plugins: 44 | registry+https://github.com/rust-lang/crates.io-index |
| syn@3.0.9 | root, floom-plugins | root: 9, floom-plugins: 11 | registry+https://github.com/rust-lang/crates.io-index |
| windows@0.58.0 | root, floom-ui, floom-editor | root: 26, floom-ui: 7, floom-editor: 26 | registry+https://github.com/rust-lang/crates.io-index |
| windows-sys@0.61.2 | root, floom-editor, floom-plugins | root: 24, floom-editor: 13, floom-plugins: 40 | registry+https://github.com/rust-lang/crates.io-index |
| syn@2.0.119 | floom-ui, floom-editor, floom-plugins | floom-ui: 7, floom-editor: 8, floom-plugins: 9 | registry+https://github.com/rust-lang/crates.io-index |

The cross-workspace view includes all occurrences of names in the duplicate-name union; it is not a statement that every listed occurrence is duplicated within its own workspace. Feature-list differences across workspaces may reflect different workspace feature selections or default resolution; the exact cause and target applicability are not proven by the existing evidence.

## 5. Limits

Feature-context evidence is **PARTIAL**. Unverified: all-features resolution, per-target feature resolution, optional dependency activation in each target, feature unification behavior in any actual build, and functional/security consequences. EC-02 all-features package inventories are presence lists, not feature-resolution evidence.
