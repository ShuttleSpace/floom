# Floom 2.0 Phase 1 — Workspace 清单

> 基线：`HEAD = 7b848af1`（`docs: add phase 1 read-only source and dependency audit prompt`）；只读源码盘点，未运行 build/test。

> 方法：读取根 `Cargo.toml`、`cargo metadata --locked --offline`（已缓存输出 `/tmp/floom_metadata_full.json`，497 packages）、三份 satellite workspace 清单、文件系统枚举 `tests/`/`examples/`/`benches/`；统计不含 vendor 上游 package 作为第一方成员。

## 1. 总览

| 分类 | 数量 | 说明 |
|---|---:|---|
| 根 Cargo workspace members | 51 | 43 个 `crates/**` + 8 个 `examples/floom-*`；含 lib/bin/test/bench 等 target |
| Satellite workspace 成员 | 35 | plugins 22 + floom-ui 9 + floom-editor 4（各自独立 workspace/Cargo.lock） |
| 第一方 workspace packages 合计 | 86 | 不含 vendor fork 与 CLI fixture |
| 根 metadata packages（含外部） | 497 | 51 workspace + 425 registry + 21 path；446 非 workspace |
| vendor fork path packages | 11 | `crates/vendor/floem-winit` 上游 fork，经 `[patch]`/path 引入 |
| 顶层 Cargo workspace | 4 | 根 + plugins + floom-ui + floom-editor |
| CLI fixture workspaces | 0（已跟踪） | `crates/app/floom-cli/fixtures/**` 被 `.gitignore` 排除，由测试运行时生成；本机残留目录不是仓库成员，不计入（见 §4.2） |
| CI workflows | 4 | `ci-core.yml`、`ci-platform.yml`、`ci-plugins.yml`、`docs.yml` |
| `scripts/` 文件 | 34 | 见 §6；另有 `scripts/manual/` 设备/冒烟脚本 |

> 说明：`crates/vendor/` 是上游 fork（winit）；`crates/ecosystem/` 为独立 satellite workspace，根 `cargo test --workspace` 不会覆盖；`examples/floom-tsx-app`（无 Cargo.toml）与 `examples/floom-plugin-demo`（生成脚手架）被根 workspace exclude。

## 2. 根 workspace members（51）

