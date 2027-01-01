# ADR-06 Owner Decision Proposal

**Status: PENDING OWNER APPROVAL.** No item below is approved or frozen by this document.

This is the single decision package for ADR-06 finalization. Approval should be recorded in an Owner decision record; approval of this text must not be inferred from summary documents or implementation work.

## Decision D1 — Matrix Authority

### Recommended decision

**Approve ADR-06 Option A: Versioned Declarative Certification Matrix.**

The authority for certification facts is a single version-controlled, reviewable, traceable matrix file at an Owner-approved path (proposed canonical path: `docs/architecture-2.0/certification/certification-matrix.v1.tsv`; not created by this proposal).

Binding constraints:

1. One authoritative matrix file holds the certification record history; derived indexes/views are not authorities.
2. The matrix is version-controlled and every revision is diffable and reviewable.
3. No runtime global Registry, no runtime database, and no implicit discovery source is introduced.
4. C-01 remains the fact model (`ImplementationEvidence` and `CertificationStatus` stay separate dimensions) and C-02 remains the exact identity query.
5. A missing record returns `Missing`; it must never be converted into `Absent` or into an invented implementation-evidence value.
6. Two different `record_id` values using the same Platform × Capability × Provider triple must be rejected.
7. Certification records are never generated automatically from `Capability`/`PlatformCapabilities` bitflags or Provider probing.

### Why not B or C

- **Option B (runtime capability bits as authority)** was not selected: bitflags describe runtime capability claims, not reviewed certification; deriving records from them would repeat the drift and false-support risk ADR-06 identifies.
- **Option C (human/process review only)** was not selected as the sole source: it can work operationally, but lacks the single traceable artifact and schema validation that the PoC path provides.

### If not approved

ADR-06's authority source remains undecided; ADR-06 remains unchanged; no matrix is frozen as authority and C-03 stays blocked.

## Decision D2 — Canonical IDs and Identity Rules

### Recommended decision

Approve the following canonical identity rules and the registry proposal in `identity-registry-proposal.md`.

1. **Syntax**: every Platform ID, Capability ID, Provider ID, and record ID is ASCII lowercase matching `^[a-z][a-z0-9_]*$`.
2. **Matching**: exact, case-sensitive matching; no automatic trimming and no case folding.
3. **Capability IDs**: freeze the eight IDs and mappings: `windowing`, `clipboard`, `ime`, `accessibility`, `webgpu`, `software_render`, `touch`, `native_view`.
4. **Provider IDs**: each Provider ID is explicitly declared by its actual implementation owner in the identity registry; no Provider discovery, probing, or implicit registration. No real Provider ID or certification record is created by this proposal.
5. **Unknown bitflags**: an unknown capability bit has no default mapping and fails closed; adding a bit requires an explicit schema/registry decision.
6. **Platform IDs**: approve `web`, `tui`, `embedded`, `ios`, `android`, `ohos` as formal candidates, and resolve desktop as follows:
   - **Recommended (D2-desktop)**: represent desktop per OS with explicit platform IDs `desktop_macos`, `desktop_linux`, `desktop_windows`; do not use a bare `desktop` aggregate for `Supported` claims.
   - **Alternative (requires explicit Owner choice)**: `desktop` may be an aggregate identity only with a written definition of every target OS it represents; a `Supported` record must have reviewed evidence covering all declared targets; partial-OS evidence cannot claim full `desktop` support. `platform_version` is never a substitute for OS/platform identity.
   - Until this subdecision is approved, bare `desktop` is not allowed to assert `Supported` in the frozen schema.
7. **Deprecation**: deprecating a Platform, Capability, Provider, or record ID is terminal; history is retained and the ID is never reactivated or reused. Identity triples once used remain reserved.
8. **Record identity**: a `record_id` may have contiguous history revisions with the same identity; identity columns are immutable across a record's history; different `record_id` values may never share the same Platform × Capability × Provider triple.

### If not approved

The canonical sets and desktop scope remain proposals. No schema can be considered frozen, and no provider or platform ID is canonical.

## Decision D3 — Compatibility and Migration Policy

### Recommended decision

Freeze the dual-track compatibility policy in `compatibility-and-migration-policy.md`:

