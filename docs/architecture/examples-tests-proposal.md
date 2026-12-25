# Examples & Tests 目标架构与迁移提案 — Floom (Stage 3)

本文基于 Stage 1 审计与 Stage 2 竞品研究，给出适合 Floom 当前架构的目标体系、推荐目录与 Crate 结构、分阶段迁移清单、以及每个阶段的验收命令。

核心原则（与 m01512 一致）：事实优先、先复用后新增、最小必要改动、每个阶段可验收、阶段 1–3 不修改业务代码，阶段 4 需用户确认。

---

## 1. 目标架构概览

### 1.1 职责分层（四层，不新增 Crate 除非必需）

| 层 | 职责 | 现有载体 | 是否新增 Crate |
|---|---|---|---|
| A. Learning Examples | 单知识点、短代码、可运行、有预期行为 | `examples/floom-showcase`（拆分最小示例）、`examples/floom-native-plugin` | 否（复用 `examples/`，不新增 workspace） |
| B. Component Gallery / Stories | 稳定 ID、可独立定位、可被测试引用、可生成金样 | `crates/devtools/floom-gallery` `catalog()` | 否 |
| C. Showcase / Demo Applications | 真实应用交互与路由，非唯一测试入口 | `examples/floom-showcase` | 否 |
| D. Test Infrastructure | Unit / Widget / App Integration / Layout / Interaction / Snapshot / Accessibility / Platform Smoke / E2E / Benchmark | `floom-testkit`、`floom-snapshot`、`floom-gallery`、`floom-accuracy`、`floom-drive`、`cargo test` + Criterion | 否（补齐能力，不新增 crate） |

### 1.2 单一 Story/Scenario 元数据层（最小）

建议在 `crates/devtools/floom-gallery` 内增加一个只读元数据注册表 `stories.rs`（或在 `catalog()` 旁），每个条目包含：

- `id: &'static str`（与 catalog id 相同，不重复定义）
- `title`、`description`
- `component`（所属组件/功能）
- `build: fn(&PreviewValues, DesignSystemChoice, &MultiTheme) -> Box<dyn WidgetAny>`（复用 catalog 的 `fixture` 工厂，不复制 UI 代码）
- `interactions: Option<&[StoryInteraction]>`（tap/key/type_text 等，复用 `floom-testkit` 动词）
- `assertions: Option<&[StoryAssertion]>`（文本/布局/语义断言）
- `platform: Option<&[Platform]>`（平台限制）
- `snapshot: Option<SnapshotConfig>`（scene/semantics/pixel，复用 `floom-snapshot`）

Gallery、Headless Test、Snapshot Test、文档四者通过同一 `id` 引用同一元数据，避免三份独立定义。不引入 DSL，全部用普通 Rust `struct` + `fn`。

### 1.3 测试执行模型（不新增 CLI）

保留现有入口，职责明确：

- `cargo test` / `cargo nextest run --workspace`：单进程 headless 测试（Testkit、Snapshot、Gallery、Unit）。
- `cargo test -p floom-showcase`：Showcase 内部测试。
- `cargo bench` / `scripts/check-perf-budgets.sh`：性能基准（单主机，不进 CI）。
- `scripts/run-golden-examples.sh`：Golden Example 运行门禁。
- `floom test` / `floom verify` / `floom snapshot`（`floom-cli`）：项目脚手架生命周期命令，对已有项目目录运行 `cargo test` / `cargo snapshot`，不复制 Cargo 功能。
- `floom drive`：跨进程 wire 驱动（E2E/Platform Smoke）。

不新增 `floom test` 作为与 `cargo test` 并行的测试 runner；`floom-cli` 现有 `test`/`verify`/`snapshot` 足以服务脚手架项目。

### 1.4 平台测试矩阵（分层，明确 Skip）

| 层级 | 运行环境 | 载体 | Skip 机制 |
|---|---|---|---|
| Compile Check | CI Host | `cargo check --target <plat>` | 缺目标/工具链 → `check-only`，不报 artifact |
| Headless Test | CI Host | `floom-testkit` + `FakePlatform` | 无平台依赖，不 Skip |
| Software Render | CI Host | `SoftwarePresenter` 离屏 | 无显示器，不 Skip |
| Native Smoke | 对应平台 | `floom-window-*`、`floom-macos`、`floom-android`、`floom-ohos` | 缺 SDK/设备/模拟器 → Skip + 原因 |
| Device E2E | 真机/模拟器 | `floom drive` + `floom-accuracy` | 缺设备 → Skip + 原因 |
| Performance | 固定环境 | Criterion + `check-perf-budgets.sh` | 非参考机 → 归档数字，不当阈值 |

所有平台测试必须：说明需要哪些工具链/设备/模拟器；未满足时 Skip 并报告原因；禁止静默跳过，禁止将未执行标记为 Passed。

---

## 2. 推荐目录与 Crate 结构

### 2.1 目录（不动现有 `examples/`、`crates/` 布局，只在 `docs/` 新增，并在 `crates/devtools/floom-gallery` 内增元数据）

