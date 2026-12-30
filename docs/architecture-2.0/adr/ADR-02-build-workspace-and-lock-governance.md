# ADR-02 — Build Workspace, Lock Lifecycle and Patch Integration Governance

| 项 | 值 |
|---|---|
| ADR | ADR-02 |
| Status | **APPROVED / OWNER REVIEW APPROVED** |
| Owner Review Status | **APPROVED — STAGE 2A ACCEPTED; STAGE 3 AUTHORIZED** |
| 日期 | 2026-12-31 |
| Draft 创建基线 | `28884e1fb42cf5fc8270306d886b4302f36a4dc1` |
| Owner Review / Stage 2A 验证基线 | `fad44adb508af8fe86a1f66d30845ee23f5e1ae7` |
| Owner 批准 / Stage 3 授权基线 | `d2ea758ccecc4d3149b71752ed07dd9d804f3497` |
| 授权依据 | Owner 已批准本 ADR，并授权 Stage 3 最小整改；范围与实施结果见 §15，不包含 workspace 重构、依赖升级、vendor fork 更新或供应链政策变更 |
| 关联 Phase 1 项 | `BLD-01`、`VND-01`、`DEP-03`、`DEP-02`、`ADR-08`（相关提案） |
| 关联记录 | [BLD-01 Scope & Owner Decision](../bld-01-scope-and-owner-decision.md)（含 Stage 2A 结果）、[DEP-01 Final Disposition Review](../dep-01-final-disposition-review.md)、[C3 Cross-track Evidence Intake](../c3-cross-track-evidence-intake.md)、[GAP-21 C3 Evidence Intake](../gap-21-c3-evidence-intake.md) |

> **状态声明**：Owner 已将本 ADR 更新为 **APPROVED / OWNER REVIEW APPROVED**，并接受 Stage 2A 证据，同时保留 V1 UI 离线验证阻塞和 V2 真实 TSX 生成流程未验证的限制。Stage 3 最小整改已授权，实施结果见 §15；ADR-02 批准不等于所有技术实现已完成。Phase 1 / Phase 2 原始记录保持不修改。

## 证据标记

本文使用以下标记区分内容性质：

- **【已确认事实】**：来自当前仓库 manifest、CI 配置或已提交治理记录的静态事实。
- **【已批准历史政策】**：此前 Owner 已批准的原则或方向，不等于 BLD-01 已完成。
- **【已批准政策方向】**：Owner 在 Stage 2A 授权时明确冻结的政策方向；不是 Stage 3 实施授权。
- **【Stage 2A 证据】**：在临时 detached worktree / 临时文件中获得的验证结果；不等同于 build、test 或运行时证据。
- **【待 Owner 决策】**：本 ADR 中仍开放的最终批准或 Stage 3 授权事项。
- **【待技术验证 / 未验证】**：尚未通过所需验证，或受环境/授权限制未能确认的事项。

## 1. Context and Problem Statement

### 1.1 已确认的仓库事实

- 根 workspace 在 `Cargo.toml:8-17` 排除 `crates/vendor`、`crates/ecosystem`、`examples/floom-tsx-app` 与 `examples/floom-plugin-demo`；根成员不包含 satellite 与 vendor workspace。
- 当前主要独立 workspace 包括：
  - 根 workspace：`Cargo.toml`；
  - Editor workspace：`crates/ecosystem/floom-editor/Cargo.toml:1-3`，resolver `"3"`，成员为 `floom-editor` 与三个 examples；
  - UI workspace：`crates/ecosystem/floom-ui/Cargo.toml`；
  - Plugins workspace：`crates/ecosystem/plugins/Cargo.toml:5-7`，resolver `"3"`；
  - Vendor fork workspace：`crates/vendor/floem-winit/Cargo.toml:1-4`，resolver `"2"`。
- 除主要 workspace 外，插件示例和生成型 TSX 应用也存在独立 workspace manifest；它们不应被默默视作主要 workspace 的同一生命周期。
- 当前受 Git 跟踪的 lock 文件为：根 `Cargo.lock`、`crates/ecosystem/floom-ui/Cargo.lock`、`crates/ecosystem/plugins/Cargo.lock`。
- `crates/ecosystem/floom-editor/Cargo.lock` 当前被 `crates/ecosystem/floom-editor/.gitignore:2` 的 `/Cargo.lock` 忽略；本地存在旧文件不等于仓库中有受控 lock。
- `crates/vendor/floom-winit-ohos/Cargo.lock` 与插件示例 lock 被 `.gitignore` 忽略；生成型 TSX 应用 `.floom/run/Cargo.lock` 位于被忽略的生成目录。
- 根、Editor、UI 三处声明同一组 `[patch."https://github.com/lapce/winit"]`：
  - `Cargo.toml:213-216`
  - `crates/ecosystem/floom-editor/Cargo.toml:41-44`
  - `crates/ecosystem/floom-ui/Cargo.toml:78-81`
