# GAP-21 D-02 — Supply Chain Risk Classification and Disposition Policy

| 项 | 值 |
|---|---|
| 文档 | D-02 Supply Chain Risk Classification and Disposition Policy |
| Status | **APPROVED** |
| Owner Review Status | **APPROVED** |
| Owner Approval Date | 2026-12-31 |
| Approval Basis | [D-02 Owner Decision Record](gap-21-d02-owner-decision-record.md)（`APPROVED`，2026-12-31） |
| Date | 2026-12-31 |
| Baseline | `main` @ `78b9407fbcdf638da7ee88efe22b317c3e9d7dcc` |
| D-01 | `APPROVED / OPTION A` |
| ADR-08 | `APPROVED` |
| GAP-21 | `OPEN` |
| Visibility Inventory | `ACCEPTED` |
| Technical Coverage | `NOT VERIFIED` |
| Remediation | `NOT AUTHORIZED` |
| PoC-SUP-01 | `NOT AUTHORIZED` |

> **状态声明**：本文是 D-02 供应链风险分类与处置政策，已由 Owner 于 2026-12-31 通过 [D-02 Owner Decision Record](gap-21-d02-owner-decision-record.md) 第 4 节批准。本文不增加未经批准的新政策。D-02 批准不授权 D-03 技术证据采集、PoC-SUP-01、扫描工具运行、任何修复或依赖变更，也不改变 ADR-08、D-01、GAP-21、VND-01、DEP-03 或 BLD-01 的既有状态。

## 1. Purpose / Scope

### 1.1 Purpose

D-02 的目的是在已批准的 D-01 Controlled Rust Baseline 之上，提出一套可审核的供应链风险分类、证据要求、处置优先级和治理生命周期政策，供 Owner 决定是否采纳。

D-02 要回答：

1. 哪些风险维度必须被记录和评估；
2. 什么算“风险事实”“风险判断”“风险等级”和“处置优先级”；
3. Critical / High / Medium / Low / Unknown 如何定义；
4. 每种等级需要什么证据、由谁批准、能否暂缓、如何关闭和复核；
5. Discovery、Assessment、Remediation Proposal、Authorization、Execution、Verification、Acceptance 之间的边界；
6. Owner 与自动化工具、分析角色、其他治理轨道之间的责任边界。

### 1.2 Scope

本草案适用于 D-01 确认的受控 Rust 基线和可见性对象，包括：

- Root workspace 和 `Cargo.lock`；
- `floom-ui`、`floom-editor`、`floom-plugins` 三个 satellite workspace 及其独立 `Cargo.lock`；
- Vendor forks 与 Vendor 内部 package manifests、配置；
- 22 个插件的 `build.rs` / `cc` / `native/` 构建链作为可见性对象。

具体纳入/排除对象以 [D-01 Final Controlled Rust Baseline Record](gap-21-d01-supply-chain-coverage-baseline.md) 为准。

D-02 只定义政策与记录规则；不自行执行发现、评估工具、修复、依赖变更或验收。

### 1.3 Out of Scope（摘要）

本草案不授权、也不执行：

- `cargo audit`、`cargo deny`、供应链扫描、许可证扫描或其他工具运行；
- `cargo metadata`、`cargo tree`、`cargo fetch`、build、test、benchmark、CI；
- Cargo、lock、`deny.toml`、CI、Gate、脚本或产品代码修改；
- 依赖升级、删除、统一、替换或去重；
- `PoC-SUP-01`、D-03–D-08、VND-01 或 DEP-03；
- 法律意见、漏洞确认、实际风险接受或任何修复授权。

完整限制见 §11。

## 2. Baseline Reference

本草案基于以下现有治理记录，不修改其中已批准内容或历史证据：

