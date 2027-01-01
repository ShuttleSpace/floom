# Owner Decision Record — OR-06

**Decision source:** Owner instruction for OR-06, dated 2027-01-01 (`GAP-21 / OR-06 — Final ADR-06 Decision Application`).
**Record status:** RECORDED — decisions applied in this package; no historical ADR or evidence is overwritten.
**Approval note:** No separately signed OR-05 approval form exists in the repository; the OR-06 Owner instruction is the decision source and explicitly supplies the approved decisions.

## 1. Decisions

| ID | Decision | Status | Scope |
|---|---|---|---|
| CAP-MAP-CORR | Adopt the corrected eight-capability mapping verified against `capabilities.rs`: named constants authoritative, `u32`, unknown/future bits fail closed. | APPROVED / VERIFIED | No source/test changes; no bitflag-generated records. |
| D1 | Option A: one versioned declarative Certification Matrix is the authority for certification facts. | APPROVED | No runtime global Registry or database; no Provider discovery/probing; C-01 fact model; C-02 lookup API; matrix is declaration authority. Exact path/roles remain open (U-05). |
| D2 | Canonical identity: nine Platform IDs, eight Capability IDs, explicit Provider IDs. | APPROVED | See §2; per-OS desktop IDs required for Supported; bare `desktop` not approved; no real Provider ID registered by this record. |
| D3 | Dual-track compatibility and migration. | APPROVED | Legacy `PlatformCapabilities`/`supports`/`require` unchanged; certification view opt-in; C-02 `Missing/Found/Conflict` unchanged; `SourceDrift` adapter-layer only; deprecated tombstones retained, never reactivated/reused/Supported externally; no default enforcement or legacy removal. |
| S1 | Schema v1 freeze | APPROVED — CONDITIONAL FREEZE | Status `FROZEN_WITH_CONDITIONS`; specification freeze only; production validation, real evidence, loader, roles and operational policies remain open. |
| C03-G1 | Six-condition C-03 entry gate adopted as principles. | APPROVED (principles only) | C-03 remains BLOCKED / NOT AUTHORIZED. |

## 2. Approved canonical identity

Platform IDs: `web`, `tui`, `embedded`, `ios`, `android`, `ohos`, `desktop_macos`, `desktop_linux`, `desktop_windows`.

Capability mapping (named constants in `crates/platform/floom-platform/src/capabilities.rs:58-81` are authoritative):

| Capability ID | Constant | `u32` value |
|---|---|---:|
| `windowing` | `Capability::WINDOWING` | `0x0001` |
| `clipboard` | `Capability::CLIPBOARD` | `0x0002` |
| `ime` | `Capability::IME` | `0x0004` |
| `accessibility` | `Capability::ACCESSIBILITY` | `0x0008` |
| `webgpu` | `Capability::WEBGPU` | `0x0040` |
| `software_render` | `Capability::SOFTWARE_RENDER` | `0x0080` |
| `touch` | `Capability::TOUCH` | `0x0100` |
| `native_view` | `Capability::NATIVE_VIEW` | `0x0400` |

Provider IDs require explicit implementation-owner registration and Owner approval. **No real Provider ID is approved or registered.** IDs are exact lowercase `^[a-z][a-z0-9_]*$`, never inferred from package names, diagnostic strings, bitflags or probes (see `docs/architecture-2.0/adr-06-finalization/identity-registry-proposal.md:49-81`).

## 3. Decisions explicitly not granted

- **M-01 matrix establishment:** NOT AUTHORIZED — prerequisites (path/roles, real Provider ID, real reviewed record) are unmet.
- **C-03 / loader / runtime registry:** BLOCKED / NOT AUTHORIZED.
- **Real Provider registration / real record / certification matrix:** NOT AUTHORIZED / NOT CREATED.
- **Product source/API changes, legacy switch, remediation:** NOT AUTHORIZED.
- **Risk acceptance / Finding closure:** NOT AUTHORIZED.
- **Git commit/push/merge/rebase:** NOT AUTHORIZED; worktree remains uncommitted.

## 4. Evidence citations

- `docs/architecture-2.0/adr-06-finalization/or-05/final-owner-decision-proposal.md` §§1–7
- `docs/architecture-2.0/adr-06-finalization/or-05/capability-mapping-correction.md`
- `docs/architecture-2.0/adr-06-finalization/c03-readiness-criteria.md`
- `docs/architecture-2.0/adr-06-finalization/certification-matrix-schema-v1-proposal.md`
- `crates/platform/floom-platform/src/capabilities.rs:58-81`
- `crates/platform/floom-platform/src/certification.rs`
- `docs/architecture-2.0/poc-adr06-a-02/README.md` (historical 129/130; not rewritten)
