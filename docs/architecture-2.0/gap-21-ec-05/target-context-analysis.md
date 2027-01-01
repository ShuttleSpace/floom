# EC-05 — Target Context Analysis

## 1. Evidence basis

Inputs are D-03's existing `cargo metadata --locked` JSON (no per-target filter) and D-03's `cargo tree ... --duplicates` / `--target all --duplicates` outputs. EC-05 ran **no** Cargo resolution, build, check, or target compilation. An incoming edge target expression proves only that the dependency requirement is conditionally declared in metadata; it does **not** prove the package is selected on a particular target, compiled, linked, or executed.

The analyzer marks an item `target_conditioned` when at least one incoming edge carries a target expression (and records the exact expressions in `target_conditions`). `incoming_edge_kinds` and parent details remain in `raw/duplicate-package-inventory.json` and `raw/target-feature-context.json`.

## 2. Workspace coverage

| Workspace | Target-conditioned groups | Target-conditioned items | Duplicate items | Notes |
|---|---:|---:|---:|---|
| Root | 17 | 25 | 74 | Apple/iOS/macOS, Android, Redox, Windows targets, cfg(any(...)) conditions observed |
| `floom-ui` | 0 | 0 | 10 | no target expression observed on incoming edges |
| `floom-editor` | 9 | 11 | 60 | Apple/iOS/macOS, Redox, Windows conditions observed |
| `floom-plugins` | 3 | 4 | 16 | Windows, UEFI `r-efi`, and `getrandom` cfg condition observed |

## 3. Target-conditioned item records

Each `target_conditioned` item has its exact expressions below. `non_unconditional_incoming_edges` in raw JSON gives the parent/edge-level attribution; this table summarizes the condition set.

### Root

Groups with target-conditioned items: **17**; items: **25**.

| Item ID | Package | Group | Target expression(s) on incoming edges | Incoming parents | Incoming edge kinds |
|---|---|---|---|---|---|
| EC05-ROOT-P04 | block2@0.6.2 | EC05-ROOT-G02 | cfg(target_vendor = "apple") | 4 | normal |
| EC05-ROOT-P17 | jni@0.22.4 | EC05-ROOT-G08 | cfg(target_os = "android") | 1 | normal |
| EC05-ROOT-P21 | objc2@0.6.4 | EC05-ROOT-G10 | cfg(target_os = "ios"); cfg(target_os = "macos"); cfg(target_vendor = "apple") | 12 | normal |
| EC05-ROOT-P23 | objc2-app-kit@0.3.2 | EC05-ROOT-G11 | cfg(target_os = "macos"); cfg(target_vendor = "apple") | 2 | normal |
| EC05-ROOT-P25 | objc2-foundation@0.3.2 | EC05-ROOT-G12 | cfg(target_os = "macos"); cfg(target_vendor = "apple") | 6 | normal |
| EC05-ROOT-P30 | redox_syscall@0.5.18 | EC05-ROOT-G15 | cfg(target_os = "redox") | 2 | normal |
| EC05-ROOT-P44 | windows@0.58.0 | EC05-ROOT-G22 | cfg(target_os = "windows"); cfg(windows) | 3 | normal |
| EC05-ROOT-P46 | windows-core@0.58.0 | EC05-ROOT-G23 | cfg(target_os = "windows"); cfg(windows) | 3 | normal |
| EC05-ROOT-P56 | windows-sys@0.45.0 | EC05-ROOT-G28 | cfg(windows) | 1 | normal |
| EC05-ROOT-P58 | windows-sys@0.61.2 | EC05-ROOT-G28 | arm64ec-pc-windows-msvc; cfg(all(windows, not(target_arch = "arm64ec"))); cfg(target_os = "windows"); cfg(windows) | 6 | normal |
| EC05-ROOT-P59 | windows-targets@0.42.2 | EC05-ROOT-G29 | cfg(not(windows_raw_dylib)) | 1 | normal |
| EC05-ROOT-P61 | windows_aarch64_gnullvm@0.42.2 | EC05-ROOT-G30 | aarch64-pc-windows-gnullvm | 1 | normal |
| EC05-ROOT-P62 | windows_aarch64_gnullvm@0.52.6 | EC05-ROOT-G30 | aarch64-pc-windows-gnullvm | 1 | normal |
| EC05-ROOT-P63 | windows_aarch64_msvc@0.42.2 | EC05-ROOT-G31 | aarch64-pc-windows-msvc; aarch64-uwp-windows-msvc | 1 | normal |
| EC05-ROOT-P64 | windows_aarch64_msvc@0.52.6 | EC05-ROOT-G31 | cfg(all(target_arch = "aarch64", target_env = "msvc", not(windows_raw_dylib))) | 1 | normal |
| EC05-ROOT-P65 | windows_i686_gnu@0.42.2 | EC05-ROOT-G32 | i686-pc-windows-gnu; i686-uwp-windows-gnu | 1 | normal |
| EC05-ROOT-P66 | windows_i686_gnu@0.52.6 | EC05-ROOT-G32 | cfg(all(target_arch = "x86", target_env = "gnu", not(target_abi = "llvm"), not(windows_raw_dylib))) | 1 | normal |
| EC05-ROOT-P67 | windows_i686_msvc@0.42.2 | EC05-ROOT-G33 | i686-pc-windows-msvc; i686-uwp-windows-msvc | 1 | normal |
| EC05-ROOT-P68 | windows_i686_msvc@0.52.6 | EC05-ROOT-G33 | cfg(all(target_arch = "x86", target_env = "msvc", not(windows_raw_dylib))) | 1 | normal |
| EC05-ROOT-P69 | windows_x86_64_gnu@0.42.2 | EC05-ROOT-G34 | x86_64-pc-windows-gnu; x86_64-uwp-windows-gnu | 1 | normal |
| EC05-ROOT-P70 | windows_x86_64_gnu@0.52.6 | EC05-ROOT-G34 | cfg(all(target_arch = "x86_64", target_env = "gnu", not(target_abi = "llvm"), not(windows_raw_dylib))) | 1 | normal |
| EC05-ROOT-P71 | windows_x86_64_gnullvm@0.42.2 | EC05-ROOT-G35 | x86_64-pc-windows-gnullvm | 1 | normal |
| EC05-ROOT-P72 | windows_x86_64_gnullvm@0.52.6 | EC05-ROOT-G35 | x86_64-pc-windows-gnullvm | 1 | normal |
| EC05-ROOT-P73 | windows_x86_64_msvc@0.42.2 | EC05-ROOT-G36 | x86_64-pc-windows-msvc; x86_64-uwp-windows-msvc | 1 | normal |
| EC05-ROOT-P74 | windows_x86_64_msvc@0.52.6 | EC05-ROOT-G36 | cfg(all(any(target_arch = "x86_64", target_arch = "arm64ec"), target_env = "msvc", not(windows_raw_dylib))) | 1 | normal |