| Package | 路径 | 分组 | 当前角色（Cargo description） | tests 文件数 | src `#[test]` 数 | benches | examples |
|---|---|---|---|---:|---:|---:|---:|
| `floom-app` | `crates/app/floom-app` | app | Headless app shell that hosts a Floom 2.0 widget tree | 44 | 9 | 0 | 0 |
| `floom-cli` | `crates/app/floom-cli` | app | Command line tools for Floom: scaffold a Flutter-style multi-platform project | 1 | 149 | 0 | 0 |
| `floom-mcp` | `crates/app/floom-mcp` | app | Model Context Protocol server for Floom: the agent protocol, in the shape a harness expects | 1 | 0 | 0 | 0 |
| `floom` | `crates/app/floom` | app | Floom 2.0 public facade: the beginner-facing prelude and feature bundles | 9 | 4 | 0 | 0 |
| `floom-accessibility` | `crates/core/floom-accessibility` | core | Semantics tree and accessibility adapter ABI for Floom 2.0 | 1 | 3 | 1 | 0 |
| `floom-core` | `crates/core/floom-core` | core | Core Widget/Element contracts for Floom 2.0 | 1 | 13 | 0 | 0 |
| `floom-layout` | `crates/core/floom-layout` | core | Backend-neutral layout API for Floom 2.0 (Taffy adapter) | 2 | 0 | 1 | 0 |
| `floom-persistence` | `crates/core/floom-persistence` | core | Key-value persistence and versioned restoration snapshots for Floom 2.0 | 0 | 6 | 0 | 0 |
| `floom-runtime-core` | `crates/core/floom-runtime-core` | core | Retained element runtime primitives for Floom 2.0 | 3 | 26 | 1 | 0 |
| `floom-scene` | `crates/core/floom-scene` | core | Retained scene graph for Floom 2.0 (renderer- and OS-independent) | 2 | 0 | 0 | 0 |
| `floom-signal` | `crates/core/floom-signal` | core | Fine-grained reactivity primitives: signals, effects, memos and derived state for Floom 2.0 | 6 | 42 | 1 | 0 |
| `floom-style` | `crates/core/floom-style` | core | Style properties and selectors for Floom 2.0 | 1 | 0 | 0 | 0 |
| `floom-types` | `crates/core/floom-types` | core | Platform-neutral value types and IDs for Floom 2.0 | 0 | 102 | 0 | 0 |
| `floom-devtools` | `crates/devtools/floom-devtools` | devtools | Headless inspector for Floom 2.0: element-tree navigation, style/layout inspection, source mapping, semantics viewer and the why-did-this-update report | 7 | 0 | 0 | 0 |
| `floom-gallery` | `crates/devtools/floom-gallery` | devtools | Reusable component preview host and golden-fixture registry for Floom | 1 | 0 | 0 | 0 |
| `floom-hot-reload` | `crates/devtools/floom-hot-reload` | devtools | Hot-reload of widget, style and IR changes for Floom 2.0 applications | 2 | 0 | 0 | 0 |
| `floom-inspector` | `crates/devtools/floom-inspector` | devtools | Versioned inspection protocol for Floom 2.0 devtools: tree/style/layout/scene/performance snapshots | 1 | 0 | 0 | 0 |
| `floom-snapshot` | `crates/devtools/floom-snapshot` | devtools | Deterministic scene / semantics / pixel snapshots for Floom 2.0 visual-regression tests | 5 | 18 | 0 | 0 |
| `floom-testkit` | `crates/devtools/floom-testkit` | devtools | Headless test harness that drives a Floom 2.0 app the way a window would | 2 | 0 | 0 | 0 |
| `floom-dsl` | `crates/frontend/floom-dsl` | frontend | Declarative UI DSL: parser, lowering to the UI IR, and builder codegen | 4 | 85 | 0 | 0 |
| `floom-tsx` | `crates/frontend/floom-tsx` | frontend | TSX front end for Floom: compile-time lowering of TSX into the UI IR | 14 | 13 | 0 | 0 |
| `floom-native-ffi` | `crates/native/floom-native-ffi` | native | The C ABI for native composition providers: a Swift, Java, C++ or ArkTS provider, driven by Rust | 2 | 0 | 0 | 0 |
| `floom-native` | `crates/native/floom-native` | native | Native composition for Floom 2.0: participant slot pool, provider ABI, lifecycle controller | 3 | 21 | 1 | 0 |
| `floom-platform-android` | `crates/platform/floom-platform-android` | platform | Android platform adapter for Floom 2.0 | 1 | 35 | 0 | 0 |
| `floom-platform-desktop` | `crates/platform/floom-platform-desktop` | platform | Desktop platform adapter for Floom 2.0 (Winit lifecycle mapping) | 3 | 40 | 0 | 0 |
| `floom-platform-embedded` | `crates/platform/floom-platform-embedded` | platform | Embedded (framebuffer) platform backend for Floom 2.0 | 1 | 0 | 0 | 0 |
| `floom-platform-harmony` | `crates/platform/floom-platform-harmony` | platform | HarmonyOS platform backend for Floom 2.0: a N-API cdylib whose surface is an ArkUI XComponent OHNativeWindow | 1 | 11 | 0 | 0 |
| `floom-platform-ios` | `crates/platform/floom-platform-ios` | platform | iOS platform backend for Floom 2.0: a staticlib linked into a UIKit app, presenting into a UIView/CAMetalLayer drawable | 1 | 16 | 0 | 0 |
| `floom-platform-tui` | `crates/platform/floom-platform-tui` | platform | Terminal (character-grid) platform backend for Floom 2.0 | 0 | 22 | 0 | 1 |
| `floom-platform-web` | `crates/platform/floom-platform-web` | platform | Web/WASM platform adapter for Floom 2.0 | 1 | 5 | 0 | 0 |
| `floom-platform` | `crates/platform/floom-platform` | platform | Platform ABI for Floom 2.0 (OS-neutral contracts) | 2 | 48 | 0 | 0 |
| `floom-ui-events-winit` | `crates/platform/floom-ui-events-winit` | platform | A library for bridging ui-events and winit | 0 | 1 | 0 | 0 |
| `floom-renderer-software` | `crates/render/floom-renderer-software` | render | Software/CPU Scene renderer adapter for Floom 2.0 | 10 | 27 | 1 | 0 |
| `floom-renderer-tui` | `crates/render/floom-renderer-tui` | render | Terminal (character-cell) Scene renderer and presenter for Floom 2.0 | 1 | 23 | 0 | 0 |
| `floom-renderer-vello` | `crates/render/floom-renderer-vello` | render | Vello Scene adapter for Floom 2.0 Renderer ABI (recording layer + WGPU presenter) | 2 | 50 | 1 | 0 |
| `floom-renderer-web` | `crates/render/floom-renderer-web` | render | Web/WASM canvas presenter for Floom 2.0 (CPU scene rasterizer + canvas blit) | 2 | 0 | 0 | 0 |
| `floom-renderer` | `crates/render/floom-renderer` | render | Renderer ABI for Floom 2.0 (backend-neutral) | 4 | 20 | 0 | 0 |
| `floom-accuracy` | `crates/system/floom-accuracy` | system | AI/design accuracy loop: a reference screen gallery, a render-and-compare evaluation harness, and an agent repair benchmark | 12 | 5 | 0 | 1 |
| `floom-animation` | `crates/system/floom-animation` | system | Animation scheduler for Floom 2.0 | 2 | 5 | 1 | 0 |
| `floom-text` | `crates/widgets/floom-text` | widgets | Renderer-neutral text layout and shaping for Floom 2.0 | 1 | 29 | 1 | 0 |
| `floom-virtual` | `crates/widgets/floom-virtual` | widgets | Retained virtual scrolling viewport for Floom 2.0 | 1 | 0 | 1 | 0 |
| `floom-widgets-data` | `crates/widgets/floom-widgets-data` | widgets | Tier-2 advanced data widgets for Floom 2.0 (virtualized grids, trees, charts, media) | 5 | 18 | 1 | 0 |
| `floom-widgets` | `crates/widgets/floom-widgets` | widgets | Tier-0 primitive widgets for Floom 2.0 (renderer- and OS-free) | 10 | 68 | 0 | 0 |
| `floom-android-example` | `examples/floom-android` | floom-android |  | 0 | 0 | 0 | 0 |
| `floom-macos` | `examples/floom-macos` | floom-macos | Floom 2.0 macOS gate probe: real window, text field, system clipboard, feature-gated | 0 | 0 | 0 | 0 |
| `floom-native-plugin` | `examples/floom-native-plugin` | floom-native-plugin | Native plugin golden example: capability negotiation, slot lifecycle and pooling | 0 | 0 | 0 | 0 |
| `floom-ohos` | `examples/floom-ohos` | floom-ohos |  | 0 | 0 | 0 | 0 |
| `floom-probe` | `examples/floom-probe` | floom-probe | Device-verification probe: in one window, every control the on-screen cases need | 0 | 0 | 0 | 0 |
| `floom-showcase` | `examples/floom-showcase` | floom-showcase | One application over the engine, signals, the ported kits, and the editor | 0 | 53 | 0 | 0 |
| `floom-window-software` | `examples/floom-window-software` | floom-window-software | Floom 2.0 in a real window with the software renderer — no GPU needed | 0 | 0 | 0 | 0 |
| `floom-window` | `examples/floom-window` | floom-window | Floom 2.0 counter in a real OS window (winit + vello GPU), feature-gated | 0 | 0 | 0 | 0 |

> `tests` 文件数来自包内 `tests/**/*.rs`（包含 helper/fixture；完整路径见 §4）。`src #[test]` 计数为文本匹配近似值，仅作盘点线索，不等同测试通过证据。

## 3. Satellite workspace members（合计 35：非 plugin 13 + plugin 22）

