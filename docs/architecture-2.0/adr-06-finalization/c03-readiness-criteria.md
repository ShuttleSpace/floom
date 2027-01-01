# C-03 Readiness Criteria

**Status: PROPOSED GATE — PENDING OWNER APPROVAL.** Meeting these criteria is necessary but would not itself authorize C-03. C-03 remains blocked.

## Minimum gate

C-03 may not start implementation until all six conditions are met and recorded in an Owner decision:

| # | Condition | Required evidence | Current status |
|---|---|---|---|
| 1 | D1, D2, D3 approved | Owner decision record with explicit approval of authority, canonical IDs (including desktop scope), and compatibility policy | **Not met** — all proposals pending |
| 2 | Schema v1 frozen | Owner-approved schema version, columns, validation rules, lifecycle/evidence/date/TSV behavior | **Not met** — proposal pending |
| 3 | Matrix maintenance and review responsibility assigned | Named role/owner and reviewer process for adding/changing/revoking records, evidence verification, conflict handling, and deprecation | **Not met** — no authority assigned |
| 4 | At least one real, reviewed initial certification record | One non-synthetic record backed by real evidence and real review, passing schema and evidence validation | **Not met** — no real record exists; PoC synthetic fixtures are not acceptable |
| 5 | Real consumer designated | Named product caller/platform path whose owner commits to consume the opt-in view and states its scope | **Not met** — no consumer designated |
| 6 | Opt-in API and test scope defined | Approved scope for any new loader/adapter/API types and tests; explicitly preserves C-01/C-02 and legacy APIs | **Not met** — no API scope approved |

## Additional blocking items

- **Provider identity**: at least the Provider ID needed by the first real record must be explicitly registered by its implementation owner. No provider ID is approved yet; no discovery/probing is allowed.
- **Real authentication evidence**: the first record's evidence reference must resolve and match its SHA-256 under the frozen schema; a synthetic fixture or a matrix row alone is not product certification.
- **Desktop/OHOS decisions**: if the first real record touches desktop or OHOS, the D2 desktop-scope and platform/provider choices must be settled first.
- **Legacy behavior safeguard**: the C-03 implementation plan must show legacy `PlatformCapabilities`/`supports`/`require` behavior unchanged and retain C-02 lookup semantics.
- **No implicit switch**: any default enforcement or legacy removal remains out of C-03 scope unless separately authorized.

## Minimum authorized scope once the gate is met

C-03 should be scoped to the smallest useful increment:

1. Authoritative matrix file at the Owner-approved path, containing at least one real reviewed record.
2. Schema v1 loader/validator (structural, history/lifecycle, and evidence SHA-256 checks) with fail-closed behavior.
3. C-01-to-record construction and unchanged C-02 exact lookup integration.
4. Adapter-layer lifecycle/tombstone and conservative external declaration behavior, plus `SourceDrift` diagnostics.
5. Tests for valid/invalid parsing, revision/lifecycle, deprecated tombstone, evidence failure, exact identity conflict, Missing vs Absent, and legacy non-expansion.
6. No runtime global registry/database, no provider probing/discovery, no automatic bitflag-to-record generation.

## Explicitly not met / not authorized

- At proposal time, the gate has zero of six conditions fully evidenced.
- C-03, provider registration, loader implementation, matrix creation, and any product API change are **not authorized**.
- PoC-ADR06-A-01's 32 passing checks prove feasibility only; they are synthetic fixtures and do not satisfy condition 4.
- No formal certification record, capability claim, or risk acceptance results from this proposal.
