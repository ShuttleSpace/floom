# ADR-08 — Supply Chain Visibility and Risk Acceptance Governance

| 项 | 值 |
|---|---|
| ADR | ADR-08 |
| Status | **APPROVED** |
| Owner Review Status | **APPROVED** |
| Owner Approval Date | 2026-12-31 |
| 日期 | 2026-12-31 |
| 创建基线 | `c172fec3966079f723480a51b0ac58333f132a5e` |
| 授权依据 | Owner `AUTHORIZED — ADR-08 DOCUMENT DRAFTING ONLY`（2026-12-31）；Final Owner Approval：`APPROVED — ADR-08 SUPPLY-CHAIN GOVERNANCE`（2026-12-31） |
| 授权范围 | 起草与最终批准范围见 §8；不授权 PoC-SUP-01、产品实现、供应链技术整改或其他治理轨道启动 |
| 关联 Phase 1 项 | `GAP-21`（供应链）、`VND-01`、`DEP-03`、`BLD-01`、`DEP-01` |
| 关联 Owner 决策 | `OD-08`、`OD-09`（已批准供应链治理原则）；`OD-10`（已批准阶段授权与授权门禁） |
| 关联记录 | [Gap Register](../phase-2-reconciliation/gap-register.md)、[Owner Closure](../phase-2-reconciliation/owner-closure.md)、[ADR/PoC & Owner Decisions](../phase-2-reconciliation/adr-poc-and-owner-decisions.md)、[Adjustment Proposals](../phase-2-reconciliation/adjustment-proposals.md)、[GAP-21 C3 Evidence Intake](../gap-21-c3-evidence-intake.md)、[C3 Cross-track Evidence Intake](../c3-cross-track-evidence-intake.md)、[ADR-02](./ADR-02-build-workspace-and-lock-governance.md)、[BLD-01 Final Closeout](../bld-01-final-closeout-review.md)、[DEP-01 Final Disposition](../dep-01-final-disposition-review.md) |

> **状态声明**：本文已由 Owner 于 2026-12-31 正式批准为 **`APPROVED — ADR-08 SUPPLY-CHAIN GOVERNANCE`**，批准范围为经 Independent Owner Review 和 Post-Revision Verification 的供应链治理原则及政策框架。文中标记为 `PENDING OWNER DECISION` 的事项仍未决定，不得解释为默认批准；本 ADR 的批准不关闭 `GAP-21`，不授权 `PoC-SUP-01`、技术实施、依赖变更、Vendor 更新或产品实现。`OD-08`、`OD-09` 提供已批准的供应链治理原则；`OD-10` 是阶段授权、批准边界以及 PoC / 产品实现 / `Replace` / `Remove` 的授权门禁，不是供应链实质政策原则。

## 证据标记

- **【已批准原则】**：来自 `OD-08`、`OD-09` 或既有 Owner 决策记录的已批准供应链治理原则，不等同于本 ADR 已批准。
- **【授权边界依据】**：来自 `OD-10` 或同等 Owner 授权记录的阶段授权、批准边界，以及 PoC / 产品实现 / `Replace` / `Remove` 门禁；不是供应链实质政策原则。
- **【已接收证据】**：Owner 已接收、但未被本 ADR 重新验证的证据条目。
- **【现有仓库事实】**：来自当前仓库或历史只读审计记录的事实，不代替本轮验证。
- **【待 Owner 决策】**：本 ADR 中尚未批准的具体政策选择，统一标记为 `PENDING OWNER DECISION`。
- **【未验证】**：当前证据无法确认，或尚未执行技术验证的事项。
- **【建议】**：供 Owner 审阅的候选方案或 PoC 范围，不是已批准政策，也不是执行授权。

## 1. Context and Problem Statement

### 1.1 已确认的缺口与证据边界

【现有仓库事实】`GAP-21` 是供应链治理缺口，Phase 2 Gap Register 记录的现状包括：

