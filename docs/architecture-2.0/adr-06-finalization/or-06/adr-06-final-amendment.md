# ADR-06 Final Amendment Record — OR-06

**Status: RECORDED / APPLIED AS A GOVERNANCE AMENDMENT RECORD.** This file records the OR-06 Owner decision and does not modify the original ADR file (`docs/architecture-2.0/adr/ADR-06-platform-capability-provider-certification.md`) or any historical proposal.

## 1. Decisions applied

- **D1 (Authority):** Option A — a single versioned declarative Certification Matrix is the authority for certification facts. It is not a runtime global registry/database and does not discover, probe or automatically register Providers. C-01 remains the fact/lifecycle model; C-02 remains the exact lookup API.
- **D2 (Identity):** Approved nine Platform IDs (`web`, `tui`, `embedded`, `ios`, `android`, `ohos`, `desktop_macos`, `desktop_linux`, `desktop_windows`), eight Capability IDs with the verified `u32` mapping, and explicit Provider IDs. Provider registration is separate; no real Provider ID is approved here. Per-OS desktop IDs are required for Supported claims; bare `desktop` fails closed for Supported.
- **D3 (Compatibility):** Approved dual-track compatibility: legacy `PlatformCapabilities`, `supports`, `require` and C-02 `Missing/Found/Conflict` remain unchanged; certification consumption is opt-in; `SourceDrift` is an adapter-layer diagnostic; deprecated tombstones remain visible and never declare external `Supported`; no automatic switch or legacy removal.

## 2. Boundaries retained

No ADR text was edited, no schema/loader/matrix was created, no Provider was registered, and no product source/API/test was changed. The original ADR, POC evidence, OR-04 and OR-05 remain intact. The amendment is conditional on the unresolved operational items in `unresolved-items.md` and on separate authorization for any implementation.

## 3. Sources

- `docs/architecture-2.0/adr-06-finalization/or-06/owner-decision-record.md`
- `docs/architecture-2.0/adr-06-finalization/or-05/final-owner-decision-proposal.md` §1–§3
- `docs/architecture-2.0/adr-06-finalization/or-05/capability-mapping-correction.md`
- `docs/architecture-2.0/adr-06-finalization/compatibility-and-migration-policy.md`
- `docs/architecture-2.0/adr-06-finalization/identity-registry-proposal.md`
- Original ADR: `docs/architecture-2.0/adr/ADR-06-platform-capability-provider-certification.md` (read-only)
