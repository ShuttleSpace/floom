# EC-04 — Consolidated Findings

**Interpretation:** Existence of a build script, a native compile path, or an external command is not maliciousness. A successful `cargo check` is not a security review outcome. Under D-02, evidence gaps retain `Unknown` severity and `PX` priority; no finding is downgraded to `Low` on the basis that a build succeeded or a regex scan found no network API. No finding in this review is a confirmed vulnerability.

**Summary:** 5 consolidated EC-04 findings — 2 `VERIFIED` (inventory checks only), 2 `PARTIALLY VERIFIED`, 1 `NOT VERIFIED`. All retain severity `Unknown` and priority `PX`. Historical BLD IDs are mapped below; D-03 remains unmodified.

## EC04-F-01 — Build-script and proc-macro inventory

- **Finding ID:** `EC04-F-01`
- **Workspace / Package:** all four workspaces; 142 unique build-script packages (94 names) and 52 unique proc-macro packages (35 names); 22 workspace-member build scripts are all in `floom-plugins`, 120 build-script packages are external (118 Registry, 1 Git, 1 Vendor).
- **Risk dimension:** `R-06`, `R-07`, `C-01`.
- **Raw evidence location:** `raw/build-script-inventory.json`, `raw/baseline.json`, and D-03 read-only metadata files `docs/architecture-2.0/gap-21-d03/raw/{root,ui,editor,plugins}-metadata.out`.
- **Facts supported by evidence:** The locked build-script package set, source kinds, workspace memberships, paths, sizes, line counts, and SHA-256 values are recorded. Per-workspace build-script package counts are Root 77, UI 20, Editor 58, Plugins 62 (including 22 workspace members). Root/UI/editor have 0 workspace-member build scripts. Proc-macro counts are Root 32, UI 5, Editor 23, Plugins 18. Five packages overlap build-script/proc-macro sets.
- **Unverified content:** Whether every build script is semantically benign; behavior on non-host targets; whether each proc macro is invoked; whether the listed metadata fully captures dynamically generated build-time actions.
- **Severity:** `Unknown` (inventory facts do not establish a risk level).
- **Priority:** `PX`.
- **Current status:** `VERIFIED` for static inventory completeness; not a security pass.
- **Recommended follow-up (not authorization to remediate):** retain this inventory as the scoped input for any later authorized review; do not infer risk from presence alone.

## EC04-F-02 — Build-dependency declared/resolved inventory and static closure

- **Finding ID:** `EC04-F-02`
- **Workspace / Package:** all four workspaces; 92 manifest-declared build edges and 87 resolved build edges (Root 30/28, UI 3/3, Editor 23/21, Plugins 36/35); resolver build targets 13/3/11/8; closure packages 61/3/67/20 (with build scripts 16/0/16/3; with proc macros 4/0/5/1).
- **Risk dimension:** `R-06`, `R-08`, `C-01`.
- **Raw evidence location:** `raw/build-dependency-inventory.json`, `raw/build-script-inventory.json`, D-03 metadata inputs.
- **Facts supported by evidence:** Both manifest-declared and resolved build-kind edges are enumerated with source/version/target fields (declared) or resolved package details (resolved). Root's two manifest-only build declarations (`objc-sys -> cc`, `smithay-client-toolkit -> pkg-config`) are explicitly reconciled against its 28 resolved edges. `floom-plugins` has 22 workspace-member build-dependency edges; other workspaces have 0. Closure is a static reachability over-approximation, not an execution list.
- **Unverified content:** Which target-conditioned edges are selected for other platforms; whether closure packages are actually built in any specific build; whether helper crates behave as assumed when invoked.
- **Severity:** `Unknown`.
- **Priority:** `PX`.
- **Current status:** `VERIFIED` for declared/resolved inventory; closure is static and not behavioral verification.
- **Recommended follow-up (not authorization to remediate):** if further evidence is commissioned, compare build-target selection across authorized targets rather than treating closure as executed set.

## EC04-F-03 — Static build-script and proc-macro behavior review

