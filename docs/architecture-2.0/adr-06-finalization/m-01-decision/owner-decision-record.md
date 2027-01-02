<!-- SPDX-License-Identifier: MIT -->
# Owner Decision Record — Reconciliation of OR-06 vs M-01-PREP

**Purpose:** correct the governance status recorded in M-01-PREP without modifying historical files.

## 1. Authoritative decision record

Source: `docs/architecture-2.0/adr-06-finalization/or-06/owner-decision-record.md` (Owner instruction
for OR-06, dated 2027-01-01; tracked in git commit `759f1294`).

| ID | Decision | Status |
|---|---|---|
| CAP-MAP-CORR | Corrected eight-capability mapping, `u32`, named constants, unknown/future bits fail closed | APPROVED / VERIFIED |
| D1 | Option A: one versioned declarative Certification Matrix is the authority; no runtime registry/DB/discovery | **APPROVED** |
| D2 | Canonical identity: nine Platform IDs, eight Capability IDs, explicit Provider IDs; per-OS desktop IDs; bare `desktop` not approved | **APPROVED** |
| D3 | Dual-track compatibility: legacy `PlatformCapabilities`/`supports`/`require` unchanged; opt-in certification view; C-02 semantics unchanged; tombstones | **APPROVED** |
| S1 | Schema v1 freeze | **APPROVED — CONDITIONAL FREEZE** (`FROZEN_WITH_CONDITIONS`) |
| C03-G1 | Six-condition C-03 entry gate adopted | **APPROVED (principles only)** |

Approval source note (`or-06/owner-decision-record.md:4`): no separately signed OR-05 approval form
exists; the OR-06 Owner instruction is the decision source and supplies the decisions.

## 2. The M-01-PREP discrepancy

M-01-PREP `readiness/c03-gate-assessment.md:12` records:

- G1 "D1/D2/D3 formally approved" = **NOT SATISFIED**, with the claim that a grep for
  `D1.*APPROVED` / `D2.*APPROVED` / `D3.*APPROVED` over
  `docs/architecture-2.0/adr-06-finalization/**/*.md` "returns nothing" and "No Owner decision record
  exists for ADR-06".
- G2 "Schema v1 frozen and conditions met" = **PARTIALLY SATISFIED**.

Both are **incorrect on the current tree**:

- A grep of those patterns finds `or-06/owner-decision-record.md:12` and `or-06/README.md:8`.
- `or-06/owner-decision-record.md` exists and is tracked (`git ls-files .../or-06/` lists 9 files;
  first added in `759f1294`, which is an ancestor of the M-01-PREP baseline
  `b5619b4122d5533500abeab246e46b64ef43c27f`).
- OR-06 `schema-v1-freeze-record.md` records S1 as `FROZEN_WITH_CONDITIONS`, so G2 is met as a
  conditional freeze, not merely partial.

Classification: **CONFIRMED_CONTRADICTION (record error in M-01-PREP)** — the prep document says no
Owner decision record exists when one does, and its supporting grep is false. It is not a conflict
between two decisions.

## 3. Effective status

Per `docs/architecture-2.0/adr-06-finalization/or-06/c03-gate-status.md`:

| # | Condition | Status |
|---|---|---|
| 1 | D1, D2, D3 approved | **MET** (OR-06) |
| 2 | Schema v1 frozen | **MET (conditional freeze)** |
| 3 | Matrix maintenance/review responsibility assigned | NOT MET |
| 4 | At least one real reviewed initial record | NOT MET |
| 5 | Real consumer designated | NOT MET |
| 6 | Opt-in API / test scope defined | NOT MET |

**Progress: 2/6 MET; 4/6 open.** C-03 remains BLOCKED / NOT AUTHORIZED.

## 4. What OR-06 explicitly does not grant

- M-01 matrix establishment; real Provider registration / record / matrix; C-03 / loader / runtime
  registry; product source/API changes; legacy switch; risk acceptance; Finding closure; Git
  commit/push/merge/rebase.

## 5. Correction suggestion (not applied to historical files)

- M-01-PREP `c03-gate-assessment.md` G1 row should be read as superseded by OR-06: **MET**.
- G2 row should be read as **MET (conditional freeze)**.
- Record a short erratum pointing to OR-06 rather than editing the prep file in place.
- OR-06 itself needs no correction.