- [ADR-08 — Supply Chain Visibility and Risk Acceptance Governance](adr/ADR-08-supply-chain-governance.md)：`APPROVED`；定义了供应链可见性、风险记录与复核、Vendor 治理方向和授权边界。
- [D-01 — Final Controlled Rust Baseline Record](gap-21-d01-supply-chain-coverage-baseline.md)：`APPROVED — OPTION A`；确认四个受控 workspace、四个受控 lock、Vendor 可见性对象、22 个插件构建链和明确排除项。
- [GAP-21 C3 Evidence Intake](gap-21-c3-evidence-intake.md)：记录 E-01、E-02、E-03 的已接收证据及限制。
- [C3 Cross-track Evidence Intake](c3-cross-track-evidence-intake.md)：记录 X-01、X-02、X-03 的跨轨道归属。
- [Phase 2 Gap Register](phase-2-reconciliation/gap-register.md)：GAP-21 仍为 `OPEN`。
- [BLD-01 Final Closeout Review](bld-01-final-closeout-review.md)：BLD-01 `CLOSED`，不因 D-02 重开。
- [DEP-01 Final Disposition Review](dep-01-final-disposition-review.md)：DEP-01 保持 `PARTIALLY COMPLETED / OPEN`，不因 D-02 改变。
- [ADR/PoC and Owner Decisions](phase-2-reconciliation/adr-poc-and-owner-decisions.md) 与 [Owner Closure](phase-2-reconciliation/owner-closure.md)：记录 OD-08、OD-09、OD-10 及既有边界。

### 2.1 Baseline State

- D-01 的 `VISIBILITY INVENTORY ACCEPTED` 只表示对象、路径、静态成员数、锁跟踪状态和边界已被接收。
- D-01 与 ADR-08 都明确 `TECHNICAL COVERAGE NOT VERIFIED`：尚无逐包 advisory、许可证、安全、依赖解析或实际构建输入覆盖证据。
- D-02 不得将 D-01 的可见性清单解释为“未发现问题”，也不得将历史 GAP-21 描述直接当作当前技术验证结果。

## 3. Key Definitions

### 3.1 Evidence / Assessment / Severity / Priority

这四个概念必须分开记录，不得互相替代：

| 概念 | 含义 | 记录要求 | 禁止推断 |
|---|---|---|---|
| **Evidence（风险事实）** | 可追溯的观察、文件、工具输出、advisory、manifest、lock、标签或来源记录 | 记录来源、日期、范围、版本/目标、原始观察、证据限制；区分 Observed / Attested / Inferred / Unknown | 事实本身不等于最终风险结论；工具输出不等于 Owner 批准 |
| **Assessment（风险判断）** | 分析者对证据的解释、影响分析、可达性、暴露面、补偿控制和不确定性 | 给出理由、假设、未解决事实、与证据的对应关系；由分析角色提出候选判断 | 不可把推断写成事实；不可把缺少证据写成“安全” |
| **Severity（风险等级）** | 按本政策定义的风险等级：Critical / High / Medium / Low / Unknown | 依据证据和评估确定；记录判定理由、适用对象、范围和数据时点 | 不等于修复优先级；不等于授权；Unknown 不等于 Low |
| **Priority（处置优先级）** | 在资源与时间上安排调查、提案或复核的顺序 | 结合 Severity、暴露面、默认产品/构建路径、影响范围、证据完整度、补偿控制和可修复性记录 | 不是新的严重度等级；不得自动触发修改或修复 |

### 3.2 Evidence Confidence

证据记录使用以下置信状态：

- **Observed**：直接来自当前仓库静态文件、已授权读取的原始记录或可复核命令输出（需记录命令、版本、时间、范围）。
- **Attested**：来自 Owner 决策、已接收治理记录或外部可信公告，但本轮未重新验证。
- **Inferred**：根据文件/目录/命名/声明推断，尚未验证。
- **Unknown**：没有足够证据，或证据过期、缺失、冲突、未覆盖。

只有证据达到相应等级的最小要求，才可把风险从 Unknown 归入其他 Severity；`Inferred` 不得单独作为“已确认漏洞/已确认合规”的依据。

## 4. Risk Dimensions

以下维度用于记录和评估，不代表已经运行的扫描结果。一个对象可以有多个维度的事实与判断。

