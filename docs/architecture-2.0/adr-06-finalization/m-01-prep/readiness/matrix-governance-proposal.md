<!-- SPDX-License-Identifier: MIT -->
# M-01-PREP Stage 3 — Matrix Governance Proposal

**Status: PROPOSAL ONLY.** No matrix file is created, no parser or loader is written, no runtime
Registry is introduced. This is the smallest governance shape that can hold one record and still
be auditable.

## 1. Authority

| Item | Proposal |
|---|---|
| Single authoritative file | `docs/architecture-2.0/certification/certification-matrix.tsv` |
| Format | Schema v1, 16-column TSV, UTF-8, LF, no BOM, one record per row |
| Header | `schema_version` line first; unknown `schema_version` fails closed |
| Additional sources | **None.** A second matrix file is a merge request, not a matrix |
| Runtime Registry / database | **Not permitted.** The file is read at build or by an explicit consumer, never discovered at run time |
| Provider auto-registration | **Not permitted.** A record is written by a person, reviewed by a person |
| Derivation from `Capability` bitflags | **Not permitted.** A bitflag is a runtime claim, not a certification |

The reason for one file rather than one per platform is the failure mode that already happened in this
repo: `docs/gates/*.md` are six separate ledgers, and [gate-ledgers-cite-paths] records that they
silently rotted to 2.x paths because nothing compiled or grepped them. One file with one schema can be
checked by one script; six files drift independently.

## 2. Ownership (roles, not people)

| Role | Responsibility | Counted as |
|---|---|---|
| Matrix Maintainer | Owns the file, applies accepted changes, keeps row order stable | 1 role |
| Record Proposer | Drafts a record with evidence references; may be the implementer | any |
| Evidence Reviewer | Independently checks that `evidence_reference` supports the claimed state | ≥1, must differ from the proposer for `Supported` |
| `Supported` Approver | The Owner, or a role the Owner names in a decision record | Owner-delegated |
| Periodic Re-reviewer | Re-checks `reviewed_on` age and evidence reachability | 1 role |

No person is named in this document. Naming them is OD-M01-3 in `owner-decisions-required.md`.

## 3. Lifecycle

### 3.1 `record_id`

- Allocated once, never reused, never renumbered.
- Proposed shape: `<platform>.<capability>.<provider>` — readable, collision-free within a matrix
  that forbids duplicate identity tuples.
- A `record_id` whose identity tuple changes is a **new record**, not an edit.

### 3.2 `revision`

- Integer, starts at 1, increments by exactly 1 per accepted change to that record.
- A revision that changes only `evidence_sha256` / `reviewed_on` while `event_kind = evidence_update`
  is legal and does **not** change `implementation` or `certification`. POC-ADR06-A-02 §B verified this
  path.
- History is append-only in the sense that no prior revision row may be deleted. Whether the file
  keeps every revision or only the latest plus a change log is a decision for OD-M01-2.

### 3.3 `event_kind`

Legal values from Schema v1: `initial`, `evidence_update`, `status_change`, `deprecate`,
`recheck`. Anything else fails closed. `deprecate` writes a tombstone; the row is retained and the
record is reported `Unsupported` outward, never `Missing`.

### 3.4 `evidence_reference` and `evidence_sha256`

- `evidence_reference` is a repo-relative path plus a section anchor — the shape
  [gate-ledgers-cite-paths] already proved necessary, and `scripts/check-gate-paths.sh` already
  enforces for `docs/gates/*.md`.
- `evidence_sha256` is the hash of the referenced file at review time. When the file changes the hash
  no longer matches, which is a **drift signal**, not a state change: the record keeps its state and
  is flagged for re-review. Converting a hash mismatch into `ImplementationEvidence::Absent` would be
  wrong — the implementation did not disappear, the evidence moved.
- Evidence that is missing, unreadable or expired is reported as such and the record is **not**
  silently downgraded.

### 3.5 `reviewed_on`

- `YYYY-MM-DD`, validated as a real calendar date, not a plausible string.
- A record with no `reviewed_on` is invalid, not "pending".

### 3.6 Tombstones and identity

- `deprecate` retains the row; deleting it would lose the fact that the tuple was once certified.
- A deprecated identity may not be reactivated and may not be reused by a different Provider.

## 4. Governance process (minimum)

1. Proposer drafts a row + evidence reference.
2. Reviewer checks evidence against the claimed `implementation` and `certification`.
3. For `Supported` only: Owner (or delegate) approves.
4. Maintainer applies; `revision` increments; `reviewed_on` set.
5. Re-review triggered by: `evidence_sha256` mismatch, `reviewed_on` older than the agreed window,
   or a capability implementation change.
6. Schema change: new `schema_version`, all rows migrate in one reviewed change. No in-place field
   reinterpretation.

## 5. Future CI duty (not implemented)

A future check would parse the file, verify the 16 columns, verify `record_id` uniqueness, verify
`evidence_reference` paths exist (the `check-gate-paths.sh` pattern), and compare `evidence_sha256`
against the referenced file. That check does not exist. POC-ADR06-A-02 proved the *rules* with
synthetic fixtures; it did not produce a parser this repo ships, and this round is not authorized to
write one.

## 6. What this proposal deliberately does not do

- No loader, parser, database, or runtime Registry.
- No auto-discovery of Providers.
- No generation of records from `Capability` bits.
- No matrix file, no first row.
- No schema freeze (that is OR-05 S1, still `PENDING OWNER DECISION`).

## 7. Related

- `docs/architecture-2.0/adr-06-finalization/certification-matrix-schema-v1-proposal.md`
- `docs/architecture-2.0/adr-06-finalization/compatibility-and-migration-policy.md`
- `docs/architecture-2.0/adr-06-finalization/or-05/schema-v1-final-decision.md`
- `docs/architecture-2.0/poc-adr06-a-02/revision-event-validation.md`
- `docs/architecture-2.0/adr-06-finalization/m-01-prep/readiness/initial-record-candidate.md`
