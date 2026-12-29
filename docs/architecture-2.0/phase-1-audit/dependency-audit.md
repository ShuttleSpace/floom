# Floom 2.0 Phase 1 — 依赖审计

> 基线：`HEAD = 7b848af1`；只读静态审计。数据来源：根 `cargo metadata --locked --offline`（缓存 `/tmp/floom_metadata_full.json`，锁定解析 497 packages）、根/三个 satellite 的 `Cargo.toml` 与 `Cargo.lock`、`deny.toml`、`Cross.toml`、`rust-toolchain.toml`；未联网、未执行 build/test。

> 范围：默认投影含全部 target 的 Cargo metadata（target-union），因此“重复依赖”是**所有平台 target 合并**后的重复，不代表单平台构建一定同时链接；反过来也意味着单平台无法看到另一平台的耦合，需在后续 PoC 逐平台验证。

## 1. 总体依赖快照

| 指标 | 数值 | 说明 |
|---|---:|---|
| 根 workspace members | 51 | 43 crates + 8 examples（详见 workspace-inventory） |
| 根 metadata packages | 497 | 含 external 依赖与 vendor/ecosystem path packages |
| 非 workspace packages | 446 | 425 registry/git + 21 path packages |
| 21 个 path packages 构成 | 11 vendor + 10 ecosystem | vendor `floem-winit` 11 个；ecosystem 9 UI + 1 editor（作为 path 依赖进入根 metadata） |
| 根 workspace 直接外部依赖 | 42 个 registry 名字 / 46 组唯一 kind+target 约束（81 条 package-dep 记录） | 不含 40 个 workspace 内部 crate 名（268 条 package-dep 记录）；另见 7 个非 workspace path 包 |
| 其他非 workspace 直接 path 包 | 7 | `floom-core-theme`, `floom-cupertino`, `floom-editor`, `floom-fluent`, `floom-material`, `floom-ui-composites`, `floom-winit-ohos`；`floem-winit` 以 registry 名声明、经 `[patch]` 指向 vendor fork |
| 根 metadata 目标并集重复包名 | 36 个名字 / 74 个 package 实例 | 多个版本同时存在（见 §4） |
| satellite workspaces | 3 | plugins 22、floom-ui 9、floom-editor 4；各自锁文件，根 deny 不覆盖 |
| 22 个 plugin 的 `build.rs` | 22 / 22 使用 `cc` | 每个插件都可能在 build 时编译 C/ObjC/C++/native glue |
| vendor fork | 11 个 path package | `crates/vendor/floem-winit`，经 `[patch]`/path 引入，不是根 workspace member |
| deny 忽略 advisory | 4 条 | RUSTSEC-2024-0436 / 2026-0192 / 2026-0194 / 2026-0195 |
| toolchain / MSRV | Rust 1.99.1 / 1.91 | `rust-toolchain.toml` 与 `rust-version` |


> 说明：`crates/app/floom/Cargo.toml` 的默认依赖里包含非 optional 的 `floom-editor`（line 115）与 `floom-tsx`（line 123）；`floom-tsx` 又把 `swc_ecma_parser = "=43.0.0"`、`swc_ecma_ast = "=27.0.0"`、`swc_common = "=24.0.0"` 放在普通 `[dependencies]`（`crates/frontend/floom-tsx/Cargo.toml:20-22`），与其源码注释 “build-time only — it never ships” 及 AC-9 的“按需组合/无隐性依赖”目标冲突（见 §6 与 ledger `DEP-01`）。


## 2. 根 workspace 直接外部依赖（42 个名字）