- `deny.toml` 只覆盖根 workspace graph，不覆盖 `crates/ecosystem/plugins`、`crates/ecosystem/floom-ui`、`crates/ecosystem/floom-editor` 等独立 workspace/lock；
- 历史只读审计记录了跨 target 的重复包名、advisory ignore 以及许可证/安全工具未逐包运行的问题；
- 22 个插件的 `build.rs` / `cc` 与多平台原生 SDK 构建耦合缺少统一治理；
- 既有证据不足以证明存在漏洞或许可证违规，也不足以证明供应链覆盖已经完整。

【已接收证据】`gap-21-c3-evidence-intake.md` 记录 Owner 已接收以下条目作为 `GAP-21` 范围内的证据：

| 条目 | 内容 | GAP-21 处理 | 限制 |
|---|---|---|---|
| `E-01` | 独立 workspace / `Cargo.lock` 边界 | 直接接收（Owner accepted — GAP-21 scope） | 只读静态审计；未验证当前 lock 下的可复现解析 |
| `E-02` | Editor 独立 workspace 的 deny / 供应链工具覆盖缺口 | 直接接收（Owner accepted — GAP-21 scope） | 未运行 `cargo-deny`、advisory 或逐包许可证/安全检查 |
| `E-03` | 根 / Editor 跨 lock 版本差异及证据限制 | 直接接收（Owner accepted — GAP-21 scope） | 未重新量化差异，也未验证实际解析结果 |

`E-04`（Editor `Cargo.lock` 复现问题）主责为 `BLD-01`，`E-05`（重复 vendor patch 声明）主责为 `BLD-01` 并关联 `VND-01`；二者在 GAP-21 记录中仅为交叉引用，不作为本 ADR 的独立技术验证结论。`GAP-21` 当前仍为 `OPEN`；`Remediation` 为 `NOT STARTED`；`Technical Validation` 为 `NOT PERFORMED`。

### 1.2 政策目标

ADR-08 的目标是建立一套可追溯的供应链治理政策，回答：

1. 哪些 workspace、lock、vendor fork、插件构建链和工具输出必须纳入供应链可见性范围；
2. 供应链信息如何被记录、复查和审计；
3. advisory ignore、许可证风险和其他供应链风险由谁接受、如何记录、何时复核；
4. 哪些治理边界属于本 ADR，哪些继续由 `GAP-21`、`VND-01`、`DEP-03` 或其他 ADR 负责；
5. 后续验证（包括是否以及何时授权 `PoC-SUP-01`）需要什么证据门槛。

本 ADR 不执行上述整改，不改变依赖或构建配置，也不将任何待决事项写成已批准政策。

### 1.3 与其他治理事项的区分

| 事项 | 治理对象 | 当前状态 / 边界 |
|---|---|---|
| **ADR-08** | 供应链可见性范围、风险记录与接受、例外和复核政策 | `APPROVED`；不授权实施 |
| **ADR-02 / BLD-01** | 构建 workspace、锁文件生命周期、`--locked`、patch parity 等构建治理 | `ADR-02` 已 `APPROVED / OWNER REVIEW APPROVED`；`BLD-01` 已 `CLOSED`（仅批准范围）；不重开 |
| **GAP-21** | 供应链可见性与政策缺口 | `OPEN`；`Remediation NOT STARTED`；`Technical Validation NOT PERFORMED` |
| **VND-01** | Vendor fork 保留、上游同步、补丁记录、兼容性和失败策略 | 保留 fork；当前暂缓 / 未启动；需独立 Owner 决策 |
| **DEP-03** | 重复依赖、版本差异、advisory 和许可证后续处置 | Phase 1 为 `Needs ADR/PoC`；无实施授权；需 ADR-08 与后续 Owner/PoC 决策 |
| **DEP-01** | 既有依赖闭包审计、`DEP-01B/C` 处置及跨轨道证据交接 | 整体 `PARTIALLY COMPLETED / OPEN`；已完成部分不重复执行 |

## 2. Governance Coverage Scope

