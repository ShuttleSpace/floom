# ADR-06 Final Owner Decision Proposal — OR-05

**Status: PROPOSED FOR OWNER DECISION.** Approval is a governance decision only. It does not itself edit ADR-06, freeze Schema v1, create a matrix, register a Provider, implement a loader, modify source/tests, accept risk, or start C-03. Default if any item is not decided: remain pending / blocked.

## 1. Decision D1 — Authority (Option A)

**Recommended decision: APPROVE Option A — a single versioned declarative Certification Matrix.**

- The authoritative source of certification facts is one version-controlled, reviewable, traceable matrix file at the Owner-approved path (OR-04 proposal: `docs/architecture-2.0/certification/certification-matrix.v1.tsv`; not created by OR-05).
- No runtime global Registry or database is introduced. No Provider discovery, probing, or automatic registration is introduced. Historical rows are not rewritten; derived views/indexes are not authorities.
- No `CertificationRecord` may be generated from a `Capability` bitflag. C-01 remains the immutable fact/lifecycle model; C-02 remains the exact lookup API; the matrix is the declaration authority.
- **If not approved:** authority remains undecided; no matrix is authorized and C-03 remains blocked.

Source basis: `docs/architecture-2.0/adr-06-finalization/owner-decision-proposal.md:7-32`, `certification-matrix-schema-v1-proposal.md`, `compatibility-and-migration-policy.md`.

## 2. Decision D2 — Canonical Identity

**Recommended decision: APPROVE the canonical identity set and the correction record.**

### 2.1 Identifier rules

- IDs match `^[a-z][a-z0-9_]*$`, are matched exactly (no trimming/case folding), and are stable/across schema versions; a used identity is never reused.
- Platform version strings (e.g. OS versions) are `platform_version` scope fields and never Platform IDs.
- Unknown platform/capability/provider IDs, unknown schema versions, and future bit positions fail closed with no default mapping.
- Provider IDs require explicit implementation-owner registration and Owner approval. **No real Provider ID is approved or registered by this package.** No Provider is inferred from code location, package name, diagnostic string, or runtime probe.

### 2.2 Capability mapping (all eight; named constants authoritative)

The formal mapping is the named Rust constant in `crates/platform/floom-platform/src/capabilities.rs`; hex is verification data only.

| Capability ID | Authoritative constant | Actual value (`u32`) |
|---|---|---:|
| `windowing` | `Capability::WINDOWING` | `0x0001` |
| `clipboard` | `Capability::CLIPBOARD` | `0x0002` |
| `ime` | `Capability::IME` | `0x0004` |
| `accessibility` | `Capability::ACCESSIBILITY` | `0x0008` |
| `webgpu` | `Capability::WEBGPU` | `0x0040` |
| `software_render` | `Capability::SOFTWARE_RENDER` | `0x0080` |
| `touch` | `Capability::TOUCH` | `0x0100` |
| `native_view` | `Capability::NATIVE_VIEW` | `0x0400` |

