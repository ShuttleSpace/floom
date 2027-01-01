# ADR-06 Final Owner Decision Package — OR-05

**Status: PROPOSED / PENDING OWNER DECISION.** This package is a read-only source reconciliation and governance proposal. ADR-06 is not amended, Schema v1 is not frozen, no matrix or Provider record is created, C-03 is not started, and no implementation is authorized.

## Baseline and evidence boundary

- Repository: `floom`; branch `main`; HEAD `4bec0234eecf9409fd9121a37de61336c275375e`.
- Worktree before OR-05: pre-existing untracked governance packages (`docs/architecture-2.0/adr-06-finalization/`, `gap-21-*`, `gap-21-owner-review/`, `poc-adr06-a-02/`) and pre-existing C-01/C-02 worktree files (`crates/platform/floom-platform/src/certification.rs`, `tests/certification.rs`, modified `src/lib.rs`, modified `docs/progress.md`). OR-05 does not modify them.
- Inputs: OR-04 finalization proposals, POC-ADR06-A-01 reference, POC-ADR06-A-02 validation package, and current read-only source in `crates/platform/floom-platform`, `crates/app/floom`, and platform crates.
- No scan, build, test, PoC, dependency operation, network operation, or historical-evidence edit was performed in OR-05.

## Key findings

1. **Capability mapping correction is required.** `capabilities.rs` declares `Capability: u32` with named constants. OR-04's identity table has the correct values for `windowing`, `clipboard`, `ime`, and `accessibility`, but wrong values for `webgpu`, `software_render`, `touch`, and `native_view`, and labels the type `u16`. The authoritative mapping and all eight checks are in `capability-mapping-correction.md`. No source/test was changed.
2. **Canonical identity is proposed, not registered.** D2 proposes nine platform IDs (`web`, `tui`, `embedded`, `ios`, `android`, `ohos`, `desktop_macos`, `desktop_linux`, `desktop_windows`), eight capability IDs, and no real Provider ID yet. `PlatformBackend` names and runtime numeric `PlatformId` values are diagnostic/implementation identifiers, not certification identities; the explicit backend-to-platform mapping is in `raw/source-mapping.json`, `final-owner-decision-proposal.md`, and `c03-entry-gate.md`.
3. **D1/D2/D3 are ready for a single Owner decision.** D1 recommends Option A (single versioned declarative matrix); D2 recommends explicit canonical identity and per-OS desktop IDs; D3 recommends dual-track compatibility with opt-in certification, unchanged C-01/C-02, adapter-layer `SourceDrift` and Deprecated tombstone, and no legacy switch.
4. **Schema v1 is specification-complete but not frozen.** POC-ADR06-A-01 proved the original 14-column path with 17 synthetic fixtures / 32 passing checks. POC-ADR06-A-02 validated the 16-column additions with 130 new checks: 129 pass / 1 fail; the only failure is the OR-04 capability-mapping mismatch corrected for Owner adoption here. Production HTTPS, real Provider IDs/records, production loader, and operational policy remain unverified.
5. **C-03 remains blocked.** The six-condition entry gate is proposed in `c03-entry-gate.md`; even if the Owner approves D1/D2/D3 and freezes Schema v1, assigning roles, real Provider/record/consumer, and API/test scope remain unmet. Approval of this package does not authorize C-03 or any remediation.

## Package contents

| File | Purpose |
|---|---|
| `README.md` | Scope, baseline, key findings, navigation, and status boundaries |
| `capability-mapping-correction.md` | Independent correction record for all 8 capability IDs, `u32` type, unknown-bit and no-bitflag-record rules |
| `final-owner-decision-proposal.md` | Integrated D1/D2/D3/Schema/C-03/M-01 decision proposal and recommended approval sequence |
| `schema-v1-final-decision.md` | Schema v1 freeze recommendation, validated vs unverified scope, and explicit conditions |
| `c03-entry-gate.md` | Six-condition C-03 gate, current status, dependency on D1/D2/D3/S1 and roles/records |
| `unresolved-items.md` | Remaining Owner decisions, unverified items, and new OR-05 follow-ups |
| `raw/source-mapping.json` | Machine-readable capability, platform, Provider, bitflag, and PlatformBackend mapping record |
| `raw/decision-matrix.json` | Machine-readable decision options, recommendations, defaults, impacts, and authorization boundaries |
| `raw/evidence-reference-index.json` | Citation index with file hashes and section/line references |
| `raw/evidence-manifest.sha256` | SHA-256 manifest for OR-05 outputs and referenced evidence/source files |

## Requested decisions

The Owner may decide in one record: capability-mapping correction adoption, D1, D2, D3, Schema v1 freeze (S1), M-01 conditional authorization, and C03-G1 gate approval. Each is separately rejectable/deferrable; the default if not decided is pending, with no freeze and no implementation authorization. C-03 execution and any real Provider registration or matrix creation remain separately unauthorized.
