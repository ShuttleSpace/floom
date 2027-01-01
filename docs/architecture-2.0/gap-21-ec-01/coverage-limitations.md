# EC-01 Coverage Limitations

## Why coverage is unavailable

`cargo-audit` is not installed in the authorized environment:

- `cargo audit --version` → exit `101`, `error: no such command: 'audit'`
- `cargo audit --help` → exit `101`, same unknown-subcommand error
- `cargo-audit` not found in `PATH`
- No audit-like binary found in `~/.cargo/bin`

EC-01 therefore terminated at the tool-availability gate. No install or upgrade was attempted, and no substitute scanner was used.

## Coverage matrix

| Area | EC-01 coverage | Limitation |
|---|---|---|
| Root lock file | Not scanned | Scanner unavailable |
| floom-ui lock file | Not scanned | Scanner unavailable |
| floom-editor lock file | Not scanned | Scanner unavailable |
| floom-plugins lock file | Not scanned | Scanner unavailable |
| Registry packages | Not assessed for advisories | No scan executed |
| Git dependencies | Not assessed for advisories | No scan executed; D-03 already records non-registry sources as an integrity boundary |
| Path/vendor dependencies | Not assessed for advisories | No scan executed; local/path sources are outside a registry advisory lookup |
| Advisory database source/update/revision | Not available | No tool/database access |
| Dependency reachability | Not collected | No scan executed |
| Target / feature applicability | Not collected | No scan executed |
| Runtime / build exposure | Not established | No scan executed and lock-file presence alone would not prove exposure |
| Workspace advisory hits | Not determined | Not the same as zero findings |

## Interpretation rules

- **No result is not a clean result.** A workspace marked `NOT VERIFIED` was not shown to be free of advisories.
- The exit code `101` documents Cargo's inability to dispatch the `audit` subcommand. It does not represent a completed scan and cannot be translated into a finding count.
- `cargo audit` itself is not equivalent to complete supply-chain assurance. Even with the tool installed, lock-file-only results would not prove runtime exploitability, and Git/path sources may have separate coverage blind spots.
- D-03 metadata, dependency inventory, and license information are not a substitute for advisory data.
- No advisory ignore or exemption was added, and no risk was accepted.

## Required follow-up

1. Owner authorizes a way to provide the approved `cargo-audit` binary without violating the no-install restriction.
2. Confirm the tool version and supported lock-file invocation from `cargo audit --help`.
3. Re-run EC-01 for all four workspaces, recording database source/update/revision, commands, exit statuses, and complete outputs.
4. Evaluate hits separately for lock-file presence, dependency reachability, target/feature applicability, and runtime/build exposure.
5. Preserve `NOT VERIFIED` until that evidence exists.