| 依赖 | 要求 | 使用类型 | target | 直接使用者数 | 直接使用者 |
|---|---|---|---|---:|---|
| `accesskit` | ^0.24 | normal | * | 1 | floom-platform-desktop |
| `accesskit_macos` | ^0.26 | normal | cfg(target_os = "macos") | 1 | floom-platform-desktop |
| `accesskit_windows` | ^0.34 | normal | cfg(target_os = "windows") | 1 | floom-platform-desktop |
| `android_logger` | ^0.14 | normal | cfg(target_os = "android") | 1 | floom-platform-android |
| `bitflags` | ^2.9 | normal | * | 4 | floom-accessibility, floom-platform, floom-runtime-core, floom-style |
| `criterion` | ^0.8.1 | dev | * | 11 | floom-accessibility, floom-animation, floom-layout, floom-native, floom-renderer-software, floom-renderer-vello, floom-runtime-core, floom-signal, floom-text, floom-virtual, flo… |
| `cursor-icon` | ^1.2.0 | normal | * | 1 | floom-platform-desktop |
| `dpi` | ^0.1.2 | normal | * | 1 | floom-ui-events-winit |
| `floem-winit` | * | normal | *, cfg(target_os = "android") | 4 | floom-android-example, floom-platform-android, floom-platform-desktop, floom-ui-events-winit |
| `fontique` | ^0.7.0 | normal | cfg(target_env = "ohos") | 1 | floom-text |
| `getrandom` | ^0.3 | normal | * | 1 | floom-devtools |
| `image` | ^0.25 | dev, normal | * | 3 | floom-app, floom-snapshot, floom-window |
| `jni` | ^0.22 | normal | cfg(target_os = "android") | 1 | floom-platform-android |
| `js-sys` | ^0.3 | normal | cfg(target_arch = "wasm32") | 1 | floom-platform-web |
| `libc` | ^0.2 | dev, normal | cfg(unix) | 3 | floom-app, floom-platform-tui, floom-window |
| `log` | ^0.4 | normal | * | 1 | floom-platform-android |
| `metal` | ^0.32 | normal | cfg(target_os = "macos") | 1 | floom-renderer-vello |
| `ndk` | ^0.9 | normal | cfg(target_os = "android") | 1 | floom-platform-android |
| `objc2` | ^0.6 | normal | cfg(target_os = "ios"), cfg(target_os = "macos") | 2 | floom-platform-desktop, floom-platform-ios |
| `objc2-app-kit` | ^0.3 | normal | cfg(target_os = "macos") | 1 | floom-platform-desktop |
| `objc2-core-foundation` | ^0.3.2 | normal | cfg(target_os = "ios") | 1 | floom-platform-ios |
| `objc2-foundation` | ^0.3 | normal | cfg(target_os = "macos") | 1 | floom-platform-desktop |
| `parking_lot` | ^0.12 | normal | * | 1 | floom-signal |
| `parley` | ^0.7.0 | normal | * | 1 | floom-text |
| `peniko` | ^0.6.0 | normal | * | 2 | floom-renderer-software, floom-text |
| `pollster` | ^0.4.0 | normal | * | 1 | floom-renderer-vello |
| `raw-window-handle` | ^0.6.0 | normal | * | 2 | floom-platform, floom-renderer |
| `rustc-hash` | ^2.1 | normal | * | 1 | floom-text |
| `serde` | ^1.0 | normal | * | 4 | floom-accuracy, floom-dsl, floom-gallery, floom-inspector |
| `serde_json` | ^1.0 | normal | * | 7 | floom-accuracy, floom-devtools, floom-dsl, floom-gallery, floom-inspector, floom-mcp, floom-platform-harmony |
| `smallvec` | ^1.10.0, ^1.15 | normal | * | 5 | floom-animation, floom-app, floom-runtime-core, floom-scene, floom-signal |
| `swash` | ^0.2 | normal | * | 2 | floom-renderer-software, floom-text |
| `swc_common` | =24.0.0 | normal | * | 1 | floom-tsx |
| `swc_ecma_ast` | =27.0.0 | normal | * | 1 | floom-tsx |
| `swc_ecma_parser` | =43.0.0 | normal | * | 1 | floom-tsx |
| `taffy` | ^0.9.2 | normal | * | 1 | floom-layout |
| `ui-events` | ^0.3 | normal | * | 1 | floom-ui-events-winit |
| `vello` | ^0.7.0 | normal | * | 1 | floom-renderer-vello |
| `wasm-bindgen` | ^0.2 | normal | cfg(target_arch = "wasm32") | 2 | floom-platform-web, floom-renderer-web |
| `web-sys` | ^0.3 | normal | cfg(target_arch = "wasm32") | 2 | floom-platform-web, floom-renderer-web |
| `web-time` | ^1.1 | normal | cfg(target_arch = "wasm32") | 1 | floom-ui-events-winit |
| `windows-sys` | ^0.61 | normal | cfg(target_os = "windows") | 1 | floom-platform-desktop |

