# Schema v1 Final Decision Recommendation

**Status: PROPOSED FREEZE — PENDING OWNER DECISION.** No schema file, parser, loader, matrix, or product implementation is created. This document restates the final freeze scope from `docs/architecture-2.0/adr-06-finalization/certification-matrix-schema-v1-proposal.md` and records what the two synthetic PoCs do and do not prove.

## 1. Proposed freeze scope

### 1.1 File and TSV grammar

- UTF-8 without BOM; LF only; final newline required; no CRLF, blank lines, or comment lines.
- Exactly one header line with the 16 names below in exact order; reordered/renamed/missing/extra columns rejected.
- Exactly one TAB (`0x09`) separates fields; no quoting, escaping, tabs/newlines/control characters, or empty fields; values are not trimmed; leading/trailing spaces make a field invalid (ordinary internal spaces allowed in free-form text fields).
- Unknown `schema_version` values (anything other than literal `1`) fail closed; no best-effort or future-version fallback.
- Rows for one `record_id` are contiguous and ascending by `revision`. `revision` is `[1-9][0-9]*`.
- `reviewed_on` is a real Gregorian `YYYY-MM-DD`; no time/timezone; non-decreasing per record; future dates relative to validation UTC date rejected (injectable clock).
- ID fields `record_id`, `platform`, `capability`, `provider` match `^[a-z][a-z0-9_]*$` and are matched exactly.

### 1.2 Exact 16 columns and order

`1 schema_version`, `2 record_id`, `3 revision`, `4 event_kind`, `5 platform`, `6 capability`, `7 provider`, `8 implementation`, `9 certification`, `10 reviewed_on`, `11 reviewer`, `12 reason`, `13 evidence_reference`, `14 evidence_sha256`, `15 platform_version`, `16 lifecycle`.

- `implementation` ∈ `Unknown`, `NotAudited`, `Present`, `Partial`, `Stub`, `Absent`.
- `certification` ∈ `Pending`, `Supported`, `Unsupported`, `NeedsRecheck`.
- `lifecycle` ∈ `active`, `deprecated`.
- Implementation and certification are independent C-01 dimensions; `Supported` with `Unknown`, `NotAudited`, `Stub`, or `Absent` is rejected.

### 1.3 Revision, event, identity, lifecycle rules

- Revision 1 must be `event_kind=Initial`, `lifecycle=active`. Revisions are contiguous from 1; gaps/duplicates/out-of-order rows rejected.
- `platform`, `capability`, `provider` are immutable for the entire history of one `record_id`.
- Two different `record_id` values with the same Platform × Capability × Provider triple are rejected (even if one is deprecated). Used identities remain reserved; deprecated identities cannot be reused.
- Revisions after 1 must differ from the previous row in at least one mutable field; fully identical revisions rejected.
- `StateTransition`: revision >1; changes implementation and/or certification; lifecycle stays active; validated/applied through C-01 transition with history preserved.
- `EvidenceRefresh`: revision >1; state/lifecycle unchanged; evidence reference and/or hash changes.
- `ReReview`: revision >1; state/lifecycle unchanged; at least one review fact (`reviewed_on`, `reviewer`, `reason`, `platform_version`, evidence fields) changes and row is not identical.
- `Deprecation`: revision >1; active → deprecated; state may stay/change (changed state follows C-01 validation); terminal — no later revision, no reactivation.
- Deprecated tombstones preserve complete history, are distinct from `Missing`, never collapse into `Missing`, never declare external `Supported`.

### 1.4 Evidence binding and fail-closed behavior

