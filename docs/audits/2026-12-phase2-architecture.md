# Floom Phase 2 — Architecture Audit Report

Date: 2026-12-19. Baseline: `a8f9438f` plus Phase 1 commit `16443465`.
Scope: Phase 2 of the remediation spec. Phase 3–5 are not marked complete.

## 审计范围与源码证据

- Workspace 图：`docs/audits/2026-12-workspace-graph.json`（4 workspaces、85 packages、282 edges；shipped cross-layer edges 162、upward shipped edges 0；root shipped SCC 为空）。含 dev-deps 的两个 root SCC 分别是测试/工具环，不做 crate 合并。
- 核心与语义模型：`floom-core` 保持 L1 且仅依赖 `floom-types`；`floom-accessibility` 为 L3，依赖 `floom-types` + `bitflags`。`floom_core::SemanticsRole/SemanticsState/Hint` 与 `floom_accessibility` 的同名模型由 `floom-app` 做穷举映射；`floom-widgets` 还有面向控件的 `SemanticsHint`。未合并的类型是分层边界，不满足“重复即可删除”的证据；迁移 `StateBits` 会改变公开 API 且需要给 `floom-types` 引入依赖，本阶段保留并记录。
- 平台适配器：Android/iOS 各自复制了 hidden/anonymous 过滤、排序、enabled 判断和 diff apply；`CapabilityLimitedAccessibilityAdapter` 与 desktop 也复制 apply loop。源码可见行为漂移：空状态下 Android/desktop 为 enabled，iOS 为 disabled；iOS 使用 `partial_cmp().unwrap_or(Equal)`。
- 测试与工具复用：`floom-testkit::TestApp` + `FakePlatform` 对齐 headless 应用路径；`floom-snapshot` 的 `SceneSnapshot/SemanticsSnapshot/PixelSnapshot/GoldenFrames/assert_pixels/ReferencePixels` 是视觉基准入口；现有 widget/ecosystem 测试大量使用 testkit，未发现第二套原始像素比较器。独立 demo/平台 smoke 仍保留，作为后端生命周期证据。
- 平台契约覆盖：共享契约测试仅 `floom-platform`、desktop 与 embedded；Android/iOS/harmony/web/TUI 目前主要靠 crate 内单测和平台专有 smoke。该缺口记录为后续平台契约套件的输入，不在本阶段伪造通过。
- 组件/渲染/开发工具：`floom-renderer` 定义统一 `render_scene` 契约，software/vello/tui/skia 各有后端实现；未发现可安全删除的第二份实现。`floom-inspector` 是 wire DTO 协议，`floom-devtools` 的 `panel.rs`/`profiler.rs` 是应用内视图与采样器，职责不同，保留现状。`floom-snapshot` 提供唯一像素/场景基准入口。非平台文件里的 `allow(dead_code)` 注释说明是 `cfg` 目标（OHOS/web/winit）下的结构字段，不按死代码删除。

## 修改文件

- 共享算法：`crates/core/floom-accessibility/src/adapter.rs`（`AccessibilityFrame::apply_diff`、`reading_order`）、`crates/core/floom-accessibility/src/semantics.rs`（`SemanticsNode::is_enabled`）。
- 后端接入：`crates/platform/floom-platform-android/src/accessibility.rs`、`crates/platform/floom-platform-ios/src/accessibility.rs`、`crates/platform/floom-platform-desktop/src/accessibility.rs`。
- 回归测试：共享 adapter 单测、Android 默认 enabled 断言、iOS 默认启用/显式禁用回归与阅读顺序记录。
- 决策记录：`docs/adr/0002-shared-accessibility-frame-algorithms.md`。

## 架构变化

- 没有合并 crate、没有改层数、没有移动依赖，也没有改变 retained + reactive + GPU 自绘路线。
- 把语义帧的通用变更收敛到 accessibility 层的共享方法；平台后端只保留各自的编码、C ABI、AccessKit 转换和 action 投递。
- iOS 的默认 enabled 语义和排序改为与 Android/desktop 一致；桌面 `tree_update` 使用共享 `is_enabled`。

## 新增依赖和许可证

无新增依赖，`Cargo.lock` 不变；许可证仍为 MIT。新增测试只使用现有 workspace 依赖。

## 执行命令与测试结果

```text
cargo fmt --all
cargo test -p floom-accessibility -p floom-platform-android \
  -p floom-platform-ios -p floom-platform-desktop
-> accessibility 3 + 12 tests passed; android 12 passed; desktop 20 + 8 + 3 passed;
   iOS 13 passed; all doc-tests passed; 0 failed
cargo test -p floom-app --test semantics
-> 5 passed, 0 failed
cargo clippy -p floom-accessibility -p floom-platform-android \
  -p floom-platform-ios -p floom-platform-desktop --all-targets -- -D warnings
-> PASS
```

## 性能与体积变化

无热路径数据结构或渲染路径变更；共享 apply/排序避免了每个后端各自的克隆与排序实现，但本阶段未重测性能、RSS、二进制体积或 GPU 基线。无发布 artifact 生成。

## 未验证事项

- 未在真机/模拟器上重跑 TalkBack、VoiceOver 或 AccessKit 交互；本阶段只验证编码/帧/启用位与排序的单元和集成测试。
- 未验证全部 4 个 workspace 的 cross-target 编译（后续全局收口时执行）。
- 未新增平台公共契约套件，也没有把 Phase 3–5 的计划能力标记为完成。

## 剩余风险

- `SemanticsRole/State/Hint` 仍在 core、accessibility、widgets 之间存在边界映射；未来若要统一，必须单独做公开 API 变更与 ADR。
- 非可信数值边界已使用 `total_cmp`，但其他平台编码仍依赖各自 publisher 的测试；设备栈的真实阅读顺序仍需硬件/真机确认。