- **Finding ID:** `EC04-F-03`
- **Workspace / Package:** all four workspaces; all 142 build-script packages and 52 proc-macro packages were included in the heuristic scan; targeted manual review covered the notable cases listed in `build-behavior-review.md` (including `floom-plugin-camera`, `floom-plugin-webview`, `wasm-bindgen-shared`, `wayland-scanner`, `psm`, `stacker`, and codegen builders).
- **Risk dimension:** `R-06`, `R-07`, `C-01`.
- **Raw evidence location:** `raw/build-script-inventory.json` (per-package `flags`, `behavior_class`, `curated_notes`, `proc_macros` hits) and `build-behavior-review.md`.
- **Facts supported by evidence:** Heuristic classes were recorded (e.g. 51 cfg/link/env-directive only, 34 rustc compiler probes, 29 native-compile/`cc` sources, 8 pkg-config probes, 6 OUT_DIR codegen, 2 `wasm-bindgen-shared` git/fs probes). Build-script scan flags show `network_api=0`, `process=38`, `fs_read=25`, `fs_write=27`; proc-macro scan shows `net=0`, `process=3`, `fs=10`, `env=10`. Notable observed sources: `wasm-bindgen-shared` runs `git rev-parse HEAD` and reads schema files; `wayland-scanner` may run `rustfmt`; `wayland-sys`/`khronos-egl`/`x11-dl`/`yeslogic-fontconfig-sys` use `pkg-config` on gated paths; `psm` compiles bundled assembly via `cc`; `stacker` has a Windows-only C branch; several crates generate files under `OUT_DIR`.
- **Unverified content:** Full semantic correctness/behavior of all 142 scripts and 52 proc macros; dynamic command construction, dependency-mediated network, cfg-selected branches on other targets, and proc-macro test/comment false-positive separation for every hit. Absence of a regex network hit is not proof of absence of network behavior.
- **Severity:** `Unknown`.
- **Priority:** `PX`.
- **Current status:** `PARTIALLY VERIFIED` (heuristic scan + targeted manual source review; not a complete semantic audit).
- **Recommended follow-up (not authorization to remediate):** if needed, authorize a focused line-by-line review of the platform-gated network/native/codegen paths and all `process` hits, plus runtime observation under a defined policy.

## EC04-F-04 — Controlled host `cargo check` validation

- **Finding ID:** `EC04-F-04`
- **Workspace / Package:** all four workspaces; host toolchain Rust 1.99.1 on `aarch64-apple-darwin`; commands used `cargo check --workspace --locked --offline -vv`, with `floom-plugin-camera` and `floom-plugin-webview` excluded from `floom-plugins`.
- **Risk dimension:** `R-06`, `R-07`, `C-01`.
- **Raw evidence location:** `raw/build-results.json`, `raw/logs/{root,floom-ui,floom-editor,floom-plugins}.log`, `raw/baseline.json`, `raw/verification-procedure.md`.
- **Facts supported by evidence:** All four runs exited 0 under `sandbox-exec` denying network and repository writes, with `CARGO_HOME`/target dirs outside the repo, `CARGO_NET_OFFLINE=true`, and `--locked`. Elapsed times: Root 23.33 s, UI 8.19 s, Editor 20.85 s, Plugins 10.58 s. Observed build-script output directories: 34 Root (32 unique names), 8 UI, 25 Editor (23 names), 22 Plugins. Zero actual `error:` log lines. Lockfile SHA-256 values after execution equal baseline. Root `psm` produced `libpsm_s.a`/object in `OUT_DIR`; the 20 non-excluded plugin scripts produced only rerun/check-cfg directives on this host. Warnings include `rust-objcopy` SIGABRT due missing `@rpath/libLLVM.dylib` (environment toolchain issue) and one future-incompatibility block in Root/editor.
- **Unverified content:** Full codegen/linking/product binary behavior (only `cargo check`), runtime syscall/network behavior (no trace/capture), non-host targets, cross-compilation, release/packaging paths, plugin native SDK builds, and whether build success or warning presence affects security. Builder/script execution was observed only through Cargo/log outputs, not independently traced.
- **Severity:** `Unknown` (build success does not prove safety or absence of malicious behavior).
- **Priority:** `PX`.
- **Current status:** `PARTIALLY VERIFIED` (host check only; bounded scope).
- **Recommended follow-up (not authorization to remediate):** retain results as baseline evidence; any further validation (full build, other targets, native SDK, syscall tracing) requires separate Owner authorization and explicit safe environment.