- 三处当前物理路径一致，均指向 `crates/vendor/floem-winit` 下的同一组 package；当前未发现自动 patch parity 检查脚本或测试。
- 生成型 TSX 应用 manifest 会生成包含绝对路径的同类 patch；该 manifest 不被 Git 跟踪，其生成结果与受控 manifest 的一致性尚无自动检查。生成来源为 `crates/app/floom-cli/src/run_app.rs:535-580` 的 `forwarded_patches`，其中将根 manifest 的 patch 路径转为绝对路径。
- Plugin workspace 中有 22 个 `build.rs` / `cc` 原生构建链；它们属于既有资产，不是本 ADR 要删除或重写的对象。
- CI 当前存在分散的多 workspace 入口：`ci-plugins.yml` 包含 plugins 矩阵（macOS/Linux）及 `ecosystem-check`（UI/Editor 测试与 lint）；`ci-core.yml` 的 `cargo-deny` 仅以根图为范围；`scripts/gate.sh` 也包含 ecosystem 与 plugin 检查。当前没有单一入口覆盖所有 workspace、所有平台和所有供应链检查。
- `deny.toml` 明确声明其范围为根 workspace graph，不包含 `crates/vendor/*`、`crates/ecosystem/*`。
- DEP-01C2 已对 Editor workspace 的 Cargo dependency feature resolution 做过 A–E 隔离验证并获得 Owner 接受；该验证仅证明 feature graph 解析，不代表 build、test 或运行时通过。

### 1.2 问题陈述

BLD-01 的治理对象是构建可复现性与多 workspace 边界，而不是重复审计依赖内容。当前缺少一份冻结政策来统一回答：

1. 哪些 workspace 需要独立管理，构建入口和职责如何划分；
2. 每个 workspace 的 `Cargo.lock` 应跟踪、忽略还是由消费者生成；
3. `--locked` 与离线解析在哪些 workspace、哪些验收场景中必须成立；
4. 重复 `[patch]` 声明如何保持一致性，是否采用单一来源或自动 parity 检查；
5. 多 workspace 的构建入口、CI 与 gate 如何记录覆盖缺口，避免“绿色但未覆盖”；
6. resolver/feature 解析结果在后续变更中如何保护；
7. BLD-01 与 ADR-08、VND-01、DEP-03、GAP-21 的职责如何避免重叠。

【已批准历史政策】OD-08/OD-09 已批准供应链可见性与 vendor/plugin 资产治理方向；Phase 1 ledger 将 BLD-01 标为 Refactor，要求 Owner + ADR。它们提供政策方向，但尚未形成 BLD-01 关闭结论。

## 2. Goals / Non-goals

### Goals

1. 定义多 workspace 的构建拓扑、所有权边界和构建入口治理框架。
2. 为每个 workspace 的 `Cargo.lock` 生命周期提供明确政策与验收要求。
3. 定义 lock 新鲜度、`--locked` 可复现性和离线解析的政策边界。
4. 为重复 patch 声明定义自动 parity 治理要求，避免静默漂移。
5. 建立多 workspace 构建、CI 和 gate 覆盖的记录边界，识别缺口而不伪造覆盖。
6. 记录 resolver / feature resolution 约束，避免后续构建政策变更引入未解释的 feature 合并。
7. 明确 ADR-02 与 ADR-08、VND-01、DEP-03、GAP-21、BLD-01 的分界。

### Non-goals

- 不合并或拆分任何 workspace。
- 不删除、重写或替换 22 个 plugin `build.rs` / `cc` 原生构建链。
- 不替换、更新或同步 vendor fork。
- 不升级、删除或统一重复依赖。
- 不修改 `deny.toml`、advisory ignore、许可证政策或风险接受政策。
- 不重做 DEP-01C2 feature graph 验证，不把 feature 解析结果当作 build/test 证据。
- 不执行 Stage 3 配置整改、产品实现、PoC、build、test 或 benchmark。
- 不生成、刷新或修改任何 tracked `Cargo.lock`、manifest、`.gitignore`、patch、CI、gate 或源码。
- 不在本 ADR 中决定 VND-01 的上游同步、补丁维护或 fork 替换政策。

## 3. Workspace Topology and Ownership

### 3.1 当前拓扑【已确认事实】

| 工作区 | Manifest / 现状 | 当前 lock 状态 | 主要角色 |
|---|---|---|---|
| Root | `Cargo.toml`，resolver `"3"`；排除 vendor/ecosystem 等 | `Cargo.lock` 受 Git 跟踪 | SDK、核心 crate 与根 examples 的构建 |
| Editor | `crates/ecosystem/floom-editor/Cargo.toml:1-3`，resolver `"3"`；含 3 个 examples | `Cargo.lock` 被 `.gitignore` 忽略；本地可能存在 | 独立编辑器 workspace 与 examples |
| UI | `crates/ecosystem/floom-ui/Cargo.toml`，resolver `"2"`，独立 workspace | `Cargo.lock` 受 Git 跟踪 | 设计系统 kits 与 galleries |
| Plugins | `crates/ecosystem/plugins/Cargo.toml`，resolver `"3"` | `Cargo.lock` 受 Git 跟踪；部分示例 lock 被忽略 | 能力插件与平台原生链 |
| Vendor fork | `crates/vendor/floem-winit/Cargo.toml:1-4`，resolver `"2"` | 未发现受控 `Cargo.lock`；相邻 `floom-winit-ohos` lock 被忽略 | 上游 fork 资产，受 VND-01 管理 |
| Generated / example workspaces | 插件示例、生成型 TSX 应用等独立 manifest | 多数被忽略或为生成文件 | 示例/消费者构建，需单独声明边界 |

