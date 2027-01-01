# EC-04 Coverage Matrix

## 1. Workspace coverage

Status meanings follow EC-04/D-02: `VERIFIED` = reproducible evidence supports the specific bounded check; `PARTIALLY VERIFIED` = evidence exists but relevant checks remain incomplete; `NOT VERIFIED` = missing/insufficient evidence; `NOT APPLICABLE` = check does not apply. These statuses describe evidence coverage, not security risk.

| Workspace | Build-script inventory | Build-dependency inventory | Static behavior review | Controlled host `cargo check` | Plugin native SDK chains | Overall EC-04 evidence |
|---|---|---|---|---|---|---|
| Root | `VERIFIED` | `VERIFIED` | `PARTIALLY VERIFIED` | `PARTIALLY VERIFIED` (exit 0, host only) | `NOT APPLICABLE` (0 workspace build scripts) | `PARTIALLY VERIFIED` |
| `floom-ui` | `VERIFIED` | `VERIFIED` | `PARTIALLY VERIFIED` | `PARTIALLY VERIFIED` (exit 0, host only) | `NOT APPLICABLE` (0 workspace build scripts) | `PARTIALLY VERIFIED` |
| `floom-editor` | `VERIFIED` | `VERIFIED` | `PARTIALLY VERIFIED` | `PARTIALLY VERIFIED` (exit 0, host only) | `NOT APPLICABLE` (0 workspace build scripts) | `PARTIALLY VERIFIED` |
| `floom-plugins` | `VERIFIED` | `VERIFIED` | `PARTIALLY VERIFIED` | `PARTIALLY VERIFIED` (exit 0; camera/webview excluded) | `NOT VERIFIED` (explicitly prohibited native SDK builds) | `PARTIALLY VERIFIED` |

## 2. Workspace surface counts

| Workspace | Metadata packages | Workspace members | Workspace-member build scripts | All build-script packages | Proc-macro packages | Manifest build edges | Resolved build edges | Resolver unique targets | Closure packages (build-script / proc-macro) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| Root | 497 | 51 | 0 | 77 | 32 | 30 | 28 | 13 | 61 (16 / 4) |
| `floom-ui` | 133 | 9 | 0 | 20 | 5 | 3 | 3 | 3 | 3 (0 / 0) |
| `floom-editor` | 378 | 4 | 0 | 58 | 23 | 23 | 21 | 11 | 67 (16 / 5) |
| `floom-plugins` | 271 | 22 | 22 | 62 | 18 | 36 | 35 | 8 | 20 (3 / 1) |
| **Unique across workspaces** | — | — | **22** | **142 packages / 94 names** | **52 / 35 names** | **92 occurrences** | **87** | — | — |

`Resolved build edges` and closure figures are static graph facts; closure is an over-approximation, not packages observed executing. All build-script and proc-macro package counts per workspace are package occurrences; unique totals de-duplicate by `(name, version, source)`.

## 3. Controlled build summary

| Workspace | Command suffix | Exit | Elapsed | Compiled package entries | Build-script output dirs (unique names) | Lock hash unchanged |
|---|---|---:|---:|---:|---:|---|
| Root | `--workspace --locked --offline -vv` | 0 | 23.33 s | 70 | 34 (32) | yes |
| `floom-ui` | `--workspace --locked --offline -vv` | 0 | 8.19 s | 14 | 8 (8) | yes |
| `floom-editor` | `--workspace --locked --offline -vv` | 0 | 20.85 s | 42 | 25 (23) | yes |
| `floom-plugins` | `--workspace --locked --offline -vv --exclude floom-plugin-camera --exclude floom-plugin-webview` | 0 | 10.58 s | 25 | 22 (22) | yes |

All commands ran with `CARGO_HOME`/target dirs outside the repository, `CARGO_NET_OFFLINE=true`, `--locked`, and `sandbox-exec` denying network and repository writes. Only host `aarch64-apple-darwin` `cargo check` was executed.

## 4. BLD evidence status update (historical D-03 findings read-only)

| BLD Finding | Workspace | Severity / Priority | Prior status | EC-04 updated evidence status | Supports |
|---|---|---|---|---|---|
| `BLD-ROOT-01` | Root | `Unknown / PX` | `Unknown / PX` | `PARTIALLY VERIFIED` | EC04-F-01–F-04 |
| `BLD-UI-01` | `floom-ui` | `Unknown / PX` | `Unknown / PX` | `PARTIALLY VERIFIED` | EC04-F-01–F-04 |
| `BLD-EDITOR-01` | `floom-editor` | `Unknown / PX` | `Unknown / PX` | `PARTIALLY VERIFIED` | EC04-F-01–F-04 |
| `BLD-PLUGINS-01` | `floom-plugins` | `Unknown / PX` | `Unknown / PX` | `PARTIALLY VERIFIED` overall; native SDK chains `NOT VERIFIED` | EC04-F-01–F-05 |

No BLD finding changed Severity or Priority; no historical D-03 document was modified.

## 5. Coverage gaps and evidence boundaries

- **Static scan limits:** behavior classes and flags are regex/string heuristics over source; not all 142 build scripts and 52 proc-macro packages received line-by-line semantic review; target-conditional code paths are not resolved for every target.
- **No network finding is not proof of no network behavior:** `network_api=0` is a source-scan count; dynamically constructed behavior or dependency-mediated behavior is not ruled out.
- **Controlled build limits:** host-only `cargo check`; no full build/link, no tests, no release/packaging/install/deploy flows; no syscall/packet trace; `sandbox-exec` policy only; actual build-script/proc-macro execution was observed through Cargo logs, not an independent tracer.
- **Plugin native SDK gap:** `floom-plugin-camera` and `floom-plugin-webview` were excluded from Stage B due explicit prohibition; their SDKs, native compile/link success, and target behavior are `NOT VERIFIED`.
- **Platform gap:** no Windows/Linux/iOS/Android/OHOS builds or cross-compilation were run; R-07 coverage is static only outside host.
- **Security boundary:** checksum/inventory/build-success facts do not establish absence of malicious behavior, vulnerability-free status, or compliance; technical coverage remains `NOT VERIFIED` and GAP-21 remains `OPEN`.