> 主要技术栈分组：窗口/事件（`floem-winit` fork、`dpi`、`ui-events`、`raw-window-handle`、平台 `objc2*`/`windows-sys`/`ndk`/`jni`/`wasm-bindgen`）；图形文本（`vello`、`peniko`、`parley`、`swash`、`fontique`、`metal`）；布局/响应式（`taffy`、`smallvec`、`rustc-hash`、`parking_lot`）；数据（`serde`、`serde_json`、`bitflags`）；开发/测试（`criterion`、`image`、`libc`）；TSX 前端（`swc_*` 三个精确锁定版本）。

## 3. 平台 target 依赖与隐藏耦合

下表按 metadata 的 target 限定列出直接依赖；这是**静态声明层**，不含传递依赖在不同平台下的额外拉入（那些只能通过逐 target `cargo tree`/build 证据验证，本轮未执行）。

| target 条件 | 直接依赖 |
|---|---|
| `cfg(target_arch = "wasm32")` | `js-sys`, `wasm-bindgen`, `web-sys`, `web-time` |
| `cfg(target_env = "ohos")` | `fontique` |
| `cfg(target_os = "android")` | `android_logger`, `floem-winit`, `jni`, `ndk` |
| `cfg(target_os = "ios")` | `objc2`, `objc2-core-foundation` |
| `cfg(target_os = "macos")` | `accesskit_macos`, `metal`, `objc2`, `objc2-app-kit`, `objc2-foundation` |
| `cfg(target_os = "windows")` | `accesskit_windows`, `windows-sys` |
| `cfg(unix)` | `libc` |

观察：
- **桌面/移动平台栈分离**：`objc2*`/`objc2-app-kit` 仅 Apple（`objc2-core-location` 出现在 satellite 插件依赖）；`windows-sys` 仅 Windows；`jni`/`ndk`/`android_logger` 仅 Android；`wasm-bindgen`/`js-sys`/`web-sys`/`web-time` 仅 wasm32；`fontique` 仅 `target_env=ohos`；`libc` 覆盖 unix。这些 target 条件编译方向总体清晰，但意味着 Linux/Windows/macOS 的 CI host test 不能替代跨 target 编译/运行验证。
- **winit fork 跨平台耦合**：`floem-winit` 依赖既有通用 target，也有 `cfg(target_os = "android")`；`crates/vendor/floem-winit` 同时包含 appkit/uikit/android/win32/wayland/x11/orbital/web 11 个 path package，任何平台改动都可能碰到共享上游 fork，且 vendor 不在 `deny.toml` 根图范围。
- **Web 依赖面**：`floom-platform-web` 的直接 wasm 依赖仅 `js-sys`/`wasm-bindgen`/`web-sys`/`web-time`；`floom-renderer-web` 目前是 canvas blit（见 implementation-evidence AC-3），不能从依赖存在误判 DOM/CSS 主路径已实现。
- **OHOS**：`fontique` 是唯一显式 OHOS target 的外部依赖之一，平台适配还依赖 `floom-platform-harmony` 的 N-API/ArkUI 构建链；设备验证不在本机 CI。
- **Satellite 额外依赖**（不在根 metadata）：plugins 外部直接依赖含 `cc`（22 个 build-dep）、`jni`（18 个插件）、`objc2`（17 个）、`objc2-app-kit`（3）、`objc2-foundation`（3）、`objc2-core-location`（1）、`security-framework`（1）、`windows-sys`（5）、`zbus`（1）、`mdns-sd`（1）、`dirs`（3）、`block2`/`dispatch2`（各 1）、wasm 家族（webview 的 web 侧 3 个）；floom-ui/editor 另有 `parley`/`peniko`、`lapce-xi-rope`/`memchr`/`strum`/`strum_macros`/`itertools` 等。根 deny/CI 不覆盖这些 satellite 图。