### 3.2 所有权边界

- **ADR-02**：定义构建拓扑、lock 生命周期、patch 集成、构建入口与 CI 覆盖的架构政策。
- **BLD-01**：在 Owner 批准范围内落实构建/依赖可复现性治理。
- **VND-01**：持有 vendor fork 与上游同步/补丁维护/替换政策；ADR-02 只定义 Floom 如何引用和校验该资产。
- **GAP-21 / ADR-08**：持有供应链可见性、deny/advisory/许可证与风险接受范围。
- **DEP-03**：持有重复依赖、版本差异与 advisory 治理。
- **PLG / ADR-04（关联）**：持有插件构建与 IDL 兼容边界；ADR-02 不替代其决策。

【已批准政策方向】保留现有“根 + 独立 satellite + vendor workspace”拓扑，不合并或拆分为统一 workspace；各 workspace 保留独立构建入口，并建立统一覆盖矩阵（见 §7）。

## 4. Cargo.lock Lifecycle Policy

### 4.1 已批准的各 workspace 政策矩阵【已批准政策方向】

| Workspace | 已批准方向 | 证据 / 实施边界 |
|---|---|---|
| Root | `Cargo.lock` 保持 Git 跟踪 | 当前事实；V1 受控 lock 离线 `--locked` 解析通过 |
| Editor | 目标为 Git 跟踪 `Cargo.lock`；实施前必须通过 V1 | V1 在临时干净 worktree 中生成 lock 后可通过 `--locked --offline` metadata；实际修改 `.gitignore` 与跟踪 lock 需要另外的 Stage 3 授权 |
| UI | `Cargo.lock` 保持 Git 跟踪 | 当前事实；V1 离线解析受缓存缺失阻塞，见 §5.2 |
| Plugins | `Cargo.lock` 保持 Git 跟踪 | 当前事实；V1 受控 lock 离线 `--locked` 解析通过 |
| Vendor | 独立交由 VND-01，不纳入 Floom 统一 lock 生命周期 | ADR-02 仅管理调用方 `[patch]` 引用与 parity；不修改 vendor lock 策略 |
| Generated / Examples | 建立独立 manifest 清单，按生成与消费者角色定义；不自动套用主要 workspace 策略 | 清单与角色分类记录于 §7 矩阵；实际纳入检查/生成后检查属于后续授权事项 |

### 4.2 实施边界

上述政策方向是 Owner 已冻结的方向，不是已经执行的配置修改。当前仍不修改 Editor `.gitignore`、不新增或提交 Editor `Cargo.lock`、不修改插件示例或生成型 manifest 的 lock 行为。V1 的临时 lock 只存在于临时 detached worktree，验证后删除，不复制回主工作区。

## 5. Multi-workspace `--locked` Reproducibility

### 5.1 已批准政策方向【已批准政策方向】

- Root / UI / Plugins / Editor 的正式 CI 与验收使用 `--locked`。
- 专门的离线可复现性验证使用 `--locked --offline`。
- 不要求所有日常开发和普通 CI 作业离线。
- 缺失或过期的受控 lock 不允许由正式验证任务静默更新；验证必须失败并报告，而不是自动刷新 lock。
- 所有验证必须区分：依赖解析、`--locked` 检查、`--offline` 检查、build、test 与运行时行为；不得把其中一项扩大解释为其他项。

### 5.2 Stage 2A V1 隔离验证结果【Stage 2A 证据】

V1 在基于 `fad44adb508af8fe86a1f66d30845ee23f5e1ae7` 的临时 detached worktree 中执行；未使用网络，未刷新主工作区或任何 tracked lock，未运行 build/test。

| 对象 | 命令 / 条件 | 结果 | 限制 |
|---|---|---|---|
| Root | `cargo metadata --offline --locked --manifest-path Cargo.toml` | 通过（exit 0）；497 packages / 51 workspace members | 仅 metadata 解析；不证明 build/test |
| UI | `cargo metadata --offline --locked --manifest-path crates/ecosystem/floom-ui/Cargo.toml` | 阻塞（exit 101）：`failed to download 'yeslogic-fontconfig-sys v6.0.1'`，`attempting to make an HTTP request, but --offline was specified` | 缓存缺失导致无法完成离线解析；未改为在线模式，不能判定受控 lock 本身失败或通过 |
| Plugins | `cargo metadata --offline --locked --manifest-path crates/ecosystem/plugins/Cargo.toml` | 通过（exit 0）；271 packages / 22 workspace members | 仅 metadata 解析；不证明 build/test |
| Editor | 干净 worktree 初始无 lock；`cargo generate-lockfile --offline --manifest-path crates/ecosystem/floom-editor/Cargo.toml`，随后 `cargo metadata --offline --locked --manifest-path crates/ecosystem/floom-editor/Cargo.toml` | 离线生成 374 packages（lock 3787 行，临时文件），随后 metadata 通过（exit 0）；378 packages / 4 workspace members | 证明临时 lock 可生成并在临时 worktree 中 `--locked` 解析；不证明实际跟踪变更已获授权，也不证明 build/test |
| Vendor | 临时 worktree 中检查 vendor 目录 | `crates/vendor/floem-winit/Cargo.lock` 与 `crates/vendor/floom-winit-ohos/Cargo.lock` 均不存在；未执行 Floom 统一 lock 生命周期测试 | 保持 VND-01 独立边界 |