【现有仓库事实】当前仓库存在根 workspace、三个主要 satellite workspace（`floom-ui`、`floom-editor`、`floom-plugins`）、vendor fork workspace 以及生成型/示例 workspace。`ADR-02` 已确认根、UI、Plugins 与 Editor 的 lock 生命周期现状；`BLD-01` Stage 3 已将 Editor `Cargo.lock` 纳入 Git 跟踪并接入 `--locked` 构建入口。以下表格区分现有证据与仍需 Owner 决定的覆盖规则。

| 对象 | 现有证据 / 事实 | 可见性限制 | 待 Owner 决定的事项 |
|---|---|---|---|
| **Root workspace** | 根 `Cargo.toml` 与根 `Cargo.lock`；根级 `deny.toml` 与 CI 根图检查存在 | 根图检查不代表 satellite、vendor 或插件构建链完整覆盖 | 根图作为强制入口的范围、失败阈值和与卫星 workspace 的统一报告方式（`PENDING OWNER DECISION`） |
| **Satellite workspaces** | `floom-ui`、`floom-editor`、`floom-plugins` 各自独立 workspace / lock；Editor lock 已由 `BLD-01` Stage 3 纳入跟踪 | `E-01`/`E-02` 仅记录边界与覆盖缺口；尚无跨全部 satellite 的逐包、逐 lock 工具证据 | 哪些 satellite 与 lock 必须纳入统一供应链台账；Generator/example workspace 是否纳入（`PENDING OWNER DECISION`） |
| **Vendor forks** | `crates/vendor/` 中的 winit fork 等是既有资产；`OD-09` 批准保留 vendor fork | 保留 fork 不等于上游同步、补丁维护或风险复核已完成 | **已批准方向（OD-09）**：建立 Vendor 上游同步、补丁记录、兼容验证和构建失败策略。**仍待 Owner 决定（`PENDING OWNER DECISION`）**：具体执行规则、责任分工、同步频率和触发条件、兼容证据标准、失败处理细则及验收方式。OD-09 对治理方向的批准不构成 `VND-01` 实施启动授权，不授权自动更新、修改或替换 Vendor forks；ADR-08 只定义治理要求。 |
| **22 个插件及原生构建链** | `crates/ecosystem/plugins` 下 22 个插件的 `build.rs` / `cc` 构建链；`OD-09` 批准保留这些链 | 多平台 SDK 与原生构建耦合缺少统一供应链治理和逐包证据 | 是否以及如何将原生构建链的依赖、工具链、许可证和构建输入纳入供应链台账；具体验证方式（`PENDING OWNER DECISION`） |
| **独立 `Cargo.lock`** | 根、UI、Plugins 与 Editor 的受控 lock；vendor、示例或生成目录中存在被忽略或生成的 lock | 只检查根 lock 会误报“完整覆盖”；历史记录中的 lock 状态不等于当前所有子目录的可复现性已证明 | 受控 / 非受控 / 生成型 lock 的分类，生成型应用 lock 的复核责任，以及 lock 差异何时触发审查（`PENDING OWNER DECISION`） |
| **`deny.toml`、advisory ignore、许可证与安全工具** | 根级 `deny.toml` 与 4 个 `RUSTSEC` ignore 的既有记录；许可证/安全工具尚未逐包运行 | 不能从根级配置推断全部 workspace 的 advisory、许可证或安全结论 | 覆盖哪些检查、工具输出如何归档、ignore 的审批与复核规则、许可证风险由谁接受（`PENDING OWNER DECISION`） |

【待 Owner 决策】上表中尚未确定的范围边界均标记为 `PENDING OWNER DECISION`。在本 ADR 获批前，不得把本表理解为新增的强制检查范围，也不得据此运行新的工具、修改配置或宣告覆盖完成。

## 3. Policy Principles

### 3.1 已批准原则

以下原则来自 `OD-08`、`OD-09` 及 Owner 决策记录，属于【已批准原则】：