| Package | 路径 | 所属 workspace | 当前角色 | tests 文件数 | src `#[test]` 数 | build.rs |
|---|---|---|---|---:|---:|---|
| `editor` | `crates/ecosystem/floom-editor/examples/editor` | floom-editor |  | 0 | 0 | — |
| `ide` | `crates/ecosystem/floom-editor/examples/ide` | floom-editor | A miniature IDE around the ported floom-editor widget | 0 | 3 | — |
| `syntax-editor` | `crates/ecosystem/floom-editor/examples/syntax-editor` | floom-editor |  | 0 | 0 | — |
| `floom-editor` | `crates/ecosystem/floom-editor/floom-editor` | floom-editor | Floom text and code editor views | 4 | 77 | — |
| `floom-core-theme` | `crates/ecosystem/floom-ui/crates/floom-core-theme` | floom-ui |  | 2 | 0 | — |
| `floom-cupertino` | `crates/ecosystem/floom-ui/crates/floom-cupertino` | floom-ui | Cupertino (iOS) design system tokens and touch-first control variants for Floom 2.0 | 107 | 18 | — |
| `floom-design` | `crates/ecosystem/floom-ui/crates/floom-design` | floom-ui | Shared design-system spine: control variants, state mapping, colour math and gallery fixtures | 0 | 16 | — |
| `floom-fluent` | `crates/ecosystem/floom-ui/crates/floom-fluent` | floom-ui | Fluent desktop design system tokens and pointer-first control variants for Floom 2.0 | 106 | 18 | — |
| `floom-material` | `crates/ecosystem/floom-ui/crates/floom-material` | floom-ui | Material 3 design system tokens and control variants for Floom 2.0 | 100 | 24 | — |
| `floom_testing` | `crates/ecosystem/floom-ui/crates/floom-testing` | floom-ui |  | 0 | 0 | — |
| `floom-theme` | `crates/ecosystem/floom-ui/crates/floom-theme` | floom-ui | Theme tokens for Floom 2.0 | 1 | 0 | — |
| `floom-ui-composites` | `crates/ecosystem/floom-ui/crates/floom-ui-composites` | floom-ui |  | 34 | 71 | — |
| `floom-widget-runtime` | `crates/ecosystem/floom-ui/crates/floom-widget-runtime` | floom-ui |  | 0 | 0 | — |

> 上表 13 个非 plugin 成员（editor 4 + UI 9）。另有 22 个 plugin crate 全部带 `build.rs` 且使用 `cc` build-dependency（见 `dependency-audit.md`）；每个 plugin 是独立 crate、opt-in 依赖，不走根 workspace 默认构建。

### 3.1 Plugin workspace members（22）

| Package | 路径 | 当前角色 | tests 文件数 | src `#[test]` 数 |
|---|---|---|---:|---:|
| `floom-plugin-background-work` | `crates/ecosystem/plugins/floom-plugin-background-work` | 定时后台唤醒 | 0 | 2 |
| `floom-plugin-battery` | `crates/ecosystem/plugins/floom-plugin-battery` | 电池信息 | 0 | 4 |
| `floom-plugin-camera` | `crates/ecosystem/plugins/floom-plugin-camera` | 原生相机视图（逐平台实现） | 0 | 0 |
| `floom-plugin-connectivity` | `crates/ecosystem/plugins/floom-plugin-connectivity` | 网络连接状态 | 0 | 1 |
| `floom-plugin-device-info` | `crates/ecosystem/plugins/floom-plugin-device-info` | 设备身份/环境事实 | 0 | 2 |
| `floom-plugin-file-dialog` | `crates/ecosystem/plugins/floom-plugin-file-dialog` | 打开/保存路径/选目录对话框 | 0 | 4 |
| `floom-plugin-local-auth` | `crates/ecosystem/plugins/floom-plugin-local-auth` | 生物识别/设备所有者认证 | 0 | 2 |
| `floom-plugin-location` | `crates/ecosystem/plugins/floom-plugin-location` | 定位 | 0 | 2 |
| `floom-plugin-mdns` | `crates/ecosystem/plugins/floom-plugin-mdns` | mDNS/DNS-SD 服务发现 | 0 | 2 |
| `floom-plugin-network-info` | `crates/ecosystem/plugins/floom-plugin-network-info` | 当前 Wi-Fi 名称与地址 | 0 | 3 |
| `floom-plugin-notifications` | `crates/ecosystem/plugins/floom-plugin-notifications` | 通知授权 | 0 | 3 |
| `floom-plugin-open-url` | `crates/ecosystem/plugins/floom-plugin-open-url` | 交给 OS 打开 URL | 0 | 2 |
| `floom-plugin-package-info` | `crates/ecosystem/plugins/floom-plugin-package-info` | 应用自身身份 | 0 | 2 |
| `floom-plugin-paths` | `crates/ecosystem/plugins/floom-plugin-paths` | 可写目录 | 0 | 3 |
| `floom-plugin-prefs` | `crates/ecosystem/plugins/floom-plugin-prefs` | OS 偏好键值存储 | 0 | 6 |
| `floom-plugin-secure-storage` | `crates/ecosystem/plugins/floom-plugin-secure-storage` | OS 保护存储中的秘密 | 0 | 11 |
| `floom-plugin-sensors` | `crates/ecosystem/plugins/floom-plugin-sensors` | 运动/环境传感器 | 0 | 2 |
| `floom-plugin-share` | `crates/ecosystem/plugins/floom-plugin-share` | 平台分享面板 | 0 | 3 |
| `floom-plugin-tray` | `crates/ecosystem/plugins/floom-plugin-tray` | 托盘图标/菜单 | 0 | 7 |
| `floom-plugin-vibration` | `crates/ecosystem/plugins/floom-plugin-vibration` | 触感/振动 | 0 | 1 |
| `floom-plugin-wakelock` | `crates/ecosystem/plugins/floom-plugin-wakelock` | 前台保持屏幕常亮 | 0 | 3 |
| `floom-plugin-webview` | `crates/ecosystem/plugins/floom-plugin-webview` | 原生 WebView 视图（Objective-C 等） | 1 | 0 |


## 4. Examples 与 fixture workspaces

### 4.1 根 workspace 内 examples（8 个 package）