V1 结论为 **PARTIALLY VERIFIED**：Root / Plugins / Editor 的隔离 metadata 验证通过，UI 因离线缓存缺失未验证；Vendor 不做统一 lock 验证。UI 的 blocker 是环境缓存，不是已确认的 lock 缺陷；不得将该结果写成 UI 通过，也不得据此自动在线下载或修改 lock。

## 6. Patch Integration and Parity Policy

### 6.1 已批准政策方向【已批准政策方向】

- 批准“多处声明 + 自动 parity 检查”，不要求引入单一事实来源生成机制。
- parity 检查范围：Root、Editor、UI，以及生成型 TSX manifest 的生成后检查。
- 必须能够区分并报告：
  1. 声明缺失；
  2. 目标路径漂移；
  3. 目标 package identity 不一致；
  4. 重复或多余声明；
  5. 有意批准的例外（必须由 Owner 单独记录，不能静默排除）。
- 不能静默排除生成型 manifest；如果确有例外，必须有 Owner 记录的适用范围、理由和复核条件。
- 检查的正式实现位置、语言、接入 gate/CI 的入口和失败策略属于 Stage 2A 时未选定的实施机制（§11）；已在 Stage 3 授权实施，结果见 §15。

### 6.2 Stage 2A V2 隔离验证结果【Stage 2A 证据】

V2 使用 `/tmp` 中的一次性 Python 检查脚本与临时 fixtures，未保存到正式仓库、未接入 CI/gate。正例使用当前 Root/Editor/UI manifest 及现有生成型 TSX manifest 的副本；负例在临时副本上构造。未运行真实 TSX 生成器或 build。

| 用例 | 观察结果 |
|---|---|
| 正例：Root / Editor / UI | 无问题；三处 `[patch."https://github.com/lapce/winit"]` 规范化后指向相同 vendor 目标，package identity 一致（`floem-winit`、`floem-winit-core`、`dpi`） |
| 正例：生成型 TSX manifest 副本 | 无问题；绝对路径规范化后与受控 vendor 目标一致 |
| 负例：删除 Editor 声明 | 检测到 3 个缺失声明 |
| 负例：UI 路径改为其他 vendor 目录 | 检测到目标路径漂移与 package identity 不一致 |
| 负例：合成错误 package identity 的 dpi 目标 | 检测到路径漂移与 package identity 不一致 |
| 负例：增加多余声明 | 检测到多余声明 |
| 负例：重复声明 key | TOML 解析失败被报告为重复/无效声明 |
| 负例：生成型 manifest 绝对路径漂移 | 检测到目标路径差异与 package identity 不一致 |
| 例外机制测试 | 显式批准的例外被单独报告，不混同为静默通过 |

V2 证明该检查逻辑能区分上述五类问题；**未证明**真实 TSX 生成流程已接入检查，也未证明正式仓库存在 parity 检查脚本或 CI/gate 接线。生成型 manifest 目前仅有来源静态检查（`run_app.rs` 的 `forwarded_patches`）与临时 fixture 验证，真实生成后检查仍为【待技术验证 / 未验证】。

## 7. Build Entry and CI Coverage Boundaries

### 7.1 已批准政策方向【已批准政策方向】

- 保留各 workspace 独立构建入口。
- 建立统一的构建、测试、lint、lock、平台与供应链覆盖矩阵，用于记录已覆盖和未覆盖事项。
- 不引入统一 wrapper 或基于变更路径的自动触发机制。
- 覆盖矩阵是治理记录，不能用“某个 job 绿色”替代对未覆盖 workspace/平台/check 的明确声明。

### 7.2 Stage 2A V3 静态覆盖矩阵【Stage 2A 证据】

V3 只做静态检查，未运行 CI、build、test 或平台构建。完整矩阵记录在 [BLD-01 Scope & Owner Decision](../bld-01-scope-and-owner-decision.md) 的 Stage 2A 章节；关键结论如下：