1. **覆盖范围**：供应链可见性覆盖根 workspace、卫星 workspace、vendor、插件构建链和独立 lock。
2. **可追溯性**：供应链信息应可追溯到具体的 workspace、lock、依赖或构建输入及其证据来源。
3. **风险记录与复核**：advisory ignore 必须有风险记录和复核机制。
4. **保留既有资产**：保留 vendor fork 和 22 个插件原生构建链；没有兼容证据前，不替换 fork、不合并 workspace、不删除构建链。
5. **建立 Vendor 治理机制（已批准方向）**：建立 Vendor 上游同步、补丁记录、兼容验证和构建失败策略；具体执行规则、责任分工、同步频率和触发条件、兼容证据标准、失败处理细则及验收方式仍待 Owner 决定。该方向批准不构成 `VND-01` 实施启动授权，不授权自动更新、修改或替换 Vendor forks。
6. **不自动改变依赖**：不自动删除重复依赖，不自动升级依赖；不因治理政策自动改变现有构建链。
7. **工具输出不构成批准**：工具输出本身不等于 Owner 风险接受或批准。
8. **先政策后实施**：本 ADR 只定义政策；任何 PoC、实施性技术验证、依赖变更、Vendor 更新、`Replace` / `Remove` 或产品实现，均须依照适用的 Owner 授权边界另行获得明确授权。

### 3.2 尚未批准的政策规则

以下规则未由现有记录确定为最终标准，均为 `PENDING OWNER DECISION`：

- 供应链风险等级的具体分级标准、判定维度和严重度阈值；
- 是否允许授权角色代行风险接受或例外审批；例外申请、批准、记录和撤销的责任角色、授权范围和责任边界；
- advisory ignore 的必填记录字段、风险接受权限和复核周期；
- 许可证风险的接受权限、允许/拒绝分类方式和例外流程；
- 供应链证据的格式、保存位置、保留期限和审计频率；
- 检查失败时是阻断合并、阻断发布，还是仅记录为待处理；
- 生成型/示例 workspace、非受控 lock 与 vendor 上游内容的纳入方式和优先级；
- 多轨道交汇时的统一记录归属和升级到 Owner 的条件。

以上事项的具体选项见 §5；在没有 Owner 明确决定前，不得将其作为强制规则执行。

## 4. Track Responsibility Boundaries

| 轨道 / 决策 | 责任 | 与 ADR-08 的边界 |
|---|---|---|
| **ADR-02 / BLD-01** | 构建 workspace、lock 生命周期、`--locked` 可复现性、patch parity 等构建治理 | 已 `APPROVED` / `CLOSED`；ADR-08 不重开、不修改其政策，也不重复其检查项 |
| **GAP-21** | 供应链可见性与政策缺口；本 ADR 的问题来源与政策承接方 | 本 ADR 不改变 GAP-21 的 `OPEN` 状态；不宣告缺口已关闭 |
| **VND-01** | Vendor fork 保留、上游同步、补丁记录、兼容验证和构建失败策略 | ADR-08 定义供应链治理要求；VND-01 负责后续 vendor 具体治理；不自动启动或授权 VND-01 实施 |
| **DEP-03** | 重复依赖、版本差异、advisory、许可证与安全风险的后续处置 | ADR-08 提供政策边界；DEP-03 的 ADR/PoC 和技术整改仍需独立 Owner 授权，不因 ADR-08 起草而启动 |
| **DEP-01** | 既有依赖闭包审计、DEP-01A/B/C 处置与跨轨道证据交接 | 已完成的审计和交接不重复执行；C3 剩余发现已登记至其他轨道，不通过 ADR-08 重开 DEP-01 |
| **ADR-05 / ADR-06 / ADR-09** | 各自独立的安全、平台认证和运行时依赖边界政策 | 均已批准，但其 PoC 和产品实现未授权；不并入 ADR-08，不通过 ADR-08 扩大其授权 |

**明确不授权**：ADR-08 不授权任何轨道启动实施、运行 PoC、升级或删除依赖、替换 vendor fork、合并 workspace、修改插件构建链或调整 CI/门禁配置。

## 5. Risk Acceptance and Exceptions

本节【建议】供 Owner 审阅。以下选项均不构成已批准政策，最终标准一律标记为 `PENDING OWNER DECISION`。

### 5.1 风险等级与分类标准