| Package | 路径 | 角色 | tests 文件数 |
|---|---|---|---:|
| `floom-android-example` | `examples/floom-android` |  | 0 |
| `floom-macos` | `examples/floom-macos` | Floom 2.0 macOS gate probe: real window, text field, system clipboard, feature-gated | 0 |
| `floom-native-plugin` | `examples/floom-native-plugin` | Native plugin golden example: capability negotiation, slot lifecycle and pooling | 0 |
| `floom-ohos` | `examples/floom-ohos` |  | 0 |
| `floom-probe` | `examples/floom-probe` | Device-verification probe: in one window, every control the on-screen cases need | 0 |
| `floom-showcase` | `examples/floom-showcase` | One application over the engine, signals, the ported kits, and the editor | 0 |
| `floom-window` | `examples/floom-window` | Floom 2.0 counter in a real OS window (winit + vello GPU), feature-gated | 0 |
| `floom-window-software` | `examples/floom-window-software` | Floom 2.0 in a real window with the software renderer — no GPU needed | 0 |

另有非 workspace example 目录：`examples/floom-tsx-app`（无 Cargo.toml，`floom run app.tsx` 生成）与 `examples/floom-plugin-demo`（已生成脚手架，自带 `[workspace]`，被根 exclude）。

### 4.2 CLI fixture workspaces（已跟踪 0）

`crates/app/floom-cli/fixtures/` 被根 `.gitignore:33` 忽略，测试运行时按用例生成，不属于仓库 workspace。此前盘点的“15 个”来自测试用例/历史目录口径；实际本机残留 19 个 `floom-cli-test-*` 目录、31 个 `Cargo.toml`（含嵌套 `example/`），均未跟踪、不应计入 86 个第一方 package。同理 `crates/frontend/floom-dsl/tests/fixtures/` 也是 ignored 生成目录（`.gitignore:34`），不纳入测试文件清单。


## 5. 测试目标完整清单（按 package 分组，路径相对 package）

> 这是文件级清单，覆盖根 workspace 51 + satellite 35 的 `tests/**/*.rs`；不含 `src` 内联单元测试函数逐条清单（数量见上表）。未执行它们；仅证明结构存在。

- **`floom-app`** (44): `tests/allocation.rs`, `tests/canvas_repaint.rs`, `tests/composite_measure.rs`, `tests/counter.rs`, `tests/cursor.rs`, `tests/devtools_demo.rs`, `tests/drive.rs`, `tests/drive_server.rs`, `tests/event_animation.rs`, `tests/fallback_text_input.rs`, `tests/filters.rs`, `tests/focus_ring.rs`, `tests/frame_callbacks.rs`, `tests/hosted_tree.rs`, `tests/idle.rs`, `tests/image_decode.rs`, `tests/images.rs`, `tests/insets.rs`, `tests/interaction.rs`, `tests/latency.rs`, `tests/memory.rs`, `tests/min_size.rs`, `tests/motion_host.rs`, `tests/native.rs`, `tests/overlay.rs`, `tests/reactive_rebuild.rs`, `tests/reconcile.rs`, `tests/remount.rs`, `tests/rounded_rect.rs`, `tests/runner.rs`, `tests/scale_ink.rs`, `tests/scene_stream_order.rs`, `tests/scroll.rs`, `tests/semantics.rs`, `tests/shader_box.rs`, `tests/software_e2e.rs`, `tests/style.rs`, `tests/surface_padding.rs`, `tests/text_pipeline.rs`, `tests/text_remeasure.rs`, `tests/text_weight.rs`, `tests/transforms.rs`, `tests/tui_backend.rs`, `tests/tui_platform.rs`

- **`floom-cli`** (1): `tests/artifacts.rs`

- **`floom-mcp`** (1): `tests/protocol.rs`

- **`floom`** (9): `tests/desktop_software.rs`, `tests/devtools_integration.rs`, `tests/docs_parity.rs`, `tests/embedded.rs`, `tests/feature_graph.rs`, `tests/host_api.rs`, `tests/plugin_seam.rs`, `tests/prelude_surface.rs`, `tests/short_aliases.rs`

- **`floom-accessibility`** (1): `tests/semantics.rs`

- **`floom-core`** (1): `tests/contracts.rs`

- **`floom-layout`** (2): `tests/aspect_ratio.rs`, `tests/layout_contract.rs`

- **`floom-runtime-core`** (3): `tests/event_routing.rs`, `tests/runtime.rs`, `tests/scheduler_order.rs`

- **`floom-scene`** (2): `tests/resources.rs`, `tests/scene.rs`

- **`floom-signal`** (6): `tests/borrow_panic.rs`, `tests/effect.rs`, `tests/memo.rs`, `tests/read_ref.rs`, `tests/sync_signal.rs`, `tests/ui_thread_assert.rs`

- **`floom-style`** (1): `tests/style_resolve.rs`

- **`floom-devtools`** (7): `tests/inspector.rs`, `tests/panel.rs`, `tests/pick.rs`, `tests/profiler.rs`, `tests/readouts.rs`, `tests/standalone.rs`, `tests/tree.rs`

- **`floom-gallery`** (1): `tests/gallery.rs`

- **`floom-hot-reload`** (2): `tests/hot_reload.rs`, `tests/watch.rs`

- **`floom-inspector`** (1): `tests/protocol.rs`

- **`floom-snapshot`** (5): `tests/golden.rs`, `tests/golden_frames.rs`, `tests/pixel_golden.rs`, `tests/tolerance.rs`, `tests/widgets.rs`

- **`floom-testkit`** (2): `tests/clock.rs`, `tests/testkit.rs`

- **`floom-dsl`** (4): `tests/codegen_compile_fixtures.rs`, `tests/compile_fixture.rs`, `tests/ui_ir_fixtures.rs`, `tests/ui_ir_importer.rs`

- **`floom-tsx`** (14): `tests/class_golden.rs`, `tests/component_module.rs`, `tests/create_template.rs`, `tests/decl_parity.rs`, `tests/decl_test.rs`, `tests/dts_sync.rs`, `tests/error_location.rs`, `tests/golden.rs`, `tests/inline_handler.rs`, `tests/module_api.rs`, `tests/progress_kinds.rs`, `tests/reactive_emit.rs`, `tests/satellite_coverage.rs`, `tests/signal_golden.rs`