| 范围 | 当前 CI / gate 覆盖 | 明确缺口 |
|---|---|---|
| Root workspace | `ci-core.yml` 的 3-OS fmt/clippy/build/test、MSRV、bundles、wasm、GPU、cargo-deny；`scripts/gate.sh` 的 fmt/clippy/test/doc/platform/gpu 等 | 除 `ios-simulator-smoke` 的 `cargo build --package=floom-cli --locked` 外，主要 Root 验证未使用 `--locked`；未使用 `--offline`；deny 仅根图 |
| Editor workspace | `ci-plugins.yml` ecosystem-check 的 macOS 测试/clippy；fmt job 与 gate 覆盖 fmt；gate ecosystem 测试/clippy | CI 功能测试/clippy 仅 macOS；无 `--locked`/`--offline`；未纳入 cargo-deny |
| UI workspace | `ci-plugins.yml` ecosystem-check 的 macOS 全 feature 测试/clippy；fmt；gate ecosystem 测试/clippy | CI 功能验证仅 macOS；无 `--locked`/`--offline`；未纳入 cargo-deny |
| Plugins workspace | `ci-plugins.yml` plugins 的 macOS/Linux fmt/test/clippy；`ci-platform.yml` 的 Android/iOS/OHOS 交叉检查；gate plugins 与 Android/iOS/Windows/OHOS 交叉检查 | 无 `--locked`/`--offline`；未纳入 cargo-deny；Windows 插件臂在 CI 无对应 cross job（仅本地 gate 覆盖）；插件示例未构建/测试 |
| Vendor `floem-winit` workspace | 作为 Root patch 目标被 Root 构建间接编译；无独立 workspace 命令 | 无独立 fmt/clippy/test/check；无受控 lock；deny 范围不含独立 vendor workspace；归 VND-01 边界 |
| Vendor `floom-winit-ohos` | `ci-platform.yml` OHOS job 对 `crates/vendor/floom-winit-ohos/Cargo.toml` 执行 `cargo check --target aarch64-unknown-linux-ohos` | 无 `--locked`/`--offline`；无 gate 对应独立检查？静态检查显示 gate 未调用该 vendor manifest；lock 被忽略；未纳入 cargo-deny |
| Plugin examples（22 个 `example/Cargo.toml`） | `plugin-template` 检查要求 manifest 与 `src/main.rs` 存在；部分示例有 ignored lock | 未作为 workspace 构建/测试/lint；无 `--locked`/`--offline`；无独立 CI 覆盖率；不自动套用主 workspace lock 政策 |
| Plugin demo（`examples/floom-plugin-demo` 及 `demo`） | 根 workspace exclude；未发现 CI/gate 构建或测试引用 | 未构建/测试；无 lock 政策；无 `--locked`/`--offline`；deny 未覆盖 |
| Generated TSX app（`examples/floom-tsx-app/.floom/run`） | 根 exclude；`.floom/` ignored；现有生成 manifest 的 patch 路径有来源代码检查与 V2 fixture 验证 | 未作为正式 workspace 构建/测试；无生成后 parity 接线；无 `--locked`/`--offline`；无 deny 覆盖 |
| Test fixtures（CLI / DSL） | 由对应测试运行时使用；被 `.gitignore` 忽略的生成/测试支持目录 | 非产品 workspace；不纳入统一构建/CI/deny 矩阵 |

### 7.3 边界说明

- 现有 CI/gate 已覆盖部分多 workspace 的功能与交叉检查，因此不能声称“完全没有多 workspace CI”；但当前没有单一命令或单一记录证明所有 workspace、平台与供应链检查均已覆盖。
- `deny.toml` 的根图范围以及其未覆盖 satellite/vendor 的事实是 GAP-21 / ADR-08 的治理对象，不在本 ADR 中直接修改；本 ADR 不新增 advisory ignore、不修改许可证政策。
- 矩阵中的缺口均为后续 Stage 3 或 ADR-08 轨道的输入，不代表已授权修复。

## 8. Resolver / Feature Resolution Constraints

### 8.1 已确认事实与约束

- 【已确认事实】根、Editor、UI、Plugins 当前使用 resolver `"3"`（UI 为 `"2"`，vendor workspace 为 `"2"`）；具体以各 manifest 当前值为准。
- 【已确认事实】DEP-01C2 曾在隔离环境中验证 Editor workspace 五种解析上下文（A–E）的 Cargo dependency feature resolution，Owner 接受结论为 `RESOLVED / VERIFIED`；验证范围仅限 feature resolution，不代表 build/test/运行时通过。
- 【已确认事实】C2 报告记录共享依赖关键 feature 集合在 B–E 中一致、没有额外 workspace-wide 合并差异；非阻塞观察包含多版本 package、`bitflags` 1.3.2/2.13.2、`syn` 2/3 与 `dpi 0.1.2` 的双 package identity。
- 【已批准政策方向】[ADR-09](ADR-09-runtime-default-dependency-closure-feature-boundary.md) 已 **APPROVED**，持有 Runtime 默认依赖闭包、TSX / Editor feature 边界；ADR-02 不重新决定 Runtime feature 边界，只记录 workspace、lock、patch 变更对该边界的影响评估。
- 【已确认事实】上述 C2 观察不授权升级、删除、统一依赖或修改 patch；它们属于 GAP-21 / DEP-03 / VND-01 的后续治理输入。

### 8.2 变更保护

- 不重开或重做 DEP-01C2；其状态保持 `RESOLVED / VERIFIED`。
- 未来任何改变 workspace 成员、resolver、patch 集成、lock 生命周期或 feature 边界的行动，必须先做是否可能改变共享 feature 集合的影响评估。
- 实际重新验证需要另行授权，不能默认包含在 ADR-02 或 Stage 3 中。
- 若更改 lock 政策或 workspace 结构，验收至少应说明是否影响共享依赖 feature 集合；不得把“feature resolution 无冲突”扩大解释为“build/test/运行时已验证”。
- 不把重复依赖或双 package identity 当作 BLD-01 的修复目标；如涉及依赖政策，转交 DEP-03 / GAP-21 / VND-01。