```
docs/
  architecture/
    examples-tests-inventory.md        (Stage 1 已交付)
    examples-tests-competitor-analysis.md  (Stage 1 已交付)
    examples-tests-audit.md            (Stage 1 已交付)
    examples-tests-proposal.md         (本文件，Stage 1 已交付)
  examples.md                          (现有，保留)
  api/
    component-gallery.md               (现有，catalog 的 api_docs 指向此)

crates/devtools/floom-gallery/
  src/
    catalog.rs                         (现有，6 个 fixture，保留)
    stories.rs                         (新增：Story 元数据注册表，仅引用 catalog fixture)
    host.rs                            (现有，PreviewHost::render_id，保留)
    render.rs                          (现有，保留)
    lib.rs                             (现有，导出 catalog + stories)
  snapshots/                           (现有 6 个 PNG，保留)

crates/devtools/floom-testkit/
  src/
    lib.rs                             (现有 TestApp，保留)
    clock.rs                           (新增：Manual Clock，替代 SETTLE_ROUNDS 固定循环)
    artifacts.rs                       (新增：JUnit/产物/Skip Reason 最小契约)
  tests/
    testkit.rs                         (现有 11 tests，保留)
    clock.rs                           (新增：Manual Clock 测试)

crates/devtools/floom-snapshot/
  src/
    lib.rs                             (现有，保留)
    tolerance.rs                       (新增：Tolerance{Channel, PerMille} 像素容差)
  tests/
    golden.rs                          (现有，保留)
    pixel_golden.rs                    (现有，保留)
    tolerance.rs                       (新增：容差测试)

crates/system/floom-accuracy/
  examples/
    snapshot.rs                        (现有，保留)

examples/
  floom-showcase/                      (保留，增加 --no-default-features 最小模式文档)
  floom-native-plugin/                 (保留)
  ... (其他平台示例保留，不移动)
```

不新增 `demos/`、`tests/`、`stories/` 顶级目录；不新增 workspace。

### 2.2 Crate 边界（保持不变）

- 根工作空间 51 个 crate 不变。
- `floom-testkit`、`floom-snapshot`、`floom-gallery`、`floom-accuracy` 保持 `devtools` 定位，`publish = false`（gallery）或工作空间内部依赖。
- 不将 `floom-ui` 卫星工作空间并入根工作空间。

### 2.3 Feature 边界

- `floom-showcase` default=`gallery` 保留，但文档必须给出 `--no-default-features` 最小构建命令（13.9 MB vs 20.4 MB）。
- `floom-gallery` `default = []` 保留，全部 feature 显式开启。
- `floom-probe` 的 `required-features = ["real"]` 建议改为可见特征或移至平台 smoke，避免 `cargo build` 不可见 breakage（Stage 5 可选改进）。

---

## 3. 分阶段迁移清单（Stage 4 起，待用户确认）

### Stage 4：架构确认（本文件）

- 交付：本提案 + Stage 1 三份审计文档。
- 验收：用户审查并确认目标架构、目录、分阶段顺序。
- 不修改代码。

### Stage 5：Examples 体系实施

| 任务 | 验收命令 |
|---|---|
| `floom-showcase` 文档补充 `--no-default-features` 最小构建命令 | `cargo build --release -p floom-showcase --no-default-features` 成功，体积 ~13.9 MB |
| 确认 `docs/examples.md` 表与 `run-golden-examples.sh` 列表、`docs_parity.rs` 三方一致（现已通过） | `cargo test -p floom --test docs_parity` 全绿 |
| `floom-probe` 可见性评估（改为可见特征或移至平台 smoke） | `cargo build -p floom-probe` 能编译，或文档说明其 device-gated 性质 |

### Stage 6：Testkit / Runner 实施

| 任务 | 验收命令 |
|---|---|
| 在 `floom-testkit` 内增加 `clock.rs`（Manual Clock：固定起点、`advance(d)`/`frame()` 推进，代码用 `cx.now()` 而非真时钟） | `cargo test -p floom-testkit --test clock` 新增测试全绿 |
| 动画/定时测试改用 Manual Clock，替代 `SETTLE_ROUNDS=64` 固定循环 | 现有 `settle` 相关测试不回退，新增 clock 测试覆盖动画 |
| 增加最小产物契约：JUnit XML 可选输出、Skip Reason、失败产物目录、运行平台/renderer 元数据 | `cargo test -p floom-testkit` 可输出 JUnit；Skip 有原因 |
| 补充 `AccessInfo` 丰富状态（焦点/展开/选中/忙碌/忙碌等）供语义断言 | `floom-testkit` 新增断言测试 |

### Stage 7：Story / Gallery / Snapshot 整合

