# Schema v1 Freeze Record — OR-06

**Status: FROZEN_WITH_CONDITIONS.** Schema v1 specification is conditionally frozen by the OR-06 Owner decision S1. Freeze records the specification/validation scope only; it does not create a schema file, parser, loader, matrix, Provider registration, real record, or C-03 implementation.

## 1. Frozen specification scope

Source: `docs/architecture-2.0/adr-06-finalization/certification-matrix-schema-v1-proposal.md` (columns at lines 23–40; grammar §§1–6) and OR-05 `schema-v1-final-decision.md`.

- **File grammar:** UTF-8 without BOM; LF only; final newline; no CRLF/blank/comment lines; one exact 16-column header; one TAB separator; no quoting/escaping; no empty fields; no trimming; strict `schema_version=1`; unknown versions fail closed.
- **Columns (exact order):** `schema_version`, `record_id`, `revision`, `event_kind`, `platform`, `capability`, `provider`, `implementation`, `certification`, `reviewed_on`, `reviewer`, `reason`, `evidence_reference`, `evidence_sha256`, `platform_version`, `lifecycle`.
- **Identity/revision:** IDs `^[a-z][a-z0-9_]*$`, exact/case-sensitive; revision starts at 1 and is contiguous; identity triple immutable per `record_id`; duplicate triple across different `record_id` rejected; identical revision rejected.
- **Events:** `Initial`, `StateTransition`, `EvidenceRefresh`, `ReReview`, `Deprecation` with the semantics in proposal §4; deprecation terminal; no reactivation.
- **Evidence:** one primary reference per row (`repo:<path>`, `git:<40-hex>:<path>`, restricted `https://`), `evidence_sha256` exactly 64 lowercase hex; missing/inaccessible/mismatch fails closed; no automatic calendar expiry.
- **State/date:** implementation ∈ `Unknown/NotAudited/Present/Partial/Stub/Absent`; certification ∈ `Pending/Supported/Unsupported/NeedsRecheck`; lifecycle ∈ `active/deprecated`; `Supported` cannot pair with `Unknown`/`NotAudited`/`Stub`/`Absent`; `reviewed_on` real Gregorian `YYYY-MM-DD`, non-decreasing, future-date validation via injectable clock.
- **C-01/C-02 boundary:** C-01 fields/enums unchanged; C-02 `Missing/Found/Conflict` unchanged; `SourceDrift` remains adapter-layer.

## 2. Freeze checklist

| # | Item | Evidence | Result |
|---|---|---|---|
| 1 | All eight capability mappings verified | `capabilities.rs:58-81`; OR-06 narrow check | PASS |
| 2 | 16-column structure/definitions consistent | proposal lines 23–40; POC A02 schema/date 29/29 | PASS |
| 3 | Revision/event semantics explicit | proposal §§3–4; A02 revision/event 29/29 | PASS |
| 4 | Evidence reference/hash rules explicit | proposal §5; A02 evidence 34/34 | PASS |
| 5 | `reviewed_on` format/strict parsing explicit | proposal §2; A02 schema/date 29/29 | PASS |
| 6 | Deprecated tombstone semantics explicit | proposal §4; A02 deprecation 7/7 | PASS |
| 7 | Duplicate identity/history continuity explicit | proposal §§3–4; A02 revision/event 29/29 | PASS |
| 8 | Fail-closed behavior explicit | proposal §§1, 5–6; A02 checks; OR-06 unknown-bit check | PASS |

## 3. Conditions not waived

1. Real HTTPS retrieval, authoritative hosts, TLS/redirect/cache/raw-body hashing (POC used synthetic fixtures).
2. Production parser/loader, resource limits, concurrency/partial writes, migration behavior, operational enforcement.
3. Real Provider ID registration/approval, real reviewed initial record, real matrix, real consumer, actual Platform×Capability×Provider certification.
4. Review cadence/staleness policy, authoritative validation clock/timezone, review-fact governance (U-09/U-12).
5. Operational policies U-05–U-17 (matrix path/roles, evidence formats/cache, deprecated adapter shape, SourceDrift surface, permanent reservation, schema evolution, C-01 reuse).
6. Approval of real Provider IDs, M-01, C-03, or any product/API/source implementation.

**Conclusion:** Schema v1 specification is frozen with conditions; any production implementation, matrix creation, or C-03 work remains separately blocked/unauthorized. See `unresolved-items.md` and `c03-gate-status.md`.