## 9. Security and Supply-chain Boundary with ADR-08

### 9.1 职责分界

- **ADR-08**：供应链可见性、deny/advisory/许可证、风险接受、覆盖范围政策。
- **GAP-21**：总体供应链治理缺口与证据可见性。
- **BLD-01 / ADR-02**：提供 workspace、lock、patch 与构建入口事实，确保构建可复现性；不决定风险接受或依赖替换。

### 9.2 已批准历史政策与当前缺口

- 【已批准历史政策】OD-08：供应链可见性覆盖根/卫星/vendor/插件构建链/独立 lock；advisory ignore 需风险记录与复核；不自动删除或升级依赖。
- 【已批准历史政策】OD-09：保留 vendor fork 与 22 个 plugin 原生构建链；建立上游同步、补丁记录、兼容验证和构建失败策略；无兼容证据前不替换、合并或删除。
- 【已确认事实】ADR-08 当前不存在；OD-08/OD-09 的批准不等于 ADR-08 已建立；创建 ADR-08 需要单独 Owner 授权。
- 【已确认事实】当前 `deny.toml` 范围是根图，不覆盖独立 satellite/vendor；这是 GAP-21 / ADR-08 的治理对象，不是 ADR-02 可以直接修改的配置。
- 【Stage 2A 证据】V3 静态矩阵记录了 deny/advisory 当前仅覆盖 Root graph；该缺口未在 Stage 2A 修复，仍归 GAP-21 / ADR-08。

### 9.3 边界约束

本 ADR 不修改 `deny.toml`、不新增 advisory ignore、不改变许可证政策、不声明供应链合规已完成。若 BLD-01 / ADR-02 的整改需要扩展 deny 覆盖或改变风险接受，必须先在 GAP-21 / ADR-08 轨道另行决策。

## 10. Vendor Boundary with VND-01

- 【已确认事实】`crates/vendor/floem-winit` 是独立 workspace（resolver `"2"`），通过多处 `[patch]` 被根、Editor、UI 引用；当前未发现该 workspace 的受控 lock。
- 【已确认事实】邻近的 `crates/vendor/floom-winit-ohos` 是独立 package manifest，当前存在被 `.gitignore` 忽略的本地 `Cargo.lock`；`ci-platform.yml` 仅对其执行 OHOS cross `cargo check`。
- 【已批准历史政策】Phase 1 `VND-01` 为 **Keep**：保留 vendor fork 与相关资产；其上游同步、补丁记录、兼容验证与替换政策由 VND-01 负责。该历史文本语义保持不变，不修改 Phase 1 Ledger。
- 【已确认事实】C3 证据 X-02 已同时登记为 BLD-01 / VND-01 输入；证据接收不代表 patch parity 或 vendor 治理已完成。
- 【已批准政策方向】Vendor fork、上游同步、补丁更新和替换属于 VND-01；ADR-02 只管理调用方的 `[patch]` 引用与 parity。VND-01 上游同步与 fork 更新继续暂缓，不因 ADR-02 的 Stage 2A 验证而启动。
- 边界：ADR-02 不修改 vendor fork、不决定上游同步节奏、不替换或删除 fork；BLD-01 只验证/记录 patch 引用一致性及构建可复现性要求。vendor 的 lock 生命周期不纳入 Floom 统一 lock 政策。

## 11. Selected Policy Directions vs Unselected Mechanisms

### 11.1 已选定（已批准政策方向）

| 议题 | 已批准方向 |
|---|---|
| Lock 生命周期 | Root / UI / Plugins 保持受控；Editor 目标为受控，实施前需通过 V1 且实际变更需 Stage 3 授权；Vendor 交 VND-01；Generated / Examples 建立独立清单，不自动套用主要策略 |
| 锁定解析 | 正式 CI/验收使用 `--locked`；专门离线验证使用 `--locked --offline`；不要求所有日常工作离线；缺失/过期受控 lock 不得静默更新 |
| Patch parity | 多处声明 + 自动 parity 检查；范围含 Root/Editor/UI 与生成型 TSX 生成后检查；必须区分缺失、路径漂移、package identity、重复/多余、Owner 例外 |
| 构建入口 | 保留各 workspace 独立入口；建立统一覆盖矩阵；不引入统一 wrapper 或路径触发机制 |
| Resolver / feature | 不重开 DEP-01C2；ADR-09 持有 Runtime feature 边界；ADR-02 记录变更影响评估 |
| Vendor / 供应链 | Vendor fork 与同步归 VND-01；ADR-08/GAP-21 负责 deny/advisory/许可证与风险接受；VND-01 继续暂缓 |

### 11.2 Stage 2A 时点未选定机制（已由 Stage 3 授权收敛）

以下为 Stage 2A 时点尚未选定的问题；Owner 已在 Stage 3 授权中选定最小实施范围，实施结果见 §15。

