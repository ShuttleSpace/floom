# GAP-21 EC-01 — Security Advisory Evidence Completion

## Status

- **EC-01:** `BLOCKED / NOT VERIFIED`
- **Security Coverage:** `NOT VERIFIED` for all four workspaces
- **GAP-21:** `OPEN`
- **Remediation:** `NOT AUTHORIZED`
- **D-03 / D-04:** unchanged

## Scope and authorization baseline

Authorized work was limited to checking the four Cargo workspaces and locks below with the existing `cargo-audit` installation:

| Workspace | Lock file | Existing finding |
|---|---|---|
| Root | `Cargo.lock` | `SEC-ROOT-01` |
| floom-ui | `crates/ecosystem/floom-ui/Cargo.lock` | `SEC-UI-01` |
| floom-editor | `crates/ecosystem/floom-editor/Cargo.lock` | `SEC-EDITOR-01` |
| floom-plugins | `crates/ecosystem/plugins/Cargo.lock` | `SEC-PLUGINS-01` |

Authorization baseline:

- Branch: `main`
- Expected and observed HEAD: `4bec0234eecf9409fd9121a37de61336c275375e`
- D-03: `COMPLETED / PARTIALLY VERIFIED`
- D-04: `APPROVED`
- EC-01: `AUTHORIZED`
- GAP-21: `OPEN`

The authorization covered only EC-01. No D-05–D-08 work, remediation, dependency changes, or risk acceptance was authorized.

## Execution environment

| Tool | Result |
|---|---|
| Cargo | `cargo 1.99.1 (5f94df478 2026-08-27)` |
| Rustc | `rustc 1.99.1 (58cf8f9c3 2026-10-13)` |
| cargo-audit | Not installed (`cargo audit --version` exit `101`) |
| Standalone `cargo-audit` | Not found in `PATH`; no audit-like binary in `~/.cargo/bin` |
| Advisory database | Unavailable; no update, source snapshot, or revision obtained |

`cargo audit --version` and `cargo audit --help` both returned Cargo's unknown-subcommand error with exit code `101`. The output is captured in `raw/`. No audit command was run against any lock file because the required tool was not installed.

## Result summary

Per EC-01 section 3, tool execution stopped immediately when `cargo-audit` was found to be unavailable. No installation or upgrade was attempted, and no unapproved alternative scanner was substituted.

- Workspaces inspected by cargo-audit: **0 of 4**
- Advisories found: **not determined** (scan did not run)
- Affected packages (deduplicated): **not determined**
- Fix versions identified: **not determined**
- Advisory database metadata: **not available**
- Workspace status: all four are `BLOCKED / NOT VERIFIED`

"Not determined" here is not a clean scan or a zero-vulnerability result. It means no advisory evidence exists for this EC-01 run.

## Required next authorization

Owner authorization is needed before any of the following:

1. Installing or otherwise provisioning `cargo-audit`, or pointing to an approved preinstalled binary.
2. Confirming and approving the exact lock-file invocation supported by that version.
3. Re-running EC-01 with database source/update and raw outputs captured for lock-file presence, dependency reachability, target/feature applicability, and runtime/build exposure.

No EC-02 or other follow-on work was started.

## Deliverables

- `docs/architecture-2.0/gap-21-ec-01/workspace-results.md`
- `docs/architecture-2.0/gap-21-ec-01/advisory-findings.md`
- `docs/architecture-2.0/gap-21-ec-01/coverage-limitations.md`
- `docs/architecture-2.0/gap-21-ec-01/evidence-index.md`
- `docs/architecture-2.0/gap-21-ec-01/raw/`

## Acceptance state

| Criterion | State |
|---|---|
| Four workspaces have a recorded result or explicit blocker | Met: explicit blocker for all four |
| Tool version traceable | Met for Cargo, Rustc, and missing cargo-audit |
| Database source and update traceable | Not applicable: tool unavailable, no database access |
| Advisory IDs, versions, and evidence recorded | No advisory records possible; scan blocked |
| Hit results separated from uncovered scope | Met: all workspaces marked `NOT VERIFIED` |
| Existing SEC findings assessed | Met to the extent possible: all remain unchanged and `NOT VERIFIED` |
| Project config, locks, and historical evidence unchanged | Verified: no tracked changes; D-03 and D-04 files untouched |
| `git diff --check` | Pass (exit 0) |
| Git worktree state recorded | Only existing untracked D-03/D-04 deliverables plus new untracked EC-01 deliverables |