1. Existing `PlatformCapabilities`, `supports`, and `require` behavior remains unchanged.
2. The new certification view is **opt-in** only.
3. `Missing`, `Conflict`, `Pending`, `NeedsRecheck`, and `Unsupported` never declare external `Supported`.
4. Deprecated records are exposed as an adapter-layer `Deprecated` tombstone (distinct from `Missing`) and never declare external `Supported`; C-02's `Missing / Found / Conflict` enum and semantics are not changed.
5. Mismatch between legacy capability bits and the matrix is reported through an independent `SourceDrift` state; it is not folded into C-02's lookup result.
6. Conservative compatibility rule: in the opt-in view, external `Supported` requires an active, non-deprecated, evidence-valid matrix record with `CertificationStatus::Supported` **and** the legacy capability bit present. The new view never expands declared support beyond the legacy bit.
7. Migration is staged: shadow comparison (observe/report only) → opt-in view → separate Owner-authorized switch. Any breaking public API change requires separate authorization.

### If not approved

Legacy behavior stays unchanged and no opt-in certification view is authorized; C-03 remains blocked.

## Decision S1 — Certification Matrix Schema v1 Freeze

### Recommended decision

Approve `certification-matrix-schema-v1-proposal.md` as the Schema v1 proposal, subject to D1/D2/D3 and the conditions in that document. The freeze covers:

- exact TSV header and 16 columns;
- schema version 1 fail-closed behavior;
- contiguous revision, immutable identity, and duplicate identity rejection;
- review event kinds (`Initial`, `StateTransition`, `EvidenceRefresh`, `ReReview`, `Deprecation`);
- terminal deprecated tombstones with history retained;
- evidence reference syntax, SHA-256 binding, and unavailable/invalid evidence handling;
- strict UTF-8/LF/TSV/no-escaping rules, date validation, and unknown-field rejection.

Schema v1 is a freeze proposal only; no parser, loader, matrix, or product code is implemented here. The PoC schema did not yet include the proposed `event_kind` and `evidence_sha256` columns, so those additions are part of this governance decision and remain subject to later authorized implementation validation.

### If not approved

No schema is frozen; C-03 cannot start.

## Decision C03-G1 — C-03 Entry Gate

Approve the readiness criteria in `c03-readiness-criteria.md` as the minimum gate for C-03. This does **not** authorize C-03. At proposal time the gate is unmet: D1/D2/D3/S1 are pending, authority roles are not assigned, no real reviewed certification record exists, no real consumer is designated, and the opt-in API/test scope is not defined.

## Decision impact and authorization boundary

| Decision | Impact if approved | Separate authorization still required |
|---|---|---|
| D1 / D2 / D3 | Settles the authority, canonical identity set, and compatibility rules; prevents C-03 from using an ambiguous baseline | Providing or editing the authoritative matrix/registry, implementing APIs/loaders, and changing legacy behavior |
| S1 | Freezes the proposed Schema v1 semantics; enables a future C-03 plan | Implementing/validating the parser, loader, evidence retrieval, and tests; validating the new `event_kind`/`evidence_sha256` fields |
| C03-G1 | Adopts the entry criteria only | C-03 implementation, any Provider/record creation, and any remediation or public API change |

Approval of any decision is a governance decision only. It neither authorizes product code, certification records, provider registration, risk acceptance, nor any GAP-21 remediation. If an item is deferred or rejected, the default state in that item's section applies. No new architecture review stage is introduced; the Owner may approve all items in one decision record.

## Approval Record Template

The Owner may approve or reject each item in one record:

- D1: [ ] Approve Option A / [ ] Reject / [ ] Defer
- D2: [ ] Approve IDs and desktop recommendation / [ ] Approve IDs with aggregate desktop / [ ] Reject / [ ] Defer
- D3: [ ] Approve dual-track policy / [ ] Reject / [ ] Defer
- S1: [ ] Approve Schema v1 freeze / [ ] Reject / [ ] Defer
- C03-G1: [ ] Approve readiness criteria (not C-03 execution) / [ ] Reject / [ ] Defer

**Default if no explicit decision:** all items remain pending; ADR-06 is unchanged; option authority remains undecided; C-03 remains blocked and not authorized.