| 编号 | 维度 | 必须记录/评估的内容 | 所需证据示例 | 边界与限制 |
|---|---|---|---|---|
| **R-01** | 已知安全漏洞与受影响版本 | advisory/advisory 标识、受影响 package/version、进入的 workspace/lock、默认路径/条件路径、已知缓解或修复版本 | 官方 advisory、已授权工具输出、锁定版本、依赖路径证据 | 未运行扫描时只能记录“未验证/未知”，不能声称没有漏洞；重复或版本差异不等于漏洞确认 |
| **R-02** | 依赖维护状态及上游活跃度 | 上游是否归档、停止维护、长期无发布、维护者/仓库状态；是否仍被默认路径依赖 | 上游仓库/发布记录、advisory 的维护状态说明、已接收证据 | 维护状态是风险信号，不等同于可利用漏洞；需记录数据时点 |
| **R-03** | License 与许可证兼容性 | 声明的 license、允许/拒绝/待定、义务与兼容性风险、是否进入产品路径 | manifest/license 文件、许可证台账（若未来授权采集）、法务/合规意见 | SPDX 声明不等于法律结论；许可证风险接受权限仍是 D-05/D-03 待决事项 |
| **R-04** | 供应链来源、完整性与可追溯性 | registry/git/path/vendor 来源、URL/revision/hash、lock 锁定信息、patch 路径、Vendor 上游与补丁追溯 | `Cargo.toml`、`Cargo.lock`、patch 声明、vendor 路径、来源记录 | 路径一致不等于完整性已验证；未检查 checksum/来源真实性时标记 Unknown |
| **R-05** | 依赖来源类型 | 区分 registry、git、path、vendor 及其组合；本地/生成路径的来源和更新责任 | manifest、lock、workspace 成员、patch/vendor 配置 | 不因来源类型本身直接判定风险高低；path/vendor 需要额外追溯信息 |
| **R-06** | 构建脚本、proc-macro、native build 等构建期风险 | 是否存在 `build.rs`、proc-macro、`cc`、原生编译、生成代码、外部命令或网络依赖；影响哪些目标 | `build.rs`、`Cargo.toml`、`native/`、构建输入清单（若未来授权） | 静态存在 `build.rs`/`cc` 不等于恶意或可利用；本轮不执行构建脚本 |
| **R-07** | 平台特定依赖与原生工具链风险 | target triple、平台条件依赖、系统库/SDK、交叉编译工具链、平台专属 native 代码 | manifest target 配置、lock target 信息、平台构建声明、工具链记录 | 未做跨平台构建/验证时不得声称平台覆盖通过 |
| **R-08** | 间接依赖及传递依赖风险 | 非直接依赖、传递路径、重复版本、feature/target 差异、跨 lock 版本差异、共享核心 crate | 依赖图/解析结果（需未来授权）、lock 记录、重复包和版本差异证据 | 重复包名/版本差异本身不是缺陷证明；没有图证据时保持 Unknown |
| **C-01** | 证据覆盖与知识质量（横切属性） | 哪些对象/锁/平台未检查、工具缺失、证据过期、优先补证事项 | 覆盖矩阵、工具版本/时间、未覆盖清单、Owner 接收记录 | 覆盖缺口必须显式记录；不能把“未检查”包装成 Low 或已通过 |

### 4.1 Dimension Rules

1. 每个维度都应保留“事实 → 判断 → 等级”的链接，不得只保留一个等级标签。
2. 多个维度可共同影响一个对象的评估，但不得简单相加、平均或用数量代替严重度判断。
3. 未发现某项证据时，结果可以是 Unknown；不得写成“无风险”。
4. 任何风险等级都必须有适用范围（workspace、lock、package、version、target、平台、路径或构建输入）。

## 5. Severity Model

> 以下等级定义和处置时限构成**初始治理 SLA（`INITIAL GOVERNANCE SLA`）**，已随 D-02 于 2026-12-31 批准。

### 5.1 Level Definitions and Disposition Rules

