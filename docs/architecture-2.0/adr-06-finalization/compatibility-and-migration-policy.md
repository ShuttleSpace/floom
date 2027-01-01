# Compatibility and Migration Policy Proposal

**Status: PROPOSED — PENDING OWNER APPROVAL.** No public API, capability bits, or product behavior is changed by this document.

## 1. Frozen compatibility boundary (D3)

1. **Legacy track is unchanged.** `PlatformCapabilities` bitflags, `supports(...)`, `require(...)`, and all existing platform/backend behavior keep their current semantics. No existing caller is changed or required to adopt certification.
2. **Certification track is opt-in.** A new certification view may be consulted only through an explicitly opted-in API/path approved for implementation. There is no automatic global enforcement and no implicit switch based on file presence.
3. **C-02 is unchanged.** `query_certification(...)` keeps its exact three-axis lookup and `Missing / Found / Conflict` results. New lifecycle/evidence behavior is in an adapter layer above/around C-02.
4. **C-01 is unchanged as the fact model.** `ImplementationEvidence` and `CertificationStatus` remain independent; no new enum/API is proposed here.

## 2. External support decision (opt-in view)

Policy: the new view is conservative — it may report `Supported` only when **all** of these hold:

- the legacy capability bit is present for that platform (the new view never expands declared support);
- an active (non-deprecated) matrix record exists for the exact Platform × Capability × Provider triple;
- C-01 validates the state and `certification == Supported`, so the record's `declared_support()` is `Supported` (C-01 rejects `Supported` paired with `Unknown`, `NotAudited`, `Stub`, or `Absent`; `Partial` remains subject to C-01's state rules);
- the record's evidence reference resolves and matches its recorded SHA-256;
- no structural/identity/conflict/validation error affects the lookup.

No other combination may declare external `Supported`. In particular:

| Matrix/validation condition | External declaration | Notes |
|---|---|---|
| `Missing` | Unsupported (not Supported) | C-02 remains `Missing`; distinct from `Absent` |
| `Found`, `Pending` | Unsupported | Never promoted to Supported |
| `Found`, `NeedsRecheck` | Unsupported | Also used when evidence fails validation |
| `Found`, `Unsupported` | Unsupported | Explicit unsupported certification |
| `Found`, `Conflict` | Unsupported | Conflict is surfaced; never silently resolved |
| `Found`, active `Supported`, C-01 state valid, evidence valid | Supported only if legacy bit also present | Opt-in only; `Partial` is not promoted beyond C-01's valid state rules |
| Matrix says Supported but legacy bit absent | Unsupported + `SourceDrift` | Legacy boundary is not expanded |
| Deprecated record | Unsupported via `Deprecated` tombstone, distinct from `Missing` | History retained; no reactivation |
| Evidence inaccessible/hash mismatch | Unsupported + effective `NeedsRecheck` diagnostic | Historical row not rewritten |
| Unknown/unregistered IDs or unknown schema version | Fail closed / validation error | No fallback mapping |

Explicit implementation evidence `Absent` is a `Found` record with implementation `Absent`, not `Missing`; it declares Unsupported.

## 3. `SourceDrift`

`SourceDrift` is an independent diagnostic state in the compatibility/adaptation layer, not a value inserted into C-01 or a fourth C-02 lookup result:

- **Bit without record** — legacy bit set, but matrix has no active supported record for the identity (Missing/Pending/NeedsRecheck/Unsupported/Deprecated/invalid evidence). External view remains Unsupported; diagnostic reports drift so operators can reconcile.
- **Record without bit** — matrix claims Supported but legacy bit is absent. External view remains Unsupported (never expand support); diagnostic reports drift.
- **Both absent** — no drift; Unsupported by default.
- Legacy-only legacy callers are untouched and continue to see legacy bits only; drift is observable in the opt-in/diagnostic path.

## 4. Migration stages (no switch in this round)

1. **Shadow comparison (pre-opt-in).** Load/validate a proposed matrix and compare against legacy capabilities for diagnostics/reporting only. No callers change behavior; reports include drift and schema/evidence failures. No product API is switched.
2. **Opt-in certification view.** After the schema is frozen and implementation is separately authorized, an explicit new API can consume the matrix for opted-in callers only. Legacy calls remain unchanged.
3. **Owner-authorized switch.** Any change to default enforcement, legacy API removal, or replacing bitflag authority requires a separate explicit Owner authorization and compatibility plan. No switch is approved by this proposal.

Rollback/disengagement: because the view is opt-in, an opt-in caller can stop using it without changing legacy behavior. Matrix removal or rollback must retain review history and must not rewrite historical records; governance of retention is in `c03-readiness-criteria.md` and `unresolved-decisions.md`.

## 5. Breaking changes and versioning

- Changing an existing public API signature or behavior is a breaking change requiring separate explicit authorization after a migration/compatibility plan.
- Schema changes use `schema_version`; unknown versions fail closed. A new schema version requires its own approval; v1 records are not silently reinterpreted.
- ID deprecation retains history and tombstones; IDs are never reused.
- Any legacy-to-certification mapping bug is fixed in the adapter layer without changing C-01/C-02 semantics.

## 6. What is explicitly not decided

- The exact Rust type/signature/name of the opt-in API is not approved.
- No automatic default enforcement date, deprecation schedule, or removal date for legacy APIs is set.
- No matrix file is created or imported, and no certification claim is made.
- C-03 remains blocked until its readiness criteria are met.
