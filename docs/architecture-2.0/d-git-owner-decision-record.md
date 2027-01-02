<!-- SPDX-License-Identifier: MIT -->
# D-GIT Owner Decision Record — Historical Governance Closure

**Status: RECORDED — Owner approved D-GIT-01 … D-GIT-06 before this round.**
This record fixes decisions that were already taken. It does not change any GAP-21 Finding,
Technical Coverage verdict, Risk classification, or Remediation authorization.

## 1. Baseline

| Item | Value |
|---|---|
| Repository | `/Users/humphrey/Project/Rust/floom/floom` |
| Branch / HEAD | `main` / `b5619b4122d5533500abeab246e46b64ef43c27f` |
| Tracked worktree | clean (`git status --short --branch` → `## main...github/main`) |
| `github/main` | `b5619b41…` (0 ahead / 0 behind) |
| `origin/main` (gitee) | `200187e76c949791aef9d841b8cd5c4f7bc967d9`, 2026-11-15; `main` is 378 commits ahead |
| Root `Cargo.lock` | `5516705366e67feec6f71ec7e803822fa80fe3dd50d0f07a6ec182704825654d` |
| `crates/ecosystem/floom-ui/Cargo.lock` | `4f7657087a29dc38ef0d60119cbcedd966abbad2c05eb5a68502f02fe7cafe26` |
| `crates/ecosystem/floom-editor/Cargo.lock` | `edb0f50d21a6b6328b07350fc19584cf69f26fd5886edb65086af391d0ab0afd` |
| `crates/ecosystem/plugins/Cargo.lock` | `1730aa9fef1943b607e01afb78c7fe105b76cf4a5ce2cc525f8ec2a9baae57e5` |

The four lockfile hashes are identical to those recorded by D-03, D-04 and EC-01 … EC-06, so every
supply-chain observation in those packages still describes the current dependency graph.

## 2. Decisions

### D-GIT-01 — Ratification of commit `759f1294`

- Commit `759f1294e2383a673f60f32ac2989a08f6d849e4` (parent `4bec0234`), subject
  `governance: finalize ADR-06 and GAP-21 review evidence`, 326 files, +210,243 / −1, already pushed
  to `github/main` on 2027-01-01 22:35:44.
- **Owner decision: the cumulative content of `759f1294` is ratified.** Current public history is
  accepted as-is; no revert, no force-push, no history rewrite.
- **Historical fact preserved:** OR-06 authorized **9** files (all under
  `docs/architecture-2.0/adr-06-finalization/or-06/`); the commit contained **317** files outside
  that authorization. Ratification does **not** retroactively widen OR-06's scope — OR-06 remains a
  9-file authorization and `759f1294` remains a commit that exceeded it.

### D-GIT-02 — Handling of the six follow-up reconciliation commits

- `c2f4e575`, `e2b9e718`, `b72d5758`, `bd134491`, `dfccc42b`, `b5619b41` — each a single file under
  `docs/architecture-2.0/adr-06-finalization/m-01-prep/`, each pushed.
- **Owner decision: accepted as in-scope governance records.** Their self-referential defect
  (a report declaring "no Git write this round" that a later, separately instructed commit publishes)
  is recorded as a statement-scope gap, not a factual error.
- **Owner decision: no further same-type commit-range reconciliation reports are to be produced.**
  The loop is closed; the open items it kept restating are handled by D-GIT-01 … D-GIT-06.

### D-GIT-03 — Remote baseline

- **GitHub (`github`) is the current working baseline.**
- **Gitee (`origin`) is frozen at `200187e7`.** No fetch, no pull, no sync, no push. The 378-commit
  divergence is a known, accepted state and is not a defect to be repaired in this round.

### D-GIT-04 — C-01 / C-02 targeted re-verification

- C-01/C-02 are re-verified on the current baseline rather than quoted from an earlier report.
  Results: `targeted-verification-results.md` under `m-01-prep/readiness/`.
- Passing tests prove the `floom-platform` certification model and lookup behave as specified. They
  do **not** certify any platform Provider and do not create a certification record.

### D-GIT-05 — EC-04 independent errata

- The historical `declared_build_dependency_edges = 4` field is erroneous; canonical totals are
  **92 declared / 87 resolved** build-dependency edges. Correction recorded separately in
  `docs/architecture-2.0/gap-21-errata/EC-04-build-dependency-edge-count.md`.
- The original EC-04 raw JSON is **not** modified. EC-04's technical evidence status and every
  GAP-21 Finding are unchanged by the errata.

### D-GIT-06 — Resumption of M-01-PREP

- M-01-PREP Stage 1 … Stage 6 are resumed as **read-only** inventory and proposal work
  (`docs/architecture-2.0/adr-06-finalization/m-01-prep/readiness/`).
- Formal M-01 implementation, matrix creation, Provider registration, and C-03 remain
  **NOT AUTHORIZED**.

## 3. What this record does not do

- It does not approve ADR-06 D1 / D2 / D3 (OR-05 remains `PROPOSED / PENDING OWNER DECISION`).
- It does not freeze Schema v1.
- It does not close, downgrade, accept or reclassify any GAP-21 Finding.
- It does not move GAP-21 Technical Coverage off `NOT VERIFIED` or Remediation off `NOT AUTHORIZED`.
- It does not authorize any dependency change, upgrade, deduplication, vendor edit, or build.

## 4. Related

- `docs/architecture-2.0/adr-06-finalization/m-01-prep/git-commit-scope-reconciliation.md` (S0-1)
- `docs/architecture-2.0/adr-06-finalization/m-01-prep/commit-content-attribution.md`
- `docs/architecture-2.0/gap-21-errata/EC-04-build-dependency-edge-count.md`
- `docs/architecture-2.0/adr-06-finalization/or-05/README.md`
