# Unresolved Items — OR-05

**Status: OPEN / PENDING OWNER DECISION.** OR-05 proposes resolutions but closes nothing. The following records the remaining Owner decisions, unverified technical conditions, and OR-05 follow-ups. No item is silently converted from unverified to verified.

## 1. Owner decisions from OR-04 (U-01..U-17)

| ID | Item | OR-05 status / recommendation |
|---|---|---|
| U-01 | D1 authority | Proposed: Option A versioned declarative matrix (`final-owner-decision-proposal.md` §1); pending Owner decision |
| U-02 | D2 canonical IDs / desktop scope | Proposed: eight capability IDs with corrected bit mapping, nine platform IDs, explicit per-OS desktop IDs, Provider registration rules (`§2`); pending Owner decision. Bare `desktop` remains unsupported/fail-closed unless separately defined |
| U-03 | D3 compatibility | Proposed: dual-track opt-in policy, unchanged C-01/C-02, SourceDrift adapter, Deprecated tombstone, no switch; pending Owner decision |
| U-04 | Schema v1 freeze | Proposed freeze subject to conditions (`schema-v1-final-decision.md`); pending Owner decision |
| U-05 | Authority path and roles | Pending Owner: approve proposed path `docs/architecture-2.0/certification/certification-matrix.v1.tsv` and assign maintenance/reviewer roles/process |
| U-06 | Real Provider IDs | Open: no real Provider ID approved. Implementation owner must register explicitly; no discovery/probing |
| U-07 | First real reviewed record and consumer | Open: no real record, evidence-backed review, or designated consumer |
| U-08 | Evidence formats / hosts / cache / SHA | Open: schema semantics defined; real HTTPS/authoritative hosts, offline validation, cache and whole-file/raw-body conventions need Owner confirmation and production validation |
| U-09 | Evidence staleness / cadence | Open: no automatic calendar expiry in schema; Owner must set review cadence and response to stale evidence |
| U-10 | Review event mapping | Proposed semantics and synthetic A02 validation exist; Owner confirmation and production tests remain |
| U-11 | Free-form grammar | Proposed no-quoting/escaping/no-leading-trailing-space grammar and synthetic A02 coverage exist; Owner acceptance remains |
| U-12 | Date/clock rule | Proposed UTC-date future rejection and validation clock; synthetic validation done; authority timezone/clock policy remains open |
| U-13 | Deprecated adapter result shape | Open for C-03/API scope: must be distinct from Missing and never Supported; exact type/result shape not approved |
| U-14 | SourceDrift surface | Open: independent adapter diagnostic required; exact exposure/type and legacy-caller observation rules not approved |
| U-15 | Permanent identity reservation | Proposed permanent non-reuse/reservation after deprecation; Owner confirmation pending |
| U-16 | Schema evolution | Open: unknown versions/extra columns fail closed; future version approval/migration process not defined |
| U-17 | Implementation vs certification transitions / C-01 reuse | Proposed C-01 state rules and A02 compatibility checks pass synthetically; Owner confirmation of no C-01 API changes remains |

## 2. OR-05 follow-ups

| ID | Open item | Evidence / why open | Next governance action |
|---|---|---|---|
| OR05-U-01 | OR-04 capability table has four wrong hex values and `u16` type; POC A02 recorded 1 failure | `capabilities.rs:58-81`; `capability-mapping-correction.md`; `poc-adr06-a-02/platform-identity-validation.md` | Owner adopts correction, then a future authorized edit to OR-04/identity proposal; no historical overwrite by OR-05 |
| OR05-U-02 | `PlatformBackend` has no explicit canonical identity method; names and numeric runtime IDs are not authoritative | `crates/app/floom/src/platform.rs:91-96,151-232`; `raw/source-mapping.json` | Adopt explicit adapter mapping in D2; if a future API change is wanted, separately authorize it |
| OR05-U-03 | Bare `desktop` / unsupported targets / future platform IDs handling | `identity-registry-proposal.md:49-67`; OR-05 mapping table | Owner defines any aggregate alias (including full target set/evidence) or keeps fail-closed; future IDs fail closed |
| OR05-U-04 | Real Provider and real certification record absent; real evidence resolution unverified | `c03-readiness-criteria.md`; A02 unverified list | Complete U-05..U-07, M-01 prerequisites, and real Provider/evidence review |
| OR05-U-05 | Production validation gaps: HTTPS retrieval, parser/loader/concurrency/migration/resource limits | `poc-adr06-a-02/README.md` and `final-recommendation.md`; A02 conditions | Authorize a bounded implementation/validation task later; not C-03 by default |
| OR05-U-06 | Open operational schema choices U-08..U-17 | `unresolved-decisions.md`; OR-05 proposal | Owner records decisions before implementation/freeze conditions, especially before C-03 |

## 3. Current blockers and boundaries

- OR-04/U-01..U-04 are pending; none is approved by OR-05.
- C-03 gate: 0/6 conditions met at OR-05 preparation time; even favorable D1/D2/D3/S1 decisions leave roles (3), real record (4), real consumer (5), and API/test scope (6) unmet.
- No real Provider ID, real matrix, real record, loader, parser, or product API is created.
- No risk acceptance, Finding closure, remediation authorization, legacy switch, or GAP-21 status change is made.
- All synthetic PoC results remain synthetic; production proof is not claimed.