| 等级 | 判定条件 | 所需证据 | 初始治理 SLA（已批准） | Owner 是否必须批准 | 是否允许暂缓及记录要求 | 关闭条件与复核条件 |
|---|---|---|---|---|---|---|
| **Critical** | 证据显示对受控基线/默认产品路径或可信构建链存在严重安全、完整性或供应链破坏影响，且缺乏有效补偿控制；或存在可信依据表明高影响漏洞/构建期执行风险已实际暴露 | 受影响对象/版本/路径、来源（advisory/构建/仓库证据）、影响范围、暴露条件和缓解状态；需要可追溯且足够具体的证据 | 立即通知 Owner 并 triage；1 个工作日内形成 containment/缓解提案；在任何合并/发布前由 Owner 决定；不得自动修改 | **是**：风险接受、暂缓、修复授权、验证接受和关闭均需 Owner | 不允许无记录暂缓；仅在 Owner 明确临时风险接受后暂缓，记录范围、理由、补偿控制、到期日和复核日 | 关闭需修复验证证据 + Owner 接受，或 Owner 明确接受剩余风险并设置到期/复核；advisory、lock、vendor、平台或构建链变化时重新评估 |
| **High** | 证据显示对受控范围有显著影响的安全、License、来源完整性或构建期风险，可能进入默认路径或大范围使用；尚不足以判定 Critical，或已有部分补偿控制 | 同上；至少包含影响对象、版本/平台、进入路径或暴露理由、当前控制、证据来源与时点 | triage ≤2 个工作日；修复/处置提案 ≤5 个工作日；Owner 决定是否授权处置 | **是**：风险接受、暂缓、修复授权和关闭需 Owner | 仅在 Owner 明确批准后暂缓；记录理由、范围、补偿控制、到期日、复核日和重启条件 | 修复验证 + Owner 接受，或有时限的 Owner 风险接受；≤30 天复核，并在相关依赖/lock/vendor/target 变化时复核 |
| **Medium** | 证据显示中等影响或范围受限的风险，例如非默认路径、局部组件、已有可接受补偿控制，或需要计划处置的 policy deviation | 事实 + 范围/触发条件 + 影响评估 + 当前控制；核心事实缺失时应回到 Unknown | triage ≤5 个工作日；修复/处置提案 ≤10 个工作日；按计划处理 | **是**（当前无 D-03 授权角色时）：风险接受、暂缓、修复授权和关闭需 Owner | 可在 Owner 批准下暂缓；记录理由、处置计划、复核日；≤90 天复核 | 修复验证 + Owner 接受，或有记录且有时限的 Owner 风险接受；到期或条件变化时复核 |
| **Low** | 证据显示影响有限、处于非关键或非默认路径、已有有效控制，且不构成 High/Medium 影响；仍需保留记录 | 具体事实、影响范围、为什么低影响、补偿控制；证据不足时不得判 Low | 记录与评估 ≤10 个工作日；纳入计划或监控；按事件/周期复核 | **是**（当前无 D-03 授权角色时）：风险接受、暂缓、关闭需 Owner；不得由工具自动接受 | 可记录后暂缓/监控，但必须写明理由、责任人、复核日；≤180 天或事件驱动复核 | 修复验证或 Owner 记录的接受/监控决定；新证据或范围变化时升级/重新评估 |
| **Unknown** | 证据缺失、过期、冲突、未覆盖、未运行授权工具、缺少许可证/来源/维护信息，或现有证据不足以支持任何严重度判断；**不是 Low，也不是默认 High** | 必须记录已知事实、缺失事实、为何 Unknown、需要补的证据、责任人与计划日期；补证后重新分级 | ≤1 个工作日登记证据缺口；≤3 个工作日给出补证计划；补证前不计入已确认漏洞/合规结论 | **是**：任何将 Unknown 关闭、接受或转为非 Unknown 且无充分证据的决定均需 Owner | 不得把 Unknown 当作可暂缓的 Low；补证延期也需记录理由和复核日；**关键路径 Unknown 必须登记临时控制**（范围、理由、限制/补偿动作、责任人、到期日或复核日）；不影响关键路径的 Unknown 保留 PX 和补证计划，不据此自动降级 | 只有补证并重新归入 Critical/High/Medium/Low，或 Owner 明确记录并接受剩余不确定性（带范围、到期和复核）后方可关闭；不得标记为“安全关闭” |

### 5.2 Severity Rules

