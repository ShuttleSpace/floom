<!-- SPDX-License-Identifier: MIT -->
# M-01-PREP — Owner Decisions Required

**Status: DECISION REQUEST.** Nothing here is decided. Each item names what the Owner must decide,
the evidence behind it, the options, the recommendation, and the default if no decision is made.

## OD-M01-1 — Approve the first Provider ID

**Background.** `or-05/raw/source-mapping.json` records `provider_ids.real_ids_approved = []`. No
Provider ID is registered anywhere. The first record candidate
(`initial-record-candidate.md`) proposes `nspasteboard` for `desktop_macos` × `clipboard`, and the
first consumer candidate (`first-consumer-proposal.md`) would need `tui-osc52` for `tui` × `clipboard`.

**Options.**
1. Approve `nspasteboard` only (unblocks one record).
2. Approve `nspasteboard` and `tui-osc52` (unblocks record + consumer).
3. Approve neither; M-01 stays blocked at G4.

**Recommendation.** Option 1 now, `tui-osc52` only when C-03 is separately authorized. Approving a
Provider ID that no consumer reads yet would register a name before its behaviour is exercised.

**Default if undecided.** No Provider ID approved; no record can be created.

**Execution authorization needed?** No — approval of an ID creates no record and changes no code.

## OD-M01-2 — Approve the matrix file path and revision retention

**Background.** `matrix-governance-proposal.md` §1 proposes the single file
`docs/architecture-2.0/certification/certification-matrix.tsv` and §3.2 leaves open whether every
revision row is kept or only the latest plus a change log.

**Options.**
1. Single file, all revisions retained as rows (append-only, self-describing history).
2. Single file, latest row only + a separate change log file.
3. Defer the path decision; keep no matrix.

**Recommendation.** Option 1. Schema v1 already requires contiguous revisions per `record_id` and
rejects identical revisions, so the file is a history by construction; a second change log would be a
second source of truth.

**Default if undecided.** No matrix file; M-01 cannot start.

**Execution authorization needed?** Creating the file is an M-01 execution step, so yes — separate
from this path decision.

## OD-M01-3 — Assign the roles

**Background.** `matrix-governance-proposal.md` §2 defines five roles (Matrix Maintainer, Record
Proposer, Evidence Reviewer, `Supported` Approver, Periodic Re-reviewer) and names nobody.
`c03-readiness-criteria.md` condition 3 is "no authority assigned".

**Options.**
1. Owner names all five roles now.
2. Owner names Maintainer + Reviewer only; `Supported` approval stays with the Owner.
3. Leave unassigned.

**Recommendation.** Option 2. `Supported` is the one claim that can over-promise, so keeping that
approval with the Owner while delegating drafting and review is the smallest credible split.

**Default if undecided.** G3 stays `PARTIALLY SATISFIED`; no record may be reviewed.

**Execution authorization needed?** No — role assignment is governance, not code.

## OD-M01-4 — Create the first certification record

**Background.** `initial-record-candidate.md` recommends `desktop_macos` × `clipboard` × `nspasteboard`
at `ImplementationEvidence::Present` + `CertificationStatus::Pending`, explicitly **not** `Supported`.
Evidence: 6 unit tests over a private pasteboard, plus `docs/gates/macos.md` item 4 **pass** with a
cross-process read by the driver.

**Options.**
1. Authorize creation of exactly this record, at `Present` + `Pending`.
2. Authorize creation but require a fresh device re-run of the macOS clipboard row on the current
   baseline first (the gate row is from 2026-11-29; this round did not re-drive a GUI app).
3. Do not create a record yet.

**Recommendation.** Option 2, then Option 1. The cross-process proof is the strongest evidence in the
tree, but it was produced on a build four commits back; re-running it costs one GUI launch and removes
the only "is this still true" question in the record.

**Default if undecided.** G4 stays `NOT SATISFIED`; C-03 stays blocked.

