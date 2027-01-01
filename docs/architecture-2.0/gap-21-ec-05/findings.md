# EC-05 — Consolidated Findings

**Interpretation:** A duplicate package name, a version split, a target condition, or a feature difference is not by itself a vulnerability, defect, or legal problem. EC-05 records static dependency contexts from existing locked evidence. Under D-02, incomplete target/feature/execution evidence retains `Unknown` severity and `PX` priority; evidence gaps are not downgraded to Low. No finding is a confirmed vulnerability, and no dependency cleanup is authorized.

**Summary:** 6 consolidated EC-05 findings. All retain severity `Unknown` and priority `PX`; evidence statuses are bounded static assessments (`PARTIALLY VERIFIED`), not security conclusions. Historical D-03 DUP findings remain unedited.

## EC05-F-01 — Root duplicate dependency context

- **Finding ID:** `EC05-F-01`
- **Workspace / Package:** Root; 36 duplicate-name groups / 74 duplicate package records; 35 multi-version groups plus `dpi@0.1.2` same-version multi-source; 25 target-conditioned items in 17 groups; 8 build-path items; 5 proc-macro-path items; 18 build-script items; 6 proc-macro items.
- **Risk dimension:** `R-08`, `C-01` (D-03 DUP context); no new risk rating is inferred.
- **Raw evidence location:** `raw/duplicate-package-inventory.json`, `raw/target-feature-context.json`, `raw/dependency-paths.json`, `raw/baseline.json`; input D-03 metadata `docs/architecture-2.0/gap-21-d03/raw/root-metadata.out`; D-03 `risk-register.md` `DUP-ROOT-01`.
- **Facts supported by evidence:** Traceable group/item IDs enumerate versions, source categories, target conditions, resolved feature sets, incoming edges/parents, declared constraints, shortest paths, and direct workspace edges. Root lock duplicate keys equal metadata duplicate keys; the only lock-only package (`floom-winit-ohos@0.4.11`) is not a duplicate. `dpi@0.1.2` exists as both vendor Path and Registry records. Examples: `bitflags@1.3.2` via `floom-renderer-vello -> vello -> png` and `bitflags@2.11.0` direct from four workspace members; `thiserror@2.0.18` is the only direct build-incoming-edge item via `vello_shaders@0.7.0`; `syn` 2.0.117/3.0.9 follow different proc-macro paths.
- **Unverified content:** Actual target/feature activation (no all-features or per-target resolution, no target build); whether paths are required in any product build; runtime/build behavior; source equivalence for `dpi`; security/advisory applicability and license compliance; whether any duplicate can be removed/unified.
- **Severity:** `Unknown`.
- **Priority:** `PX`.
- **Current status:** `PARTIALLY VERIFIED` — static inventory, paths, target expressions, and default-resolve features are traceable; activation/execution/risk remains unverified.
- **Recommended follow-up (not authorization to remediate):** if authorized later, compare per-target/per-feature resolution and evaluate duplicate consolidation separately; do not modify manifests, locks, or vendor sources under EC-05.

## EC05-F-02 — floom-ui duplicate dependency context

- **Finding ID:** `EC05-F-02`
- **Workspace / Package:** `floom-ui`; 5 duplicate-name groups / 10 records (`font-types`, `miniz_oxide`, `read-fonts`, `skrifa`, `syn`), all Registry multi-version; 0 target-conditioned items; 0 build/proc-macro items; 10/10 items have dev path contexts.
- **Risk dimension:** `R-08`, `C-01`.
- **Raw evidence location:** `raw/duplicate-package-inventory.json`, `raw/target-feature-context.json`, `raw/dependency-paths.json`; D-03 metadata `docs/architecture-2.0/gap-21-d03/raw/ui-metadata.out`; D-03 `DUP-UI-01`.
- **Facts supported by evidence:** All 5 groups and 10 item IDs are enumerated with versions, Registry source, constraints, paths, and default resolved features. Examples: `font-types` 0.10.1 via `read-fonts@0.35.0` and 0.12.2 via `skrifa@0.44.0 -> read-fonts@0.41.0`; `miniz_oxide` 0.8.9 via `png@0.18.1` and 0.9.1 via `flate2@1.1.10`; `syn` 2.0.119 and 3.0.3 follow proc-macro paths. No target expression was observed on incoming edges.
- **Unverified content:** Actual feature activation/all-features/per-target resolution; whether dev-context items are built in any test/product flow; runtime/compile behavior; license/security impact; compatibility or dedup feasibility. “0 target-conditioned items” is a metadata observation, not proof about all targets.
- **Severity:** `Unknown`.
- **Priority:** `PX`.
- **Current status:** `PARTIALLY VERIFIED` (identity and static path evidence; target/feature execution unverified).
- **Recommended follow-up:** none authorized; if commissioned, inspect per-target/feature resolution and actual build scope.

