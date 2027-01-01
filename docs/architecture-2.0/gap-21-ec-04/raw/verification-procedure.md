# EC-04 — Verification Procedure

This file records the procedures used for EC-04. Temporary analysis scripts, Cargo home copies, target directories, sandbox profiles, and raw logs lived under `/tmp/ec04/` and were removed after formal evidence and logs were copied into `raw/`. No Cargo.toml, Cargo.lock, Cargo configuration, source, vendor, script, CI, or historical evidence was edited.

## 1. Baseline

- Record branch, HEAD, and `git status --short` in `raw/baseline.json` before creating the EC-04 directory.
- Compute SHA-256 and byte sizes for the four lockfiles: root `Cargo.lock`, `crates/ecosystem/floom-ui/Cargo.lock`, `crates/ecosystem/floom-editor/Cargo.lock`, `crates/ecosystem/plugins/Cargo.lock`.
- Record existing untracked historical evidence directories (`gap-21-d03`, `gap-21-d04`, `gap-21-ec-01`, `gap-21-ec-02`, `gap-21-ec-03`) as read-only baseline.
- Use the explicit Rust 1.99.1 toolchain under `/Users/humphrey/.rustup/toolchains/1.99.1-aarch64-apple-darwin/bin`; verify `rustc -Vv` and `cargo -V`.

## 2. Stage A — static scan

- Inputs: read-only D-03 `cargo metadata --locked` outputs for the four workspaces.
- Inventory: for each package target with `custom-build` or `proc-macro`, record source kind, package name/version, workspace membership, manifest path, `build.rs` path where present, byte size, line count, SHA-256; de-duplicate by `(name, version, source)`.
- Build edges: extract (a) package manifest declarations with `kind = "build"` and (b) resolved graph edges whose `dep_kinds` include `kind = "build"`; compute resolver build-target sets and static closure by following resolved non-dev edges from build-dependency targets.
- Static behavior indicators: scan every build script and proc-macro source for `Command`/process, `cc::Build`, `pkg-config`, filesystem reads/writes, environment reads, `OUT_DIR`, `cargo:rustc-*` directives, and network APIs. Record hits as heuristic flags, classify source patterns, and manually inspect notable scripts (`wasm-bindgen-shared`, `wayland-scanner`, `psm`, `stacker`, `floom-plugin-camera`, `floom-plugin-webview`, codegen crates).
- Outputs: `raw/build-script-inventory.json`, `raw/build-dependency-inventory.json`, and the narrative documents.

## 3. Stage B — controlled host build

- Prepare external temporary directories: `/tmp/ec04/cargo-home` (populated from existing local cache; no registry update), `/tmp/ec04/target/<workspace>`, `/tmp/ec04/logs`, and temporary `sandbox-exec` profile.
- Run each command from the corresponding workspace with `--locked --offline -vv`, `CARGO_NET_OFFLINE=true`, `CARGO_INCREMENTAL=0`, `CARGO_BUILD_JOBS=4`, inherited `RUSTC`/`RUSTDOC`/`RUSTFLAGS` unset, and `CARGO_HOME`/`CARGO_TARGET_DIR` outside the repository.
- Apply `sandbox-exec` policy: allow default, deny network, deny file writes under `/Users/humphrey/Project/Rust/floom/floom`.
- Commands: `cargo check --workspace --locked --offline -vv` for Root, `floom-ui`, `floom-editor`; same plus `--exclude floom-plugin-camera --exclude floom-plugin-webview` for `floom-plugins`.
- Record exit code, elapsed time from Cargo `Finished` line, compiled packages, build-script output directories (`debug/build/*/output`), warning counts, and log SHA-256. Copy logs verbatim to `raw/logs/`.
- Recompute lockfile SHA-256 values and confirm they equal baseline. Do not run release, install, deploy, plugin native SDK, or cross-target builds.

## 4. Final checks

- Confirm no tracked file changed and only the new EC-04 directory was added to the working tree (plus pre-existing untracked evidence).
- Remove `/tmp/ec04/` temporary scripts, cache copy, target dirs, sandbox profile, and raw logs after logs are copied.
- Generate `raw/evidence-manifest.sha256` over all EC-04 files except the manifest itself, sorted by path.