- **`floom-native-ffi`** (2): `tests/c_layout.rs`, `tests/c_vtable.rs`

- **`floom-native`** (3): `tests/contract.rs`, `tests/negotiation.rs`, `tests/pool.rs`

- **`floom-platform-android`** (1): `tests/native_sdk.rs`

- **`floom-platform-desktop`** (3): `tests/accessibility.rs`, `tests/lifecycle.rs`, `tests/winit_capabilities.rs`

- **`floom-platform-embedded`** (1): `tests/embedded.rs`

- **`floom-platform-harmony`** (1): `tests/native_sdk.rs`

- **`floom-platform-ios`** (1): `tests/native_sdk.rs`

- **`floom-platform-web`** (1): `tests/native_sdk.rs`

- **`floom-platform`** (2): `tests/contracts.rs`, `tests/window_control.rs`

- **`floom-renderer-software`** (10): `tests/allocations.rs`, `tests/brush.rs`, `tests/emoji_pixels.rs`, `tests/filters.rs`, `tests/paths.rs`, `tests/shadow_spread.rs`, `tests/skia_recording.rs`, `tests/text_clip.rs`, `tests/text_pixels.rs`, `tests/transforms.rs`

- **`floom-renderer-tui`** (1): `tests/tui_pixels.rs`

- **`floom-renderer-vello`** (2): `tests/gpu_pixels.rs`, `tests/gpu_time.rs`

- **`floom-renderer-web`** (2): `tests/web_pixels.rs`, `tests/web_presenter.rs`

- **`floom-renderer`** (4): `tests/capabilities.rs`, `tests/contract.rs`, `tests/degradation.rs`, `tests/render_handoff.rs`

- **`floom-accuracy`** (12): `tests/agent_agent_loop.rs`, `tests/agent_artifacts.rs`, `tests/agent_bridge.rs`, `tests/agent_ids.rs`, `tests/agent_keys.rs`, `tests/agent_loopback.rs`, `tests/agent_protocol.rs`, `tests/agent_schema.rs`, `tests/benchmark.rs`, `tests/evaluation.rs`, `tests/gallery.rs`, `tests/headless.rs`

- **`floom-animation`** (2): `tests/motion.rs`, `tests/scheduler.rs`

- **`floom-text`** (1): `tests/shaping.rs`

- **`floom-virtual`** (1): `tests/virtual.rs`

- **`floom-widgets-data`** (5): `tests/chart.rs`, `tests/data_grid.rs`, `tests/media.rs`, `tests/model.rs`, `tests/tree.rs`

- **`floom-widgets`** (10): `tests/carry_state.rs`, `tests/circular_progress.rs`, `tests/controls.rs`, `tests/primitives.rs`, `tests/progress_linear.rs`, `tests/ripple.rs`, `tests/scroll.rs`, `tests/surface.rs`, `tests/text_input.rs`, `tests/vector_icon.rs`

- **`floom-core-theme`** (2): `tests/design_system_themes.rs`, `tests/new_component_contracts.rs`

- **`floom-cupertino`** (107): `tests/cupertino_alert.rs`, `tests/cupertino_app.rs`, `tests/cupertino_app_bar.rs`, `tests/cupertino_autocomplete.rs`, `tests/cupertino_avatar.rs`, `tests/cupertino_badge.rs`, `tests/cupertino_banner.rs`, `tests/cupertino_bottom_navigation.rs`, `tests/cupertino_breadcrumbs.rs`, `tests/cupertino_button.rs`, `tests/cupertino_button_api.rs`, `tests/cupertino_button_group.rs`, `tests/cupertino_calendar.rs`, `tests/cupertino_card.rs`, `tests/cupertino_card_api.rs`, `tests/cupertino_carousel.rs`, `tests/cupertino_checkbox.rs`, `tests/cupertino_checkbox_btn.rs`, `tests/cupertino_chip.rs`, `tests/cupertino_chip_group.rs`, `tests/cupertino_code.rs`, `tests/cupertino_color_picker.rs`, `tests/cupertino_combobox.rs`, `tests/cupertino_confirm_edit.rs`, `tests/cupertino_container.rs`, `tests/cupertino_counter.rs`, `tests/cupertino_data_iterator.rs`, `tests/cupertino_datatable.rs`, `tests/cupertino_date_adapter_provider.rs`, `tests/cupertino_date_picker.rs`, `tests/cupertino_defaults_provider.rs`, `tests/cupertino_dialog.rs`, `tests/cupertino_dialog_api.rs`, `tests/cupertino_display_provider.rs`, `tests/cupertino_divider.rs`, `tests/cupertino_divider_api.rs`, `tests/cupertino_empty_state.rs`, `tests/cupertino_expand_transition.rs`, `tests/cupertino_expansion_panels.rs`, `tests/cupertino_fade_transition.rs`, `tests/cupertino_file_input.rs`, `tests/cupertino_floating_action_button.rs`, `tests/cupertino_footer.rs`, `tests/cupertino_form.rs`, `tests/cupertino_grid.rs`, `tests/cupertino_hover.rs`, `tests/cupertino_icon.rs`, `tests/cupertino_icon_api.rs`, `tests/cupertino_icon_button.rs`, `tests/cupertino_icons_provider.rs`, `tests/cupertino_image.rs`, `tests/cupertino_infinite_scroller.rs`, `tests/cupertino_item_group.rs`, `tests/cupertino_kbd.rs`, `tests/cupertino_list.rs`, `tests/cupertino_list_group.rs`, `tests/cupertino_list_item.rs`, `tests/cupertino_list_subheader.rs`, `tests/cupertino_locale_provider.rs`, `tests/cupertino_main.rs`, `tests/cupertino_menu.rs`, `tests/cupertino_menu_api.rs`, `tests/cupertino_navigation_drawer.rs`, `tests/cupertino_number_input.rs`, `tests/cupertino_otp_input.rs`, `tests/cupertino_overlay.rs`, `tests/cupertino_pagination.rs`, `tests/cupertino_parallax.rs`, `tests/cupertino_progress_circular.rs`, `tests/cupertino_progress_linear.rs`, `tests/cupertino_pull_to_refresh.rs`, `tests/cupertino_radio.rs`, `tests/cupertino_radio_group.rs`, `tests/cupertino_range_slider.rs`, `tests/cupertino_rating.rs`, `tests/cupertino_responsive.rs`, `tests/cupertino_scale_transition.rs`, `tests/cupertino_select.rs`, `tests/cupertino_sheet.rs`, `tests/cupertino_skeleton_loader.rs`, `tests/cupertino_slide_group.rs`, `tests/cupertino_slide_transition.rs`, `tests/cupertino_slider.rs`, `tests/cupertino_snackbar.rs`, `tests/cupertino_spacer.rs`, `tests/cupertino_sparkline.rs`, `tests/cupertino_speed_dial.rs`, `tests/cupertino_stepper.rs`, `tests/cupertino_switch.rs`, `tests/cupertino_system_bar.rs`, `tests/cupertino_table.rs`, `tests/cupertino_tabs.rs`, `tests/cupertino_text.rs`, `tests/cupertino_text_api.rs`, `tests/cupertino_text_field.rs`, `tests/cupertino_text_field_api.rs`, `tests/cupertino_textarea.rs`, `tests/cupertino_theme_provider.rs`, `tests/cupertino_time_picker.rs`, `tests/cupertino_timeline.rs`, `tests/cupertino_toolbar.rs`, `tests/cupertino_tooltip.rs`, `tests/cupertino_treeview.rs`, `tests/cupertino_validation_messages.rs`, `tests/cupertino_virtual_scroller.rs`, `tests/cupertino_window.rs`, `tests/gallery.rs`

