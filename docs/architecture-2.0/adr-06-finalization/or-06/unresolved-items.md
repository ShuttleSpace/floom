# Unresolved Items — OR-06

**All items remain open unless explicitly marked as a governance decision recorded by OR-06.** OR-06 performs a narrow mapping check and applies decisions; it does not implement or certify anything.

## 1. Open decision/operational items

| ID | Item | Status after OR-06 | Remaining gap |
|---|---|---|---|
| U-05 | Authority path and roles | OPEN | No Owner-approved matrix path, maintenance owner, reviewer role/process, change/deprecation authority. OR-05 proposed path only. |
| U-06 | Real Provider IDs | OPEN | No real Provider ID registered/approved; explicit implementation-owner registration required; no inference/probing. |
| U-07 | First real reviewed record/consumer | OPEN | No real evidence-backed record, independent review, or designated consumer. |
| U-08 | Evidence formats/hosts/cache/SHA | OPEN | Production authoritative hosts, HTTPS retrieval, cache/offline/raw-body conventions not validated. |
| U-09 | Staleness/cadence | OPEN | No automatic expiry; Owner must set review cadence and stale-evidence response. |
| U-10 | Review event mapping | PARTIAL | Specification frozen and synthetic A02 checked; production parser/validation unverified. |
| U-11 | Free-form grammar | PARTIAL | Specified/synthetically checked; production parser/loader absent. |
| U-12 | Date/clock rule | PARTIAL | UTC-date future rejection specified; authoritative clock/timezone policy open. |
| U-13 | Deprecated adapter result shape | OPEN | Must be distinct from Missing and never Supported; exact opt-in API type/shape not approved. |
| U-14 | SourceDrift surface | OPEN | Independent adapter diagnostic required; exact type/exposure not approved. |
| U-15 | Permanent identity reservation | POLICY RECORDED / ENFORCEMENT OPEN | No implementation/operational mechanism. |
| U-16 | Schema evolution | OPEN | Future version approval/migration process undefined; unknown versions fail closed. |
| U-17 | Implementation vs certification transitions / C-01 reuse | PARTIAL | API boundaries approved; production integration/confirmation open. |

## 2. Production/unverified conditions

- Real HTTPS retrieval, TLS/host/redirect/cache/raw-body hashing: **NOT VERIFIED** (POC synthetic).
- Production parser/loader/resource limits/concurrency/partial writes/migration: **NOT VERIFIED**.
- Real Provider identity, real reviewed record, real matrix, real consumer: **NOT CREATED / NOT AUTHORIZED**.
- Production runtime integration, opt-in API, legacy safeguard implementation: **NOT AUTHORIZED**.
- Full 130-check POC rerun after OR-06: **NOT PERFORMED**; historical 129/130 remains recorded.

## 3. Gate/authorization

- C-03: **BLOCKED / NOT AUTHORIZED** — gate 2/6 MET; conditions 3–6 and additional blockers open.
- M-01: **NOT AUTHORIZED**.
- Real Provider registration, matrix creation, real records, loader, product source/API changes, remediation, risk acceptance, Finding closure: **NOT AUTHORIZED**.
- Git commit/push/merge/rebase: not performed.

## 4. Next actions (separate authorization required)

1. Owner assigns matrix path/roles and reviewer process (U-05).
2. Implementation owner proposes and Owner approves real Provider ID(s) (U-06).
3. Define first validation scope and approved evidence formats/clock (U-08–U-12) before any real record.
4. Separate M-01 authorization after prerequisites, if Owner chooses to proceed.

No item is silently converted to approved/verified. See `docs/architecture-2.0/adr-06-finalization/or-06/schema-v1-freeze-record.md` §4 and `c03-gate-status.md`.
