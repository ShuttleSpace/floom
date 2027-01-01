# EC-04 — Build-behavior Review (Stage A)

## 1. Method and confidence

Stage A scanned every `build.rs` in the 142 unique build-script packages in `raw/build-script-inventory.json` and the source trees of the 52 unique proc-macro packages, using:
- direct file reads, SHA-256/size/line recording, and targeted inspection of scripts with process/filesystem/network/compiler indicators;
- deterministic regex/string indicators for `Command`, `std::process`, `cc::Build`, `pkg-config`, filesystem read/write, environment reads, `OUT_DIR`, `cargo:rustc-*` directives, and network APIs;
- manual spot review of the notable scripts listed below, including `floom-plugins` workspace `build.rs` files.

`raw/build-script-inventory.json` records per-package behavior classes, flags, external-command candidates, and curated notes. The class labels are **heuristic descriptors**, not semantic verification. A static source review can show that a code path exists or is plausible; it cannot prove that every branch is unreachable, nor prove the absence of dynamically constructed behavior. Confidence is `Observed` for inventory hashes/counts, and `Inferred` for unexecuted platform paths.

## 2. Static classification summary

| Behavior class (heuristic) | Build-script packages | Meaning / observed examples |
|---|---:|---|
| `cfg_link_env_directives_only` | 51 | Mostly `cargo:rustc-cfg`/`rustc-link`/rerun/env reads; e.g. `ahash`, `crossbeam`, `libm`, `objc2`, `serde_core`, Windows target import libs |
| `rustc_compiler_probe` | 34 | Invokes `rustc --version` or reads compiler environment to gate cfgs; e.g. `anyhow`, `crc32fast`, `libc`, `object`, `proc-macro2`, `serde`, `rustversion`, `thiserror` |
| `native_compile_cc` | 29 | Contains `cc::Build`/native compile code; includes 20 plugin scripts whose C source is target-gated, plus `psm`, `stacker`, `objc-sys`, `wayland-backend`, `android-activity`, `alloca` |
| `pkg_config_probe` | 8 | Calls `pkg-config` on platform-gated paths; examples `khronos-egl`, `smithay-client-toolkit`, `wayland-sys`, `x11-dl`, `yeslogic-fontconfig-sys` |
| `out_dir_codegen` | 6 | Generates files under `OUT_DIR`: `crunchy`, `glutin_wgl_sys`, `khronos_api`, `serde_json`, `vello_shaders`, `wit-bindgen` |
| `no_external_action_detected` | 10 | No explicit external-action indicator in the heuristic scan; e.g. `async-io`, `borsh`, `naga`, `num-traits`, `rayon-core`, `wgpu*` |
| `native_compile_with_pkgconfig` | 2 | `floom-plugin-camera`, `floom-plugin-webview` (native C paths plus `pkg-config`-derived include/link flags) |
| `external_git_probe_with_fs_read` | 2 | `wasm-bindgen-shared` 0.2.126/0.2.130: reads schema sources and probes `git rev-parse HEAD` |

Indicator flags across build scripts (a script can have multiple): `env=121`, `cfg=97`, `rerun_if=94`, `process=38`, `link=33`, `cc=31`, `fs_write=27`, `out_dir=27`, `fs_read=25`, `pkg_config=10`, `bindgen=2`, `rustc_env=4`, `network_api=0`, `cmake=0`. These are regex hits on source text, including strings/comments, and are not execution counts.

Proc-macro source scan indicators: `process=3`, `fs=10`, `net=0`, `env=10` packages. The hits are limited to known crates and are either compile-time input reading or test/comment false positives; see `raw/build-script-inventory.json`→`proc_macros` for exact file/line hits. No proc-macro `network_api` hit was found.

## 3. Notable observed behavior