1. **Unknown 不等于 Low**：Unknown 是证据不足状态，不是低风险判断。
2. **发现问题不等于授权修复**：任何等级都只产生 Assessment/Proposal；修复必须经过独立授权。
3. **风险接受不等于风险消失**：风险接受仅是带范围、期限和复核条件的治理决定。
4. **工具输出不等于 Owner 最终判断**：自动化结果只能作为 Evidence，不能自动完成 Severity 接受、关闭或 Remediation。
5. **默认产品路径优先**：同一事实若进入默认产品/默认构建路径，评估影响时可提高优先级或严重度，但必须写明理由，不机械相加。
6. **冲突处理**：证据冲突或评估分歧时，不得强行给出确定等级；标记 Unknown 或升级到 Owner/评审角色处理，并记录冲突双方。
7. **聚合规则**：每个 finding 保留独立严重度；对象/workspace 汇总取**最高有证据支持的等级**，不允许无证据降级；汇总不应把多个 Low 自动合并成 High，也不能把 Unknown 计入 Low；缺少证据支持时保持 Unknown 并补证。
8. **关键路径 Unknown**：关键路径指默认产品路径、默认构建路径或 D-01 受控 lock/build chain。关键路径上的 Unknown 必须登记临时控制（interim control），记录控制范围、理由、限制/补偿动作、责任人和到期/复核条件；临时控制不得自动修改代码、依赖或配置，无可行控制时应升级 Owner 决定是否暂停推进。

## 6. Evidence Requirements

### 6.1 Minimum Record Fields

每个风险记录至少应包含：

- 标识与标题；
- D-01 覆盖对象（workspace、lock、package、version、target/platform、vendor/plugin/build chain）；
- 风险维度（R-01–R-08，及 C-01 覆盖说明）；
- 原始事实（Evidence）及来源、日期、版本/时点、证据限制；
- 判断（Assessment）、假设和未解决事实；
- 证据置信状态（Observed / Attested / Inferred / Unknown）；
- 候选 Severity 及判定理由；
- Priority 及排序理由；
- 当前补偿控制/缓解措施（如有）；
- 推荐下一步（补证、提案、监控或无需行动）；
- 责任人和复核日期（如适用）；
- 当前状态（如 `Unknown / Discovery Needed`、`Assessed`、`Proposal Only`、`Accepted by Owner`、`Closed`）；
- Owner 决定记录（当且仅当已经获得明确决定时）。

### 6.2 Evidence Quality Rules

1. 任何工具类证据必须记录工具名称、版本、命令/配置、运行时间、范围和原始输出位置；本轮没有此类运行结果。
2. 仓库静态证据应记录文件路径和检查时点；目录/命名推断必须标记 `Inferred`，不能升级为 Observed 事实。
3. `Unknown` 必须明确缺少什么证据以及由谁、何时补证；不得用空白字段表示。
4. 历史 Phase 1 / Phase 2 / GAP-21 接收证据可以作为 `Attested` 输入，但其原始限制必须保留，不能改写成当前技术验证结论。
5. 外部 advisory、上游公告和许可证信息需记录来源与获取日期；过期信息需标记并重新确认。
6. Owner 决定需另有决策记录或引用；不得从工具输出、提交信息或沉默推断批准。

## 7. Prioritization Rules

Priority 与 Severity 分开，回答“先处理什么”，而不是“有多严重”。采用 P0–P3；PX 表示证据不足、暂不可排序（不是普通优先级）。初始优先级如下（已随 D-02 于 2026-12-31 批准）：

| Priority（已批准） | 典型条件 | 允许的动作 | 不表示 |
|---|---|---|---|
| **P0 — Immediate** | Critical 且涉及默认产品/构建路径；或存在可信即时暴露；或 Unknown 覆盖默认路径且可能造成高影响，需要立即补证/限制推进 | 通知 Owner、紧急证据采集/containment 提案；不得自动修复 | 不自动授权修改或发布阻断 |
| **P1 — Near-term** | High；或 Critical 已受控但仍需近期决策；或关键 Unknown 阻碍评估 | 排定评估/提案和 Owner 决策 | 不自动进入修复 |
| **P2 — Scheduled** | Medium；或有明确计划的 Lower/Unknown 组合 | 纳入计划、分配证据/提案工作 | 不代表可忽略 |
| **P3 — Monitor** | Low 且证据完整、控制有效；或有明确复核日的已接受风险 | 记录、监控、到期/事件复核 | 不代表风险消失或永久豁免 |
| **PX — Evidence-first（非普通优先级）** | Unknown 且当前无法合理分级；需要补充事实 | 仅安排补证与评审；保留 Unknown 等级；关键路径 Unknown 按 §5.2 登记临时控制 | 不等于 Low，不等于已排序，不等于已接受 |

