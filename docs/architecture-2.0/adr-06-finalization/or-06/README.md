# ADR-06 Finalization — OR-06 Final Decision Application

**Status: COMPLETED (narrow verification + governance record).**
**Baseline:** `main` @ `4bec0234eecf9409fd9121a37de61336c275375e`; working tree already had OR-05/C-01/C-02 and earlier evidence changes/untracked artifacts. This package adds only OR-06 files; no source, ADR original, Cargo, CI, Vendor or historical evidence was modified.

## Outcome

- **D1: APPROVED** — Option A, one versioned declarative Certification Matrix is the authority. No runtime global Registry/database, no automatic Provider discovery/registration, no bitflag-to-record synthesis.
- **D2: APPROVED** — nine Platform IDs, eight Capability IDs with verified `u32` bit mapping, explicit Provider IDs. No real Provider ID is registered or approved.
- **D3: APPROVED** — dual-track compatibility/migration policy; legacy `PlatformCapabilities`, `supports`, `require`, C-01/C-02 semantics remain unchanged; certification view is opt-in; `SourceDrift` is adapter-layer only.
- **S1: APPROVED — CONDITIONAL FREEZE** — Schema v1 specification is `FROZEN_WITH_CONDITIONS`; the 8 freeze checklist items pass. Production evidence/loader/HTTPS/roles/records remain open.
- **C03-G1: APPROVED (gate principles only)** — six-condition gate adopted; **C-03 remains BLOCKED / NOT AUTHORIZED** (2/6 conditions met; 4/6 open).
- **Not granted:** M-01, real Provider registration, real records/matrix, loader/parser, product API/source changes, legacy switch, C-03, risk acceptance, Finding closure.

## Narrow verification evidence

Verified against `crates/platform/floom-platform/src/capabilities.rs` (named constants lines 58–81) and `certification.rs`:

| Check | Result |
|---|---|
| Eight capability names/values; `u32`; unknown bits fail closed | **8/8 PASS**; `all_bits=0x05cf`; unknown `0x0010`/`0x0020`/`0x0200` rejected |
| No bitflag-to-`CertificationRecord` synthesis | No code path found in `certification.rs`; record construction requires explicit args |
| POC-ADR06-A-02 mapping defect | Confirmed historical failure; corrected mapping recorded here; historical files untouched |
| Full 130-check PoC rerun | Not performed; historical 129/130 preserved |

First verification attempt used rustc 1.100.1 against existing 1.99.1 artifacts and failed with E0514; rerun with Rust 1.99.1 artifacts succeeded. Temporary `/tmp/or06_verify*` artifacts were removed.

## Files

- [owner-decision-record.md](owner-decision-record.md) — authoritative OR-06 decision transcription
- [capability-mapping-verification.md](capability-mapping-verification.md) — mapping evidence and boundaries
- [adr-06-final-amendment.md](adr-06-final-amendment.md) — amendment record; original ADR untouched
- [schema-v1-freeze-record.md](schema-v1-freeze-record.md) — conditional freeze record
- [c03-gate-status.md](c03-gate-status.md) — six-condition gate assessment
- [unresolved-items.md](unresolved-items.md) — open conditions and blockers
- `raw/verification-results.json` — machine-readable verification and decision summary
- `raw/evidence-manifest.sha256` — SHA-256 manifest for cited inputs and OR-06 outputs

## Boundaries retained

This package does not create a matrix, register Providers, create records, implement a loader, or authorize C-03. The decision source is the OR-06 Owner instruction; no earlier separately signed OR-05 form exists in the repository. See [unresolved-items.md](unresolved-items.md).
