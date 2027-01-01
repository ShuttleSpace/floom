# C-03 Entry Gate — Status After OR-05

**Status: PROPOSED GATE — PENDING OWNER APPROVAL.** C-03 is **BLOCKED / NOT AUTHORIZED** in OR-05. Approving D1/D2/D3, Schema v1, M-01, or this gate does not itself start C-03 or authorize product implementation.

## 1. Minimum gate (six conditions)

Source: `docs/architecture-2.0/adr-06-finalization/c03-readiness-criteria.md`.

| # | Condition | Required evidence | Status before Owner decision | Effect of Owner approval of OR-05 |
|---|---|---|---|---|
| 1 | D1, D2, D3 approved | Owner decision record explicitly approving authority, canonical IDs (including desktop scope), and compatibility policy | **Not met** — proposals pending | Could become met only by explicit Owner approval record; adoption of capability correction is prerequisite |
| 2 | Schema v1 frozen | Owner-approved schema version, columns, validation rules, lifecycle/evidence/date/TSV behavior | **Not met** — proposal pending | Could become met with explicit S1 freeze decision |
| 3 | Matrix maintenance and review responsibility assigned | Named role/owner and reviewer process for add/change/revoke, evidence verification, conflict, deprecation | **Not met** — no authority assigned | Remains unmet; Owner must assign roles and process |
| 4 | At least one real, reviewed initial certification record | Non-synthetic record, real evidence and review, passing schema/evidence validation | **Not met** — no real record; synthetic fixtures excluded | Remains unmet; M-01 is proposed as the bounded matrix-establishment path after prerequisites |
| 5 | Real consumer designated | Named product caller/platform path whose owner commits to consume opt-in view and states scope | **Not met** — none designated | Remains unmet |
| 6 | Opt-in API and test scope defined | Approved scope for loader/adapter/API types and tests; preserves C-01/C-02 and legacy APIs | **Not met** — none approved | Remains unmet |

## 2. Additional blockers

- **Provider identity:** at least the real Provider ID needed by the first record must be explicitly registered by its implementation owner; no real Provider ID exists or is approved.
- **Real evidence:** first record's evidence must resolve and match SHA-256 under the frozen schema; synthetic fixtures are not product certification. Real HTTPS resolution has not been executed.
- **Desktop/OHOS decisions:** if first record touches desktop or OHOS, D2 per-OS desktop scope and platform/provider choices must be settled; bare `desktop` cannot assert Supported.
- **Legacy safeguard:** C-03 plan must prove legacy `PlatformCapabilities`/`supports`/`require` unchanged and C-02 lookup semantics retained.
- **No implicit switch:** default enforcement, legacy removal, or switching consumers out of C-03 scope unless separately authorized.
- **Mapping correction:** adopt `capability-mapping-correction.md` and ensure any implementation uses named constants/actual `u32` bits, unknown-bit fail-closed, no bitflag-generated record.

## 3. Current conclusion

At OR-05 preparation time, **0 of 6 conditions are met**, and no additional blocker is satisfied by a real record/Provider/consumer. C-03 cannot start. The gate may be approved as the minimum criteria, but even after D1/D2/D3/S1 approval, conditions 3–6 and the additional blockers remain open.

## 4. Relationship to M-01

OR-05 proposes M-01 as a bounded matrix-establishment decision: create/populate the authoritative matrix (at the Owner-approved path) with at least one real reviewed initial record, subject to D1/D2/D3/S1 adoption, roles/path, real Provider ID, and real evidence. M-01 is **not** production loader/API/C-03 implementation and is **not authorized** by OR-05 itself. A separate Owner decision and execution record are required. Completing M-01 may supply gate condition 4, but does not satisfy conditions 3, 5, or 6 by itself and does not authorize C-03.
