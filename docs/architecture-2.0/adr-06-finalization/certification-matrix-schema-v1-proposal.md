# Certification Matrix Schema v1 Proposal

**Status: PROPOSED FREEZE — PENDING OWNER APPROVAL.** No matrix file, parser, loader, or product code is created by this proposal.

This proposal extends the POC-ADR06-A-01 TSV format. The PoC proved the core path with synthetic fixtures (17 fixtures, 32 passing checks, 0 failures) and concluded **FEASIBLE WITH CONDITIONS**. The PoC format did not include the proposed `event_kind` and `evidence_sha256` columns; those are governance additions in this schema proposal and must be validated by any later authorized implementation. The PoC is not production verification.

## 1. File and TSV grammar

- Encoding: valid UTF-8, no BOM.
- Line endings: LF (`\n`) only; CRLF is rejected; final newline required.
- Structure: exactly one header line, then one or more record lines; no blank lines, no comment lines.
- Header: exact 16 names in exact order; any unknown, missing, reordered, or renamed column is rejected.
- Separator: a single TAB (`0x09`) between fields. Quoting, escaping, and multi-line fields are not supported in v1.
- Fields: no field may be empty; no field may contain TAB, CR, LF, NUL, or other ASCII control characters; values are not trimmed. Leading/trailing spaces make a field invalid. Free-form text fields (`reviewer`, `reason`, `platform_version`) may contain ordinary printable spaces internally.
- `schema_version` must be `1` for every row. Any other value fails closed with an unsupported-version error; no best-effort parsing of future versions or unknown fields.
- Rows belonging to the same `record_id` must be contiguous and ordered by ascending `revision`; interleaving records is rejected.
- `revision` is a base-10 positive integer `[1-9][0-9]*` (no sign, no leading zero).
- `reviewed_on` is `YYYY-MM-DD`, validated as a real Gregorian calendar date; no time or timezone component in v1. Per record, `reviewed_on` is non-decreasing across revisions; a date later than the validation UTC date is rejected (injectable clock for tests).
- All ID fields (`record_id`, `platform`, `capability`, `provider`) must match `^[a-z][a-z0-9_]*$` and match exactly; there is no implicit trim or case folding.

## 2. Columns

| # | Column | Required value / rule |
|---|---|---|
| 1 | `schema_version` | Literal `1` |
| 2 | `record_id` | Lowercase ID; owns the revision history |
| 3 | `revision` | Positive contiguous integer starting at 1 per `record_id` |
| 4 | `event_kind` | `Initial`, `StateTransition`, `EvidenceRefresh`, `ReReview`, `Deprecation` |
| 5 | `platform` | Registered Platform ID |
| 6 | `capability` | Registered Capability ID |
| 7 | `provider` | Registered Provider ID |
| 8 | `implementation` | `Unknown`, `NotAudited`, `Present`, `Partial`, `Stub`, `Absent` |
| 9 | `certification` | `Pending`, `Supported`, `Unsupported`, `NeedsRecheck` |
| 10 | `reviewed_on` | Strict ISO calendar date `YYYY-MM-DD` |
| 11 | `reviewer` | Non-empty review identity/role string |
| 12 | `reason` | Non-empty review reason string |
| 13 | `evidence_reference` | Primary evidence reference, format in §5 |
| 14 | `evidence_sha256` | Exactly 64 lowercase hexadecimal characters, required on every row |
| 15 | `platform_version` | Non-empty exact platform/runtime version scope string; never an OS/platform identity substitute |
| 16 | `lifecycle` | `active` or `deprecated` |

The two C-01 dimensions remain independent columns. State validity is also checked by C-01: for example `Supported` with `Unknown`, `NotAudited`, `Stub`, or `Absent` is rejected.

## 3. Revision, identity, and duplicate rules

1. Revision 1 of a record is the initial row; it must be `event_kind=Initial` and `lifecycle=active`.
2. Revisions for one `record_id` are contiguous (`1, 2, 3, ...`); gaps, duplicates, and out-of-order rows are rejected.
3. `platform`, `capability`, and `provider` are immutable for the entire history of one `record_id`.
4. A later revision of the same `record_id` may repeat the same identity; this is the only allowed form of identity repetition.
5. Two different `record_id` values with the same Platform × Capability × Provider triple are rejected, even if one is deprecated.
6. A once-used identity triple remains reserved; a deprecated record's triple cannot be reused.
7. Every revision after 1 must differ from its previous row in at least one mutable field; a completely identical revision is rejected.

## 4. Review events and lifecycle

| `event_kind` | Required semantics |
|---|---|
| `Initial` | Only revision 1; lifecycle must be `active` |
| `StateTransition` | Revision > 1; `implementation` or `certification` (or both) changes; lifecycle stays `active`; applied through C-01 transition and appends history |
| `EvidenceRefresh` | Revision > 1; state and lifecycle unchanged; `evidence_reference` and/or `evidence_sha256` changes |
| `ReReview` | Revision > 1; state and lifecycle unchanged; at least one review fact (`reviewed_on`, `reviewer`, `reason`, `platform_version`, or evidence fields) changes and the row is not identical |
| `Deprecation` | Revision > 1; lifecycle changes `active -> deprecated`; state may remain unchanged or also change (if changed, apply C-01 transition); terminal |

