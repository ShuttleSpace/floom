# EC-04 — Build-time Supply-chain Evidence Review

**Status:** `EC-04 COMPLETED / PARTIALLY VERIFIED`  
**Stage A (read-only static review):** `COMPLETED`  
**Stage B (controlled build validation):** `PARTIALLY VERIFIED` — host-only `cargo check` executed for all four workspaces; plugin native SDK builds, cross-target builds, full linking/packaging, and runtime syscall tracing were not executed.  
**GAP-21 remains OPEN.** Technical Coverage remains `NOT VERIFIED`; Remediation remains `NOT AUTHORIZED`. No source, manifest, lockfile, Cargo config, vendor file, script, CI, or historical evidence was modified, and no decision was committed or pushed.

## 1. Baseline and scope

Baseline records the pre-EC-04 state (tracked HEAD/branch, lock hashes, and pre-existing historical evidence directories; the new EC-04 directory is excluded); see `raw/baseline.json`.

| Item | Recorded value |
|---|---|
| Repository | `/Users/humphrey/Project/Rust/floom/floom` |
| Branch / HEAD | `main` / `4bec0234eecf9409fd9121a37de61336c275375e` |
| Controlled workspaces | Root, `floom-ui`, `floom-editor`, `floom-plugins` |
| Toolchain | Rust 1.99.1 (`aarch64-apple-darwin`), Cargo 1.99.1, LLVM 23.1.1 |
| Root `Cargo.lock` SHA-256 | `5516705366e67feec6f71ec7e803822fa80fe3dd50d0f07a6ec182704825654d` |
| `floom-ui/Cargo.lock` SHA-256 | `4f7657087a29dc38ef0d60119cbcedd966abbad2c05eb5a68502f02fe7cafe26` |
| `floom-editor/Cargo.lock` SHA-256 | `edb0f50d21a6b6328b07350fc19584cf69f26fd5886edb65086af391d0ab0afd` |
| `floom-plugins/Cargo.lock` SHA-256 | `1730aa9fef1943b607e01afb78c7fe105b76cf4a5ce2cc525f8ec2a9baae57e5` |
| Pre-existing untracked evidence | `gap-21-d03`, `gap-21-d04`, `gap-21-ec-01`, `gap-21-ec-02`, `gap-21-ec-03` (read-only, not modified) |

The four lockfiles and tracked working tree were unchanged after the run; see `raw/baseline.json` and `raw/build-results.json`. `gap-21-d03` maintains the prior BLD surface counts and remains read-only; this review adds new evidence and does not rewrite it.

## 2. Deliverables

- `build-script-inventory.md` — build-script and proc-macro inventory across the four workspaces.
- `build-dependency-analysis.md` — declared/resolved build edges, resolver targets, and closure counts.
- `build-behavior-review.md` — source-level behavior observations, notable scripts, and static-scan limits.
- `controlled-build-results.md` — commands, sandbox setup, exit codes, timing, outputs, warnings, and exclusions.
- `findings.md` — five EC-04 findings mapped to the D-03 BLD findings, with required D-02 fields.
- `coverage-matrix.md` — workspace × check coverage and updated BLD evidence status.
- `raw/` — baseline, inventories, build results, procedure, logs, and SHA-256 manifest.

## 3. Key results

- **Workspace-level build scripts:** only `floom-plugins` has workspace members with build scripts (22/22 plugins). Root (51 members), `floom-ui` (9), and `floom-editor` (4) have zero workspace-member build scripts.
- **Unique static surface:** 142 build-script packages (94 names) and 52 proc-macro packages (35 names) across the four metadata graphs; 22 of the 142 build-script packages are `floom-plugins` workspace members and 120 are external (118 Registry, 1 Git, 1 Vendor). Five packages appear in both build-script and proc-macro sets.
- **Build dependencies:** 92 manifest-declared build-dependency edges and 87 resolved build edges across the four workspaces (Root 30/28, UI 3/3, Editor 23/21, Plugins 36/35). Resolver build-target reachability is a static over-approximation, not an execution list.
- **Static behavior:** no build script matched the network-API regex; `process` indicators appear in 38 scripts and 3 proc-macro crates, including expected `rustc --version`, `pkg-config`, `git rev-parse`, `emcc`, `freebsd-version`, and optional `rustfmt`. This is a source heuristic, not semantic proof or absence-of-behavior proof.
- **Controlled host build:** all four `cargo check --workspace --locked --offline -vv` runs exited 0 under `sandbox-exec` with network denied and writes under the repository denied. Observed elapsed times: Root 23.33 s, `floom-ui` 8.19 s, `floom-editor` 20.85 s, `floom-plugins` 10.58 s. Build-script output directories: 34 Root (32 unique names), 8 UI, 25 Editor (23 unique names), 22 Plugins.
- **Plugin native chains:** `floom-plugin-camera` and `floom-plugin-webview` were excluded from the controlled build because their native SDK compilation is explicitly prohibited by the task. The other 20 plugin build scripts executed without native compiler output and emitted only rerun/check-cfg lines on this host. Plugin native SDK support and build success remain `NOT VERIFIED`.
- **Findings:** all five EC-04 findings keep `Unknown` severity and `PX` priority under D-02 because existence, static scan, and a successful host check do not establish risk level or security. Evidence statuses are `VERIFIED` (inventories), `PARTIALLY VERIFIED` (static behavior and controlled host check), and `NOT VERIFIED` (plugin native SDK chains). No historical finding was edited.

## 4. Stage status and blocked/unexecuted checks

| Check | Stage | Status | Reason |
|---|---|---|---|
| Build-script inventory from locked metadata | A | `VERIFIED` | 142 unique packages scanned; per-workspace counts and source kinds recorded |
| Build-dependency declared/resolved inventory | A | `VERIFIED` | All four metadata graphs parsed; 92 declared / 87 resolved edges |
| Build-script/proc-macro static behavior review | A | `PARTIALLY VERIFIED` | Heuristic scan + targeted manual review; not full semantic review of every code path/platform |
| Controlled host `cargo check` (four workspaces) | B | `PARTIALLY VERIFIED` | Exit 0, `--locked --offline`, sandboxed; host macOS arm64 only, check-only, excluded native SDK plugins |
| Full `cargo build` / link / packaging | B | `NOT VERIFIED` | Not run; task asked for minimal controlled validation and forbade deployment/install/release flows |
| Plugin native SDK build chains | B | `NOT VERIFIED` | Explicitly prohibited: `floom-plugin-camera` / `floom-plugin-webview` excluded; SDKs not exercised |
| Cross-target builds (Windows/Linux/iOS/Android/OHOS) | B | `NOT VERIFIED` | Not executed; no cross-target SDK/toolchain authorization or validation |
| Runtime syscall/network observation | B | `NOT VERIFIED` | No syscall trace or packet capture collected; only `sandbox-exec` policy plus logs |
| Semantic review of every build script/proc-macro | A | `PARTIALLY VERIFIED` | Inventory and heuristic hits recorded; full line-by-line semantic audit not performed for all 142 scripts/52 proc macros |

## 5. Temporary artifacts and cleanup

All temporary work was outside the repository under `/tmp/ec04/` (analysis script, `CARGO_HOME` copy, target dirs, sandbox profile, raw logs, and summary JSONs). Formal logs were copied to `raw/logs/`; the temporary directory was removed after copying and hashing. No temporary files remain; formal evidence is under `docs/architecture-2.0/gap-21-ec-04/`. This review authorizes no remediation, commit, or push and stops for Owner Review.
