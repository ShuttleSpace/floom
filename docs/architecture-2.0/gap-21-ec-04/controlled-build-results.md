# EC-04 — Controlled Build Results (Stage B)

## 1. Procedure

Before execution, all build artifacts and Cargo home were placed outside the repository under `/tmp/ec04/`. The temporary Cargo home used a pre-populated local cache copy; no network update was requested. A temporary sandbox profile was applied.

Common controls for all four commands:
- Working directory: the corresponding workspace directory under the repository.
- `CARGO_HOME=/tmp/ec04/cargo-home` (outside repository).
- `CARGO_TARGET_DIR=/tmp/ec04/target/<workspace>` (outside repository).
- `CARGO_NET_OFFLINE=true`, `CARGO_INCREMENTAL=0`, `CARGO_BUILD_JOBS=4`.
- Rust toolchain explicitly `/Users/humphrey/.rustup/toolchains/1.99.1-aarch64-apple-darwin/bin` (`rustc 1.99.1`, `cargo 1.99.1`); inherited `RUSTC`/`RUSTDOC`/`RUSTFLAGS` unset so a shell shim could not change the compiler.
- `sandbox-exec` profile: allow default, deny network, deny file writes under the repository subpath. This is a policy sandbox; no syscall trace or packet capture was collected.
- Commands used `--workspace --locked --offline -vv`. No `Cargo.lock` update was permitted. No install, release, deployment, or plugin native SDK build was run.
- Logs were captured with stdout/stderr redirected to `/tmp/ec04/logs/<workspace>.log` and copied verbatim to `raw/logs/`.

Commands:
- Root: `cargo check --workspace --locked --offline -vv`
- `floom-ui`: `cargo check --workspace --locked --offline -vv`
- `floom-editor`: `cargo check --workspace --locked --offline -vv`
- `floom-plugins`: `cargo check --workspace --locked --offline -vv --exclude floom-plugin-camera --exclude floom-plugin-webview`

## 2. Results

| Workspace | Exit code | Elapsed | Compiled package entries | Build-script output dirs | Unique build-script names | Log bytes | Log SHA-256 (prefix) |
|---|---:|---:|---:|---:|---:|---:|---|
| Root | 0 | 23.33 s | 70 | 34 | 32 | 1,369,126 | `3b75a0e45509…` |
| `floom-ui` | 0 | 8.19 s | 14 | 8 | 8 | 248,077 | `d1e7a34075cd…` |
| `floom-editor` | 0 | 20.85 s | 42 | 25 | 23 | 1,034,949 | `cebf9e4f9268…` |
| `floom-plugins` | 0 | 10.58 s | 25 | 22 | 22 | 226,402 | `7e8499d8bcf2…` |

Full log hashes are in `raw/build-results.json` and `raw/evidence-manifest.sha256`. All four lockfile hashes after execution equal the baseline hashes in `raw/baseline.json`; no lockfile changed.

Build-script output directories are the directories under each temporary `debug/build/<name>-<hash>/` that contain an `output` file after execution. Root's 34 directories represent 32 unique package names because `naga` and `num-traits` have two output directories; the editor's 25 represent 23 unique names for the same reason. Raw output references are recorded in `raw/build-results.json`.

## 3. Observed warnings and environment issues

- `cargo check` produced zero actual `error:` lines in all four logs.
- Upstream crates emitted warnings (for example, an unused-assignment warning in `objc2-encode` and one future-incompatibility block in Root/editor).
- Root/UI/editor logs include repeated `warning: stripping debug info with rust-objcopy failed: signal: 6 (SIGABRT)` because the installed `rust-objcopy` cannot load `@rpath/libLLVM.dylib`. Counts: Root 55, UI 11, editor 36, plugins 2. These are toolchain/environment warnings, not source/build-script failures.
- `grep error` hits in logs are predominantly `--error-format` command arguments; parsed actual errors were zero.
- On macOS host, `floom-plugins` compiled 20 of 22 plugin members; `floom-plugin-camera` and `floom-plugin-webview` were excluded. The 20 built plugin output directories emitted only cargo rerun/check-cfg directives in this run; no native C compiler output was produced for them on this target.
- Root's `psm` build script produced native files under `OUT_DIR`: `libpsm_s.a` and its object file (exact paths, sizes, SHA-256 in `raw/build-results.json`). `stacker`'s Windows-only C branch did not compile a native library on this host (its build-script output was empty).
- The full static build-script surface is larger than this run's executed set; the observed output directories are this run's host-specific results, not the static 142-package inventory.

## 4. Scope and limitations

- This is a host-only **`cargo check`** under macOS `aarch64-apple-darwin`, not a full `cargo build`, link, test, packaging, release, or deployment.
- `cargo check` executes build scripts and proc macros in the build graph but avoids full code generation/linking for crates; build success therefore does not establish runtime behavior or binary integrity.
- The sandbox denies network and repository writes, but no syscall tracing, packet capture, or seccomp audit was collected; the evidence is the sandbox policy, command exit codes, logs, and output directory listings.
- Cross-target and plugin native SDK builds were not executed (explicitly prohibited for plugin native SDKs; other targets lacked authorization/SDK validation).
- Temporary `CARGO_HOME`, target directories, sandbox profile, and raw logs were removed after copying formal logs and evidence to `raw/`. All work products required by the task are under `docs/architecture-2.0/gap-21-ec-04/`.

## 5. Raw evidence references

- `raw/build-results.json`
- `raw/logs/root.log`, `raw/logs/floom-ui.log`, `raw/logs/floom-editor.log`, `raw/logs/floom-plugins.log`
- `raw/baseline.json`
- `raw/verification-procedure.md`