This adopts the corrections in `capability-mapping-correction.md` (OR-04's proposal table had `webgpu/software_render/touch/native_view` as `0x0010/0x0020/0x0040/0x0080` under a `u16` heading). No bitflag creates a certification record; an unknown/future bit has no default ID.

### 2.3 Platform IDs (proposed candidates)

Approve the nine explicit candidates: `web`, `tui`, `embedded`, `ios`, `android`, `ohos`, `desktop_macos`, `desktop_linux`, `desktop_windows`.

Desktop **must** use the per-OS IDs for `Supported` claims. The bare `desktop` aggregate is not approved for Supported claims; if the Owner later wants a bare aggregate, separate approval must define its complete target-OS set and require evidence covering every target. Until then bare `desktop` fails closed (including for external Supported).

### 2.4 Explicit PlatformBackend identity mapping

This is a proposed adapter mapping, not a change to `PlatformBackend` or its diagnostic `name()`. The runtime numeric `PlatformId` and backend display name are not certification identities.

| App `PlatformBackend` | Selection/source | Proposed canonical Platform ID |
|---|---|---|
| `DesktopBackend` | `crates/app/floom/src/platform.rs:443`, selected by desktop/renderer-gpu cfg (`:160-168`) | compile target OS: macOS → `desktop_macos`; Linux → `desktop_linux`; Windows → `desktop_windows`; other target → no approved ID, fail closed |
| `DesktopSoftwareBackend` | `platform.rs:532`, selected by desktop/renderer-software cfg (`:171-181`) | same compile-target mapping; other target fails closed |
| `TuiBackend` | `platform.rs:630`, tui cfg (`:182-190`) | `tui` |
| `EmbeddedBackend` | `platform.rs:694`, embedded cfg excluding wasm/android/ios/ohos (`:195-205`) | `embedded` (scope in `platform_version`/evidence) |
| `IosBackend` | `platform.rs:768`, `ios` + `target_os=ios` (`:209-213`) | `ios` |
| `HarmonyBackend` | `platform.rs:1049`, `harmony` + `target_env=ohos` (`:222-226`) | `ohos` |
| `OhosWinitBackend` | `platform.rs/ohos_winit.rs:311`, `harmony-winit` + `target_env=ohos` (`:217-221`) | `ohos` |
| `WebBackend` | `platform.rs:1233`, `web` + `wasm32` (`:152-155`) | `web` |
| `AndroidBackend` | `platform.rs:1306`, `mobile` + `renderer-gpu` + `target_os=android` (`:156-159`) | `android` |
| `NoBackend` | `platform.rs:239`, fallback (`:227-231`) | none — no certification identity, fail closed |

`PlatformBackend::name()` is documented as diagnostic (`platform.rs:91-96`); observed runtime numeric IDs (`WinitPlatform` `3:1`, iOS `11:1`, Harmony `12:1`, Web `20:1`, Android `10:1`, Embedded `30:1`, TUI `40:1`) are not authoritative certification IDs. The exact cited mapping is in `raw/source-mapping.json`.

## 3. Decision D3 — Compatibility and Migration

**Recommended decision: APPROVE the dual-track compatibility policy in `compatibility-and-migration-policy.md`.**

1. Existing `PlatformCapabilities` bitflags, `supports(...)`, `require(...)`, and existing platform/backend behavior remain unchanged.
2. Certification view is **opt-in** only; no automatic global enforcement or implicit switch based on file presence.
3. C-02 exact lookup and `Missing / Found / Conflict` semantics remain unchanged. `Missing` is not `ImplementationEvidence::Absent`.
4. `SourceDrift` is an independent diagnostic in the consumer/adapter layer, not a C-01 enum value or fourth C-02 result. It reports bit-without-record, record-without-bit, or both-absent conditions.
5. Deprecated records are exposed as an adapter-layer `Deprecated` tombstone distinct from `Missing`, retain full history, cannot be reactivated or identity-reused, and never declare external `Supported`.
6. Conservative rule: external `Supported` requires active non-deprecated record, C-01 valid `Supported`, resolved matching evidence SHA-256, and the legacy capability bit present. The new view never expands declared support beyond legacy bits.
7. Migration is shadow comparison (report only) → explicitly authorized opt-in view → separately Owner-authorized switch. No default enforcement, legacy removal, or breaking public API change is approved here.

**If not approved:** legacy behavior stays as is; no opt-in certification view is authorized; C-03 remains blocked.

## 4. Decision S1 — Schema v1 Freeze

**Recommended decision: APPROVE Schema v1 as specified in `schema-v1-final-decision.md`, subject to adopting the capability-mapping correction and recording the unresolved Owner choices in `unresolved-items.md`.**

The 16-column TSV schema, strict grammar/date rules, revision/event/lifecycle semantics, evidence reference and SHA-256 binding, identity immutability, duplicate triple rejection, and fail-closed conditions are specified in OR-04's `certification-matrix-schema-v1-proposal.md` and validated synthetically by POC-ADR06-A-02 (129/130; sole failure was the design mapping corrected here). Schema freeze does not implement a parser/loader, create a matrix, or satisfy real-evidence requirements. The POC did not perform real HTTPS or production validation.

## 5. Decision M-01 — Authorization for Matrix Establishment

**Recommended decision: AUTHORIZE M-01 conditionally only after the prerequisites below are recorded; no matrix is created by OR-05.**

For this package, M-01 means establishing/populating the authoritative matrix at the Owner-approved path with at least one real, reviewed initial record whose evidence resolves and matches its SHA-256. It excludes production loader/C-03 API implementation, runtime enforcement, and legacy switching.

Conditions before M-01 starts:

1. D1, D2, D3, and S1 approved (including adoption of the capability correction);
2. Owner-approved matrix path and named maintenance/reviewer roles (U-05);
3. At least one implementation-owner-approved real Provider ID (U-06);
4. Named real review evidence and record with scope/version/platform/provider confirmed (U-07);

**If not approved:** no matrix establishment; default state is not authorized. Even if approved, M-01 creation requires a separate execution record and does not authorize C-03.

## 6. Decision C03-G1 — C-03 Entry Gate

**Recommended decision: APPROVE the six-condition entry criteria in `c03-entry-gate.md` as the minimum gate; C-03 remains BLOCKED/NOT AUTHORIZED.**

Approval adopts criteria only. Even after D1/D2/D3 and Schema v1 are approved, conditions 3–6 (roles, real record, designated consumer, opt-in API/test scope) and additional blockers (real evidence, Provider ID, desktop/OHOS scope where applicable, legacy safeguard, no implicit switch) remain. C-03 starts only after all are met and recorded with explicit implementation authorization.

## 7. Approval record template

For each item mark one: `[ ] Approve` / `[ ] Approve with conditions` / `[ ] Reject` / `[ ] Defer`.

- `[ ]` CAP-MAP-CORR: adopt `capability-mapping-correction.md` (u32 + corrected values; unknown bits fail closed; no record from bitflag).
- `[ ]` D1: approve Option A versioned declarative matrix.
- `[ ]` D2: approve canonical IDs, per-OS desktop IDs, explicit backend mapping, and Provider registration rules.
- `[ ]` D3: approve dual-track compatibility/migration policy.
- `[ ]` S1: freeze Schema v1 subject to conditions.
- `[ ]` M-01: authorize matrix establishment only after prerequisites.
- `[ ]` C03-G1: approve C-03 entry criteria without authorizing C-03.

**Default if no explicit decision:** all items remain pending; ADR-06 remains unchanged; Schema v1 is not frozen; no matrix, Provider registration, real record, loader, C-03, remediation, or risk acceptance is authorized.