### 7.1 Prioritization Inputs

排序时应记录：

- Severity（或 Unknown 状态）；
- 是否进入默认产品/默认构建路径；
- 受影响范围（单 workspace / 多 workspace / vendor / 插件构建链 / 多平台）；
- 证据置信度与覆盖缺口；
- 是否存在有效补偿控制；
- 修复/验证的可行性与影响；
- 与其他治理轨道（VND-01、DEP-03、BLD-01）的边界和依赖。

### 7.2 Prioritization Boundaries

- 优先级不改变 Risk Severity；不得把 Unknown 写成 Low/P3 以绕过评估。
- 优先级排序不等于 Remediation Authorization；任何修复仍需独立 Owner 授权。
- Owner 可以调整优先级，但必须记录理由。
- 新增证据、lock/vendor/target 变化、安全性公告或平台变化可触发重新排序。

## 8. Remediation Lifecycle

以下七个阶段必须分离，不得合并为一次自动化操作，也不得由前一阶段自动触发后一阶段。

| 阶段 | 目的 | 允许产出 | 授权/责任边界 | 进入下一阶段的条件 |
|---|---|---|---|---|
| **1. Discovery（发现与证据采集）** | 获取事实、覆盖范围和原始证据 | 证据清单、覆盖缺口、候选风险记录 | 仅在单独授权范围内执行；当前无工具/PoC 授权 | 证据足以进入评估，或明确记录 Unknown 与缺口 |
| **2. Assessment（风险分析与分级）** | 分析影响、暴露、范围、补偿控制和不确定性，给出候选 Severity/Priority | Assessment 记录、候选等级、理由、待补证项 | 分析角色只提出判断；最终接受和风险判断归 Owner（或未来明确授权） | 有可审阅的 Assessment；存在 Unknown 则保留 Unknown 或安排补证 |
| **3. Remediation Proposal（修复方案提议）** | 提出不执行的方案、备选、影响和验证计划 | Proposal、影响分析、回滚/验证计划 | 仅提议；不得执行依赖变更、代码修改或配置变更 | Owner 审阅提案并作出授权决定 |
| **4. Remediation Authorization（修复授权）** | Owner 明确批准或拒绝具体动作、范围、条件和验收标准 | Owner Decision 记录 | **仅 Owner 可授权**；D-03 等政策未批准前不得推定授权角色 | 有明确授权及允许修改的文件/范围 |
| **5. Remediation Execution（实际修复）** | 按授权执行有限的修改/处置 | 变更记录、提交/证据 | 仅在授权范围内执行；不得顺带扩大范围、升级依赖或修改未批准轨道 | 执行完成并产生可验证结果 |
| **6. Verification（修复验证）** | 验证修复有效、无回归、范围符合授权 | 验证证据、原始输出、限制 | 验证者记录事实；不得用工具输出代替 Owner 接受 | 证据满足关闭/复核要求 |
| **7. Acceptance（Owner 验收与关闭）** | Owner 决定接受、拒绝、暂缓或关闭 | Owner Acceptance/Deferral/Close 记录 | **仅 Owner 可最终验收**；风险接受与关闭需记录范围和复核条件 | 记录闭合，或保留带期限/条件的接受 |

### 8.1 Lifecycle Rules

1. Discovery 不等于 Assessment，Assessment 不等于修复授权。
2. Remediation Proposal 可以是只读或文档产物；不得夹带未授权修改。
3. Authorization 必须与实际执行范围一一对应；范围扩大需要重新授权。
4. Verification 只能证明被验证范围和时点的事实，不自动关闭风险。
5. Acceptance 必须由 Owner 作出；自动化工具不能代替。
6. 任何阶段都可以因 Unknown/证据不足而停止或返回前一阶段；停止本身需记录。
7. **Remediation Authorization、Execution、Verification、Acceptance 分别管理**，不得合并或自动衔接；前一阶段完成不自动触发下一阶段。