### floom-ui

Groups with target-conditioned items: **0**; items: **0**.

No duplicate item has a target expression on an incoming metadata edge. This is a metadata observation, not evidence that no target-specific dependency can be active (the D-03 metadata resolution is not a per-target build).

### floom-editor

Groups with target-conditioned items: **9**; items: **11**.

| Item ID | Package | Group | Target expression(s) on incoming edges | Incoming parents | Incoming edge kinds |
|---|---|---|---|---|---|
| EC05-EDITOR-P04 | block2@0.6.2 | EC05-EDITOR-G02 | cfg(target_vendor = "apple") | 4 | normal |
| EC05-EDITOR-P20 | objc2@0.6.5 | EC05-EDITOR-G09 | cfg(target_os = "macos"); cfg(target_vendor = "apple") | 11 | normal |
| EC05-EDITOR-P22 | objc2-app-kit@0.3.2 | EC05-EDITOR-G10 | cfg(target_os = "macos"); cfg(target_vendor = "apple") | 2 | normal |
| EC05-EDITOR-P24 | objc2-foundation@0.3.2 | EC05-EDITOR-G11 | cfg(target_os = "macos"); cfg(target_vendor = "apple") | 6 | normal |
| EC05-EDITOR-P30 | redox_syscall@0.5.18 | EC05-EDITOR-G14 | cfg(target_os = "redox") | 2 | normal |
| EC05-EDITOR-P43 | windows@0.58.0 | EC05-EDITOR-G20 | cfg(target_os = "windows"); cfg(windows) | 3 | normal |
| EC05-EDITOR-P45 | windows-core@0.58.0 | EC05-EDITOR-G21 | cfg(target_os = "windows"); cfg(windows) | 3 | normal |
| EC05-EDITOR-P51 | windows-link@0.100.0 | EC05-EDITOR-G24 | cfg(windows) | 1 | normal |
| EC05-EDITOR-P53 | windows-link@0.2.1 | EC05-EDITOR-G24 | cfg(windows) | 10 | normal |
| EC05-EDITOR-P58 | windows-sys@0.101.0 | EC05-EDITOR-G27 | cfg(windows) | 2 | normal |
| EC05-EDITOR-P60 | windows-sys@0.61.2 | EC05-EDITOR-G27 | cfg(target_os = "windows"); cfg(windows) | 3 | normal |

### floom-plugins

Groups with target-conditioned items: **3**; items: **4**.

| Item ID | Package | Group | Target expression(s) on incoming edges | Incoming parents | Incoming edge kinds |
|---|---|---|---|---|---|
| EC05-PLUGINS-P02 | getrandom@0.4.3 | EC05-PLUGINS-G01 | cfg(any(unix, windows, target_os = "wasi")); cfg(windows) | 2 | normal |
| EC05-PLUGINS-P05 | r-efi@5.3.0 | EC05-PLUGINS-G03 | cfg(all(target_os = "uefi", getrandom_backend = "efi_rng")) | 1 | normal |
| EC05-PLUGINS-P06 | r-efi@6.0.0 | EC05-PLUGINS-G03 | cfg(all(target_os = "uefi", getrandom_backend = "efi_rng")) | 1 | normal |
| EC05-PLUGINS-P16 | windows-sys@0.61.2 | EC05-PLUGINS-G08 | cfg(target_os = "windows"); cfg(windows) | 19 | normal |


## 4. Cross-target evidence and limits

- D-03 contains `--target all --duplicates` output in addition to host/default duplicate output. The `floom-plugins` host `cargo tree --duplicates` output is empty, while the all-target output contains duplicate entries; this demonstrates that lock-level duplicates are not all simultaneously active in the host view. These files are supporting evidence only and are not a new target build.
- Conditions observed include `cfg(target_vendor = "apple")`, `cfg(target_os = "macos")`, `cfg(target_os = "ios")`, `cfg(target_os = "redox")`, `cfg(windows)`, `cfg(target_os = "windows")`, specific Windows target names, and `cfg(all(target_os = "uefi", getrandom_backend = "efi_rng"))`, among others in raw JSON.
- **Not verified:** selection for each concrete target triple, target-specific feature resolution, cross-compilation success, native SDK linkage, and runtime behavior. No assertion is made that a target-conditioned package is “actually enabled” on any platform.
