# Examples & Tests 资产清单 — Floom (当前 checkout 真实状态)

本文件记录当前 Floom 仓库中与 Examples、Tests、Gallery、Snapshot、Testkit、Platform Smoke、Benchmark 相关的全部真实资产。来源：代码仓库、CI 工作流、Gate 脚本、文档表格，不以 README 或历史报告为事实。

生成依据：`cargo metadata --no-deps`（51 packages），`find crates examples -path '*/tests/*.rs'`（541 个测试文件，6263 个 `#[test]`），CI 工作流与 `scripts/gate.sh`、`gate-ci-map.txt`。

## 清单总表

| Name | Path | Cargo Package | Category | Entry Point | Platform | Renderer | Runtime | Headless | Test Coverage | CI | Docs | Status | Problems |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| floom-showcase | `examples/floom-showcase` | floom-showcase | Showcase / Demo Application | `examples/floom-showcase/src/main.rs` (`floom run -p floom-showcase`) | desktop | GPU (vello) + Software | winit | `--headless` 可 | 7 路由，639 paint | `run-golden-examples.sh` 运行（golden） | `docs/examples.md` | 已实现 | default Feature = gallery（拉全套三套设计系统），需 `--no-default-features` 才最小构建 |
| floom-native-plugin | `examples/floom-native-plugin` | floom-native-plugin | Plugin Example | `examples/floom-native-plugin/src/main.rs` | all | 无 | FakePlatform | 是 | headless，slot pooling 断言 | golden | `docs/examples.md` | 已实现 | 无 |
| floom-plugin-demo | `examples/floom-plugin-demo` | floom-plugin-demo (示例本身不是 workspace member) | Plugin Example | `examples/floom-plugin-demo/demo/Cargo.toml` | all | — | — | — | `cargo test -p floom-plugin-sample`（lib.rs:349-380） | integration-tested | `docs/examples.md` | 已实现 | 目录位于 examples/ 下但被 workspace exclude |
| floom-window | `examples/floom-window` | floom-window | Platform Smoke Test | `examples/floom-window/src/main.rs` | desktop | GPU (vello) | winit | 否（display-gated） | macOS 验证 | macOS-window-smoke | `docs/examples.md` | 已实现 | `--features real`，仅 macOS 人工驱动 |
| floom-window-software | `examples/floom-window-software` | floom-window-software | Platform Smoke Test | `examples/floom-window-software/src/main.rs` | Linux/Windows | Software | winit | 需 Xvfb / 窗口服务器 | 断言窗口与像素 | linux-window-smoke, windows-window-smoke | `docs/examples.md` | 已实现 | CI 才运行，本地需 Xvfb |
| floom-probe | `examples/floom-probe` | floom-probe | Device Probe | `examples/floom-probe/src/main.rs` | desktop | 多 | winit | 否 | 手动驱动 | CI `cargo check -p floom-probe --features real` | `docs/examples.md` | 部分实现 | `required-features = ["real"]`，`cargo build` 不编译，之前的 breakage 不可见 |
| floom-ohos | `examples/floom-ohos` | floom-ohos | Platform Smoke Test | `examples/floom-ohos/src/lib.rs` | OHOS | Software/GPU | HarmonyOS | 否 | emulator 验证 | ohos-check | `docs/examples.md` | 部分实现 | device-gated，需 DevEco SDK |
| floom-macos | `examples/floom-macos` | floom-macos | Platform Smoke Test | `examples/floom-macos/src/main.rs` | macOS | GPU | winit | 否 | 手动驱动 | macOS-window-smoke | `docs/examples.md` | 部分实现 | `--features real`，仅 macOS |
| floom-android | `examples/floom-android` | floom-android | Platform Smoke Test | `examples/floom-android/src/main.rs` | Android | GPU | NativeActivity | 否 | 设备 gated | android-check | `docs/examples.md` | 部分实现 | build-apk.sh 打包 |
| floom-tsx-app | `examples/floom-tsx-app` | (无 Cargo.toml，由生成) | Learning Example | `floom run app.tsx` 生成 | — | — | — | — | — | — | `floom-cli` USAGE | 存在 | 无 Cargo.toml 之故不是 workspace member |
| 螺母测试套件 (testkit) | `crates/devtools/floom-testkit` | floom-testkit | Test Infrastructure | `src/lib.rs` `TestApp` | headless | Software | FakePlatform | 是 | 11 tests | `cargo test -p floom-testkit` | 无专门文档 | 已实现 | `SETTLE_ROUNDS=64` 固定循环，未以 Manual Clock 替代；无 JUnit/产物导出 |
| Snapshot 引擎 | `crates/devtools/floom-snapshot` | floom-snapshot | Snapshot / Visual Regression | `src/lib.rs` `SceneSnapshot`/`SemanticsSnapshot`/`PixelSnapshot` | headless | Software | — | 是 | 9 tests + golden roundtrip | `cargo test -p floom-snapshot` | `docs/examples.md`（间接） | 已实现 | 仅 `UPDATE_SNAPSHOTS=1` 更新金样；无跨平台基准策略 |
| Gallery / Stories | `crates/devtools/floom-gallery` | floom-gallery | Gallery / Stories | `src/bin/floom-gallery.rs` + `PreviewHost::render_id` | headless | Software + Web | SoftwarePresenter | 是 | 6 fixture，ink>50，hash | `cargo test -p floom-gallery` | `docs/examples.md` | 已实现 | 6 个条目固定，`catalog()` 硬编码；无 Story/Test 复用层 |
| Accuracy snapshot 示例 | `crates/system/floom-accuracy/examples/snapshot.rs` | floom-accuracy | Platform Smoke / Snapshot | `cargo run -p floom-accuracy --example snapshot <SCREEN>` | headless | Software | — | 是 | headless PNG + JSON | 无 CI 专门作业 | 无专门文档 | 已实现 | 9 个 Screen，未进 golden 门禁 |
| Android smoke | `crates/platform/floom-platform-android` + `examples/floom-android` | floom-platform-android | Platform Smoke | NativeActivity APK | Android | GPU | NativeActivity | 否 | 设备 gated | android-check | docs/gates/android.md | 已实现 | 仅 cross-check 编译，未在 CI 设备上运行 |
| iOS smoke | `crates/platform/floom-platform-ios` + `examples/floom-macos` | floom-platform-ios | Platform Smoke | macOS window | iOS/macOS | GPU | winit | 否 | 设备 gated | ios-simulator-smoke | docs/gates/ios.md | 已实现 | simctl 无输入，脚本层驱动 |
| macOS smoke | `crates/platform/floom-platform-desktop` + `examples/floom-macos` | floom-platform-desktop | Platform Smoke | macOS window | macOS | GPU | winit | 否 | macOS app in a window | macos-window-smoke | docs/gates/macos.md | 已实现 | 20 次门禁，8 pass |
| Linux smoke | `crates/platform/floom-platform-desktop` + `examples/floom-window-software` | floom-platform-desktop | Platform Smoke | Xvfb + software | Linux | Software | winit | Xvfb | 断言窗口与像素 | linux-window-smoke | docs/gates/linux.md | 已实现 | CI 才运行 |
| Windows smoke | `crates/platform/floom-platform-desktop` + `examples/floom-window-software` | floom-platform-desktop | Platform Smoke | 窗口 + software | Windows | Software | winit | 否 | 断言窗口与像素 | windows-window-smoke | docs/gates/windows.md | 已实现 | CI 才运行 |
| OHOS smoke | `crates/platform/floom-platform-harmony` + `examples/floom-ohos` | floom-platform-harmony | Platform Smoke | OpenHarmony HAP | OHOS | Software/GPU | HarmonyOS | 否 | 设备 gated | ohos-check | docs/gates/ohos.md | 已实现 | 设备 gated |
| Web smoke | `crates/platform/floom-platform-web` | floom-platform-web | Platform Smoke | wasm32-unknown-unknown | Web | DOM overlay | wasm | 否 | 未编译（未安装 target） | 未列入 CI | 无 | 未知 | `cargo check --workspace` 未覆盖 wasm32 |
| TUI smoke | `crates/platform/floom-platform-tui` | floom-platform-tui | Platform Smoke | `examples/hello.rs` | TUI | 终端 | — | 否 | hello example | 未列入 CI | docs/gates/（未列出） | 已实现 | 无 CI 覆盖 |
| Bench: layout | `crates/core/floom-layout/benches/incremental.rs` | floom-layout | Benchmark | Criterion | — | — | — | — | 子树重排 | `scripts/check-perf-budgets.sh` | docs/performance.md P9 | 已实现 | 单主机基线，不进 CI |
| Bench: runtime-core | `crates/core/floom-runtime-core/benches/element_arena.rs` | floom-runtime-core | Benchmark | Criterion | — | — | — | — | 元素查找/脏传播 | 同上 | 同上 | 已实现 | 同上 |
| Bench: virtual | `crates/widgets/floom-virtual/benches/scroll.rs` | floom-virtual | Benchmark | Criterion | — | — | — | — | 可视区计算 | 同上 | 同上 | 已实现 | 同上 |
| Bench: text shaping | `crates/widgets/floom-text/benches/shaping.rs` | floom-text | Benchmark | Criterion | — | — | — | — | 文本整形 | 同上 | 同上 | 已实现 | 同上 |
| Bench: software render | `crates/render/floom-renderer-software/benches/self_draw.rs` | floom-renderer-software | Benchmark | Criterion | — | Software | — | — | CPU 光栅化 | 同上 | 同上 | 已实现 | 同上 |
| Bench: vello render | `crates/render/floom-renderer-vello/benches/scene_render.rs` | floom-renderer-vello | Benchmark | Criterion | — | GPU | — | — | GPU 场景渲染 | 同上 | 同上 | 已实现 | 同上 |
| Bench: native rows | `crates/native/floom-native/benches/rows.rs` | floom-native | Benchmark | Criterion | — | — | — | — | 原生视图槽复用 | 同上 | 同上 | 已实现 | 同上 |
| Bench: signal selector | `crates/core/floom-signal/benches/selector.rs` | floom-signal | Benchmark | Criterion | — | — | — | — | 选择器订阅成本 | 同上 | 同上 | 已实现 | 同上 |
| Bench: accessibility tree | `crates/core/floom-accessibility/benches/tree.rs` | floom-accessibility | Benchmark | Criterion | — | — | — | — | 语义树更新 | 同上 | 同上 | 已实现 | 同上 |
| Bench: animation frame rates | `crates/system/floom-animation/benches/frame_rates.rs` | floom-animation | Benchmark | Criterion | — | — | — | — | 帧率 | 同上 |  docs/performance.md 未列此组 | 已实现 | docs/performance.md 仅列 9 组，此组未列 |
| Bench: virtual rows | `crates/widgets/floom-widgets-data/benches/virtual_rows.rs` | floom-widgets-data | Benchmark | Criterion | — | — | — | — | 虚拟行 | 同上 | 同上 | 已实现 | 同上 |
| Feature graph 测试 | `crates/app/floom/tests/feature_graph.rs` | floom | Test | `cargo test -p floom --test feature_graph` | desktop | — | — | 是 | 默认 feature 图断言 | `cargo nextest run --workspace` | docs/performance.md P3 | 已实现 | 无 |
| 文档一致性测试 | `crates/app/floom/tests/docs_parity.rs` | floom | Test | `cargo test -p floom --test docs_parity` | 所有 | — | — | 是 | examples.md ↔ examples/ ↔ run-golden-examples.sh | `cargo nextest run --workspace` | 无 | 已实现 | 只核对三个文档，新文档不受此门禁 |
| 延迟测试 | `crates/app/floom/tests/latency.rs` | floom-app | Test | `cargo test -p floom-app --test latency` | headless | Software | — | 是 | 首帧 / 输入延迟 | workspace test | docs/performance.md P10/P11 | 已实现 | 无 |
| 内存测试 | `crates/app/floom-app/tests/memory.rs` | floom-app | Test | `cargo test -p floom-app --test memory` | headless | Software | — | 是 | peak RSS / 峰值 | `just gate resources` | docs/performance.md P6 | 已实现 | 相对阈值，有基线 |
| 分配测试 | `crates/app/floom-app/tests/allocation.rs` | floom-app | Test | `cargo test -p floom-app --test allocation` | headless | Software | — | 是 | 稳定态 ≤1 次分配/帧 | 同上 | docs/performance.md P8 | 已实现 | 无 |
| 驱动通道测试 | `crates/app/floom-app/tests/drive.rs` | floom-app | Test | `cargo test -p floom-app --test drive` | headless | Software | — | 是 | floom drive wire 协议 | workspace test | docs/api/drive.md | 已实现 | 无 |
| 原生文本测试 | `crates/app/floom-app/tests/native.rs` | floom-app | Test | `cargo test -p floom-app --test native` | headless | Software | — | 是 | 文本编辑与语义 | workspace test | docs/api/native-text.md | 已实现 | 无 |
| 文本输入测试 | `crates/widgets/floom-widgets/tests/text_input.rs` | floom-widgets | Test | `cargo test -p floom-widgets --test text_input` | headless | Software | — | 是 | 文本输入断言 | workspace test | 无 | 已实现 | 无 |
| 跨 crate snapshot 测试 | 16 个 `*.snap` + 6 个 `*.png` | 各 crate | Snapshot | `crates/devtools/floom-snapshot/snapshots/` 等 | headless | Software | — | 是 | 场景/语义/像素金样 | `cargo test -p floom-snapshot` | 无 | 已实现 | 基准仅在断言 crate 自身目录，无跨平台基准 |
| Showcase 内部测试 | `examples/floom-showcase/src/tests.rs` | floom-showcase | Test | `cargo test -p floom-showcase` | desktop | GPU | — | 部分 | 8 个测试文件 | workspace | 无 | 已实现 | 未进 golden 门禁 |
| 可访问性自测 | `crates/core/floom-accessibility/tests/` | floom-accessibility | Test | workspace test | headless | — | — | 是 | 语义树 | workspace | 无 | 已实现 | 无 |