## EC04-F-05 — Plugin native SDK build chains (`floom-plugin-camera`, `floom-plugin-webview`)

- **Finding ID:** `EC04-F-05`
- **Workspace / Package:** `floom-plugins`; all 22 plugin workspace members have `build.rs`, with `floom-plugin-camera` and `floom-plugin-webview` carrying explicit target-gated native compile and system-library/pkg-config paths.
- **Risk dimension:** `R-06`, `R-07`, `C-01`.
- **Raw evidence location:** `raw/build-script-inventory.json` (entries for `floom-plugin-camera`/`floom-plugin-webview`), source files `crates/ecosystem/plugins/floom-plugin-camera/build.rs` and `crates/ecosystem/plugins/floom-plugin-webview/build.rs`, `raw/build-results.json`, and task prohibition in EC-04 scope.
- **Facts supported by evidence:** The camera script can copy `floom_native_provider.h` into `OUT_DIR`, select target native sources, compile Objective-C/C++/C with `cc`, and query GStreamer via `pkg-config` on Linux; the webview script similarly copies the provider header and compiles native code with `pkg-config` include/link flags for GTK3/WebKit2GTK 4.1/JavaScriptCoreGTK 4.1 on Linux and platform frameworks on macOS/iOS/Windows. Both were excluded from the controlled host run because executing plugin native SDK builds is explicitly prohibited. The other 20 plugin build scripts produced only directives in the host run.
- **Unverified content:** Native SDK availability, host/device toolchains, actual native compilation/link success and failure modes for camera/webview and their target paths (macOS/iOS/Windows/Linux/OHOS), and runtime/native code behavior. No native build was attempted, so no conclusion about success, failure, or safety is drawn.
- **Severity:** `Unknown`.
- **Priority:** `PX` (pending explicit authorization and separated native-build environment).
- **Current status:** `NOT VERIFIED` for plugin native SDK chains; static source classification and non-native plugin execution only.
- **Recommended follow-up (not authorization to remediate):** keep plugin native SDK builds out of scope until an Owner-authorized validation defines target SDKs, network/offline policy, sandbox, and artifact handling; do not treat the host `cargo check` as native chain validation.

## Mapping to D-03 BLD findings and updated evidence status

Historical D-03 findings remain recorded in `docs/architecture-2.0/gap-21-d03/build-time-risks.md` and were not edited. EC-04 updates their evidence coverage as follows:

| D-03 Finding | Workspace | Prior status | EC-04 updated evidence status | EC-04 findings | Remaining unverified |
|---|---|---|---|---|---|
| `BLD-ROOT-01` | Root | `Unknown / PX` | `PARTIALLY VERIFIED` for inventories + host check; `PARTIALLY VERIFIED` static behavior; native/plugin chains N/A | `EC04-F-01`–`F-04` | Other target/platform branches, full build/link, runtime trace, semantic review of all scripts |
| `BLD-UI-01` | `floom-ui` | `Unknown / PX` | `PARTIALLY VERIFIED` for inventories + host check; `PARTIALLY VERIFIED` static behavior | `EC04-F-01`–`F-04` | Other targets, full build/link, runtime trace, complete semantic review |
| `BLD-EDITOR-01` | `floom-editor` | `Unknown / PX` | `PARTIALLY VERIFIED` for inventories + host check; `PARTIALLY VERIFIED` static behavior | `EC04-F-01`–`F-04` | Other targets, full build/link, runtime trace, complete semantic review |
| `BLD-PLUGINS-01` | `floom-plugins` | `Unknown / PX` | `PARTIALLY VERIFIED` for inventories + non-excluded host check; `NOT VERIFIED` for camera/webview native SDK chains | `EC04-F-01`–`F-05` | Plugin native SDK chains (camera/webview), other targets, full build/link, runtime trace, complete semantic review |

All BLD and EC-04 findings retain `Unknown` severity and `PX` priority; no risk acceptance, remediation, or downgrade is implied by this evidence update.
