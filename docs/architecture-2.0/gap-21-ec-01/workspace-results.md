# EC-01 Workspace Results

Execution rule applied: `cargo-audit` was not installed, so no lock file was scanned and no workspace command was executed. The results below describe the blocker, not a vulnerability-free result.

| Workspace / lock file | D-03 finding | Command executed | Result | Advisory hits | Coverage |
|---|---|---|---|---|---|
| Root — `Cargo.lock` | `SEC-ROOT-01` | None; blocked before scan | `BLOCKED / NOT VERIFIED` | Not determined | Not covered |
| floom-ui — `crates/ecosystem/floom-ui/Cargo.lock` | `SEC-UI-01` | None; blocked before scan | `BLOCKED / NOT VERIFIED` | Not determined | Not covered |
| floom-editor — `crates/ecosystem/floom-editor/Cargo.lock` | `SEC-EDITOR-01` | None; blocked before scan | `BLOCKED / NOT VERIFIED` | Not determined | Not covered |
| floom-plugins — `crates/ecosystem/plugins/Cargo.lock` | `SEC-PLUGINS-01` | None; blocked before scan | `BLOCKED / NOT VERIFIED` | Not determined | Not covered |

## Blocker evidence

- Environment check commands: `cargo audit --version`, `cargo audit --help`
- Both exit codes: `101`
- Cargo diagnostic: `error: no such command: 'audit'`
- Standalone check: `cargo-audit` absent from `PATH` and from `~/.cargo/bin`
- Raw evidence: `raw/cargo-audit-version.log`, `raw/cargo-audit-help.log`, `raw/standalone-check.log`, `raw/toolchain.log`

These commands only checked tool availability; none read a lock file for advisories. Consequently, this document cannot claim that any workspace has zero advisories.

## Per-workspace notes

### Root — `Cargo.lock` (`SEC-ROOT-01`)

- Tool unavailable; not scanned.
- No advisory ID, package/version hit, dependency path, source type, reachability, or exposure evidence collected.
- Suggested finding state: unchanged; remains not verified pending tool execution.

### floom-ui — `crates/ecosystem/floom-ui/Cargo.lock` (`SEC-UI-01`)

- Tool unavailable; not scanned.
- No advisory ID, package/version hit, dependency path, source type, reachability, or exposure evidence collected.
- Suggested finding state: unchanged; remains not verified pending tool execution.

### floom-editor — `crates/ecosystem/floom-editor/Cargo.lock` (`SEC-EDITOR-01`)

- Tool unavailable; not scanned.
- No advisory ID, package/version hit, dependency path, source type, reachability, or exposure evidence collected.
- Suggested finding state: unchanged; remains not verified pending tool execution.

### floom-plugins — `crates/ecosystem/plugins/Cargo.lock` (`SEC-PLUGINS-01`)

- Tool unavailable; not scanned.
- No advisory ID, package/version hit, dependency path, source type, reachability, or exposure evidence collected.
- Suggested finding state: unchanged; remains not verified pending tool execution.

## Coverage statement

All four workspaces are uncovered in EC-01. Absence of a result means "not run", not "no matching advisories." The D-03 workspace inventory remains the historical baseline and was not modified.