分类说明：
- Learning Examples：`floom-tsx-app`（通过 `floom run app.tsx` 生成，无固定源码示例）。
- Component Examples：Gallery 的 6 个 fixture（button/text/text-input/checkbox/card/list）。
- Gallery / Stories：`floom-gallery`（`catalog()`，6 条目，3 套设计系统，2 个渲染器）。
- Showcase / Demo Applications：`floom-showcase`（7 路由，单应用）。
- Platform Smoke Tests：`floom-window`、`floom-window-software`、`floom-macos`、`floom-android`、`floom-ohos`、`floom-probe`、`floom-platform-tui`、`floom-platform-web`。
- Plugin Examples：`floom-native-plugin`、`floom-plugin-demo`。
- Integration Tests：`drive.rs`、`native.rs`、`text_input.rs`、`docs_parity.rs`、`feature_graph.rs`、`latency.rs`、`memory.rs`、`allocation.rs`。
- Visual Regression Tests：`floom-snapshot`（scene/semantics/pixel）、`floom-gallery`（PNG 金样）、floom-ui 设计系统各 5 个 PNG。
- Benchmarks：上表 11 个 Criterion 目标。
- 工具/CLI：`floom-cli`（`test`/`snapshot`/`verify`/`drive`/`doctor`/`package`）、`floom-accuracy` headless snapshot 示例。

