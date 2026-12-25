# Examples & Tests 审计报告 — Floom (当前 checkout 真实状态)

本阶段只读，不修改任何业务代码或目录结构。所有结论均附文件路径、符号、验证命令与实际结果。

## 1. 当前真实架构

Floom 的 Examples/Tests 体系分布在四个区域，各自职责大致清晰但之间缺乏统一注册表：

### 1.1 示例（Examples）

`examples/` 下 9 个带 `Cargo.toml` 的子目录（`floom-android`、`floom-macos`、`floom-native-plugin`、`floom-ohos`、`floom-plugin-demo`、`floom-probe`、`floom-showcase`、`floom-window-software`、`floom-window`），加 1 个无 `Cargo.toml` 的 `floom-tsx-app`（由 `floom run app.tsx` 生成，故未被 workspace 拥有）。

- `floom-showcase` 是唯一的“应用级”示例：7 路由单应用（`/`、`/components`、`/signals`、`/kits`、`/gallery`、`/editor`、`/devtools`），`default = ["gallery"]` Feature 拉入三套设计系统与 composites，完整构建 20.4 MB，最小构建 13.9 MB。
- `floom-native-plugin`、`floom-plugin-demo`：插件示例，headless，已集成测试。
- `floom-window`、`floom-window-software`、`floom-macos`、`floom-android`、`floom-ohos`、`floom-probe`：平台 smoke / 设备 probe，大多 `device-gated` 或 `display-gated`，`floom-probe` 因 `required-features = ["real"]` 而不被 `cargo build` 编译。
- `docs/examples.md` 表与 `scripts/run-golden-examples.sh` 的 `EXAMPLES` 列表、`docs_parity.rs` 三方一致性由门禁强制（`cargo test -p floom --test docs_parity` 全绿）。

### 1.2 画廊/故事（Gallery / Stories）

`crates/devtools/floom-gallery`：`catalog()` 返回 6 个固定条目（button/text/text-input/checkbox/card/list），每个条目有稳定 `id`、`source`、`api_docs`、`controls`、`fixture` 工厂函数，可通过 `PreviewHost::render_id` 在 software/web 两个渲染器下出图并断言 `ink > 50` 与三类 hash 非空。`publish = false`，`default = []`。

### 1.3 测试基础设施

- `crates/devtools/floom-testkit`：`TestApp`（FakePlatform + AppRunner + SoftwarePresenter），`Selector { Id, Label, Role }`，`tap/click/key/type_text/drag/settle/drain` 等，11 个测试全绿。无 Manual Clock，无 JUnit，无 Skip Reason，无失败产物导出。
- `crates/devtools/floom-snapshot`：`SceneSnapshot`/`SemanticsSnapshot`/`PixelSnapshot`，`UPDATE_SNAPSHOTS=1` 生成金样，失败写 `*-actual.png`，9 个测试全绿。金样写入断言 crate 自身目录（`snapshots_dir!()` 解析到 `CARGO_MANIFEST_DIR`）。
- `crates/system/floom-accuracy`：headless `snapshot` 示例（9 个 Screen，PNG+JSON），未进 golden 门禁。

### 1.4 平台测试

`docs/gates/{macos,linux,windows,android,ios,ohos}.md` 逐平台 8 项实测账本（pass/fail/partial/device-gated/n/a，共 28 pass、15 fail、7 partial、26 device-gated、3 n/a）。CI 平台工作流：`xarch-check`、`ios-simulator-smoke`、`macos-window-smoke`、`linux-window-smoke`、`windows-window-smoke`、`gpu-pixels-lavapipe`。Web（wasm32-unknown-unknown）未安装 target，未进 CI；TUI 无 CI 覆盖。

### 1.5 性能/基准

11 个 Criterion bench 目标（layout/incremental、runtime-core/element_arena、virtual/scroll、text/shaping、renderer-software/self_draw、renderer-vello/scene_render、native/rows、signal/selector、accessibility/tree、animation/frame_rates、widgets-data/virtual_rows）。`docs/performance.md` 指标台账 P1–P12，P6/P8 有 `just gate resources` 基线门禁，P7 仅探针无阈值，P9 热基准单主机不进 CI。bench 表仅列 9 组，2 组未列。

### 1.6 CI 与门禁

`scripts/gate.sh` 34 个 gate，`gate-ci-map.txt` 映射到 CI 作业名或 `local`（带原因）。`check-gate-parity.sh` 强制两者一致。`cargo test --workspace --exclude floom-platform` 为核心测试（排除需显示器的 `floom-platform`）；卫星工作空间（`floom-ui`、`floom-editor`、`plugins`）各自门禁。`run-golden-examples.sh` 运行 2 个 headless golden example。

## 2. 已有能力