- Exactly one primary `evidence_reference` per revision: `repo:<relative-path>`, `git:<40-lowercase-hex-commit>:<relative-path>`, or `https://<host>/<path>` with TLS/public host restrictions; `repo:`/`git:` may append `#L<start>`/`#L<start>-L<end>`; no untracked/absolute/file/local paths.
- `evidence_sha256` required on every row: exactly 64 lowercase hex characters. For repo/git, SHA-256 over whole tracked file/blob bytes (not selected line locator); for HTTPS, over exact response body bytes without transformation.
- Missing/inaccessible/mismatched evidence fails closed: reject the new revision; an existing active row is not eligible for external `Supported` and is surfaced as effective `NeedsRecheck`/`Unsupported` with diagnostic, without rewriting history.
- No automatic calendar expiry is defined. Staleness is explicit via `ReReview`, `NeedsRecheck`, `StateTransition`, `Deprecation`, or failed evidence validation; operational cadence remains an Owner policy decision.
- Structural validation, lifecycle/history validation, and evidence validation are staged; unknown/unregistered IDs and structural errors fail closed.
- C-01 boundary unchanged: adapter maps the composed evidence reference into `ReviewRecord.evidence_reference` (e.g. `<reference>;sha256=<hash>`); no C-01 field/enum change and C-02 `Missing/Found/Conflict` semantics unchanged.

## 2. Validation status (synthetic PoCs only)

| Evidence | Result | What it shows |
|---|---|---|
| POC-ADR06-A-01 (`raw/poc-evidence-reference.json`) | 17 synthetic fixtures, 32 pass / 0 fail; FEASIBLE WITH CONDITIONS | Original 14-column path `matrix -> CertificationRecord -> query_certification -> DeclaredSupport`; no `event_kind`/`evidence_sha256` |
| POC-ADR06-A-02 A. 16-column/TSV/dates | 29 pass / 0 fail | header/order/type/grammar/ISO dates/future dates |
| A02 B. Revision/Event | 29 pass / 0 fail | continuity/immutability/duplicate/event semantics |
| A02 C. Evidence | 34 pass / 0 fail | ref syntax/hash mismatch/missing/inaccessible fail-closed semantics |
| A02 D. Deprecated | 7 pass / 0 fail | tombstone/history/non-reactivation/distinct Missing/Unsupported |
| A02 E. Platform identity | 14 pass / **1 fail** | identity/Provider/bit boundaries; fail is OR-04 capability bit mapping, corrected in `capability-mapping-correction.md` |
| A02 F. C-01/C-02 compatibility | 16 pass / 0 fail | unchanged APIs, SourceDrift adapter, fail-closed opt-in |
| **A02 total** | **130 checks: 129 pass / 1 fail** | only failure is mapping proposal vs actual constants |

The OR-04 `owner-decision-proposal.md` note that `event_kind`/`evidence_sha256` were unvalidated was accurate before A02; A02 now supplies synthetic validation, but does not constitute production verification. The A02 mapping failure remains a recorded historical result; OR-05's correction is a proposed governance adoption, not a rerun/redefinition.

## 3. Not production-verified / conditions before implementation

The following remain unverified or open and must not be promoted to “passed”:

1. Real HTTPS retrieval/TLS/redirect/cache/raw-body SHA-256 against an authoritative host (A02 used synthetic fixtures and did not network).
2. Production parser/loader/evidence resolver, concurrency/partial writes, resource limits, and migration behavior; A02 only exercised an in-memory synthetic validator.
3. Real Provider ID registration, real reviewed initial record, real matrix, real consumer, and actual Provider/platform certification scope.
4. Review cadence/staleness policy, authoritative validation clock/timezone, and review-fact governance.
5. Operational choices for U-08 through U-17 (evidence formats/cache, staleness, free-form grammar, date clock, Deprecated adapter shape, SourceDrift surface, permanent reservation, schema evolution, C-01 reuse).
6. Adoption of the capability mapping correction and any future A02-style re-validation required by the Owner.
7. Owner designation of matrix path and maintenance/review roles.

**Recommendation:** approve Schema v1 freeze only with those conditions recorded. Without explicit Owner approval, Schema v1 remains a proposal and C-03 remains blocked.
