# ADR-02 — Build Workspace, Lock Lifecycle and Patch Integration Governance

| 项 | 值 |
|---|---|
| ADR | ADR-02（Draft） |
| Status | **DRAFT / PENDING OWNER REVIEW** |
| Owner Review Status | **PENDING** |
| 日期 | 2026-12-31 |
| 基线 HEAD | `28884e1fb42cf5fc8270306d886b4302f36a4dc1` |
| 授权依据 | Owner 2026-12-31 启动 BLD-01 独立治理轨道，授权 Stage 1 范围冻结及创建 ADR-02 Draft；未授权 Stage 2、Stage 3、PoC 或产品实现 |
| 关联 Phase 1 项 | `BLD-01`、`VND-01`、`DEP-03`、`DEP-02`、`ADR-08`（相关提案） |
| 关联记录 | [BLD-01 Scope & Owner Decision](../bld-01-scope-and-owner-decision.md)、[DEP-01 Final Disposition Review](../dep-01-final-disposition-review.md)、[C3 Cross-track Evidence Intake](../c3-cross-track-evidence-intake.md)、[GAP-21 C3 Evidence Intake](../gap-21-c3-evidence-intake.md) |

> **状态声明**：本文件为 **DRAFT / PENDING OWNER REVIEW**。文中所有选项均为待决方案，不代表已选定、已批准或已实施。本文不授权 lock 生成或刷新、workspace/patch/CI/deny 修改、技术验证、PoC 或产品实现。Stage 2 尚未授权。

## 证据标记

本文使用以下标记区分内容性质：

- **【已确认事实】**：来自当前仓库 manifest、CI 配置或已提交治理记录的静态事实。
- **【已批准历史政策】**：此前 Owner 已批准的原则或方向，不等于 BLD-01 已完成。
- **【待 Owner 决策】**：本 ADR 中保留的开放选项，尚无选定方案。
- **【待技术验证】**：未来需要 Stage 2 或单独授权验证才能确认的事项。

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
- 生成型 TSX 应用 manifest 会生成包含绝对路径的同类 patch；该 manifest 不被 Git 跟踪，其生成结果与受控 manifest 的一致性尚无自动检查。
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

【已批准历史政策】OD-08/OD-09 已批准供应链可见性与 vendor/plugin 资产治理方向；Phase 1 ledger 将 BLD-01 标为 Refactor，要求 Owner + ADR。它们提供政策方向，但尚未形成 ADR-02 政策或 BLD-01 关闭结论。

## 2. Goals / Non-goals

### Goals

1. 定义多 workspace 的构建拓扑、所有权边界和构建入口治理框架。
2. 为每个 workspace 的 `Cargo.lock` 生命周期提供可比较的选项和验收要求。
3. 定义 lock 新鲜度、`--locked` 可复现性和离线解析的候选政策边界。
4. 为重复 patch 声明定义 parity 治理选项，避免静默漂移。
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
- 不执行 Stage 2、Stage 3、PoC、build、check、test、benchmark 或 `cargo tree` / `cargo metadata`。
- 不生成、刷新或修改任何 `Cargo.lock`、manifest、`.gitignore`、patch、CI、gate 或源码。
- 不在本 ADR 中决定 VND-01 的上游同步、补丁维护或 fork 替换政策。

## 3. Workspace Topology and Ownership

### 3.1 当前拓扑【已确认事实】

| 工作区 | Manifest / 现状 | 当前 lock 状态 | 主要角色 |
|---|---|---|---|
| Root | `Cargo.toml`，resolver `"3"`；排除 vendor/ecosystem 等 | `Cargo.lock` 受 Git 跟踪 | SDK、核心 crate 与根 examples 的构建 |
| Editor | `crates/ecosystem/floom-editor/Cargo.toml:1-3`，resolver `"3"`；含 3 个 examples | `Cargo.lock` 被 `.gitignore` 忽略；本地可能存在 | 独立编辑器 workspace 与 examples |
| UI | `crates/ecosystem/floom-ui/Cargo.toml`，独立 workspace | `Cargo.lock` 受 Git 跟踪 | 设计系统 kits 与 galleries |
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