- **`floom-editor`** (4): `tests/editing.rs`, `tests/ime.rs`, `tests/paint.rs`, `tests/public_api.rs`

- **`floom-fluent`** (106): `tests/fluent_alert.rs`, `tests/fluent_app.rs`, `tests/fluent_app_bar.rs`, `tests/fluent_autocomplete.rs`, `tests/fluent_avatar.rs`, `tests/fluent_badge.rs`, `tests/fluent_banner.rs`, `tests/fluent_bottom_navigation.rs`, `tests/fluent_breadcrumbs.rs`, `tests/fluent_button.rs`, `tests/fluent_button_api.rs`, `tests/fluent_button_group.rs`, `tests/fluent_calendar.rs`, `tests/fluent_card.rs`, `tests/fluent_card_api.rs`, `tests/fluent_carousel.rs`, `tests/fluent_checkbox.rs`, `tests/fluent_checkbox_btn.rs`, `tests/fluent_chip.rs`, `tests/fluent_chip_group.rs`, `tests/fluent_code.rs`, `tests/fluent_color_picker.rs`, `tests/fluent_combobox.rs`, `tests/fluent_confirm_edit.rs`, `tests/fluent_container.rs`, `tests/fluent_counter.rs`, `tests/fluent_data_iterator.rs`, `tests/fluent_datatable.rs`, `tests/fluent_date_adapter_provider.rs`, `tests/fluent_date_picker.rs`, `tests/fluent_defaults_provider.rs`, `tests/fluent_dialog.rs`, `tests/fluent_dialog_api.rs`, `tests/fluent_display_provider.rs`, `tests/fluent_divider.rs`, `tests/fluent_divider_api.rs`, `tests/fluent_empty_state.rs`, `tests/fluent_expand_transition.rs`, `tests/fluent_expansion_panels.rs`, `tests/fluent_fade_transition.rs`, `tests/fluent_file_input.rs`, `tests/fluent_floating_action_button.rs`, `tests/fluent_footer.rs`, `tests/fluent_form.rs`, `tests/fluent_grid.rs`, `tests/fluent_hover.rs`, `tests/fluent_icon.rs`, `tests/fluent_icon_api.rs`, `tests/fluent_icon_button.rs`, `tests/fluent_icons_provider.rs`, `tests/fluent_image.rs`, `tests/fluent_infinite_scroller.rs`, `tests/fluent_item_group.rs`, `tests/fluent_kbd.rs`, `tests/fluent_list.rs`, `tests/fluent_list_group.rs`, `tests/fluent_list_item.rs`, `tests/fluent_list_subheader.rs`, `tests/fluent_locale_provider.rs`, `tests/fluent_main.rs`, `tests/fluent_menu.rs`, `tests/fluent_menu_api.rs`, `tests/fluent_navigation_drawer.rs`, `tests/fluent_number_input.rs`, `tests/fluent_otp_input.rs`, `tests/fluent_overlay.rs`, `tests/fluent_pagination.rs`, `tests/fluent_parallax.rs`, `tests/fluent_progress_circular.rs`, `tests/fluent_pull_to_refresh.rs`, `tests/fluent_radio.rs`, `tests/fluent_radio_group.rs`, `tests/fluent_range_slider.rs`, `tests/fluent_rating.rs`, `tests/fluent_responsive.rs`, `tests/fluent_scale_transition.rs`, `tests/fluent_select.rs`, `tests/fluent_sheet.rs`, `tests/fluent_skeleton_loader.rs`, `tests/fluent_slide_group.rs`, `tests/fluent_slide_transition.rs`, `tests/fluent_slider.rs`, `tests/fluent_snackbar.rs`, `tests/fluent_spacer.rs`, `tests/fluent_sparkline.rs`, `tests/fluent_speed_dial.rs`, `tests/fluent_stepper.rs`, `tests/fluent_switch.rs`, `tests/fluent_system_bar.rs`, `tests/fluent_table.rs`, `tests/fluent_tabs.rs`, `tests/fluent_text.rs`, `tests/fluent_text_api.rs`, `tests/fluent_text_field.rs`, `tests/fluent_text_field_api.rs`, `tests/fluent_textarea.rs`, `tests/fluent_theme_provider.rs`, `tests/fluent_time_picker.rs`, `tests/fluent_timeline.rs`, `tests/fluent_toolbar.rs`, `tests/fluent_tooltip.rs`, `tests/fluent_treeview.rs`, `tests/fluent_validation_messages.rs`, `tests/fluent_virtual_scroller.rs`, `tests/fluent_window.rs`, `tests/gallery.rs`