## 4. 重复依赖（target union，36 个名字）

| 包名 | 版本 | 实例数 | 备注 |
|---|---|---:|---|
| `bitflags` | 1.3.2, 2.11.0 | 2 | 1.x/2.x |
| `block2` | 0.5.1, 0.6.2 | 2 |  |
| `dpi` | 0.1.2 | 2 |  |
| `foldhash` | 0.1.5, 0.2.0 | 2 |  |
| `font-types` | 0.10.1, 0.11.0 | 2 |  |
| `hashbrown` | 0.14.5, 0.15.5, 0.16.1 | 3 | 0.14/0.15/0.16 三版本 |
| `itertools` | 0.13.0, 0.14.0 | 2 |  |
| `jni` | 0.21.1, 0.22.4 | 2 | 0.21/0.22 |
| `jni-sys` | 0.3.0, 0.4.1 | 2 |  |
| `objc2` | 0.5.3, 0.6.4 | 2 | 0.5/0.6 同时存在 |
| `objc2-app-kit` | 0.2.2, 0.3.2 | 2 | 0.2/0.3 |
| `objc2-foundation` | 0.2.2, 0.3.2 | 2 | 0.2/0.3 |
| `png` | 0.17.16, 0.18.1 | 2 |  |
| `read-fonts` | 0.35.0, 0.37.0 | 2 |  |
| `redox_syscall` | 0.5.18, 0.9.1 | 2 |  |
| `rustc-hash` | 1.1.0, 2.1.1 | 2 |  |
| `siphasher` | 0.3.11, 1.0.4 | 2 |  |
| `skrifa` | 0.37.0, 0.40.0 | 2 |  |
| `syn` | 2.0.117, 3.0.9 | 2 | 2.x 与 3.x 同时存在，proc-macro/derive 链路分叉 |
| `thiserror` | 1.0.69, 2.0.18 | 2 | 1.x/2.x 同时存在 |
| `thiserror-impl` | 1.0.69, 2.0.18 | 2 |  |
| `windows` | 0.58.0, 0.62.2 | 2 | 0.58/0.62 |
| `windows-core` | 0.58.0, 0.62.2 | 2 | 0.58/0.62 |
| `windows-implement` | 0.58.0, 0.60.2 | 2 |  |
| `windows-interface` | 0.58.0, 0.59.3 | 2 |  |
| `windows-result` | 0.2.0, 0.4.1 | 2 |  |
| `windows-strings` | 0.1.0, 0.5.1 | 2 |  |
| `windows-sys` | 0.45.0, 0.59.0, 0.61.2 | 3 | 三版本（0.45/0.59/0.61），Windows 生态常见但增大图与编译面 |
| `windows-targets` | 0.42.2, 0.52.6 | 2 |  |
| `windows_aarch64_gnullvm` | 0.42.2, 0.52.6 | 2 |  |
| `windows_aarch64_msvc` | 0.42.2, 0.52.6 | 2 |  |
| `windows_i686_gnu` | 0.42.2, 0.52.6 | 2 |  |
| `windows_i686_msvc` | 0.42.2, 0.52.6 | 2 |  |
| `windows_x86_64_gnu` | 0.42.2, 0.52.6 | 2 |  |
| `windows_x86_64_gnullvm` | 0.42.2, 0.52.6 | 2 |  |
| `windows_x86_64_msvc` | 0.42.2, 0.52.6 | 2 |  |

`deny.toml` 设置 `[bans] multiple-versions = "warn"`、`wildcards = "warn"`；因此这些重复不会让 gate 变红，只是警告。注意多数重复来自图形/窗口/平台依赖树（Windows/winit/objc2/font stack），不是第一方代码直接重复，但会增加编译时间、审计面与升级耦合。

## 5. Build / 打包 / 交叉编译耦合