- Stage 3 是否以及何时修改 Editor `.gitignore` 并提交其 `Cargo.lock` 跟踪变更。
- parity 检查的正式脚本位置、实现语言、数据模型、生成型 TSX 生成后检查的接入点与失败策略。
- 生成型/示例 manifest 的具体清单格式、角色分类和例外审批表单。
- 覆盖矩阵的维护方式、更新入口，以及是否将任何缺口转为 CI/gate 修复。
- CI/验收引入 `--locked` 的具体文件与作业改造；专门离线验证作业的接线。
- UI 离线缓存缺失的补充验证方式，以及是否需要在获得授权后补齐。
- 风险接受记录的具体范围、理由、责任人和复核条件（如涉及供应链风险则转 ADR-08 / GAP-21）。

## 12. Owner Decisions (Resolved)

以下 Stage 2A 时点问题已由 Owner 裁定并记录；实施结果见 §15：

1. Stage 2A 的 V1–V3 证据 **ACCEPTED**，但保留限制：UI V1 离线解析因缺少缓存 **NOT VERIFIED**；V2 真实 TSX 生成流程未验证，生成后 parity 检查须在临时输出目录执行且不得覆盖用户数据或主仓库文件；V3 覆盖缺口不因本 ADR 自动修复。
2. ADR-02 已从 Draft 变更为 **APPROVED / OWNER REVIEW APPROVED**。
3. Stage 3 最小整改已授权：Editor `Cargo.lock` 纳入 Git 跟踪；多处 patch 声明自动 parity 检查；受控 workspace 的正式 CI/gate 使用 `--locked`；Generated TSX manifest 生成后 parity 检查接入。未授权 workspace 重构、依赖升级、vendor fork 更新、供应链政策变更或全局 `--offline`。
4. V3 覆盖缺口、UI 离线验证补充、Windows 插件 CI 覆盖、Vendor OHOS 独立检查保留为后续治理输入；不改变 VND-01 / GAP-21 / DEP-03 状态。

## 13. Acceptance Criteria

### 13.1 ADR-02 本身的接受条件

**Owner 裁定：已满足并批准（见 §12、§15）。** 以下条件作为记录保留：

- Owner 完成对 Stage 2A 证据的审阅，并对 §12 的剩余事项作出明确裁定；
- 已确认事实、历史政策、已批准政策方向、Stage 2A 证据、未验证事项和未授权实施机制保持可区分；
- 职责边界获得批准，未复制或替代 ADR-08 / VND-01 / DEP-03 / GAP-21；
- 状态从 `DRAFT / OWNER DIRECTIONS ACCEPTED / PENDING STAGE 2A EVIDENCE AND FINAL OWNER APPROVAL` 变更为正式批准只能由 Owner 明确裁定；
- 不把本 Draft 中任何未选定机制描述成已实施；
- 证据载体至少包括：Owner 决策记录（本 ADR 与 BLD-01 记录）、V1–V3 验证报告（BLD-01 Stage 2A 章节）、必要的实际 CI/gate 输出（若后续授权实施）、风险接受记录（范围、理由、责任人、复核条件；供应链风险由 ADR-08/GAP-21 持有）。

### 13.2 未来 BLD-01 关闭的前置条件【待 Owner 决定】

若 Owner 未来要求关闭 BLD-01，至少应满足：

1. 每个纳入范围的 workspace 的 lock 生命周期已有明确决定并记录；
2. 若需要 `--locked --offline`，有对应验证证据且明确干净 checkout 与已有本地 ignored lock 的区别；UI 的未验证项已有补充证据或被明确接受/记录；
3. patch parity 方案已选定并通过正例/负例验证，真实生成型 TSX 的生成后检查已落地或残余风险被正式接受；
4. 多 workspace 构建入口、CI/gate 与 deny 覆盖矩阵已记录，缺口已归属对应治理轨道；
5. 未改变 22 个 plugin 原生构建链、vendor fork、依赖版本或 supply-chain 风险接受，除非另有单独授权；
6. 未把 feature resolution 验证扩大为 build/test/runtime 结论；
7. Owner 明确批准 BLD-01 状态更新或关闭。

## 14. Consequences and Migration Considerations

- **若 Stage 3 将 Editor lock 改为受控**：需要单独批准 `.gitignore` 与 lock 文件变更；干净 checkout 行为、CI `--locked` 行为和相关发布流程会改变；在授权前不得生成或提交 lock。
- **若 UI 离线解析需要补充验证**：在缓存可用或获准的隔离环境中继续使用 `--locked --offline`；不得以在线解析替代并宣称离线验证通过。
- **若实施 patch parity 检查**：可能新增脚本、测试或 gate/CI 接线；需评估生成型 TSX 的生成后检查、例外记录与失败阻断方式。
- **若保留独立构建入口**：需要维护覆盖矩阵并明确缺口；若未来增加统一入口或路径触发，需另行决策并评估 CI 成本。
- **若扩展 `--locked` 要求**：可能增加 CI 时间和 lock 更新维护；锁文件更新应与依赖/补丁变更审批联动。
- **与 VND-01 / ADR-08 的接口**：本 ADR 只定义边界和证据输入；vendor fork 更新、advisory 风险接受、deny 扩展不在本 ADR 自动生效。
- **Stage 3 迁移结果**：Owner 已授权并记录的最小整改见 §15；未改变 workspace 成员、resolver、vendor fork、依赖版本、deny 配置或 22 个 plugin 原生构建链。UI V1 离线验证限制保留。

