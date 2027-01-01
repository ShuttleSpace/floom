# EC-05 Coverage Matrix

## 1. Workspace coverage

Status meanings follow EC-04/D-02: `VERIFIED` = reproducible evidence supports the specific bounded check; `PARTIALLY VERIFIED` = evidence exists but relevant checks remain incomplete; `NOT VERIFIED` = missing/insufficient evidence. These statuses describe evidence coverage, not security risk.

| Workspace | Identity + lock reconciliation | Target-conditioned context | Feature context | Dependency path / build / proc-macro context | Cross-workspace context | Duplicate counts | Overall EC-05 |
|---|---|---|---|---|---|---|---|
| Root | VERIFIED | PARTIALLY VERIFIED | PARTIALLY VERIFIED | PARTIALLY VERIFIED | PARTIALLY VERIFIED | 36 groups / 74 records | PARTIALLY VERIFIED |
| floom-ui | VERIFIED | PARTIALLY VERIFIED | PARTIALLY VERIFIED | PARTIALLY VERIFIED | PARTIALLY VERIFIED | 5 groups / 10 records | PARTIALLY VERIFIED |
| floom-editor | VERIFIED | PARTIALLY VERIFIED | PARTIALLY VERIFIED | PARTIALLY VERIFIED | PARTIALLY VERIFIED | 27 groups / 60 records | PARTIALLY VERIFIED |
| floom-plugins | VERIFIED | PARTIALLY VERIFIED | PARTIALLY VERIFIED | PARTIALLY VERIFIED | PARTIALLY VERIFIED | 8 groups / 16 records | PARTIALLY VERIFIED |

`VERIFIED` for identity/lock reconciliation means the duplicate `(name, version, source)` key sets in each metadata graph match its lockfile and the counts are reproducible from the supplied D-03/lock inputs. It does not mean the packages are safe, compatible, or free of vulnerability.

## 2. D-03 DUP evidence status update (historical D-03 read-only)

| D-03 Finding | Workspace | D-03 prior status | EC-05 evidence status | EC-05 findings |
|---|---|---|---|---|
| `DUP-ROOT-01` | Root | `Unknown / PX`; Observed（风险评估未完成） | `PARTIALLY VERIFIED` (static context); `Unknown / PX` | `EC05-F-01`, `EC05-F-05`, `EC05-F-06` |
| `DUP-UI-01` | `floom-ui` | `Unknown / PX`; Observed（风险评估未完成） | `PARTIALLY VERIFIED` (static context); `Unknown / PX` | `EC05-F-02`, `EC05-F-05` |
| `DUP-EDITOR-01` | `floom-editor` | `Unknown / PX`; Observed（风险评估未完成） | `PARTIALLY VERIFIED` (static context); `Unknown / PX` | `EC05-F-03`, `EC05-F-05`, `EC05-F-06` |
| `DUP-PLUGINS-01` | `floom-plugins` | `Unknown / PX`; Observed（风险评估未完成） | `PARTIALLY VERIFIED` (static context); `Unknown / PX` | `EC05-F-04`, `EC05-F-05`, `EC05-F-06` |

No D-03 historical document was modified; all prior `Unknown / PX` ratings remain. EC-05's `PARTIALLY VERIFIED` is an evidence-coverage update only.

## 3. Cross-reference coverage with EC-01–EC-04

| Workspace | Duplicate items | Items with EC-01 continuation-01 status recorded | EC-02 matched items | EC-03 cross-ref items (findings recorded) | EC-04 build-script match | EC-04 proc-macro match |
|---|---|---|---|---|---|---|
| Root | 74 | 74 | 74 | 74 | 18 | 6 |
| floom-ui | 10 | 10 | 10 | 10 | 0 | 0 |
| floom-editor | 60 | 60 | 60 | 60 | 4 | 6 |
| floom-plugins | 16 | 16 | 16 | 16 | 5 | 2 |

Cross-reference interpretation:

- **EC-01:** EC-01 continuation 01 is `PARTIALLY VERIFIED`; EC-05 records its status per duplicate item but does not rerun auditing. Its vulnerability/warning lists have no direct name/version hit for the duplicate set, but yanked scan was incomplete and non-registry packages were not covered; no absence-of-risk conclusion is made. `items_with_ec01`/`ec01` fields are retained in raw JSON.
- **EC-02:** All 160 duplicate items match EC-02 package evidence (`items_ec02_matched` sums to 160). EC-02 license compliance remains `NOT VERIFIED` for all workspaces; duplicate items inherit only the recorded evidence reference, not a legal conclusion. EC-02 fields show gaps such as package-dir license files missing, nonstandard slash expressions, and items absent from EC-02 default/all-features lists.
- **EC-03:** EC-05 uses the D-03 source identities and EC-03 source-context references where present; source trust/integrity is outside EC-05. `dpi` source divergence is a source-identity fact, not an EC-03 integrity failure by itself.
- **EC-04:** EC-04 build-script and proc-macro inventories match duplicate items (Root 18/6, UI 0/0, Editor 4/6, Plugins 5/2; build-script / proc-macro). EC-04 host check and plugin native SDK exclusions remain as recorded; EC-05 does not execute builds.

## 4. Coverage by dimension

| Dimension | Coverage | Evidence | Known gaps |
|---|---|---|---|
| Duplicate name/version/source inventory | `VERIFIED` | raw inventory + lock reconciliation | Static identity only; package semantics not assessed |
| Target context | `PARTIALLY VERIFIED` | D-03 metadata target expressions + D-03 target-all duplicate trees | No target build, no per-target resolution; absence of a condition is not proof of target-independence |
| Feature context | `PARTIALLY VERIFIED` | default metadata resolve features + manifest feature tables | No all-features/per-target resolution; feature unification not observed |
| Dependency paths / build / proc-macro | `PARTIALLY VERIFIED` | BFS shortest paths, incoming edges, constraints, EC-04 match | No execution, build inclusion, or runtime evidence; one shortest path per item shown in Markdown |
| Cross-workspace identity | `PARTIALLY VERIFIED` | union/multiplicity/shared identities/source and feature diffs | No unified workspace resolver; includes single-occurrence names in union |
| D-03/EC-01–EC-04 linking | `VERIFIED` for traceability; underlying checks unchanged | raw cross-reference fields and docs | EC-01/EC-02 underlying statuses remain partial/unverified as recorded |

## 5. Gaps and boundaries

- No Cargo resolution, update, download, build, test, benchmark, or install was executed for EC-05. No source, manifest, lockfile, config, CI, script, vendor file, or historical evidence was modified.
- Target selection and feature unification on concrete targets are `NOT VERIFIED`; only default metadata features and declared target expressions are recorded. `floom-ui` target-conditioned item count is zero in metadata, but its target/feature execution status is not thereby verified.
- Build/proc-macro presence and path contexts are static; actual execution, native SDK chains, and runtime behavior are outside EC-05 and remain as recorded in EC-04.
- EC-01 advisory coverage is incomplete; EC-02 legal/license compliance is unverified; neither can be used to declare duplicates safe or unsafe.
- All findings retain `Unknown / PX`; no remediation, deduplication, version unification, risk acceptance, or waiver is authorized.
