# Capability Mapping Correction — Proposal

**Status: PROPOSED CORRECTION — PENDING OWNER ADOPTION.** This is an independent correction record for OR-05. It does not overwrite OR-04 or POC-ADR06-A-02 history and does not modify source code or tests.

## 1. Authoritative basis

The authoritative mapping is the named Rust constants in `crates/platform/floom-platform/src/capabilities.rs`, not copied numeric literals:

- `Capability` is declared as `pub struct Capability: u32` at `capabilities.rs:58`.
- Constants are at `capabilities.rs:60,67,70,73,75,77,79,81`.
- OR-04 `identity-registry-proposal.md:16` currently labels its column `Legacy bit (u16)` and lists the values below.
- POC-ADR06-A-02 `platform-identity-validation.md` recorded the mismatch and failed check 15 (`8 capability ID-to-bitflag mappings match actual Capability constants`).

Hex values below are verification information only; the named constant and expression are the formal mapping.

## 2. Complete eight-capability reconciliation

| Canonical Capability ID | Formal named mapping (authoritative) | Expression | Actual hex (check) | OR-04 proposed hex | Result |
|---|---|---|---|---:|---:|---|
| `windowing` | `Capability::WINDOWING` | `1 << 0` | `0x0001` | `0x0001` | matches |
| `clipboard` | `Capability::CLIPBOARD` | `1 << 1` | `0x0002` | `0x0002` | matches |
| `ime` | `Capability::IME` | `1 << 2` | `0x0004` | `0x0004` | matches |
| `accessibility` | `Capability::ACCESSIBILITY` | `1 << 3` | `0x0008` | `0x0008` | matches |
| `webgpu` | `Capability::WEBGPU` | `1 << 6` | `0x0040` | `0x0010` | **mismatch — correct proposal** |
| `software_render` | `Capability::SOFTWARE_RENDER` | `1 << 7` | `0x0080` | `0x0020` | **mismatch — correct proposal** |
| `touch` | `Capability::TOUCH` | `1 << 8` | `0x0100` | `0x0040` | **mismatch — correct proposal** |
| `native_view` | `Capability::NATIVE_VIEW` | `1 << 10` | `0x0400` | `0x0080` | **mismatch — correct proposal** |

All eight entries were checked. There are no additional entries in the proposal table. Four values match; four require correction. The restored proposal table should use the named constants and record the actual `u32` type and hex values above.

## 3. Required corrections and invariants

1. **Correct the proposal table** in a future Owner-approved governance edit: change the column/type from `Legacy bit (u16)` to the actual `u32` bit type and correct `webgpu`, `software_render`, `touch`, and `native_view` to `0x0040`, `0x0080`, `0x0100`, and `0x0400`.
2. **Unknown or future bits have no default mapping.** Bit positions not defined by the named `Capability` constants — including `0x0010` (bit 4), bits 5 and 9, and any future constant — must fail closed rather than map to a guessed ID. This is a negative requirement on identity lookup.
3. **Never generate a `CertificationRecord` from a bitflag.** A legacy bit only states runtime capability; certification requires an explicit matrix record, reviewed evidence, and validation. The opt-in compatibility view is defined in `compatibility-and-migration-policy.md`.
4. **No source or test changes in OR-05.** The constants and tests remain untouched. The correction is to the design/proposal input; any implementation validation is separately authorized future work.
5. **Historical status preserved.** The OR-04 table and POC failure remain as written. This record proposes the correction and records that the POC did not re-run; it does not claim a new check passed.

## 4. Effect on the decision package

Adopting this correction removes the only failed POC-ADR06-A-02 check at the proposal level and aligns D2 identity mapping with the actual implementation. It does not freeze Schema v1, authorize C-03, register a Provider, create a matrix record, or change runtime behavior.