【待 Owner 决策】是否保持现有“根 + 独立 satellite + vendor workspace”拓扑不变；是否要求一个统一构建入口，还是保留多个入口但建立强制覆盖矩阵；是否将插件示例/生成型 workspace 纳入正式构建政策。

## 4. Cargo.lock Lifecycle Options

### 4.1 按 workspace 评估的决策矩阵

【待 Owner 决策】不假设所有 workspace 采用同一策略。

| Workspace | 当前事实 | 待决问题 |
|---|---|---|
| Root | lock 受 Git 跟踪 | 是否保持跟踪；CI/验收是否要求 `--locked --offline`；离线解析是否正式要求 |
| Editor | lock 被 `.gitignore` 忽略；本地旧 lock 可能导致 `--locked` 失败；干净检出可能无 lock | 是否改为跟踪 lock；是否由消费者/构建入口生成；如何定义干净检出验收；是否要求离线生成/解析 |
| UI | lock 受 Git 跟踪 | 是否保持跟踪；是否与根使用同一验收规则；是否要求 `--locked --offline` |
| Plugins | workspace lock 受跟踪；插件示例 lock 被忽略 | workspace 与示例是否分别定义生命周期；CI 是否要求 `--locked`；示例生成如何保证可复现 |
| Vendor | 独立 workspace；未发现受控 lock；相邻 `floom-winit-ohos` lock 被忽略 | 是否由 Floom 锁定，还是视为上游/调用方责任；如何在边界测试中证明一致 |

### 4.2 候选方案【待 Owner 决策】

**方案 A：每个需要可复现构建的 workspace 跟踪自己的 lock**

- 优点：干净 checkout 的解析和 `--locked` 行为明确；审计对象可见。
- 代价：每次依赖或 workspace 变更可能产生多 lock 更新；需要管理重复 patch 与跨 lock 版本差异；可能增加 CI/提交流程成本。
- 未决：是否适用于 Editor、Plugins 示例、vendor；是否需要刷新策略与变更审批。

**方案 B：允许有意忽略 lock，由消费者或构建入口生成**

- 优点：适合作为库发布的 satellite，减少受控 lock 的维护负担；保持消费者按自身解析选择版本。
- 代价：干净 checkout 的解析可能随时间变化，`--locked` 不成立；需要定义生成入口、离线依赖与验收方式；更难证明构建可复现。
- 未决：哪些 workspace 属于此类；生成是否必须在 CI/发布前执行；如何防止本地 stale lock 被误用。

**方案 C：混合策略，按 workspace 角色明确例外**

- 优点：根/应用型 workspace 与库型 satellite 可采用不同生命周期，避免“一刀切”。
- 代价：必须有清晰的覆盖矩阵、例外记录和验收规则；否则容易退化为默认忽略或责任不清。
- 未决：每个 workspace 的角色分类、允许的例外、CI 校验边界。

**方案 D：其他方案**

- 需明确适用 workspace、lock 生成/跟踪责任、`--locked` 行为和失败处理；在 Owner 批准前不纳入。

### 4.3 当前政策状态

以上方案均**未选定**。特别是 Editor lock 的处理必须先于具体“刷新/生成 lock”动作决策；不得把本地 ignored lock 的过期误写为仓库受控 lock 的过期。任何 lock 文件或 `.gitignore` 修改都需要 Owner 单独授权。

## 5. Multi-workspace `--locked` Reproducibility

### 5.1 已确认事实与限制

- 【已确认事实】Editor 当前没有受 Git 跟踪的 `Cargo.lock`；此前审计发现的 `--locked --offline` 失败发生在本机存在 ignored lock 的情境。干净 checkout 与本地环境行为可能不同。
- 【已确认事实】根、UI、Plugins 有受控 lock，但本轮只读审查没有验证它们在干净 checkout 中的当前 `--locked` 状态。
- 【已确认事实】多 workspace 各自解析，根 workspace 的 lock 不会自动约束 satellite；patch 声明也必须在每个声明它的 workspace 内一致。
- 【待技术验证】不同 workspace 在目标环境中的 `--locked --offline` 结论、missing lock 与 stale lock 的具体失败模式，需要 Stage 2 的 V1 验证后才能确定。