| 任务 | 验收命令 |
|---|---|
| 在 `floom-gallery` 内增加 `stories.rs` 元数据注册表，每个条目引用 catalog fixture（不复制 UI） | `cargo test -p floom-gallery` 全绿；每个 story id 与 catalog id 一一对应 |
| Gallery、Headless Test、Snapshot Test 通过 story id 复用同一场景创建逻辑 | 同一 `id` 在 `catalog()` 和 `stories()` 中同时存在，不重复定义 |
| 像素容差 `Tolerance{Channel, PerMille}` + 平台分基准（字体差异下容差） | `cargo test -p floom-snapshot --test tolerance` 全绿；失败写 `*-actual.png` |
| 禁止普通 CI 自动覆盖 Golden 基准；仅 `UPDATE_SNAPSHOTS=1` 显式更新 | `UPDATE_SNAPSHOTS=1 cargo test -p floom-snapshot` 可重录；普通 `cargo test` 不修改金样 |

### Stage 8：Platform / E2E / Benchmark

| 任务 | 验收命令 |
|---|---|
| Web（wasm32-unknown-unknown）编译与测试入 CI | `rustup target add wasm32-unknown-unknown`；CI 新增 wasm 作业 |
| TUI CI 覆盖 | `floom-platform-tui/examples/hello.rs` 纳入 CI |
| 平台测试 Skip 机制统一（需哪些工具链/设备/模拟器，未满足即 Skip + 原因） | `cargo test -p floom-platform-<plat>` 缺 SDK 时输出 Skip 原因并退出码 0 |
| 性能基准单主机基线不进 CI，归档数字 + 人工复核 | `scripts/check-perf-budgets.sh` 保持 local，P7 探针继续无阈值 |

### Stage 9：CI / Gate / 文档一致性

| 任务 | 验收命令 |
|---|---|
| 清理 `docs_parity.rs` 注释中的旧路径（`docs/2.0/EXAMPLES.md` → `docs/examples.md` 等） | `cargo test -p floom --test docs_parity` 仍全绿 |
| `docs/performance.md` bench 表补充缺失的 2 组（`floom-animation::frame_rates`、`floom-widgets-data::virtual_rows` 等） | 文档表与实际 11 个 bench 目标一致 |
| 更新根 README、`examples/README.md`、`docs/testing/`、`docs/platforms.md` 的运行命令 | 文档命令可复制执行 |
| 单一事实源：如确认需要，以代码/结构化元数据生成 Examples/Gallery/门禁列表，不维护多份手工清单 | `docs_parity.rs` 风格门禁覆盖新增元数据 |

---

## 4. 每个阶段的验收命令汇总

| 阶段 | 命令 | 预期 |
|---|---|---|
| Stage 0（现状） | `git status --short`、`git branch --show-current`、`git log -5 --oneline` | 工作区干净或仅有用户已有改动 |
| Stage 1（审计） | `cargo fmt --all -- --check`、`cargo test --offline --workspace --exclude floom-platform`、`scripts/run-golden-examples.sh`、`scripts/check-gate-paths.sh`、`scripts/check-test-assertions.sh`、`scripts/check-gate-parity.sh` | 全通过（已验证） |
| Stage 5 | `cargo build --release -p floom-showcase --no-default-features`、`cargo test -p floom --test docs_parity` | 成功，体积 ~13.9 MB，三方一致 |
| Stage 6 | `cargo test -p floom-testkit`、`cargo test -p floom-testkit --test clock` | 全绿，Manual Clock 测试通过 |
| Stage 7 | `cargo test -p floom-gallery`、`cargo test -p floom-snapshot`、`cargo test -p floom-snapshot --test tolerance`、`UPDATE_SNAPSHOTS=1 cargo test -p floom-snapshot` | 全绿，容差测试通过，显式更新可重录 |
| Stage 8 | `rustup target add wasm32-unknown-unknown && cargo check -p floom-platform-web --target wasm32-unknown-unknown`、`cargo test -p floom-platform-tui --example hello` | Web 可编译，TUI 有 CI 入口 |
| Stage 9 | `cargo test -p floom --test docs_parity`、`scripts/check-gate-parity.sh`、`scripts/check-gate-paths.sh` | 全通过，文档命令真实可执行 |

---

## 5. 明确不做什么（与 m01512 一致）

1. 不新增 `demos/`、`tests/`、`stories/` 顶级目录。
2. 不新增与 `cargo test` 并行的 `floom test` 测试 runner。
3. 不将 `floom-ui` 卫星工作空间并入根工作空间。
4. 不为每个简单示例创建独立 Cargo Package。
5. 不把所有示例塞进单一庞大 Showcase。
6. 不为形式新增 JUnit/产物依赖，只做有实际价值的产物。
7. 不照搬 NSGo/MyGo 的目录结构或字符串选择器 DSL。
8. 不修改公共 Widget API，除非有明确证据和用户确认。
9. 不自动覆盖 Golden 基准。
10. 不删除现有平台能力。

---

## 6. 阶段一验收（Stage 0–3）

- 只读审计完成，未修改任何业务代码或目录结构。
- 四份文档均已生成：`examples-tests-inventory.md`、`examples-tests-competitor-analysis.md`、`examples-tests-audit.md`、`examples-tests-proposal.md`（本文件）。
- 基线验证已执行并全部通过。
- 各失败已归类，未修改无关代码。

Stage 1–3 到此结束，等待用户审查架构提案并进入 Stage 4 确认。