## 9. Owner Approval Boundaries

| 事项 | Owner 是否必须批准 | 说明 |
|---|---|---|
| 采纳 D-02 分级、证据、优先级和生命周期政策 | **是** | 当前文档仅为草案；未批准前不成为强制政策 |
| 授权 Discovery 工具运行、PoC-SUP-01 或技术验证 | **是** | 当前 `PoC-SUP-01: NOT AUTHORIZED`；`Technical Coverage: NOT VERIFIED` |
| Remediation Proposal 的接受与 Remediation Authorization | **是** | 提案不等于授权；所有实际修复必须明确授权 |
| 风险接受、暂缓、例外、撤销和最终关闭 | **是** | 当前没有 D-03 授权的代行角色；风险接受不等于风险消失 |
| 修改 Severity/Priority 或接受 Unknown 的剩余风险 | **是** | 需记录理由、范围、期限和复核条件 |
| 启动 VND-01 / DEP-03 的具体工作 | **是** | 本草案不启动，也不替代其独立授权 |
| 修改 ADR-08、D-01、Phase 1/2 历史记录或 BLD-01 结论 | **是（且不应由 D-02 自行进行）** | 保持既有边界 |

### 9.1 Role Boundaries

- **自动化工具**：只能产生 Evidence；不得作出 Owner 风险接受、关闭、修复或授权决定；不得自动修改依赖或配置。
- **分析/记录角色**（如未来 Owner 授权）：可以整理证据、提出 Assessment 和 Proposal；不得代替 Owner 接受风险或授权修复。
- **Owner**：拥有政策批准、风险接受、暂缓/例外、修复授权、最终验收和关闭权力。
- **其他轨道**：VND-01 负责 vendor 具体治理；DEP-03 负责重复依赖、版本差异、advisory 和许可证后续处置；BLD-01 已关闭；D-02 不改变其状态，也不把 D-02 判断当作其他轨道的实施授权。

## 10. Exceptions and Risk Acceptance

> 本节风险接受原则已随 D-02 于 2026-12-31 批准；涉及 D-03（例外与风险接受权限）、D-04（Advisory Ignore 记录与复核）、D-05（License 风险接受）的具体规则仍待 Owner 分别决定；D-02 不自行建立代行角色或批准任何例外。

### 10.1 Minimum Principles

1. **风险接受是显式决定**：必须有 Owner 记录、对象与范围、Severity/Unknown、理由、补偿控制（如有）、批准人、批准日期、到期日/复核日及复核责任人。
2. **风险接受不等于风险消失**：记录必须保留原始风险事实和未解决的不确定性；不得将状态写成“无风险”或“已解决”。
3. **Unknown 不能按 Low 接受**：若 Owner 接受 Unknown 的剩余不确定性，必须明确写出证据缺口、接受范围、到期和复核条件。
4. **例外必须有期限和撤销条件**：临时 risk acceptance / exception 不能永久自动续期；到期或触发条件出现时必须复核。
5. **工具输出不能产生例外**：自动化扫描/工具结果只提供证据，不能自动 ignore、接受或修改 `deny.toml`。
6. **例外记录与风险记录关联**：例外必须指向 finding/assessment 标识，不得只写包名或模糊范围。

### 10.2 Minimum Exception / Acceptance Record

至少记录（最终字段与权限仍待 D-03/D-04/D-05 决定）：

- 记录标识与关联 finding；
- 适用范围：workspace、lock、package、version、target/platform；
- 风险等级或 Unknown 状态；
- 接受/例外理由、影响和未解决事实；
- 补偿控制或限制条件（如有）；
- 批准人（当前应为 Owner，除非未来 D-03 明确授权角色）；
- 批准日期、生效日期、到期日或复核触发条件；
- 复核责任人、复核周期和撤销/提前终止条件；
- 关联证据和后续处置状态。

### 10.3 Revocation and Expiry