- **`floom-material`** (100): `tests/gallery.rs`, `tests/md_alert.rs`, `tests/md_app.rs`, `tests/md_app_bar.rs`, `tests/md_autocomplete.rs`, `tests/md_avatar.rs`, `tests/md_badge.rs`, `tests/md_banner.rs`, `tests/md_bottom_navigation.rs`, `tests/md_breadcrumbs.rs`, `tests/md_button.rs`, `tests/md_button_group.rs`, `tests/md_calendar.rs`, `tests/md_card.rs`, `tests/md_carousel.rs`, `tests/md_checkbox.rs`, `tests/md_checkbox_btn.rs`, `tests/md_chip.rs`, `tests/md_chip_group.rs`, `tests/md_code.rs`, `tests/md_color_picker.rs`, `tests/md_combobox.rs`, `tests/md_confirm_edit.rs`, `tests/md_container.rs`, `tests/md_counter.rs`, `tests/md_data_iterator.rs`, `tests/md_datatable.rs`, `tests/md_date_adapter_provider.rs`, `tests/md_date_picker.rs`, `tests/md_defaults_provider.rs`, `tests/md_dialog.rs`, `tests/md_display_provider.rs`, `tests/md_divider.rs`, `tests/md_empty_state.rs`, `tests/md_expand_transition.rs`, `tests/md_expansion_panels.rs`, `tests/md_fade_transition.rs`, `tests/md_file_input.rs`, `tests/md_floating_action_button.rs`, `tests/md_footer.rs`, `tests/md_form.rs`, `tests/md_grid.rs`, `tests/md_hover.rs`, `tests/md_icon.rs`, `tests/md_icon_button.rs`, `tests/md_icons_provider.rs`, `tests/md_image.rs`, `tests/md_infinite_scroller.rs`, `tests/md_item_group.rs`, `tests/md_kbd.rs`, `tests/md_list.rs`, `tests/md_list_group.rs`, `tests/md_list_item.rs`, `tests/md_list_subheader.rs`, `tests/md_locale_provider.rs`, `tests/md_main.rs`, `tests/md_menu.rs`, `tests/md_navigation_drawer.rs`, `tests/md_number_input.rs`, `tests/md_otp_input.rs`, `tests/md_overlay.rs`, `tests/md_pagination.rs`, `tests/md_parallax.rs`, `tests/md_progress_circular.rs`, `tests/md_progress_linear.rs`, `tests/md_pull_to_refresh.rs`, `tests/md_radio.rs`, `tests/md_radio_group.rs`, `tests/md_range_slider.rs`, `tests/md_rating.rs`, `tests/md_responsive.rs`, `tests/md_scale_transition.rs`, `tests/md_select.rs`, `tests/md_sheet.rs`, `tests/md_skeleton_loader.rs`, `tests/md_slide_group.rs`, `tests/md_slide_transition.rs`, `tests/md_slider.rs`, `tests/md_snackbar.rs`, `tests/md_spacer.rs`, `tests/md_sparkline.rs`, `tests/md_speed_dial.rs`, `tests/md_stepper.rs`, `tests/md_switch.rs`, `tests/md_system_bar.rs`, `tests/md_table.rs`, `tests/md_tabs.rs`, `tests/md_text.rs`, `tests/md_text_field.rs`, `tests/md_textarea.rs`, `tests/md_theme_provider.rs`, `tests/md_time_picker.rs`, `tests/md_timeline.rs`, `tests/md_toolbar.rs`, `tests/md_tooltip.rs`, `tests/md_treeview.rs`, `tests/md_validation_messages.rs`, `tests/md_virtual_scroller.rs`, `tests/md_window.rs`, `tests/motion.rs`

- **`floom-theme`** (1): `tests/tokens.rs`

- **`floom-ui-composites`** (34): `tests/badge.rs`, `tests/checkbox.rs`, `tests/checkbox_host.rs`, `tests/checkbox_measure.rs`, `tests/chip.rs`, `tests/combobox.rs`, `tests/combobox_widget.rs`, `tests/counter.rs`, `tests/dialog_presence.rs`, `tests/forms.rs`, `tests/icon_button.rs`, `tests/list_item.rs`, `tests/menu.rs`, `tests/mountable.rs`, `tests/nav_host.rs`, `tests/overlay_host.rs`, `tests/popup_placement.rs`, `tests/radio.rs`, `tests/radio_measure.rs`, `tests/reconcile_surfaces.rs`, `tests/scroll_surfaces.rs`, `tests/select.rs`, `tests/select_interaction.rs`, `tests/select_style.rs`, `tests/select_widget.rs`, `tests/slider.rs`, `tests/slider_capture.rs`, `tests/slider_interaction.rs`, `tests/slider_measure.rs`, `tests/text_field.rs`, `tests/text_field_host.rs`, `tests/text_field_measure.rs`, `tests/tooltip.rs`, `tests/tree_view.rs`


## 6. Bench、examples、CI 与 scripts 清单

### 6.1 Root bench/example targets

- `floom-accessibility`: bench `tree` — `crates/core/floom-accessibility/benches/tree.rs`

- `floom-layout`: bench `incremental` — `crates/core/floom-layout/benches/incremental.rs`

- `floom-runtime-core`: bench `element_arena` — `crates/core/floom-runtime-core/benches/element_arena.rs`

- `floom-signal`: bench `selector` — `crates/core/floom-signal/benches/selector.rs`

- `floom-native`: bench `rows` — `crates/native/floom-native/benches/rows.rs`

- `floom-platform-tui`: example `hello` — `crates/platform/floom-platform-tui/examples/hello.rs`

- `floom-renderer-software`: bench `self_draw` — `crates/render/floom-renderer-software/benches/self_draw.rs`

- `floom-renderer-vello`: bench `scene_render` — `crates/render/floom-renderer-vello/benches/scene_render.rs`

- `floom-accuracy`: example `snapshot` — `crates/system/floom-accuracy/examples/snapshot.rs`