## EC05-F-03 — floom-editor duplicate dependency context

- **Finding ID:** `EC05-F-03`
- **Workspace / Package:** `floom-editor`; 27 duplicate-name groups / 60 records; 26 multi-version groups plus `dpi@0.1.2` Path+Registry; 11 target-conditioned items in 9 groups; 11 build-path items; 3 proc-macro-path items; 4 build-script items; 6 proc-macro items; 1 direct workspace-member item (`bitflags@2.13.2` from `floom-editor`).
- **Risk dimension:** `R-08`, `C-01`.
- **Raw evidence location:** `raw/duplicate-package-inventory.json`, `raw/target-feature-context.json`, `raw/dependency-paths.json`; D-03 metadata `docs/architecture-2.0/gap-21-d03/raw/editor-metadata.out`; D-03 `DUP-EDITOR-01`.
- **Facts supported by evidence:** Groups/items include exact versions, sources, paths, constraints, target expressions, and default-resolved features. `dpi` has vendor Path and Registry copies; `thiserror@2.0.21` has a direct build incoming edge from `vello_shaders@0.7.0`; `windows-link` has three versions (0.100.0/0.101.0/0.2.1); `font-types`, `read-fonts`, `skrifa`, and `hashbrown` show multi-version splits; `bitflags@2.13.2` is a direct workspace-member requirement.
- **Unverified content:** Actual target/feature activation; source equivalence for `dpi`; build/runtime behavior; security/license applicability; whether version splits reflect incompatible constraints; any dedup/upgrade outcome.
- **Severity:** `Unknown`.
- **Priority:** `PX`.
- **Current status:** `PARTIALLY VERIFIED` (static context traceable; target/feature/execution and risk unverified).
- **Recommended follow-up:** no action authorized; future review should use per-target/all-features resolution and separate compatibility analysis.

## EC05-F-04 — floom-plugins duplicate dependency context

- **Finding ID:** `EC05-F-04`
- **Workspace / Package:** `floom-plugins`; 8 duplicate-name groups / 16 records; all 8 groups multi-version; 4 target-conditioned items in 3 groups; 3 build-path items; 2 proc-macro-path items; 5 build-script items; 2 proc-macro items; 1 direct workspace-member group-record (`windows-sys@0.61.2` directly required by five plugins); 0 dev-path items.
- **Risk dimension:** `R-08`, `C-01`.
- **Raw evidence location:** `raw/duplicate-package-inventory.json`, `raw/target-feature-context.json`, `raw/dependency-paths.json`; D-03 metadata `docs/architecture-2.0/gap-21-d03/raw/plugins-metadata.out`; D-03 `DUP-PLUGINS-01`.
- **Facts supported by evidence:** All 8 groups/16 records are enumerated: `getrandom` 0.3.4/0.4.3, `jni-sys` 0.3.1/0.4.1, `r-efi` 5.3.0/6.0.0, `redox_syscall` 0.5.18/0.9.5, `syn` 2.0.119/3.0.9, `thiserror`/`thiserror-impl` 1.0.69/2.0.21, `windows-sys` 0.59.0/0.61.2. `getrandom@0.3.4` and `0.4.3` have target-conditional paths (including UEFI `r-efi`); D-03 host `cargo tree --duplicates` output is empty while all-target output is non-empty, so lock duplicates are not all host-active.
- **Unverified content:** Actual target selection/compilation for plugin targets, native SDK build/link behavior, runtime/plugin behavior, feature activation, security/license impact, compatibility, and whether plugin-specific dependencies need separate resolution. EC-04's plugin native SDK exclusion remains in force.
- **Severity:** `Unknown`.
- **Priority:** `PX`.
- **Current status:** `PARTIALLY VERIFIED` (static identity/path/target-condition/feature facts; execution and risk unverified).
- **Recommended follow-up:** none authorized; any future target/plugin validation requires separate Owner authorization and safe environment.

## EC05-F-05 — Cross-workspace duplicate identity and feature divergence