### 3.1 Plugin workspace build scripts (`floom-plugins`, 22 members)
- The 20 non-excluded plugin build scripts share a small boilerplate: emit `cargo:rerun-if-changed` and check-cfg directives, check whether a target-matched C source exists under `native/`, and invoke `cc::Build` when present. In the controlled host execution (see `controlled-build-results.md`), these 20 emitted no native compiler invocation because no target C source was present; their output directories contain only cargo directive files.
- `floom-plugin-camera` (`crates/ecosystem/plugins/floom-plugin-camera/build.rs`) has explicit per-target native compilation: macOS/iOS Objective-C (`floom_camera.m`, ARC, AppKit/UIKit + AVFoundation), Windows C++ (`/std:c++17`), Linux C with `gstreamer-1.0`/`gstreamer-video-1.0` include lookup via `pkg-config`, and OHOS C++ gated by target-env and check-only conditions. It copies `floom_native_provider.h` from the repository into `OUT_DIR` and emits `floom_plugin_native` cfg.
- `floom-plugin-webview` (`crates/ecosystem/plugins/floom-plugin-webview/build.rs`) copies the same provider header, compiles native code for macOS (AppKit/Foundation/WebKit), iOS (UIKit/Foundation/WebKit), Linux (GTK3/WebKit2GTK 4.1/JavaScriptCoreGTK 4.1 via `pkg-config` include/lib flags), and Windows (user32/gdi32/ole32 + WebView2LoaderStatic), with cross-check guards. OHOS has no compiled native half in this script and emits a warning/absence path.
- Neither camera nor webview was executed in Stage B because the task explicitly prohibited plugin native SDK builds. Their target SDKs, system headers/libraries, and successful native linking are `NOT VERIFIED`.

### 3.2 Registry and vendored build scripts
- `wasm-bindgen-shared` invokes `git rev-parse HEAD` from inherited working directory to derive a version/hash, and reads its schema sources; this is a real external command plus filesystem read, though not network access.
- `wayland-scanner` reads protocol XML files and optionally invokes `rustfmt` to format generated Rust when available; `wayland-sys`/`khronos-egl`/`x11-dl`/`yeslogic-fontconfig-sys` invoke `pkg-config` through the `pkg-config` crate on relevant target paths.
- Native compilers/code generators present in source include `psm` (bundled assembly via `cc`; controlled host produced `out/libpsm_s.a` and object), `stacker` (Windows-only C branch), `objc-sys`/`android-activity`/`alloca` (target-gated native builds), and OUT_DIR codegen from `vello_shaders`, `khronos_api`, `serde_json`, `wit-bindgen`, `glutin_wgl_sys`, and `crunchy`.
- Other `process` candidates in helper build scripts include `rustc --version` compiler probes, `emcc -dumpversion`, and `freebsd-version`; the inventory records their source locations. No network APIs were found by the scan, but the scan is not proof of no network behavior (for example, behavior through a dependency or dynamically constructed command would not be proven absent).
- `windows-implement` proc-macro source has a test-only `rustfmt` command invocation; `document-features` reads `Cargo.toml`; `paste`/`rustversion`/`strum_macros` read environment variables; `zerocopy-derive` has test-only output-bless writes. These are marked as proc-macro source hits, not runtime observation.

## 4. Mapping to risk dimensions (D-02)

- **R-06 (build scripts, proc macros, native builds, generated code, external commands):** present and inventoried; behavior classifications and controlled host outputs recorded.
- **R-07 (platform/toolchain-specific build paths):** platform-gated native/pkg-config branches were identified statically, but only `aarch64-apple-darwin` host `cargo check` was executed; other target paths are unverified.
- **R-08 / C-01:** version overlap across workspaces (142 unique build-script packages vs 217 workspace occurrences; repeated versions in metadata) and coverage gaps are recorded in the inventory and coverage matrix.

## 5. Evidence boundaries

Stage A does not prove security, absence of malicious behavior, or build reproducibility. It does not provide a full semantic audit of all 142 build scripts and 52 proc-macro packages; targeted review plus heuristic scan leaves dynamic and target-specific behavior unverified. The controlled Stage B evidence is a host check under a sandbox policy (see `controlled-build-results.md`), not a runtime syscall trace and not a plugin native SDK validation.