### 5.2 候选政策【待 Owner 决策】

1. **强制 `--locked --offline`**：对所有纳入构建验收的 workspace 要求受控 lock 且可离线锁定解析。
2. **按 workspace 分类要求**：应用/发布入口强制 `--locked --offline`；库型 workspace 允许生成 lock，但必须记录生成与验证方法。
3. **仅在线/生成式验证**：不强制 `--locked`，仅记录解析结果；需要说明如何满足可复现性要求及其风险。
4. **其他**：必须说明适用边界和证据。

无论选择哪种政策，未来验收都必须明确区分：

- “能够解析当前工作区的 lock”与“能够从干净 checkout 复现解析”；
- 离线解析与在线解析；
- 依赖解析、build、test 和运行时行为。

### 5.3 与 CI 的关系

CI 是否使用 `--locked`、是否在每个 workspace 执行、是否允许生成 lock，均属于【待 Owner 决策】。现有 CI 覆盖不等于政策已经决定；不得从现有 workflow 反推所有 workspace 已满足 `--locked` 要求。

## 6. Patch Integration and Parity Options

### 6.1 已确认事实

- 【已确认事实】根、Editor、UI 三处重复声明同一组 `[patch."https://github.com/lapce/winit"]`，当前物理路径一致。
- 【已确认事实】当前没有自动 patch parity 检查或测试。
- 【已确认事实】生成型 TSX manifest 也会生成绝对路径的同类 patch，且不被 Git 跟踪；它可能成为未纳入 parity 的漂移入口。
- 【已批准历史政策】OD-09：保留 vendor fork 与相关构建资产；VND-01 继续负责 fork 资产本身。
- 【待技术验证】V2 需要验证 parity 检查对缺失、路径漂移、重复声明和解析到不同 package identity 的检测能力；不要求通过完整 build 证明。

### 6.2 候选方案【待 Owner 决策】

**方案 A：单一事实来源**

- 由一个受控源生成或统一管理 patch 声明，各 workspace 消费同一来源。
- 优点：从结构上减少漂移；缺点：需要引入生成机制或维护入口，可能与 Cargo workspace 独立解析、生成型 manifest 和发布打包流程产生耦合；需定义生成物是否受控及失败模式。

**方案 B：多处声明 + 自动 parity 检查**

- 保留根/Editor/UI 各自声明，增加自动检查比较规范化路径、package key、目标 package 与一致性。
- 优点：改动较小，不改变现有 workspace 边界；缺点：仍需维护重复声明，检查必须覆盖生成型 manifest 或明确其边界，且检查接入 gate/CI 需要授权。

**方案 C：按 workspace 边界定义有限例外**

- 对某些生成型或消费者 workspace 明确不纳入 parity，但记录适用边界、验证责任与失败处理。
- 优点：避免为生成物引入不必要约束；缺点：如果边界定义不清，可能成为漂移盲区。

**方案 D：其他方案**

- 必须说明适用范围、单一事实来源或校验方式、CI/gate 接入点、失败行为和验收证据；在 Owner 批准前不实施。

### 6.3 当前政策状态

以上方案均**未选定**。本次不修改 patch 路径，不创建检查脚本，不将生成型 TSX manifest 纳入或排除；所有决定留在本 Draft 的 Open Owner Decisions 中。

## 7. Build Entry and CI Coverage Boundaries

### 7.1 已确认事实