**Execution authorization needed?** Yes — creating a record and (if Option 2) launching the app.

## OD-M01-5 — Where the consumer gets its records

**Background.** ADR-06 D1 forbids a runtime Registry, so a consumer must be *handed* the record slice.
`first-consumer-proposal.md` §6 item 3 names this as the real blocker: compile-time embed, a caller
argument, or a `const` table are all legal shapes and none is chosen.

**Options.**
1. `const` table generated from the TSV at build time.
2. Caller passes `&[CertificationRecord]` explicitly (no build step, every call site visible).
3. Defer until C-03 is authorized.

**Recommendation.** Option 2 for the first consumer. It needs no build script, no new dependency and
no generated file, and it keeps the "no runtime discovery" rule literally true. A build-time table
can follow once there is more than one consumer.

**Default if undecided.** No consumer wiring; G6 stays `NOT SATISFIED`.

**Execution authorization needed?** Yes — it changes a public-ish signature path.

## OD-M01-6 — Accessibility bit inconsistency

**Background.** `Capability::ACCESSIBILITY` is set by no preset (`capabilities.rs:17` table:
"none of them yet") although three adapters exist and two have passing device rows
(`docs/gates/macos.md` item 3, `docs/gates/android.md` item 3). A certification record for
accessibility would contradict the runtime bit.

**Options.**
1. Leave as is; record the inconsistency and do not certify accessibility.
2. Authorize a later change to set the bit where the adapters are attached (product change).

**Recommendation.** Option 1 this round. Setting the bit is a product change, and the gate rows are
older than the current baseline; the honest state is "adapters exist, capability not claimed".

**Default if undecided.** Accessibility stays uncertifiable and unclaimed; nothing breaks.

**Execution authorization needed?** Option 2 would need it; Option 1 does not.

## OD-M01-7 — EC-04 errata disposition

**Background.** `docs/architecture-2.0/gap-21-errata/EC-04-build-dependency-edge-count.md` records that
`raw/build-script-inventory.json` has `declared_build_dependency_edges = 4` while the workspace map
sums to 92 and `raw/build-dependency-inventory.json` also says 92. The generator lived in a removed
`/tmp/ec04/` directory, so the exact mechanism is UNKNOWN and is recorded as such.

**Options.**
1. Accept the errata as the correction record; leave the raw JSON untouched.
2. Accept and additionally annotate the raw JSON with a sibling `.errata.md` (no value change).
3. Reject the errata.

**Recommendation.** Option 1. The raw file is historical evidence; the errata names the value, the
canonical numbers, and the missing mechanism without pretending to know why the generator wrote 4.

**Default if undecided.** The discrepancy stays open in GAP-21's register; EC-04 findings unchanged.

**Execution authorization needed?** No — the errata file already exists as a document.

## Summary

| Decision | Blocks | Recommendation | Auth needed |
|---|---|---|---|
| OD-M01-1 Provider ID | G4 | Approve `nspasteboard` only | No |
| OD-M01-2 matrix path | M-01 | Single file, all revisions | Yes (creation) |
| OD-M01-3 roles | G3 | Maintainer + Reviewer; Owner approves `Supported` | No |
| OD-M01-4 first record | G4 | Re-run device row, then create at `Present`+`Pending` | Yes |
| OD-M01-5 consumer input | G6 | Caller-passed slice | Yes |
| OD-M01-6 accessibility bit | none | Leave, record inconsistency | No (Option 1) |
| OD-M01-7 EC-04 errata | GAP-21 register | Accept as correction record | No |

## Related

- `docs/architecture-2.0/adr-06-finalization/m-01-prep/readiness/c03-gate-assessment.md`
- `docs/architecture-2.0/adr-06-finalization/or-05/unresolved-items.md`
- `docs/architecture-2.0/gap-21-errata/EC-04-build-dependency-edge-count.md`
- `docs/architecture-2.0/d-git-owner-decision-record.md`