- A `StateTransition`/`Deprecation` that changes state must satisfy C-01 state validation and preserve review history.
- Deprecation is terminal: no revision may follow a deprecated row; reactivation is forbidden.
- A deprecated record keeps its complete history. It is not deleted or rewritten as if it never existed.
- **Deprecated versus Missing:** the matrix adapter/query layer must recognize a deprecated tombstone distinctly from `Missing` and from an active record. It must never report a deprecated record as externally `Supported`. C-02 `Missing / Found / Conflict` semantics and API remain unchanged; lifecycle is handled by the matrix adapter layer (whether by wrapping an underlying `Found` or returning a separate adapter result). A deprecated identity must not collapse into `Missing`.
- Deprecated external declaration is always `Unsupported`.

## 5. Evidence references and hash binding

### Reference syntax (v1)

Exactly one primary reference per revision. Allowed forms:

- `repo:<relative-path>` — a tracked file in the repository tree containing the matrix revision. Path is POSIX-style, relative, no leading `/`, no `..` segment, no trailing/duplicate `/`.
- `git:<40-lowercase-hex-commit>:<relative-path>` — an explicit Git commit and tracked path. Full 40-character commit required; abbreviated hashes are not accepted.
- `https://<host>/<path>` — external public source over TLS; no credentials, no plain HTTP, no localhost/private-network shortcut.

`repo:` and `git:` may append `#L<start>` or `#L<start>-L<end>` as a line locator; the hash is of the complete file/blob bytes, not the selected lines. Host-local untracked paths (`file://`, absolute paths, `/tmp/...`) are not allowed in the authoritative matrix; they are not durable audit evidence.

### `evidence_sha256`

- Required on every row: exactly 64 lowercase hex characters.
- For `repo:`/`git:`: SHA-256 of the whole tracked file/blob bytes.
- For `https:`: SHA-256 of the exact HTTP response body bytes retrieved for the reference, with no transformation; prefer raw content endpoints over rendered pages.
- The C-01 boundary is unchanged: the loader maps the primary reference into `ReviewRecord.evidence_reference` as an opaque composed string (e.g. `<reference>;sha256=<hash>`); C-01 does not gain a new field.

### Validation and stale/inaccessible evidence

- Structural validation (offline, deterministic) checks syntax, fields, IDs, revisions, events, dates, state validity, hash syntax, and lifecycle.
- Evidence resolution validation checks that `repo:`/`git:` paths exist in the referenced tree/commit and hashes match; `https:` references must be retrievable and match the recorded hash. This must succeed before a new revision is accepted into the authoritative matrix and before any record is eligible to declare external `Supported`.
- Inaccessible, missing, or hash-mismatched evidence fails closed: the affected new revision is rejected; an existing active row is not eligible for external `Supported` and must be surfaced as effective `NeedsRecheck` / `Unsupported` with a diagnostic, without rewriting historical rows.
- Schema v1 defines no automatic calendar expiry. Evidence becomes stale through explicit `ReReview` / `NeedsRecheck` / `StateTransition` / `Deprecation`, or through failed evidence resolution. Any time-based review cadence is an operational policy decision, not an implicit schema timer.

## 6. C-01 / C-02 mapping and validation stages

1. **Parse/schema validation**: exact header, 16 fields, TSV grammar, enum/ID/date/event rules; reject unknown fields and future versions.
2. **Lifecycle/history validation**: contiguous revisions, immutable identity, duplicate-triple rejection, event transition rules, no revision after deprecation; build C-01 `CertificationRecord` objects.
3. **Evidence validation**: resolve references and verify SHA-256; fail closed as described above.
4. **Query integration**: C-02 `query_certification` remains exact and unchanged (`Missing`, `Found`, `Conflict`). The matrix adapter adds lifecycle/tombstone and evidence-eligibility handling outside C-02. `Missing` remains `Missing`; explicit `Absent` remains a `Found` record with implementation evidence `Absent`; `Pending`/`NeedsRecheck`/`Unsupported` remain found but externally `Unsupported`; `Conflict` never declares `Supported`.
5. **No legacy-bit generation**: no record is synthesized from `PlatformCapabilities` or runtime probes.

## 7. Remaining conditions before production

- Owner approval of D1/D2/D3 and this Schema v1 freeze.
- Authorized implementation and tests for the added `event_kind`, `evidence_sha256`, date calendar validation, and evidence resolution behavior; the PoC did not exercise these additions.
- Definition of the authoritative matrix owner/reviewer process and provider registry entries; see `c03-readiness-criteria.md`.
- No formal matrix or real certification record exists as a result of this proposal.
