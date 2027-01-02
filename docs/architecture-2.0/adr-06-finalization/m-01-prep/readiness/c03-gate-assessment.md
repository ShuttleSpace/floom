<!-- SPDX-License-Identifier: MIT -->
# M-01-PREP Stage 5 — C-03 Gate Assessment

**Status: ASSESSMENT ONLY.** No gate is satisfied by this document. C-03 is not started and not
authorized. Every status below cites evidence that exists today on baseline
`b5619b4122d5533500abeab246e46b64ef43c27f`.

## 1. The six gates

| # | Gate | Status | Evidence |
|---|---|---|---|
| G1 | D1/D2/D3 formally approved | **NOT SATISFIED** | `or-05/final-owner-decision-proposal.md` status `PROPOSED / PENDING OWNER DECISION`; grep for `D1.*APPROVED`/`D2.*APPROVED`/`D3.*APPROVED` over `docs/architecture-2.0/adr-06-finalization/**/*.md` returns nothing. No Owner decision record exists for ADR-06. |
| G2 | Schema v1 frozen and conditions met | **PARTIALLY SATISFIED** | `or-05/schema-v1-final-decision.md` is a `PROPOSED FREEZE — PENDING OWNER DECISION`; the 16-column grammar, event kinds, identity immutability and fail-closed rules are specification-complete and were exercised by synthetic fixtures in POC-ADR06-A-01 (32 checks) and POC-ADR06-A-02 (130 checks, 129 pass / 1 fail = the OR-04 capability-mapping mismatch, corrected in `or-05/capability-mapping-correction.md`). Not frozen, no shipped parser. |
| G3 | Matrix maintenance and review responsibility assigned | **PARTIALLY SATISFIED** | `matrix-governance-proposal.md` defines five roles, lifecycle, and re-review triggers — a proposal, with no person named. `c03-readiness-criteria.md` condition 3 says "no authority assigned". |
| G4 | At least one real, reviewed certification record | **NOT SATISFIED** | No matrix file exists (`docs/architecture-2.0/certification/` does not exist). `initial-record-candidate.md` recommends `desktop_macos` × `clipboard` × `nspasteboard` at `ImplementationEvidence::Present` + `CertificationStatus::Pending` — deliberately not `Supported`, and not created. Synthetic fixtures are not acceptable per `c03-readiness-criteria.md`. |
| G5 | First real consumer designated | **PARTIALLY SATISFIED** | `first-consumer-proposal.md` names `TuiPlatform::set_text` (`crates/platform/floom-platform-tui/src/lib.rs:179`) as the only non-test, non-diagnostic consumer. No owner has committed to consume the opt-in view, and §6 item 3 (how the record slice reaches the consumer without a loader) is unresolved. |
| G6 | Opt-in API, file scope and test acceptance defined | **NOT SATISFIED** | No API scope approved. `c03-readiness-criteria.md` condition 6 is "Not met — no API scope approved". D3's dual-track shape is proposed only. |

## 2. What the statuses deliberately do not say

- **G2 `PARTIALLY SATISFIED` does not mean a production parser exists.** The two PoCs ran synthetic
  fixtures in a temp crate outside the repo. No `certification-matrix.tsv`, no loader, no validator is
  in the tree. "Schema FROZEN_WITH_CONDITIONS" would be an Owner decision, not a code fact.
- **G3/G5 `PARTIALLY SATISFIED` does not mean anyone is assigned.** A proposal that names roles is
  not an assignment; a proposal that names a call site is not a consumer commitment.
- **G4 `NOT SATISFIED` cannot be closed by this round.** The one candidate is `Pending` on purpose:
  no approved reviewer, no approved Provider ID, no `reviewed_on` with authority behind it.

## 3. Two independent prerequisites

M-01 (matrix creation) and C-03 (consumer integration) are separate authorizations and neither
implies the other:

| Prerequisite | M-01 | C-03 |
|---|---|---|
| D1/D2/D3 approved (G1) | required | required |
| Schema v1 frozen (G2) | required | required |
| Roles assigned (G3) | required | required |
| One reviewed record (G4) | **produced by M-01** | required input |
| Consumer designated (G5) | not required | required |
| Opt-in API scope (G6) | not required | required |

M-01 could start once G1–G3 hold and G4 is its own deliverable. C-03 cannot start until G4 produces a
record and G5/G6 are settled. This is why `owner-decisions-required.md` separates them.

## 4. Missing-capability note (not a gate)

`Capability::ACCESSIBILITY` is set by no preset (`crates/platform/floom-platform/src/capabilities.rs:17`
table: "none of them yet") although three adapters exist
(`floom-platform-desktop/src/accessibility.rs:81`, `floom-platform-ios/src/accessibility.rs:123`,
`floom-platform-android/src/accessibility.rs:147`). A certification record for accessibility would
therefore disagree with the runtime bit. This is recorded as an inconsistency to decide, **not** as a
C-03 gate — fixing it would be a product change and this round is not authorized.

## 5. Related

- `docs/architecture-2.0/adr-06-finalization/c03-readiness-criteria.md`
- `docs/architecture-2.0/adr-06-finalization/or-05/c03-entry-gate.md`
- `docs/architecture-2.0/adr-06-finalization/m-01-prep/readiness/owner-decisions-required.md`
