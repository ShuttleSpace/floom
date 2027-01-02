<!-- SPDX-License-Identifier: MIT -->
# M-01-DECISION-01 — Decision Preparation Package

**Status: DECISION PREPARATION ONLY.** No matrix file is created, no Provider ID is registered, no
certification record exists, no Supported claim is made, and neither M-01 nor C-03 is authorized.
This package prepares the Owner decisions needed to leave the current blocked state.

**Baseline:** branch `main`, HEAD `b5619b4122d5533500abeab246e46b64ef43c27f`; see `raw/baseline.json`.
Working tree: only the untracked M-01-PREP / d-git / errata directories and this new package — no
tracked source, manifest, lock or historical evidence modified.

## 1. What this package establishes

1. **Governance reconciliation (corrects M-01-PREP):** OR-06 `owner-decision-record.md` is the
   authorized Owner decision record and it **APPROVES D1 (Option A), D2 (canonical IDs), D3
   (dual-track)** and records S1 as **FROZEN_WITH_CONDITIONS**. M-01-PREP `c03-gate-assessment.md:12`
   (G1 NOT SATISFIED, G2 PARTIALLY SATISFIED) is stale/incorrect — its claimed grep missed
   `or-06/`. OR-06 `c03-gate-status.md` records **2/6 gates MET** (conditions 1 and 2); conditions
   3–6 remain NOT MET. See `owner-decision-record.md` and `c03-gate-final-assessment.md`.
2. **Provider identity candidate:** `nspasteboard` is proposed for `desktop_macos` × `clipboard`
   only as an identity candidate. It is **not approved or registered**; Owner approval is requested
   in `provider-id-decision.md`.
3. **Matrix authority:** D1 Option A is approved — one versioned declarative matrix is the single
   authority, no runtime registry. The exact path is **not yet approved** and two candidate names
   exist (`certification-matrix.tsv` vs `certification-matrix.v1.tsv`). See `matrix-authority-decision.md`.
4. **Roles:** five responsibility roles are defined; **no person is named**; Owner must designate
   them (`role-assignment.md`).
5. **Initial record candidate:** `desktop_macos` × `clipboard` × `nspasteboard` at
   `ImplementationEvidence::Present` + `CertificationStatus::Pending` (never `Supported`).
   Historical macOS gate row 4 is a windowed-app pass. Targeted existing unit tests were re-run this
   round (exit 0) but the round-trip test **skipped its assertions** because this non-app process has
   no pasteboard daemon (`write=true, changeCount=0`); the GUI path needs Accessibility/Screen
   Recording TCC and was **not re-run**. See `initial-record-verification.md`.
6. **Consumer alignment (corrects M-01-PREP):** the real macOS clipboard consumer is the floom-app
   drive channel (`crates/app/floom-app/src/drive.rs:340,345` via `Request::ClipboardGet/Set` in
   `drive/server.rs:225-229`), not `TuiPlatform::set_text` (platform `tui`, wrong triple). No consumer
   has committed to the opt-in view. See `consumer-alignment.md`.

## 2. Files

| File | Content |
|---|---|
| `owner-decision-record.md` | Reconciliation of OR-06 vs M-01-PREP G1/G2; authoritative current status |
| `provider-id-decision.md` | `nspasteboard` identity candidate and approval request |
| `matrix-authority-decision.md` | Authority, candidate path, Schema v1 boundary |
| `role-assignment.md` | Five roles and Owner designation requirements |
| `initial-record-verification.md` | Historical gate definition, targeted re-run, GUI conditions |
| `consumer-alignment.md` | Corrected consumer finding and triple alignment |
| `c03-gate-final-assessment.md` | Final 6-condition gate status (2/6 MET) |
| `unresolved-items.md` | Open decisions, blockers and record corrections |
| `raw/baseline.json` | Baseline and lock hashes |
| `raw/evidence-reference-index.json` | Evidence references used |
| `raw/evidence-manifest.sha256` | SHA-256 of files in this package |

## 3. What this round did not do

- No matrix file created (`docs/architecture-2.0/certification/` does not exist).
- No Provider registration, no certification record, no Supported claim.
- No product source/API/captures change; no Cargo.toml / Cargo.lock / CI / Vendor / supply-chain change.
- No C-03, no loader/parser, no risk acceptance, no Finding closure.
- No Git commit / push / merge / rebase.
- Historical D-01..EC-06, OR-01..OR-06 and M-01-PREP evidence was read only and is unmodified;
  corrections are recommendations recorded here.

**Stop point:** awaiting Owner decision on the items in `unresolved-items.md`.