| 位置 | 观察 | 影响 |
|---|---|---|
| 22 个 `crates/ecosystem/plugins/*/build.rs` | 全部使用 `cc` build-dependency 编译 native glue；`floom-plugin-webview` 还声明 C/ObjC/WebKitGTK/WebView2 等原生半部 | 每个插件不是纯 Rust；跨平台构建需要对应 SDK/编译器；根 workspace 默认不构建它们，但 CI `ci-plugins.yml`、`ecosystem-check`、`gate ecosystem` 才覆盖 |
| `crates/vendor/floem-winit` | 11 个 path package + `[patch]`；根、floom-ui、floom-editor 各自在 Cargo.toml 重复 pin `[patch."https://github.com/lapce/winit"]` 以共享同一 `floem-winit-core`/`dpi` | 三份 workspace 独立 resolution/patch；版本/补丁漂移风险；vendor 不在根 deny 的 graph scope |
| `crates/app/floom/Cargo.toml` | 默认依赖含 `floom-editor` 与 `floom-tsx`；`floom-tsx` 普通依赖 swc 三件套（精确 `=43/27/24`） | 默认 facade 的依赖图显著大于“platform/renderer 按需”目标；`feature_graph` 测试只验证 renderer/platform 后端边界，不检查 swc/editor，AC-9 隐性依赖证据缺失 |
| `Cross.toml` + CI `xarch-check` | cross 配置/三目标 checks；`wasm` job 另跑 wasm32 CI；`ci-platform` 有 xarch-check | 仍有平台真机/模拟器 jobs 与本地 gate 的差异；本地 `just gate` 只能部分替代 CI，且 `justfile` 注释称当前 origin/GitHub workflows 不可达 |
| `deny.toml` | 只声明根 Cargo.toml graph（examples 含）；vendor/ecosystem 说明为独立 workspace 不在内；4 条 advisory ignored；license allow-list；sources deny unknown | Satellite 依赖合规、vendor fork 许可证/advisory、跨 workspace 重复版本没有统一 gate；忽略 advisory 需在后续选型/PoC 复核 |
| CLI fixtures | 无 tracked fixture workspace；`crates/app/floom-cli/fixtures/` 被 `.gitignore:33` 忽略，测试运行时生成独立 `Cargo.toml`（本机残留 ignored 目录不计） | 不在根 workspace/CI 默认依赖图；生成 fixture 的依赖漂移不会被根 cargo-deny/metadata 自动暴露 |

## 6. 关键隐藏依赖/耦合结论（供 ledger 前置证据）

1. **AC-9 隐性依赖未满足证据**：`floom` facade 默认图的 `floom-tsx`（普通依赖 swc）+ `floom-editor` 是可见反例；`floom-tsx` 注释声称 build-time only，但依赖 kind 是 normal，实际会进入默认库依赖图（除非后续 feature/依赖调整；本轮只读审计未改）。
2. **插件信任/隔离与构建耦合**：22 个插件全部带 `cc` 原生构建；`floom-plugin-webview` 明确提供 native provider，但 Android/TUI/Web/OHOS 等 arm 存在拒绝/不支持；静态链接的插件不被 `floom-native`/plugin ABI 隔离，AC-4/5 的 IDL/隔离只能作为后续迁移/ADR，不可把现有静态链接当沙箱。
3. **平台依赖漂移**：目标并集重复（36 个包名，尤其 windows-sys/syn/objc2/thiserror/jni/hashbrown）与三份独立 workspace/patch 说明“单平台 green”不等于“跨平台无隐式耦合”；后续需要逐平台 `cargo tree`/build/PoC 证据。
4. **许可证/advisory**：`deny.toml` 4 条 ignored advisory 均为已记录例外，但 satellite/vendor 不在范围；不能据此宣称全仓供应链已审计。
5. **不存在 proc-macro 第一方 crate**：根 metadata 扫描未发现第一方 proc-macro crate（需注意外部 `syn` 重复仍是依赖树问题）；没有新增第三方 build 工具在根 workspace 之外（除 plugins `cc` 与 CLI fixture）。