- 到期未复核的接受/例外不得自动视为继续有效。
- 新 advisory、lock/vendor/target 变化、上游维护状态变化或范围扩大时，应重新评估。
- 撤销决定必须记录原因和生效范围；不得通过删除历史记录隐藏既往风险接受。

## 11. Out of Scope

本 D-02 草案明确不包含：

- 执行任何供应链扫描、advisory 查询、许可证检查或工具验证；
- 声明当前存在或不存在任何 CVE/advisory/许可证违规；
- 修改任何 Cargo 文件、lock、Vendor、插件构建链、`deny.toml`、CI、Gate、脚本或产品代码；
- 授权 `PoC-SUP-01` 或任何技术验证；
- 启动 D-03–D-08、VND-01 或 DEP-03；
- 关闭 GAP-21、改变 BLD-01 `CLOSED` 状态、改变 DEP-01/DEP-03/VND-01 状态；
- 解除 ADR-08 或 D-01 的任何未决事项；
- 作出法律结论、最终漏洞判定或 Owner 最终风险接受；
- commit 或 push 任何治理文档。

## 12. Open Questions

以下政策选择已由 Owner 于 2026-12-31 在 [D-02 Owner Decision Record (Approved)](gap-21-d02-owner-decision-record.md) 中一次性批准：

- 五级 Severity：Critical / High / Medium / Low / Unknown；
- 多维聚合取最高有证据支持的等级，不允许无证据降级；
- Unknown 不等于 Low，关键路径 Unknown 必须登记临时控制；
- 初始治理 SLA；
- Priority 采用 P0–P3，PX 表示证据不足、暂不可排序；
- C-01 作为横切证据质量属性；
- 风险接受必须有 Owner 记录、理由、期限和复核责任；
- Remediation Authorization、Execution、Verification、Acceptance 分别管理。

以下事项**不阻塞 D-02 政策批准**，但在各自轨道启动前仍需 Owner 单独决定：

1. D-03 技术证据采集的具体授权（推荐范围见 D-02 Owner Decision Record；当前未授权）；
2. D-04 Advisory Ignore 记录字段、审批权限及复核周期；
3. D-05 License 风险接受规则及是否需要法务/合规角色；
4. D-06 工具、证据格式、保存位置、保留期限及 PoC-SUP-01 授权；
5. D-07 检查失败阻断策略；
6. D-08 跨轨道记录归属和升级机制；
7. D-03 是否及如何建立代行风险接受角色；在此之前风险接受仍仅由 Owner 批准；
8. 现有 advisory ignore 记录是否需要迁移及迁移模板（归 D-04）。

## 13. Owner Decision Entry

D-02 的单一批准入口为：

**[D-02 Owner Decision Record (Approved)](gap-21-d02-owner-decision-record.md)**

该记录集中列明批准政策、明确保留的例外、未解决问题和 D-03 建议范围。Owner 已于 2026-12-31 批准 D-02；D-03 仍需单独授权。

D-02 当前状态：

**`APPROVED`**

## 14. References

- [D-02 Owner Decision Record (Approved)](gap-21-d02-owner-decision-record.md)
- [ADR-08 — Supply Chain Visibility and Risk Acceptance Governance](adr/ADR-08-supply-chain-governance.md)
- [D-01 — Final Controlled Rust Baseline Record](gap-21-d01-supply-chain-coverage-baseline.md)
- [Phase 2 Gap Register](phase-2-reconciliation/gap-register.md)
- [Phase 2 ADR/PoC and Owner Decisions](phase-2-reconciliation/adr-poc-and-owner-decisions.md)
- [Phase 2 Owner Closure](phase-2-reconciliation/owner-closure.md)
- [GAP-21 C3 Evidence Intake](gap-21-c3-evidence-intake.md)
- [C3 Cross-track Evidence Intake](c3-cross-track-evidence-intake.md)
- [BLD-01 Final Closeout Review](bld-01-final-closeout-review.md)
- [DEP-01 Final Disposition Review](dep-01-final-disposition-review.md)
- [Phase 1 Workspace Inventory](phase-1-audit/workspace-inventory.md)
- [Phase 1 Dependency Audit](phase-1-audit/dependency-audit.md)
