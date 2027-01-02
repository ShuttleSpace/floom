<!-- SPDX-License-Identifier: MIT -->
# Matrix Authority Decision — D1 Option A and Schema v1 Boundary

**Status: D1 APPROVED; EXACT PATH OPEN (U-05); NO MATRIX CREATED.**

## 1. Authority (approved)

`or-06/owner-decision-record.md:12` approves D1 Option A: **one versioned declarative Certification
Matrix is the authority for certification facts**. No runtime global registry or database; no
Provider discovery/probing; C-01 is the fact model; C-02 is the exact lookup API; the matrix is the
declaration authority.

## 2. Candidate path — not yet approved

The exact path is **not approved** (OR-06 U-05; `or-06/unresolved-items.md:9`). Two candidate names
exist in the tree:

| Source | Candidate path |
|---|---|
| OR-04/OR-05 proposal (`adr-06-finalization/owner-decision-proposal.md:13`, `unresolved-decisions.md:13`) | `docs/architecture-2.0/certification/certification-matrix.v1.tsv` |
| M-01-PREP governance proposal (`m-01-prep/readiness/matrix-governance-proposal.md:12`) and this round's brief | `docs/architecture-2.0/certification/certification-matrix.tsv` |

`docs/architecture-2.0/certification/` does **not** exist. Neither path is approved; the difference
is an unresolved naming conflict. Recommendation: Owner approves **one** exact path; this document
recommends `docs/architecture-2.0/certification/certification-matrix.tsv` (the schema version is a
column `schema_version=1`, so a `.v1` suffix duplicates versioning) and records the `.v1.tsv`
proposal as a superseded candidate. This recommendation does not create the file.

## 3. Frozen specification boundary (S1 `FROZEN_WITH_CONDITIONS`)

Source: `docs/architecture-2.0/adr-06-finalization/or-06/schema-v1-freeze-record.md`.

- UTF-8 without BOM; LF only; final newline; no CRLF/blank/comment lines; one exact 16-column header;
  one TAB separator; no quoting/escaping; no empty fields; no trimming; strict `schema_version=1`;
  unknown versions fail closed.
- Columns (exact order): `schema_version`, `record_id`, `revision`, `event_kind`, `platform`,
  `capability`, `provider`, `implementation`, `certification`, `reviewed_on`, `reviewer`, `reason`,
  `evidence_reference`, `evidence_sha256`, `platform_version`, `lifecycle`.
- Identity: `record_id` matches `^[a-z][a-z0-9_]*$`; revision starts at 1 and is contiguous; the
  identity triple (Platform × Capability × Provider) is immutable for a `record_id`; duplicate triple
  across different `record_id` rejected; identical revision rejected.
- Events: `Initial`, `StateTransition`, `EvidenceRefresh`, `ReReview`, `Deprecation`; deprecation is
  terminal; no reactivation or identity reuse; tombstones retained.
- Evidence: one primary reference per row (`repo:<path>`, `git:<40-hex>:<path>`, restricted
  `https://`); `evidence_sha256` 64 lowercase hex; missing/inaccessible/mismatch fails closed; no
  automatic calendar expiry. A hash mismatch is drift, not `ImplementationEvidence::Absent`.
- States: implementation ∈ `Unknown/NotAudited/Present/Partial/Stub/Absent`; certification ∈
  `Pending/Supported/Unsupported/NeedsRecheck`; `lifecycle` ∈ `active/deprecated`; `Supported` cannot
  pair with `Unknown`/`NotAudited`/`Stub`/`Absent`; `reviewed_on` real Gregorian `YYYY-MM-DD`,
  non-decreasing, future-date validation via injectable clock.
- C-01 fields/enums unchanged; C-02 `Missing/Found/Conflict` unchanged; `SourceDrift` stays in the
  adapter layer.

## 4. Not created / not authorized

No `certification/` directory, no matrix file, no parser/loader/validator, no row, no Supported
record, no runtime registry. Real HTTPS retrieval and production parser behavior remain unverified
(OR-06 `schema-v1-freeze-record.md` §3 conditions). M-01 and C-03 remain unauthorized.