| 能力 | 实现位置 | 验证结果 |
|---|---|---|
| Headless 交互测试 | `crates/devtools/floom-testkit` `TestApp` | 11 tests 全绿，`cargo test -p floom-testkit` |
| 场景/语义/像素金样 | `crates/devtools/floom-snapshot` | 9 tests 全绿，`UPDATE_SNAPSHOTS=1` 可更新 |
| Gallery fixture 出图与 hash 断言 | `crates/devtools/floom-gallery` | 6 fixture，ink>50，三类 hash 非空 |
| 文档-示例-脚本一致性门禁 | `crates/app/floom/tests/docs_parity.rs` | 全绿，三方列表必须相等 |
| 运行时延迟/帧 | `crates/app/floom/tests/latency.rs` | 首帧 ≤1 帧，tap 不需额外帧 |
| 内存/分配门禁 | `crates/app/floom-app/tests/memory.rs`、`allocation.rs` | `just gate resources` 有基线 |
| 驱动通道协议 | `crates/app/floom-app/src/drive/server.rs` | `Request` 枚举（tree/state/tap/type/key/settle/clock/press/screenshot/clipboard/insets） |
| 原生文本编辑 | `crates/app/floom-app/tests/native.rs` | 文本编辑与语义断言 |
| 平台 smoke | `examples/floom-window*`、`floom-macos`、`floom-android`、`floom-ohos` | CI 平台作业，device-gated/display-gated |
| Criterion 基准 | 11 个 `benches/` 目录 | `scripts/check-perf-budgets.sh`，单主机基线 |

## 3. 缺失能力

| 缺失 | 依据 | 建议优先级 |
|---|---|---|
| Manual Clock（动画/定时确定性推进） | `SETTLE_ROUNDS=64` 固定循环（`floom-testkit/src/lib.rs:63`） | 高 |
| 像素容差 + 平台分基准 | 像素金样精确匹配（`floom-snapshot/src/lib.rs:123`）；跨平台字体差异无容差 | 中 |
| 丰富的 AccessInfo 断言（焦点/展开/选中/忙碌） | `Selector` 仅 Id/Label/Role（`floom-testkit/src/lib.rs:82-92`） | 中 |
| JUnit XML / Skip Reason / 失败产物 / 运行平台与 renderer 元数据 | `floom-testkit` 与 `floom-snapshot` 无此类产物 | 中 |
| 统一 Story/Scenario 元数据注册表 | `catalog()` 硬编码 6 条目，与测试/文档无复用层 | 中 |
| Web（wasm32）编译与测试 | 未安装 `wasm32-unknown-unknown`，CI 未覆盖 | 中 |
| TUI CI 覆盖 | `floom-platform-tui` 无 CI 作业 | 低 |
| `floom-probe` 可见构建 | `required-features = ["real"]` 导致 `cargo build` 不编译 | 中 |

## 4. 重复能力

| 重复 | 说明 | 建议 |
|---|---|---|
| `floom-showcase` `/gallery` 路由 vs `floom-gallery` catalog | 两者都展示组件，但 showcase 是单应用，gallery 是 fixture 注册表；之间无共享定义 | 保留分离，但可通过 `docs_parity` 风格门禁核对 fixture ID 与文档示例一致 |
| `floom-snapshot` 金样 vs `floom-gallery` PNG 金样 vs floom-ui 各设计系统 5 个 PNG | 三套金样机制相似，但分属不同 crate，无统一更新/比较入口 | 不立即合并，统一 CLI 入口可留给后续 |
| `floom-drive` wire 协议 vs `floom-testkit` 本地驱动 | `drive` 是跨进程 wire（`floom drive` CLI），`testkit` 是同进程 `TestApp`；职责不同，无需合并 | 保留 |

## 5. 无效或低价值资产

- `examples/floom-tsx-app`：无 `Cargo.toml`，不被 workspace 拥有，由 `floom run app.tsx` 生成。目前仅作为 CLI 文档中的命令示例，无实际源码资产，不应作为示例清单的常规成员。
- `docs/2.0/EXAMPLES.md`、`ARCHITECTURE.md`、`RELEASE-POLICY.md`：`docs_parity.rs` 注释中引用但仓库中实际路径为 `docs/examples.md`、`docs/architecture.md`、`docs/release-policy.md`；旧路径不构成门禁失败（`docs_parity.rs` 不解析注释中的旧路径），但属文档偏差，需在 Stage 9 清理。
- `floom-probe`：因 `required-features = ["real"]` 而不可见于 `cargo build`，之前的 breakage 不可见，建议改为可见特征或移至平台 smoke。

## 6. 文档与代码不一致

