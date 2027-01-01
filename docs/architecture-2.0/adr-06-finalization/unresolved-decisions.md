# Unresolved Decisions and Conditions

**Status: OPEN — PENDING OWNER APPROVAL.** These are the issues that prevent this proposal from being treated as frozen. They do not authorize implementation, scanning, or C-03.

## A. Decisions required for ADR-06 finalization

| ID | Decision needed | Proposed recommendation | Blocks |
|---|---|---|---|
| U-01 | D1 authority | Approve Option A (versioned declarative matrix) | Freeze and C-03 |
| U-02 | D2 canonical IDs/desktop scope | Approve lowercase ID rules, eight capability IDs, provider-owner registration; use `desktop_macos`/`desktop_linux`/`desktop_windows`, or explicitly define a `desktop` aggregate covering all declared targets | Freeze and C-03 |
| U-03 | D3 compatibility | Approve unchanged legacy track + opt-in certification view + conservative non-expansion + SourceDrift + adapter-layer Deprecated | Freeze and C-03 |
| U-04 | Schema v1 freeze | Approve 16-column schema, strict TSV/UTF-8/LF grammar, contiguous revisions, event rules, evidence hash rules, date rules, fail-closed unknown fields/versions | Freeze and C-03 |
| U-05 | Authority path and file name | Approve canonical matrix path (proposed `docs/architecture-2.0/certification/certification-matrix.v1.tsv`) and ownership/reviewer roles | C-03 |
| U-06 | Real Provider IDs | Implementation owners must explicitly register Provider IDs (at least those needed by first real record); no IDs are approved in this proposal | C-03 initial record |
| U-07 | First real certification record and consumer | Name a real reviewed record (evidence-backed) and a real consumer/API path; no synthetic fixture allowed | C-03 |

## B. Schema details that remain conditions of the freeze

| ID | Open point | Current proposal | Needed confirmation |
|---|---|---|---|
| U-08 | Evidence reference formats | v1 allows `repo:`, `git:<40hex>:`, and public HTTPS, with line locators for repo/git; SHA-256 is required per row | Confirm allowed hosts/formats, offline verification behavior, and whether TLS retrieval caching is acceptable; agree SHA is over whole file/blob and raw HTTPS body |
| U-09 | Evidence staleness | No automatic calendar expiry in schema; explicit `NeedsRecheck`/`ReReview`/`Deprecation` or failed SHA validation | Owner process must set review cadence and the response to stale evidence; no implicit timer is proposed |
| U-10 | Review event mapping | `Initial`, `StateTransition`, `EvidenceRefresh`, `ReReview`, `Deprecation` rules as in schema | Confirm that `ReReview` can change review facts without state change and that state unchanged still creates a revision when evidence/review facts change |
| U-11 | Free-form field grammar | No quoting/escaping; no tabs/newlines/control chars; no leading/trailing spaces; ordinary internal spaces allowed in reviewer/reason/platform_version | Confirm this restriction is acceptable for reviewer/reason text or define a different safe grammar before freezing |
| U-12 | Date future/clock rule | Valid Gregorian date, non-decreasing per record, future relative to validation UTC date rejected | Confirm authority clock/timezone policy for offline validation |
| U-13 | Deprecated adapter representation | Must be distinct from `Missing` and never Supported; C-02 enum unchanged; adapter carries tombstone | Choose exact adapter-level result shape/API when C-03 implementation scope is authorized |
| U-14 | `SourceDrift` reporting surface | Independent diagnostic; not folded into C-02 lookup result | Confirm where diagnostics are exposed and whether legacy callers can observe them without behavior change |
| U-15 | Prevention of duplicate identity after deprecation | Triple and IDs remain reserved forever | Confirm permanent reservation is acceptable for all future schema versions |
| U-16 | Schema evolution | Unknown schema versions and extra columns fail closed; no migration path defined yet | Define future-version approval/migration process separately; do not implement speculative parser |
| U-17 | `implementation` vs `certification` transitions | C-01 validates combinations; C-01 transition API is reused for state changes | Confirm no C-01 API change is needed for the proposed loader/history behavior |

## C. Issues that remain explicitly unverified or unresolved

- **C-03 entry gate**: all six criteria in `c03-readiness-criteria.md` are currently not met; C-03 is not authorized.
- **PoC boundary**: PoC-ADR06-A-01 was synthetic fixtures only (17 fixtures, 32 pass, 0 fail); its verdict is **FEASIBLE WITH CONDITIONS**, not production validation. The PoC schema lacked `event_kind` and `evidence_sha256`; those additions are unvalidated until a separately authorized implementation proves them.
- **No real matrix/record/Provider ID**: no formal certification matrix, reviewed initial record, provider registration, or product consumer exists.
- **Desktop/OHOS provider coverage**: no decision establishes real desktop or OHOS certification scope or evidence; D2's desktop choice is still a proposal.
- **No risk acceptance or closure**: nothing here accepts risks, closes findings, or changes GAP-21/ADR statuses.
- **No implementation authorization**: no loader, parser, API, matrix, provider registration, or test may be added under this proposal.

## D. Recommended Owner approval block

Approve/reject/defer each separately: U-01 (D1), U-02 (D2), U-03 (D3), U-04 (Schema v1), U-05 (path/roles), U-06/U-07 (real provider/record/consumer prerequisites for C-03), and the open schema clarifications U-08–U-17. Approval of a decision is not authorization to implement C-03 or any remediation.