| 选项 | 内容 | 优点 | 代价 / 待决问题 |
|---|---|---|---|
| **A. 分层分级** | 按影响范围（根 / satellite / vendor / 插件）、可利用性、是否进入产品默认路径、是否能替换或缓解，划分低 / 中 / 高风险 | 直观，便于报告和审批 | 维度和阈值需要 Owner 确定；边界案例可能争议 |
| **B. 严重度 + 范围矩阵** | 严重度分级与覆盖范围（单 workspace / 多 workspace / 产品默认路径）交叉决定处理级别 | 避免只按“重复”或“根图”误判 | 记录成本更高，需要工具支持 |
| **C. 仅记录不预分级** | 先要求完整台账和事实记录，不预设风险等级，由 Owner 按 case 决定 | 不引入未经批准的标准，最小政策负担 | 排序和批量复核效率低 |

**待决问题（`PENDING OWNER DECISION`）**：是否采用分级；由谁给出初始风险建议；哪些影响维度必须记录；是否需要统一的严重度定义。

### 5.2 例外申请与批准责任

| 选项 | 内容 | 优点 | 代价 / 待决问题 |
|---|---|---|---|
| **A. Owner 逐项批准** | 所有供应链例外和 advisory ignore 逐项由 Owner 明确批准并记录 | 权限清晰、风险可见 | Owner 负担高，可能拖延低风险例行事项 |
| **B. 有限授权角色** | Owner 授权特定角色在明确阈值内批准低风险例外，高风险仍上报 Owner | 提升例行效率 | 需要定义授权角色、额度和审计机制；当前尚无批准的角色 |
| **C. 仅允许记录后默认阻断** | 不设一般例外；例外必须单独走 Owner 决策，未例外即阻断对应检查 | 保守、减少隐性接受 | 可能阻塞既有构建；需要明确过渡期安排 |

**待决问题（`PENDING OWNER DECISION`）**：是否存在一般例外；批准角色和权限边界；例外是否按 workspace、package、advisory 或时间范围限定；谁可以撤销例外。

### 5.3 Advisory ignore 记录要求

【已批准原则】advisory ignore 必须有风险记录和复核机制。

【建议】记录至少考虑以下字段（最终必填项为 `PENDING OWNER DECISION`）：

- advisory 标识与受影响 package / version；
- 影响的 workspace、lock 和是否进入默认产品路径；
- ignore 原因、风险说明、补偿措施或无法修复原因；
- 申请人、批准人 / 角色和批准日期；
- 复核日期或复核触发条件；
- 关联证据、工具输出和撤销条件。

**待决问题（`PENDING OWNER DECISION`）**：必填字段集合、存储位置、批准人、复核周期、过期是否自动阻断、撤销记录格式。

### 5.4 许可证风险接受

| 选项 | 内容 | 优点 | 代价 / 待决问题 |
|---|---|---|---|
| **A. 逐项 Owner 接受** | 所有许可证风险由 Owner 逐项记录接受或拒绝 | 风险责任明确 | 批量许可证审查效率低 |
| **B. 规则 + 例外** | 先批准风险分类或允许范围，再由授权角色处理范围内事项，范围外上报 | 可扩展 | 需先定义分类和授权规则，当前尚未确定 |
| **C. 先形成完整台账** | 暂不设接受权限，仅要求先形成完整许可证台账并标注风险 | 避免未经批准的政策假设 | 无法在短期内给出处置结论 |

**待决问题（`PENDING OWNER DECISION`）**：许可证风险的接受权限、分类方式、是否需要法律/合规审查角色，以及“仅记录、暂不接受”的过渡安排。

### 5.5 复核周期、证据保存与撤销

| 选项 | 内容 | 优点 | 代价 / 待决问题 |
|---|---|---|---|
| **A. 固定周期** | 所有例外和 ignore 按固定周期（候选：30 / 90 / 180 天）复核 | 可预测，便于审计 | 周期长短需 Owner 选择；不同风险可能适用不同周期 |
| **B. 事件驱动 + 定期复核** | 依赖、lock、工具输出或风险状态变化时触发复核，并保留定期复核 | 更贴近风险变化 | 事件定义和触发责任需要明确，工具支持要求更高 |
| **C. 按 release / 构建节点复核** | 在发布或主要构建节点复核，不设单独固定日历周期 | 与交付节奏一致 | 可能错过节点间的新风险 |