- **Finding ID:** `EC05-F-05`
- **Workspace / Package:** all four workspaces; 40-name duplicate union; 39 names in multiple workspaces; 38 names with cross-workspace version differences; 64 shared `(name, version, source)` identities; 7 shared identities with differing workspace-resolved feature sets; one source-divergent name `dpi`.
- **Risk dimension:** `R-08`, `C-01`.
- **Raw evidence location:** `raw/duplicate-package-inventory.json` (`cross_workspace`), `raw/target-feature-context.json`, `raw/dependency-paths.json`; D-03 four metadata graphs.
- **Facts supported by evidence:** The union, multiplicity, shared identities, version/source differences, and feature differences are enumerated and reproducible from existing evidence. Feature-different shared identities: `getrandom@0.3.4`, `objc2-app-kit@0.3.2`, `objc2-foundation@0.3.2`, `syn@2.0.119`, `syn@3.0.9`, `windows@0.58.0`, `windows-sys@0.61.2`. This comparison includes all occurrences of union names, including a workspace where a name is not itself duplicated.
- **Unverified content:** Why workspace feature sets differ (default resolution vs feature selection vs package version), whether cross-workspace version divergence is intentional, whether packages are compatible or share vulnerabilities/licenses, and whether duplication has operational impact. No unified workspace resolver was run.
- **Severity:** `Unknown`.
- **Priority:** `PX`.
- **Current status:** `PARTIALLY VERIFIED` (identity/name/version/source/feature mapping is static; semantic consequences unverified).
- **Recommended follow-up:** treat as a context inventory for any later authorized workspace-wide dependency review; do not normalize versions/features.

## EC05-F-06 — `dpi@0.1.2` multiple source identities

- **Finding ID:** `EC05-F-06`
- **Workspace / Package:** Root and `floom-editor` each have `dpi@0.1.2` from Path (`crates/vendor/floem-winit/dpi`) and Registry (crates.io); `floom-plugins` resolves `dpi` from Git `winit` revision `133268de675a4fda70816d78a7a1435eb972fea1`. Package IDs differ across source identities.
- **Risk dimension:** `R-08`, `C-01` (supply-chain source identity context; no vulnerability claim).
- **Raw evidence location:** `raw/duplicate-package-inventory.json` (Root/Editor `EC05-*-G03`, cross-workspace source differences), `raw/dependency-paths.json`; D-03 metadata and `docs/architecture-2.0/gap-21-d03/raw/*-metadata.out`.
- **Facts supported by evidence:** The same name/version is present with distinct source identities in Root/Editor; Plugins has a Git-source occurrence; shortest Path/Registry paths and incoming parents are recorded. The source divergence is the reason Root/Editor group counts exceed D-03's multiversion name counts by one each.
- **Unverified content:** Whether the Path, Registry, and Git copies are byte/content/API/behavior equivalent; whether they were built, selected, or linked in any target; checksums/provenance equivalence; security/license implications. EC-03's source checks cover locked source integrity in its own scope, not equality among these copies.
- **Severity:** `Unknown`.
- **Priority:** `PX`.
- **Current status:** `PARTIALLY VERIFIED` (source identity divergence verified; equivalence/impact unverified).
- **Recommended follow-up:** if later authorized, compare the three source instances and resolve intent; no source or dependency change is implied now.

## Mapping to D-03 DUP findings and updated evidence status

Historical D-03 findings remain recorded in `docs/architecture-2.0/gap-21-d03/risk-register.md` and were not edited. EC-05 updates their evidence coverage as follows:

| D-03 Finding | Workspace | Prior status | EC-05 updated evidence status | EC-05 findings | Remaining unverified |
|---|---|---|---|---|---|
| `DUP-ROOT-01` | Root | `Unknown / PX`; Observed（风险评估未完成） | `PARTIALLY VERIFIED` (static identity/target/path/feature context); `Unknown / PX` | `EC05-F-01`, `EC05-F-05`, `EC05-F-06` | Actual target/feature activation, execution, compatibility, source equivalence, security/license impact |
| `DUP-UI-01` | `floom-ui` | `Unknown / PX`; Observed（风险评估未完成） | `PARTIALLY VERIFIED` (static identity/path/feature context); `Unknown / PX` | `EC05-F-02`, `EC05-F-05` | Actual feature/target activation, execution, compatibility, security/license impact |
| `DUP-EDITOR-01` | `floom-editor` | `Unknown / PX`; Observed（风险评估未完成） | `PARTIALLY VERIFIED` (static identity/target/path/feature context); `Unknown / PX` | `EC05-F-03`, `EC05-F-05`, `EC05-F-06` | Actual target/feature activation, execution, compatibility, source equivalence, security/license impact |
| `DUP-PLUGINS-01` | `floom-plugins` | `Unknown / PX`; Observed（风险评估未完成） | `PARTIALLY VERIFIED` (static identity/target/path/feature context); `Unknown / PX` | `EC05-F-04`, `EC05-F-05`, `EC05-F-06` | Plugin target/execution/native SDK, feature activation, compatibility, source equivalence, security/license impact |

All EC-05 findings retain `Unknown` severity and `PX` priority. No historical D-03 finding or risk rating was modified; no risk acceptance, remediation, or downgrade is implied.