- 【已确认事实】根 workspace 不包含 `crates/ecosystem` 与 `crates/vendor`。
- 【已确认事实】`ci-plugins.yml` 包含 plugins 矩阵（macOS、Linux）与 `ecosystem-check`（UI/Editor 测试、clippy）；`scripts/gate.sh` 也包含 ecosystem 与 plugin 检查。
- 【已确认事实】`ci-core.yml` 的 `cargo-deny` 当前对根 workspace 执行；`deny.toml` 声明的范围仅是根图。
- 【已确认事实】现有 CI 和 gate 已覆盖部分多 workspace 测试/lint，因此不能声称“完全没有多 workspace CI”；但覆盖入口分散，且不覆盖所有 workspace、平台或供应链检查。
- 【已确认事实】当前没有单一命令或单一记录证明“所有 workspace 的 build/test/lint/lock/deny 覆盖矩阵”。
- 【待技术验证】V3 应静态建立该覆盖矩阵；若未来要声称某平台或某 workspace 的构建已覆盖，需要对应证据，不能用其他平台或根 workspace 结果替代。

### 7.2 候选入口政策【待 Owner 决策】

1. **保留独立入口 + 强制覆盖矩阵**：各 workspace 继续在各自入口构建/测试，但以受控矩阵记录命令、平台、checks 与缺口。
2. **增加统一聚合入口**：提供一个 wrapper 聚合各 workspace 检查，但不合并 workspace 本身；需要定义失败聚合、超时、平台矩阵和 CI 成本。
3. **按变更路径触发**：根据改动路径触发相关 workspace 检查；需要解决路径与依赖关系维护、默认分支合并队列覆盖问题。
4. **其他**：需说明覆盖定义和验收证据。

### 7.3 边界

- CI 覆盖政策属于 ADR-02 / BLD-01；deny/advisory 覆盖范围属于 ADR-08 / GAP-21，不能由 ADR-02 自行扩展。
- 不要求在本 ADR 中新增或修改任何 CI 文件；未来任何配置改动都需要 Stage 3 的单独授权。
- 对现有 CI 缺口（例如 plugins 矩阵当前仅 macOS/Linux）只记录为【待 Owner 决策】/【待技术验证】，不在本 Draft 中宣布补齐。

## 8. Resolver / Feature Resolution Constraints

### 8.1 已确认事实

- 【已确认事实】根、Editor、UI、Plugins 当前使用 resolver `"3"`；vendor workspace 使用 resolver `"2"`。
- 【已确认事实】DEP-01C2 曾在隔离环境中验证 Editor workspace 五种解析上下文（A–E）的 Cargo dependency feature resolution，Owner 接受结论为 `RESOLVED / VERIFIED`；验证范围仅限 feature resolution，不代表 build/test/运行时通过。
- 【已确认事实】C2 报告记录共享依赖关键 feature 集合在 B–E 中一致、没有额外 workspace-wide 合并差异；非阻塞观察包含多版本 package、`bitflags` 1.3.2/2.13.2、`syn` 2/3 与 `dpi 0.1.2` 的双 package identity。
- 【已确认事实】这些观察不授权升级、删除、统一依赖或修改 patch；它们属于 GAP-21 / DEP-03 / VND-01 的后续治理输入。

### 8.2 约束与变更保护【待 Owner 决策】

- 不重开 DEP-01C2 审计；后续任何改变 workspace 成员、resolver、patch 集成、lock 生命周期或 feature 边界的行动，必须评估是否需要新的 feature graph 证据。
- 后续政策不得把“feature resolution 无冲突”扩大解释为“build/test/运行时已验证”。
- 若更改 lock 政策或 workspace 结构，验收至少应说明是否影响共享依赖 feature 集合；如需重新验证，必须单独授权，不能默认包含在 Stage 2 或 Stage 3。
- 不把重复依赖或双 package identity 当作 BLD-01 的修复目标；如涉及依赖政策，转交 DEP-03 / GAP-21。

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

### 9.3 边界约束

本 ADR 不修改 `deny.toml`、不新增 advisory ignore、不改变许可证政策、不声明供应链合规已完成。若 BLD-01 / ADR-02 的整改需要扩展 deny 覆盖或改变风险接受，必须先在 GAP-21 / ADR-08 轨道另行决策。

## 10. Vendor Boundary with VND-01

