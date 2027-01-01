# ADR-06 Finalization — Owner Decision Proposal & Schema v1 Freeze Preparation

**Status: DRAFT / PENDING OWNER APPROVAL.** This directory is a governance preparation package. It does not amend ADR-06, create a certification matrix, authorize C-03, or implement any product change.

## Baseline

- Repository: `floom`
- Branch / HEAD: `main` / `4bec0234eecf9409fd9121a37de61336c275375e`
- Input evidence: approved ADR-06 (`docs/architecture-2.0/adr/ADR-06-platform-capability-provider-certification.md`), C-01/C-02 implementation and tests, and POC-ADR06-A-01.
- Pre-existing worktree state at this package's creation included the untracked OR-04 package, the untracked governance directories from D-03 through GAP-21 Owner Review, and the C-01/C-02 worktree files (`crates/platform/floom-platform/src/certification.rs`, `tests/certification.rs`, modified `src/lib.rs`, modified `docs/progress.md`). This package does not modify them.

## PoC evidence boundary

POC-ADR06-A-01 concluded **FEASIBLE WITH CONDITIONS** using synthetic fixtures only: 17 fixtures, 32 passing checks, 0 failures. It proved the declarative-matrix path `matrix -> schema validation -> CertificationRecord -> query_certification -> DeclaredSupport`, but it did **not** create real certification records, validate production loader implementation, or prove a production deployment. The PoC remains a feasibility result, not production-certified evidence; details are in `raw/poc-evidence-reference.json`.

## Decision package

| Item | Proposal | Document |
|---|---|---|
| D1 | Select ADR-06 Option A: Versioned Declarative Certification Matrix | `owner-decision-proposal.md` |
| D2 | Freeze canonical Platform, Capability, Provider and identity-lifecycle rules | `owner-decision-proposal.md`, `identity-registry-proposal.md` |
| D3 | Freeze dual-track compatibility, SourceDrift, and migration boundary | `owner-decision-proposal.md`, `compatibility-and-migration-policy.md` |
| S1 | Freeze Certification Matrix Schema v1 semantics and TSV grammar | `certification-matrix-schema-v1-proposal.md` |
| C03 | Confirm minimum deblocking conditions; C-03 remains **BLOCKED / NOT AUTHORIZED** | `c03-readiness-criteria.md` |

All recommendations are pending explicit Owner approval. Until that approval, ADR-06 remains unchanged, no authority source is frozen, and no implementation is authorized.

## Package contents

- `README.md` — scope, baseline, status, navigation.
- `owner-decision-proposal.md` — one-pass approvable D1/D2/D3/S1 decision text with options, recommendation, impact, and default if not decided.
- `certification-matrix-schema-v1-proposal.md` — columns, revision/event, deprecated tombstone, evidence binding, date and TSV grammar.
- `identity-registry-proposal.md` — canonical IDs, ownership, desktop scope, unknown-bitflag and deprecation rules.
- `compatibility-and-migration-policy.md` — legacy APIs, opt-in certification view, SourceDrift, shadow/opt-in/switch stages.
- `c03-readiness-criteria.md` — required gates before C-03, current status, and boundaries.
- `unresolved-decisions.md` — remaining Owner choices and recommended defaults.
- `raw/poc-evidence-reference.json` — machine-readable PoC evidence reference and limitations.

## Boundaries preserved

No ADR source was edited; no formal certification matrix, loader, Provider registry/discovery, product source/API, Cargo manifest/lockfile, dependency, vendor tree, CI, Cargo configuration, supply-chain policy, or Git history was changed. C-03 was not started. Synthetic fixtures are not represented as real certification facts.