## 15. Stage 3 Owner Authorization and Implementation Record

**授权基线**：`d2ea758ccecc4d3149b71752ed07dd9d804f3497`（`main`，工作区干净）。**记录日期**：2026-12-31。

**Owner 授权范围（仅限）**：ADR-02 批准与 BLD-01 Stage 3 记录；Editor `Cargo.lock` 纳入 Git 跟踪；patch parity 检查器与正负例；Generated TSX manifest 生成后检查接入；`scripts/gate.sh`、`scripts/gate-ci-map.txt`、`.github/workflows/ci-core.yml`、`.github/workflows/ci-plugins.yml` 的 `--locked` 与 parity 接线。不包含 workspace 重构、依赖升级、vendor fork 更新、供应链政策变更、完整 build/test 或远端推送。

**实施结果**：

- **ADR-02 状态**：APPROVED / OWNER REVIEW APPROVED；Stage 2A 证据已验收，V1 UI 离线阻塞与 V2 真实 TSX 生成流程未验证限制保留。
- **Editor Cargo.lock**：已从 `crates/ecosystem/floom-editor/.gitignore` 移除 `/Cargo.lock`；在当前 manifest 基线上以 `cargo generate-lockfile --offline` 生成（Cargo 1.99.1，锁定 374 packages，lock 3787 行，4 workspace members）；`cargo metadata --offline --locked` 通过（metadata 378 packages / 4 members）。
- **Patch parity 检查器**：新增 `scripts/check-patch-parity.py`，覆盖 Root / Editor / UI / generated manifest 的缺失、路径漂移、package identity、重复/无效声明、多余声明与显式 Owner 例外；`python3 scripts/tests/test_check_patch_parity.py` 9 项正负例通过。
- **Generated TSX 检查**：`crates/app/floom-cli/src/run_app.rs` 在写入生成 manifest 后调用正式 parity 检查器；本次未授权完整 build，仓库无现成 CLI 可执行文件，因此真实 TSX 生成链验证保持 **NOT VERIFIED / OPEN**，不得声称已通过真实生成链。
- **CI / gate**：`scripts/gate.sh` 增加 `patch-parity` 检查并将现有正式 Cargo 验收命令增加 `--locked`；`scripts/gate-ci-map.txt` 将 `patch-parity` 映射到 `CI core (Architecture dependency boundaries)`；`ci-core.yml` 增加 patch parity step 并为现有 Cargo 验收命令增加 `--locked`；`ci-plugins.yml` 为现有 Cargo 命令增加 `--locked`。未使用全局 `--offline`，未修改 deny.toml、advisory ignore 或 UI/Plugins/Root Cargo.lock。
- **保留限制**：UI V1 离线解析因缺少 `yeslogic-fontconfig-sys v6.0.1` 保持 **NOT VERIFIED**，未修改 UI lock；真实 TSX 生成链未验证；V3 覆盖缺口仍归 GAP-21 / ADR-08。
- **状态**：BLD-01 Stage 3 **PARTIALLY COMPLETED**；BLD-01 Overall **OPEN**（等待 Stage 4 Owner 验收）；VND-01 仍暂缓；GAP-21 / DEP-03 保持原状态；DEP-01 保持 PARTIALLY COMPLETED / OPEN。

## 证据来源

- [BLD-01 Scope & Owner Decision](../bld-01-scope-and-owner-decision.md)（Stage 1 范围 + Stage 2A 验证结果）
- [DEP-01 Final Disposition Review](../dep-01-final-disposition-review.md)
- [C3 Cross-track Evidence Intake](../c3-cross-track-evidence-intake.md)
- [GAP-21 C3 Evidence Intake](../gap-21-c3-evidence-intake.md)
- [ADR-09 — Runtime Default Dependency Closure / Feature Boundary](ADR-09-runtime-default-dependency-closure-feature-boundary.md)
- [Phase 1 Ledger](../phase-1-audit/keep-refactor-replace-remove-ledger.md)
- [Phase 1 Dependency Audit](../phase-1-audit/dependency-audit.md)
- [Phase 2 Owner Closure](../phase-2-reconciliation/owner-closure.md)
- [Phase 2 Adjustment Proposals](../phase-2-reconciliation/adjustment-proposals.md)
- 当前仓库静态配置：`Cargo.toml`、`crates/ecosystem/floom-editor/Cargo.toml`、`crates/ecosystem/floom-editor/.gitignore`、`crates/ecosystem/floom-ui/Cargo.toml`、`crates/ecosystem/plugins/Cargo.toml`、`crates/vendor/floem-winit/Cargo.toml`、`crates/vendor/floom-winit-ohos/Cargo.toml`、`crates/app/floom-cli/src/run_app.rs`、`deny.toml`、`.github/workflows/ci-core.yml`、`.github/workflows/ci-plugins.yml`、`.github/workflows/ci-platform.yml`、`scripts/gate.sh`
