<!-- SPDX-License-Identifier: MIT -->
# Role Assignment — Matrix Maintenance and Review

**Status: NO ROLE ASSIGNED. NO PERSON NAMED.** Roles below are the minimum responsibility model from
`docs/architecture-2.0/adr-06-finalization/m-01-prep/readiness/matrix-governance-proposal.md` §2/§4;
Owner must name people before condition 3 can be met (OR-06 U-05).

## 1. Five responsibilities

| Role | Responsibility | Minimum | Proposed holder |
|---|---|---|---|
| Matrix Maintainer | Owns the authoritative matrix file; applies accepted changes; keeps row order stable; does not approve its own `Supported` record | 1 named person | **Owner must designate** |
| Record Proposer | Drafts a record/row with evidence references; may be the implementer | Any; one named for the first record | **Owner must designate** |
| Evidence Reviewer | Independently checks that `evidence_reference` supports the claimed `implementation`/`certification` state | ≥1; must differ from the proposer for `Supported` | **Owner must designate** |
| `Supported` Approver | Approves `Supported` rows | Owner, or a role explicitly delegated by Owner in a decision record | **Owner must designate (or retain)** |
| Periodic Re-reviewer | Re-checks `reviewed_on` age, `evidence_sha256` reachability and record staleness | 1 named person | **Owner must designate** |
| Provider implementation owner | Explicitly declares and owns the Provider ID's definition, scope and contact/role | 1 named for `nspasteboard` | **Owner must confirm** (proposed: `floom-platform-desktop` implementation owner) |

No authority is assigned until the Owner records the names in an Owner decision record. This
document assigns nothing.

## 2. Process the named roles must follow

From `matrix-governance-proposal.md` §4:

1. Proposer drafts a row + evidence reference.
2. Evidence Reviewer independently checks evidence against claimed implementation/certification.
3. For `Supported` only: Owner or delegate approves.
4. Maintainer applies; `revision` increments by 1; `reviewed_on` set.
5. Re-review triggers: `evidence_sha256` mismatch, `reviewed_on` older than the agreed window, or an
   implementation/capability change.

Governance items also required (owner decision or explicit policy): adding/changing/revoking records,
conflict handling, deprecation authority, review cadence/staleness window (OR-06 U-09), and identity
permanent reservation (U-15).

## 3. What Owner must record

- The exact matrix path (currently two candidates — see `matrix-authority-decision.md`).
- Named Matrix Maintainer, Evidence Reviewer(s), Periodic Re-reviewer, and Proposed Reviewer for the
  first record.
- Who is `Supported` Approver (Owner or named delegate) and the scope of delegation.
- Named Provider implementation owner for `nspasteboard`.
- Whether the Proposer role is held by the same person as the implementation owner (allowed for
  non-`Supported`; Reviewer must be independent).
- Review cadence and stale-evidence policy (does not arise from a calendar expiry; schema has no
  automatic expiry).

## 4. Not done

No person has been assigned by this package; no role is claimed as satisfied; condition 3 remains
NOT MET.