1. `docs_parity.rs` 注释中引用 `docs/2.0/EXAMPLES.md`、`ARCHITECTURE.md`、`RELEASE-POLICY.md`，实际文件为 `docs/examples.md`、`docs/architecture.md`、`docs/release-policy.md`。（非门禁失败，但误导阅读者）
2. `docs/performance.md` bench 表仅列 9 组，实际 11 个 bench 目标有 2 组未列（`floom-animation::frame_rates`、`floom-widgets-data::virtual_rows` 等）。
3. `scripts/check-test-assertions.sh` 头注释称“530 files”，实际 `git ls-files` 为 529 个集成测试文件。（计数偏差，不影响功能）

## 7. CI 覆盖缺口

| 缺口 | 依据 |
|---|---|
| Web（wasm32-unknown-unknown）未编译、未测试 | `cargo check --workspace` 不覆盖 wasm32；CI 无 wasm 作业 |
| TUI 无 CI | `floom-platform-tui/examples/hello.rs` 无 CI 作业 |
| `floom-probe` 不可见 | `required-features = ["real"]`，CI 仅 `cargo check --features real` |
| 卫星工作空间（`floom-ui`、`floom-editor`）金样未被根工作空间 `cargo test --workspace` 覆盖 | `ecosystem_check()` 在 `gate.sh` 中单独运行，根工作空间 `--exclude floom-platform` 也不触及卫星 |
| 性能基准不进 CI | P9 热基准单主机，`check-perf-budgets.sh` 标记为 local |

## 8. 风险清单

| 风险 | 说明 | 缓解 |
|---|---|---|
| 默认 Feature 拉全套设计系统 | `floom-showcase` default=`gallery` 使最小示例编译 20.4 MB，新手难以快速启动 | 提供 `--no-default-features` 最小模式，文档说明 |
| `SETTLE_ROUNDS=64` 固定循环 | 动画/定时测试非确定性，可能掩蔽循环或等待不足 | 引入 Manual Clock（Stage 6） |
| 像素金样精确匹配 | 跨平台字体/DPI 导致误报 | 引入容差与平台分基准（Stage 7） |
| 无统一 Story 注册表 | Gallery、测试、文档三份独立定义，易漂移 | 建立最小元数据注册表（Stage 7） |
| `docs/` 旧路径注释 | 阅读者按注释路径找不到文件 | Stage 9 清理注释 |

## 9. 建议保留、合并、拆分、删除的项目

| 项目 | 建议 | 理由 |
|---|---|---|
| `floom-testkit` | 保留并补齐 Manual Clock/JUnit/AccessInfo | 已有完整 headless 交互链路，重写成本高 |
| `floom-snapshot` | 保留，补充容差与平台分基准 | 三类金样机制已成熟 |
| `floom-gallery` | 保留 6 个 fixture，建立 Story 元数据层 | 现有 catalog 可直接复用 |
| `floom-showcase` | 保留，提供最小 Feature 模式 | 唯一应用级示例，不宜拆分 |
| `floom-probe` | 改为可见特征或移至平台 smoke | `required-features` 导致 breakage 不可见 |
| `examples/floom-tsx-app` | 从示例清单移除（非 crate 资产） | 无 Cargo.toml，由 CLI 生成 |
| `docs/architecture/` 四份新文档 | 新建（本阶段） | 当前缺失，Stage 3 交付物 |

## 10. 推荐实施顺序（Stage 0–3 交付后）

1. Stage 4：架构确认（用户审查本审计与提案）。
2. Stage 5：Examples 体系实施（最小 Feature、命名、文档命令真实可执行）。
3. Stage 6：Testkit/Runner 实施（Manual Clock、产物契约、Skip Reason）。
4. Stage 7：Story/Gallery/Snapshot 整合（元数据注册表、容差、平台分基准）。
5. Stage 8：Platform/E2E/Benchmark（Web CI、TUI CI、Skip 机制）。
6. Stage 9：CI/Gate/文档一致性（清理旧路径注释、统一元数据）。

## 11. 阶段一验收

- 只读审计完成，未修改任何业务代码或目录结构。
- 四份文档均已生成：`examples-tests-inventory.md`、`examples-tests-competitor-analysis.md`、`examples-tests-audit.md`（本文件）、`examples-tests-proposal.md`（下一节）。
- 基线验证已执行（`cargo fmt`、`cargo test --workspace --exclude floom-platform`、`run-golden-examples.sh`、`check-gate-paths.sh`、`check-test-assertions.sh`、`check-gate-parity.sh` 均通过）。
- 各失败已归类为原有失败/环境问题/无法确定，未修改无关代码。

## 12. Git

Stage 1 交付时仅提交 `docs/architecture/` 下四份新文档，不包含用户已有改动（`docs/progress.md` 的 1 行修改与未跟踪的 `.memory/` 保留在工作区，不入本次 Commit）。