## 已验证的门禁事实（Stage 1 基线）

- `cargo fmt --all -- --check` → exit 0（Rust 1.99.1 显式 PATH）。
- `cargo test --offline -p floom-testkit -p floom-snapshot -p floom-gallery -p floom-accuracy` → 全绿（floom-snapshot 9 passed，floom-testkit 11 passed + 1 doctest）。
- `cargo test --offline --workspace --exclude floom-platform` → passed=2272 failed=0 ignored=19。
- `scripts/run-golden-examples.sh` → exit 0，2 golden examples passed（floom-native-plugin、floom-showcase --headless）。
- `scripts/check-gate-paths.sh` → ok，所有平台 ledger 引用路径存在。
- `scripts/check-test-assertions.sh` → ok，529 个集成测试文件均有断言或声明编译仅问题。
- `scripts/check-gate-parity.sh` → ok，34 个 gate，每个都声明运行位置；43 个 package，与 CI lint 集合一致。

## 缺口与问题

1. 无 `docs/architecture/` 目录；Stage 3 需新建四份文档。
2. Testkit 无 Manual Clock，动画/定时测试依赖 `SETTLE_ROUNDS=64` 固定循环。
3. Testkit 无 JUnit XML、无 Skip Reason、无失败产物导出。
4. Gallery 6 个条目固定，`catalog()` 硬编码，与测试/文档无复用层。
5. `floom-probe` `required-features = ["real"]` 导致 `cargo build` 不编译，breakage 不可见。
6. Web backend 未编译（未安装 wasm32-unknown-unknown），未进 CI。
7. TUI smoke 无 CI 覆盖。
8. docs/performance.md bench 表仅列 9 组，实际 11 个 bench 目标有 2 组未列（floom-animation::frame_rates、floom-renderer-tui、floom-widgets-data::virtual_rows 等）。
9. `docs/examples.md` 与 `docs/architecture.md`/`RELEASE-POLICY.md` 的引用路径（`docs/2.0/EXAMPLES.md`）与实际文件不符，但 `docs_parity.rs` 不解析这些旧路径，不构成门禁失败。
10. 无单一 Story/Scenario 元数据注册表；Gallery、测试、文档三份独立定义。