**待决问题（`PENDING OWNER DECISION`）**：复核周期、触发事件、证据保存位置和保留期限、失效/撤销后的处理方式。

## 6. PoC-SUP-01

**Status: NOT AUTHORIZED**

【建议】以下仅为后续可能申请的验证范围与证据门槛提案，不是 PoC 授权，也不得据此创建 PoC 工程、运行工具或修改配置。

### 6.1 建议验证范围

- 对根 workspace 与三个主要 satellite workspace（`floom-ui`、`floom-editor`、`floom-plugins`）及其独立 lock 建立只读供应链台账；
- 显示跨 lock 的重复 package、版本差异、advisory 与许可证信息，并保留每个结果的来源；
- 验证工具覆盖范围能够明确区分“已覆盖”与“未覆盖”，不得只扫根图却报告完整覆盖；
- 记录 vendor fork 和 22 个插件原生构建链的可见性边界；若工具无法覆盖，必须报告为限制而不是省略；
- 验证结果只读，不合并 workspace、不升级库、不替换 fork、不自动接受 ignore。

### 6.2 建议证据门槛

后续若 Owner 授权 PoC，可考虑要求：

1. 明确的纳入范围与排除范围清单；
2. 每个纳入 workspace / lock 的检查命令、工具版本、时间与原始输出；
3. 覆盖结果和已知盲区，区分“无发现问题”与“未检查”；
4. 重复依赖、版本差异、advisory 和许可证条目的可追溯报告；
5. 风险接受和例外记录的样例（仅演示格式，不代表真实批准）；
6. 对现有构建、锁文件和 vendor 路径“未修改”的证明。

**待决问题（`PENDING OWNER DECISION`）**：是否、何时授权 PoC-SUP-01；是否使用现有工具；是否限定输出目录；PoC 的完成门槛和失败处理。

## 7. Decision Record

### 7.1 创建依据

- Owner 授权：`AUTHORIZED — ADR-08 DOCUMENT DRAFTING ONLY`，日期 2026-12-31；
- 创建基线：`c172fec3966079f723480a51b0ac58333f132a5e`（`main`）；
- 依据来源：`OD-08`、`OD-09`（供应链治理原则）；`OD-10`（阶段授权与授权门禁），以及 `GAP-21`、`BLD-01`、`DEP-01`、`VND-01`、`DEP-03` 的现有治理记录。

### 7.2 已确认原则

- 供应链可见性覆盖根 workspace、卫星 workspace、vendor、插件构建链和独立 lock；
- advisory ignore 必须有风险记录和复核机制；
- 不自动删除重复依赖，不自动升级依赖；
- 保留 vendor fork 和 22 个插件原生构建链；
- 建立 Vendor 上游同步、补丁记录、兼容验证和构建失败策略（已批准方向；具体执行规则、责任分工、同步频率和触发条件、兼容证据标准、失败处理细则及验收方式仍待 Owner 决定）；该批准不构成 `VND-01` 实施启动授权，不授权自动更新、修改或替换 Vendor forks；
- 没有兼容证据前，不替换 fork、不合并 workspace、不删除构建链；
- 工具输出本身不等于 Owner 风险接受或批准；
- ADR-08 不自动授权其他轨道实施。

### 7.3 待 Owner 决策事项

以下均为 `PENDING OWNER DECISION`：

1. 供应链覆盖的具体纳入/排除清单与生成型 workspace 处理；
2. 风险分级、严重度和分类标准；
3. 是否允许授权角色代行风险接受或例外审批；例外申请、批准、撤销的责任角色、授权范围与责任边界；
4. advisory ignore 和许可证风险接受的记录字段与审批权限；
5. 工具、证据格式、保存位置、复核周期和失败处理；
6. 是否以及何时授权 `PoC-SUP-01`；
7. 多轨道交汇时的记录归属和升级机制；
8. Vendor 上游同步、补丁记录、兼容验证和构建失败策略的具体执行规则、责任分工、同步频率与触发条件、兼容证据标准、失败处理细则和验收方式。

