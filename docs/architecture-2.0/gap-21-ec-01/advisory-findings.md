# EC-01 Advisory Findings

## Result

No advisory records were produced because the authorized scanner was unavailable and EC-01 stopped before scanning.

- Advisory hits found: **not determined**
- Deduplicated affected packages: **not determined**
- Advisory entries recorded: **0** (because no scan ran; not evidence of zero findings)
- Fix versions identified: **not determined**
- Database source / update time / revision: **not available**

## Finding mapping

| D-03 finding | Workspace | EC-01 assessment | Suggested state change |
|---|---|---|---|
| `SEC-ROOT-01` | Root | Blocked: `cargo-audit` unavailable; no advisory data collected | None; keep D-03 original state / not verified |
| `SEC-UI-01` | floom-ui | Blocked: `cargo-audit` unavailable; no advisory data collected | None; keep D-03 original state / not verified |
| `SEC-EDITOR-01` | floom-editor | Blocked: `cargo-audit` unavailable; no advisory data collected | None; keep D-03 original state / not verified |
| `SEC-PLUGINS-01` | floom-plugins | Blocked: `cargo-audit` unavailable; no advisory data collected | None; keep D-03 original state / not verified |

No existing SEC finding was closed, deleted, downgraded, accepted, or replaced. No candidate new findings were created because there was no advisory evidence to evaluate.

## Evidence boundaries

The following were not established for any package:

1. Lockfile presence in a scan result.
2. Dependency reachability.
3. Target or feature applicability.
4. Runtime or build exposure.
5. Git, registry, or path source classification from an advisory tool.

Even if a later scan reports a package in a lock file, that fact alone would not establish exploitation or actual runtime/build exposure. Severity and priority remain Unknown / PX where evidence is insufficient under D-02.

## Tool exit code

Cargo returned exit code `101` for both `cargo audit --version` and `cargo audit --help`, with `error: no such command: 'audit'`. This is a tool-not-installed error, not a scan result and not an advisory-database signal. See `raw/` for exact output.
