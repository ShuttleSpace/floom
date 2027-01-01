# EC-01 Evidence Index

## Scope

Security advisory evidence completion for the four D-03 workspaces. Status: `BLOCKED / NOT VERIFIED`. No advisory scan was executed because `cargo-audit` is unavailable.

## Documents

| Document | Contents |
|---|---|
| `README.md` | Authorization baseline, environment, status, acceptance state, next authorization |
| `workspace-results.md` | Per-workspace blocker results mapped to `SEC-ROOT-01`, `SEC-UI-01`, `SEC-EDITOR-01`, `SEC-PLUGINS-01` |
| `advisory-findings.md` | Advisory-record state and recommended status of existing SEC findings |
| `coverage-limitations.md` | Coverage boundary, interpretation rules, and follow-up requirements |
| `evidence-index.md` | This index |

## Raw evidence

| Raw file | Captured evidence | Related scope |
|---|---|---|
| `raw/toolchain.log` | Checked-at UTC, branch, HEAD, Cargo 1.99.1, Rustc 1.99.1 | Baseline |
| `raw/cargo-audit-version.log` | Combined output of `cargo audit --version` | Tool availability |
| `raw/cargo-audit-version.exit` | Exit status `101` | Tool availability |
| `raw/cargo-audit-help.log` | Combined output of `cargo audit --help` | Tool availability |
| `raw/cargo-audit-help.exit` | Exit status `101` | Tool availability |
| `raw/standalone-check.log` | `PATH` and `~/.cargo/bin` check showing no standalone binary | Tool availability |

## Finding linkage

| Finding | Lock file | EC-01 evidence |
|---|---|---|
| `SEC-ROOT-01` | `Cargo.lock` | `README.md`, `workspace-results.md`, `advisory-findings.md`, tool-availability raw files |
| `SEC-UI-01` | `crates/ecosystem/floom-ui/Cargo.lock` | Same blocker; no scan output |
| `SEC-EDITOR-01` | `crates/ecosystem/floom-editor/Cargo.lock` | Same blocker; no scan output |
| `SEC-PLUGINS-01` | `crates/ecosystem/plugins/Cargo.lock` | Same blocker; no scan output |

## Explicit non-evidence

There are no advisory records, advisory IDs, affected-package rows, fixed-version rows, database revision records, or reachability/exposure results. None were fabricated because the scanner could not run. The existing D-03 documents and raw inventory remain untouched as the historical baseline.
