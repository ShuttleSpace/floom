<!-- SPDX-License-Identifier: MIT -->
# Unresolved Items — M-01-DECISION-01

**Status as of baseline `b5619b4122d5533500abeab246e46b64ef43c27f` (2027-01-02).**

## 1. Owner decisions required

| ID | Item | Status | Detail |
|---|---|---|---|
| OR-06-U-05 | Matrix path and roles | **OPEN** | Two candidate paths conflict: `docs/architecture-2.0/certification/certification-matrix.v1.tsv` (OR-04/05) vs `.../certification-matrix.tsv` (M-01-PREP + brief). No directory exists. Owner must approve one path and name Maintainer, Proposer, Evidence Reviewer, Supported Approver, Re-reviewer. |
| OR-06-U-06 | Real Provider IDs | **OPEN** | `nspasteboard` proposed; not approved/registered. Owner must approve exact ID and owner. |
| OR-06-U-07 | First real reviewed record / consumer | **OPEN** | Candidate record `desktop_macos` × `clipboard` × `nspasteboard` (Present+Pending). No independent review, no consumer commitment. |
| OR-06-U-09 | Review cadence / staleness | **OPEN** | No automatic expiry; Owner must set cadence and stale-evidence response. |
| OR-06-U-16 | Schema evolution | **OPEN** | Future version approval/migration process undefined; unknown versions fail closed. |
| MIN-01 | M-01 authorization | **NOT AUTHORIZED** | Separate Owner authorization needed after path/roles/Provider/record prerequisites. |
| C03 | C-03 entry | **BLOCKED** | 2/6 gate conditions met (G1, G2 conditional); G3–G6 open. |
| GUI-CLP | Windowed clipboard re-verification | **NOT RUN** | Requires Accessibility TCC grant + Screen Recording + window server; headless re-run skipped round-trip assertions (`write=true, changeCount=0`). |

## 2. Record corrections (suggestions only; historical files untouched)

| ID | Source | Issue | Suggestion |
|---|---|---|---|
| COR-01 | `m-01-prep/readiness/c03-gate-assessment.md:12` | G1 NOT SATISFIED claims grep for D1/D2/D3 APPROVED returns nothing and no Owner decision record exists — false; OR-06 record exists (grep hits `or-06/owner-decision-record.md:12`, `or-06/README.md:8`). G2 PARTIALLY SATISFIED conflicts with OR-06 `FROZEN_WITH_CONDITIONS`. | Add erratum: G1 and G2 are MET per OR-06; do not edit historical file. |
| COR-02 | `m-01-prep/readiness/first-consumer-proposal.md` §§2,4 | Claims no desktop clipboard consumer and `Platform::clipboard()` never called from `crates/app/`; recommends `TuiPlatform::set_text` (platform `tui`, wrong triple). | Erratum: real macOS clipboard consumer is `crates/app/floom-app/src/drive.rs:340,345` via `drive/server.rs:225-229`; TUI excluded from desktop record. |
| COR-03 | M-01-PREP vs OR-04/05 path | Matrix path candidates differ (`certification-matrix.tsv` vs `certification-matrix.v1.tsv`). | Owner selects one exact path in decision record. |

## 3. Known gaps in evidence (not closed)

- Clipboard headless test passed without asserting round-trip in this process (skip path
  `clipboard.rs:315-322`); historical gate evidence (`docs/gates/macos.md:10`) remains the main
  windowed evidence.
- Schema v1 production parser/loader, real HTTPS retrieval and hash validation unverified (PoCs used
  synthetic fixtures); OR-06 `schema-v1-freeze-record.md` §3 conditions remain open.
- `Capability::ACCESSIBILITY` is set by no preset (`capabilities.rs:17` table "none of them yet")
  while adapters exist (`desktop/src/accessibility.rs:81`, `ios/src/accessibility.rs:123`,
  `android/src/accessibility.rs:147`) — noted by M-01-PREP; product decision, not fixed here.
- No production consumer wiring / opt-in API type exists (G5/G6).

## 4. Not touched / not authorized

No matrix created, no Provider registered, no record, no Supported conclusion, no source/API/Cargo/
lock/CI/Vendor/supply-chain changes, no C-03, no risk acceptance, no Finding closure, no Git
operations.