- `floom-animation`: bench `frame_rates` — `crates/system/floom-animation/benches/frame_rates.rs`

- `floom-text`: bench `shaping` — `crates/widgets/floom-text/benches/shaping.rs`

- `floom-virtual`: bench `scroll` — `crates/widgets/floom-virtual/benches/scroll.rs`

- `floom-widgets-data`: bench `virtual_rows` — `crates/widgets/floom-widgets-data/benches/virtual_rows.rs`

### 6.2 CI workflows 与 jobs

| Workflow | 触发 | Jobs |
|---|---|---|
| `.github/workflows/ci-core.yml` | push, pull_request | floom-2-0, build, bundles, wasm, gpu-pixels, architecture-deps, fmt, clippy, typos, cargo-deny, msrv, size-budgets |
| `.github/workflows/ci-platform.yml` | push, pull_request, schedule, workflow_dispatch | xarch-check, ios-simulator-smoke, macos-window-smoke, linux-window-smoke, windows-window-smoke, gpu-pixels-lavapipe |
| `.github/workflows/ci-plugins.yml` | push, pull_request | plugins, ecosystem-check |
| `.github/workflows/docs.yml` | push, workflow_dispatch | build, deploy (GitHub Pages) |

> 备注：`justfile` 注释写明当前 origin 为 Gitee、GitHub workflows 在该环境不可达；gate 可在本地运行，但本地 gate 与 CI 的对应关系由 `scripts/gate-ci-map.txt` / `check-gate-parity.sh` 维护。

### 6.3 `scripts/` 完整清单（34 files）

- `scripts/README.md` — 

- `scripts/android-manifest-merge.py` — 合并 Android manifest（构建辅助）

- `scripts/android-plugin-modules.py` — 生成 Android plugin Gradle modules

- `scripts/audit-workspace-graph.py` — 审计 workspace 依赖图并写报告（不在 gate）

- `scripts/build-apk.sh` — 构建 APK

- `scripts/build.sh` — 统一 example 构建入口

- `scripts/check-architecture-deps.sh` — 架构层级/依赖方向检查（gate）

- `scripts/check-component-contract.sh` — 组件契约检查（gate）

- `scripts/check-dependency-policy.py` — 依赖策略检查（gate）

- `scripts/check-design-tokens.sh` — 设计 token 检查（gate）

- `scripts/check-ecosystem-versions.sh` — ecosystem 版本一致性检查（gate）

- `scripts/check-gate-parity.sh` — gate 与 CI 映射一致性（gate）

- `scripts/check-gate-paths.sh` — 平台账本路径存在性检查（gate）

- `scripts/check-llms-links.sh` — llms 文档链接检查（gate）

- `scripts/check-module-paths.sh` — 模块路径约定检查（gate）

- `scripts/check-no-scratch-tracked.sh` — 禁止 scratch 文件被 git 跟踪（gate）

- `scripts/check-perf-budgets.sh` — 性能预算检查（本地 gate，CI 不跑）

- `scripts/check-platform-evidence.py` — 平台账本证据格式/状态检查（gate）

- `scripts/check-plugin-facades.py` — 插件 facade 检查（gate）

- `scripts/check-plugin-templates.sh` — 插件模板检查（gate）

- `scripts/check-public-api.sh` — 公共 API 检查（gate）

- `scripts/check-release-notes.sh` — release notes 检查（gate）

- `scripts/check-resource-budgets.sh` — 资源预算检查（本地 gate）

- `scripts/check-rustdoc-examples.sh` — rustdoc 示例检查（gate）

- `scripts/check-size-budgets.sh` — 二进制大小预算检查（gate）

- `scripts/check-test-assertions.sh` — 测试断言检查（gate）

- `scripts/check-workspace-governance.py` — workspace 治理检查（gate）

- `scripts/gate-ci-map.txt` — gate check → CI/local 映射数据

- `scripts/gate.sh` — 本地统一 gate 入口（PASS/FAIL/SKIP 原因）

- `scripts/ios-bundle.sh` — iOS bundle 打包

- `scripts/manual/desktop-smoke.sh` — 

- `scripts/manual/ios-smoke.sh` — 

- `scripts/manual/macos-gate/build-drv.sh` — 

- `scripts/manual/macos-gate/drv.swift` — 

- `scripts/manual/macos-smoke.sh` — 

- `scripts/manual/probe-frame-budget.sh` — 

- `scripts/manual/probe-gpu-time.sh` — 

- `scripts/run-golden-examples.sh` — 运行 pixel-golden examples

## 7. 构建与发布元数据

- `rust-toolchain.toml`: Rust `1.99.1`；根 `Cargo.toml` `resolver = "3"`，package edition `2024`，`rust-version = "1.91"`。
- `Cross.toml`: cross 检查目标配置（见文件；跨平台 check 依赖它）。
- `deny.toml`: 依赖许可证/advisory 策略；仅覆盖根 workspace resolution，不含 vendor/ecosystem（详见 dependency-audit）。
- `Cargo.lock` 存在并被提交；三个 satellite 各有自己的 `Cargo.lock`（`crates/ecosystem/plugins/Cargo.lock` 等）。
- `.github/workflows/*`：4 个 workflow，见上。
- 生成/脚手架：`crates/app/floom-cli/src/templates.rs` 内嵌模板；`examples/floom-plugin-demo` 为生成样例；CLI 测试在运行时生成 ignored fixture workspaces（不提交，见 §4.2）。

## 8. 盘点结论与限制

- 86 个第一方 package 分布在 4 个独立 Cargo workspace；根 workspace 不覆盖 ecosystem，因此根 CI/gate 的 test 覆盖不等于全部生态覆盖；`ci-plugins.yml` 与 `gate ecosystem` 另行覆盖。
- 测试存在性很强（172 个已跟踪根 integration test 文件、satellite 355 个已跟踪 tests 文件、3 DS 套件约 100+/套），但本阶段没有运行；测试通过/平台真机证据不能从清单推断。
- 文档/CI/gate 存在明显重复入口（gate 与 CI 并行、satellite 独立锁文件），依赖与构建耦合详见 dependency-audit。