- 【已确认事实】`crates/vendor/floem-winit` 是独立 workspace（resolver `"2"`），通过多处 `[patch]` 被根、Editor、UI 引用；当前未发现该 workspace 的受控 lock。
- 【已批准历史政策】VND-01 为 **Keep**：保留 vendor fork 与相关资产；其上游同步、补丁记录、兼容验证与替换政策由 VND-01 负责。
- 【已确认事实】C3 证据 X-02 已同时登记为 BLD-01 / VND-01 输入；证据接收不代表 patch parity 或 vendor 治理已完成。
- 【待 Owner 决策】ADR-02 是否仅定义“调用方如何一致引用 vendor fork”，还是也定义 vendor workspace 的 lock/验收边界；VND-01 的上游同步与 fork 更新是否继续保持延后。

边界：ADR-02 不修改 vendor fork，不决定上游同步节奏，不替换或删除 fork；BLD-01 只验证/记录 patch 引用一致性及构建可复现性要求。

## 11. Options and Trade-offs

下表汇总主要开放选项；**均未选定**。

| 议题 | 候选方向 | 主要收益 | 主要代价/风险 |
|---|---|---|---|
| Lock 生命周期 | 全部跟踪 / 允许忽略并生成 / 按角色混合 | 明确性、低维护或灵活性的不同组合 | 多 lock 维护、干净检出不可复现或例外管理复杂 |
| `--locked` 复现 | 强制所有 / 按 workspace 分类 / 仅记录解析 | 可复现保证强度不同 | CI 成本、库型 workspace 适用性、离线依赖要求 |
| Patch parity | 单一来源 / 重复声明+检查 / 有限例外 | 结构上防漂移或不改现有 workspace | 生成机制耦合、检查维护、例外盲区 |
| 构建/CI 入口 | 独立入口+矩阵 / 统一 wrapper / 路径触发 | 低侵入或使用体验更好 | 覆盖碎片化、CI 成本、维护复杂度 |
| Vendor 边界 | 调用方锁定 / vendor workspace 纳入验收 / 独立资产边界 | 清晰划分 VND-01 与 BLD-01 | 边界不清可能重复治理或留下解析盲区 |
| 变更保护 | 仅 policy 记录 / 变更时按需验证 / 固定验证门槛 | 成本与保证强度不同 | 过重流程或证据漂移 |

任何选择都需要 Owner 明确授权，并说明验收证据、失败模式、适用边界和不做什么。

## 12. Open Owner Decisions

以下问题均为 **OPEN**，尚无选定答案：

1. 是否接受 ADR-02 的职责边界，并继续以 BLD-01 作为执行轨道？
2. 根、Editor、UI、Plugins、vendor workspace 各自采用哪种 lock 生命周期？是否允许不同策略？
3. Editor `Cargo.lock` 应改为跟踪、由消费者/构建入口生成，还是继续忽略？如继续忽略，如何定义干净 checkout 的可复现性与验收？
4. 哪些 workspace 必须使用 `--locked`？离线解析是否为正式验收要求？如何处理缺失 lock 与 stale lock？
5. Patch parity 采用单一事实来源、多处声明 + 自动检查、有限例外还是其他方案？生成型 TSX manifest 是否纳入检查？
6. 是否将 parity 检查接入 gate / CI？若接入，使用哪个入口和失败策略？
7. 多 workspace 构建入口采用独立入口 + 覆盖矩阵、统一 wrapper、路径触发还是其他？是否补齐当前 CI 覆盖缺口？
8. 是否将 vendor workspace 纳入 Floom 的 lock/验收边界，还是保持为 VND-01 独立资产、由调用方锁定？
9. ADR-08 / GAP-21 需要从 BLD-01 接收哪些证据？是否授权扩展 deny 覆盖（需另行授权，不在本 ADR 决定）？
10. VND-01 的后续上游同步与 fork 更新是否继续延后，直至 ADR-02 边界冻结？
11. 是否授权 Stage 2 的 V1–V3 验证？最低验证集合是否接受为 V1 lock 复现性、V2 patch parity 正负例、V3 覆盖矩阵？
12. 是否批准本 ADR-02 在后续阶段定稿；Draft 当前不授权任何实施或配置修改。

