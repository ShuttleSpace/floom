<!-- SPDX-License-Identifier: MIT -->
# EC-04 Errata — Build-Dependency Edge Count

**Status: ERRATUM RECORDED — historical raw JSON preserved unmodified.**
This document corrects one statistical field in the EC-04 evidence package. It does not
re-run any scan, does not change EC-04's technical evidence status, and does not touch any
GAP-21 Finding.

## 1. The error

`docs/architecture-2.0/gap-21-ec-04/raw/build-script-inventory.json`
→ `summary.declared_build_dependency_edges` = **4**

4 is the **number of workspaces** (Root, `floom-ui`, `floom-editor`, `floom-plugins`) — the same
cardinality as the keys of the adjacent `declared_build_dependency_edges_by_workspace` map. It is
not a count of build-dependency edges.

## 2. Canonical values

### Declared build-dependency edges (manifest `[build-dependencies]` declarations)

| Workspace | Declared edges |
|---|---|
| Root | 30 |
| `floom-ui` | 3 |
| `floom-editor` | 23 |
| `floom-plugins` | 36 |
| **Canonical total** | **92** |

Evidence: `raw/build-script-inventory.json`
`summary.declared_build_dependency_edges_by_workspace` = `{root:30, floom-ui:3, floom-editor:23,
floom-plugins:36}` (sum 92), and independently
`raw/build-dependency-inventory.json` `total_manifest_declared_build_dependency_edges` = 92.

### Resolved build-dependency edges (edges in the resolved graph)

| Workspace | Resolved edges |
|---|---|
| Root | 28 |
| `floom-ui` | 3 |
| `floom-editor` | 21 |
| `floom-plugins` | 35 |
| **Canonical total** | **87** |

Evidence: `raw/build-dependency-inventory.json` `total_resolved_build_edges` = 87, plus the
per-workspace resolver statistics in `raw/build-script-inventory.json`.

92 declared − 87 resolved = 5 manifest declarations with no matching resolved edge. EC-06 already
recorded this as `DISC-015` (`NO_DISCREPANCY`), with the Root explanation
`objc-sys -> cc` and `smithay-client-toolkit -> pkg-config` being manifest-only.

## 3. What 4 could have been

Three readings are consistent with the surrounding data; the evidence cannot choose between them:

1. A loop-counter assigned inside a per-workspace loop instead of an accumulator (4 iterations).
2. `len()` of the `declared_build_dependency_edges_by_workspace` map (4 keys).
3. A leftover default value that was never overwritten.

**The exact generation mechanism remains UNKNOWN.** The generator script lived under `/tmp/ec04/`
and was removed per EC-04's own cleanup procedure; it is not in the repository, so it cannot be
re-read. No cause is inferred or invented here.

## 4. Precedence rule for future readers

- `summary.declared_build_dependency_edges` = 4 → **erroneous, do not cite.**
- `summary.declared_build_dependency_edges_by_workspace` → correct, and self-consistent with the
  other EC-04 raw file.
- `total_manifest_declared_build_dependency_edges` = 92 / `total_resolved_build_edges` = 87 → correct.
- EC-04 narrative documents (README, `build-dependency-analysis.md`) already state 92; they were
  never wrong.

## 5. Why the raw JSON is not fixed

EC-04 is historical evidence under a no-mutation rule (EC-06 §6, OR-01 §2, OR-02 §D). Editing the
file would destroy the traceability that makes the rest of the package auditable and would silently
change a hash recorded in `raw/evidence-manifest.sha256`. The correction lives here, alongside it.

## 6. Scope

- No Cargo audit, deny, resolve, build, or test was run to produce this errata; it is arithmetic over
  existing EC-04 raw values.
- EC-04 evidence status: unchanged (`COMPLETED / PARTIALLY VERIFIED`).
- `EC04-F-01` … `EC04-F-05`: unchanged. `BLD-*` findings: unchanged, all `Unknown / PX`.
- GAP-21 Technical Coverage: unchanged (`NOT VERIFIED`).
- Remediation: unchanged (`NOT AUTHORIZED`).

## 7. Related

- `docs/architecture-2.0/gap-21-ec-04/raw/build-script-inventory.json`
- `docs/architecture-2.0/gap-21-ec-04/raw/build-dependency-inventory.json`
- `docs/architecture-2.0/gap-21-ec-06/raw/discrepancy-register.json` → `DISC-002`, `DISC-015`
- `docs/architecture-2.0/gap-21-owner-review/or-02-followup/governance-reconciliation.md` (DISC-002)
- `docs/architecture-2.0/d-git-owner-decision-record.md` §2 D-GIT-05