### 7.4 明确不授权事项

本 ADR 不授权：

- ADR-08 的最终批准或 `APPROVED` 状态；
- `PoC-SUP-01` 或任何其他 PoC / 技术验证；
- 产品实现、依赖升级、删除、替换或去重；
- 修改 `Cargo.toml`、`Cargo.lock`、`deny.toml`、CI、脚本或构建链；
- 修改 `GAP-21`、`BLD-01`、`DEP-01`、`VND-01`、`DEP-03` 或 Phase 1 / Phase 2 历史记录；
- 启动 `VND-01`、`DEP-03` 或其他治理轨道；
- 创建其他 ADR 或替代已批准 ADR。

## 8. Final Owner Approval Record

| 项 | 值 |
|---|---|
| Owner Decision | **APPROVED — ADR-08 SUPPLY-CHAIN GOVERNANCE** |
| Owner Approval Date | 2026-12-31 |
| Approval Scope | 经 Independent Owner Review 和 Post-Revision Verification 的供应链治理原则及政策框架 |
| ADR-08 Status | **APPROVED** |
| Owner Review Status | **APPROVED** |

### 8.1 Approved Principles

正式确认：

- `OD-08`：供应链可见性及既有 advisory ignore 风险记录与复核原则。
- `OD-09`：Vendor fork 和插件构建链保留、上游同步、补丁记录、兼容验证及构建失败策略方向。
- `OD-10`：阶段授权和实施门禁边界；`OD-10` 是授权边界依据，不是供应链实质政策原则。

### 8.2 Deferred Decisions

本次批准不代表以下事项已经决定，均继续标记为 `PENDING OWNER DECISION`，不得解释为默认批准：

- 供应链具体覆盖清单及排除规则；
- 风险等级、严重度和阈值；
- 例外审批、风险接受和撤销责任；
- Advisory Ignore 的记录字段、审批权限及复核周期；
- License 风险接受规则；
- 工具、证据格式、保存位置和保留期限；
- 检查失败的阻断策略；
- 跨轨道记录归属和升级机制。

### 8.3 Authorization Boundary

继续保持：

- `GAP-21`: `OPEN`；
- `Remediation`: `NOT STARTED`；
- `Technical Validation`: `NOT PERFORMED`；
- `PoC-SUP-01`: `NOT AUTHORIZED`；
- `VND-01`: 无新的实施授权；
- `DEP-03`: 无新的实施授权；
- `BLD-01`: `CLOSED`，不重开。

ADR-08 批准不构成 PoC、技术实施、依赖变更、Vendor 更新或产品实现授权。

## 9. References

- [Phase 2 Gap Register](../phase-2-reconciliation/gap-register.md)
- [Phase 2 Owner Adjudication & Closure Record](../phase-2-reconciliation/owner-closure.md)
- [Phase 2 ADR/PoC and Owner Decisions](../phase-2-reconciliation/adr-poc-and-owner-decisions.md)
- [Phase 2 Adjustment Proposals](../phase-2-reconciliation/adjustment-proposals.md)
- [GAP-21 Post-Phase-2 Evidence Intake — DEP-01C3](../gap-21-c3-evidence-intake.md)
- [C3 Cross-track Evidence Intake](../c3-cross-track-evidence-intake.md)
- [ADR-02 — Build Workspace, Lock Lifecycle and Patch Integration Governance](./ADR-02-build-workspace-and-lock-governance.md)
- [BLD-01 Final Closeout Review](../bld-01-final-closeout-review.md)
- [DEP-01 Final Disposition Review](../dep-01-final-disposition-review.md)
- [Phase 1 Keep/Refactor/Replace/Remove Ledger](../phase-1-audit/keep-refactor-replace-remove-ledger.md)
- [Phase 1 Workspace Inventory](../phase-1-audit/workspace-inventory.md)