## 13. Acceptance Criteria

### 13.1 ADR-02 本身的接受条件

- Owner 明确审阅并选择 Open Owner Decisions 中的政策选项；
- 已确认事实、历史政策、待决选项和待验证事项保持可区分；
- 职责边界获得批准，未复制或替代 ADR-08 / VND-01 / DEP-03 / GAP-21；
- 状态从 `DRAFT / PENDING OWNER REVIEW` 变更为正式批准只能由 Owner 明确裁定；
- 不把本 Draft 中任何选项描述成已实施。

### 13.2 未来 BLD-01 关闭的前置条件【待 Owner 决定】

若 Owner 未来要求关闭 BLD-01，至少应满足：

1. 每个纳入范围的 workspace 的 lock 生命周期已有明确决定并记录；
2. 若需要 `--locked --offline`，有对应 Stage 2 验证证据且明确干净 checkout 与已有本地 ignored lock 的区别；
3. patch parity 方案已选定并通过正例/负例验证，或残余风险被正式接受；
4. 多 workspace 构建入口、CI/gate 与 deny 覆盖矩阵已记录，缺口已归属对应治理轨道；
5. 未改变 22 个 plugin 原生构建链、vendor fork、依赖版本或 supply-chain 风险接受，除非另有单独授权；
6. 未把 feature resolution 验证扩大为 build/test/runtime 结论；
7. Owner 明确批准 BLD-01 状态更新或关闭。

## 14. Consequences and Migration Considerations

- **若 Editor lock 改为受控**：需要单独批准 `.gitignore` 与 lock 文件变更；干净 checkout 行为、CI `--locked` 行为和相关发布流程会改变；不得在未授权时生成或提交 lock。
- **若 Editor lock 继续忽略**：需要定义生成入口、离线依赖、CI 与验收规则；否则本地 stale lock 与干净 checkout 的差异仍会造成不可复现。
- **若采用 patch parity 检查**：可能新增脚本、测试或 gate/CI 接线；需评估检查是否覆盖面生成型 TSX manifest，以及失败时如何阻断。
- **若保留独立构建入口**：需要维护覆盖矩阵并明确缺口；若增加统一入口，需管理失败聚合和 CI 成本。
- **若扩展 `--locked` 要求**：可能增加 CI 时间和 lock 更新维护；锁文件更新应与依赖/补丁变更审批联动。
- **与 VND-01 / ADR-08 的接口**：本 ADR 只定义边界和证据输入；vendor fork 更新、advisory 风险接受、deny 扩展不在本 ADR 自动生效。
- **当前无迁移动作**：Stage 1 仅创建本 Draft 与 BLD-01 范围记录；Stage 2 未授权，Stage 3 未授权；没有 lock、manifest、patch、CI、gate、deny 或源码变更。

## 证据来源

- [BLD-01 Scope & Owner Decision](../bld-01-scope-and-owner-decision.md)
- [DEP-01 Final Disposition Review](../dep-01-final-disposition-review.md)
- [C3 Cross-track Evidence Intake](../c3-cross-track-evidence-intake.md)
- [GAP-21 C3 Evidence Intake](../gap-21-c3-evidence-intake.md)
- [Phase 1 Ledger](../phase-1-audit/keep-refactor-replace-remove-ledger.md)
- [Phase 1 Dependency Audit](../phase-1-audit/dependency-audit.md)
- [Phase 2 Owner Closure](../phase-2-reconciliation/owner-closure.md)
- [Phase 2 Adjustment Proposals](../phase-2-reconciliation/adjustment-proposals.md)
- 当前仓库静态配置：`Cargo.toml`、`crates/ecosystem/floom-editor/Cargo.toml`、`crates/ecosystem/floom-editor/.gitignore`、`crates/ecosystem/floom-ui/Cargo.toml`、`crates/ecosystem/plugins/Cargo.toml`、`crates/vendor/floem-winit/Cargo.toml`、`deny.toml`、`.github/workflows/ci-core.yml`、`.github/workflows/ci-plugins.yml`、`scripts/gate.sh`
