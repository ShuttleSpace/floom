# Capability Mapping Verification — OR-06

**Scope:** narrow read-only verification of the existing C-01 capability constants and their relationship to certification records. This is not a full PoC rerun and does not modify source/tests.

## 1. Authoritative source

`crates/platform/floom-platform/src/capabilities.rs:58` defines `pub struct Capability: u32`; named constants at lines 60–81 define the approved mapping:

| ID | Constant | Value | `u32` bit |
|---|---:|---:|---:|
| `windowing` | `Capability::WINDOWING` | `0x0001` | 0 |
| `clipboard` | `Capability::CLIPBOARD` | `0x0002` | 1 |
| `ime` | `Capability::IME` | `0x0004` | 2 |
| `accessibility` | `Capability::ACCESSIBILITY` | `0x0008` | 3 |
| `webgpu` | `Capability::WEBGPU` | `0x0040` | 6 |
| `software_render` | `Capability::SOFTWARE_RENDER` | `0x0080` | 7 |
| `touch` | `Capability::TOUCH` | `0x0100` | 8 |
| `native_view` | `Capability::NATIVE_VIEW` | `0x0400` | 10 |

`all_bits = 0x05cf`. There is no mapping for unknown bits (`0x0010`, `0x0020`, `0x0200`, and combinations containing them).

## 2. Verification performed

- Parsed/checked the named constants in the current source without editing it.
- Executed a narrow Rust check against the existing cached `floom_platform` artifact (Rust 1.99.1): **8/8 named-capability checks PASS**; `all_bits == 0x05cf`; `u32` confirmed; `unknown` bits rejected.
- Static inspection of `crates/platform/floom-platform/src/certification.rs`: `CertificationRecord::new(platform, capability, provider, state, review)` requires explicit identity and state arguments; no code path constructs certification records from `Capability` bitflags or `PlatformCapabilities`.
- First attempt with Rust 1.100.1 against 1.99.1 artifacts failed with E0514 (compiler/artifact mismatch), an environment/toolchain mismatch, not a source failure. Re-run with 1.99.1 passed.

## 3. Historical discrepancy preserved

POC-ADR06-A-02 recorded **129 pass / 1 fail** for 130 checks; the sole failure was the OR-04 identity table's four wrong hexadecimal values under a `u16` label (`webgpu/software_render/touch/native_view` shown as `0x0010/0x0020/0x0040/0x0080`). This package verifies the current source and records the correction; it does **not** rewrite `docs/architecture-2.0/poc-adr06-a-02/` or `or-04`.

## 4. Boundary

Mapping verification does not create a matrix, register a Provider, create a certification record, implement a loader, or authorize C-03/M-01. Unknown/future bits have no default ID; consumers must fail closed. See `crates/platform/floom-platform/src/certification.rs` for the C-01/C-02 API and `docs/architecture-2.0/adr-06-finalization/certification-matrix-schema-v1-proposal.md` for Schema v1 rules.
