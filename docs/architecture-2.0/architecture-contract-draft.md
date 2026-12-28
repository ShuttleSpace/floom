# Floom 2.0 Architecture Contract v1（Frozen）

> 阶段：Phase 0.5 完成后 — Architecture Contract Freeze Authorization Recorded
> 状态：**FROZEN v1 / Architecture Contract v1 / G6 PASS**
> 评审日期：2026-12-28
> 冻结日期：2026-12-28
> Phase 0.5 执行基线：`main` @ `728600cf`（不修改产品实现）
> Phase 0.5 结果提交：`2093e27d`
> Owner 输入状态：Owner Adjudication Recorded（2026-12-28）；Owner Freeze Authorization Recorded（2026-12-28，“授权冻结。”）
> 冻结记录：[architecture-contract-freeze.md](./architecture-contract-freeze.md)
> Phase 0.5 执行记录：[architecture-contract-approval.md](./architecture-contract-approval.md) §8
> Phase 0.4 审批记录：[architecture-contract-approval.md](./architecture-contract-approval.md) §1–§7（历史）
> Phase 0.3 评审记录：[architecture-contract-review.md](./architecture-contract-review.md)
> 决策证据：[Phase 0.2 决策恢复证据](../decisions/phase-0.2-evidence.md)
> 决策账本：[Floom 2.0 Owner Decision Ledger](../decisions/floom-2.0-decision-ledger.md)
> 差距矩阵：[Decision Gap Matrix](./decision-gap-matrix.md)

## 1. 起草范围与效力

- 本草案以已恢复且证据等级为 `E1` 的 **Q240–Q253（14 条）** 为直接依据；Q240-A 保留原始选择，其与 Q246-B 的澄清关系按证据纳入 §3.2。
- Phase 0.3 将此前未归属的 **Q241–Q245** 分别归入 AC-9–AC-13（见 [architecture-contract-review.md](./architecture-contract-review.md)）；这 5 条与 AC-1–AC-8 的交叉关系只在草案中记录。Phase 0.4 已逐条记录 AC-1–AC-13 与派生解释的审阅建议及 Owner 暂缓结果。Phase 0.5 已记录 Owner Adjudication（2026-12-28）：AC-1–AC-13 为 9 Approved / 4 Modified，D-01–D-09 为 7 Approved / 2 Modified（D-04、D-05 移入 ADR/PoC），五项 Scope Decisions 均为 Approved。Owner 于 2026-12-28 单独授权冻结（“授权冻结。”），G6 PASS；本文件内容已成为 **Floom 2.0 Architecture Contract v1（Frozen）**（见 [architecture-contract-freeze.md](./architecture-contract-freeze.md) 与 [architecture-contract-approval.md](./architecture-contract-approval.md) §9）。
- Q1–Q239 在本阶段仍为 `Unknown`，不用于推导任何架构条款、性能数值、平台承诺、语言/库选型或实现顺序。
- 本文件内容现为 **Floom 2.0 Architecture Contract v1（Frozen）**（仅限已授权冻结范围）。**冻结不构成实现批准**，不宣称任何实现状态。Implementation Evidence 在 Q1–Q253 全部保持 `Not Audited`；Implementation Status 在 Q1–Q239 保持 `Unknown`，在 Q240–Q253 保持 `Not Audited`。后续状态必须由源码、测试、CI 和平台设备证据确认。
- 本草案不替代 1.x 文档的历史价值；依 Q247-D，1.x 文档保留为历史基线，与 2.0 方向冲突的旧非目标不再构成 2.0 规范性约束。
- 所有具体技术机制、接口语法、阶段计划和数值阈值必须经过 Owner Review、ADR/PoC 与进一步证据，不能从本草案自行补全。

## 2. 决策依据（Q240–Q253）

| 条款 | Q | Owner 选择 | 证据等级 | 原始题目完整 |
|---|---|---|---|---|
| AC-1 Vision | Q247-D | 建立独立 Floom 2.0 Vision；继承既有核心质量目标并废止冲突的 1.x 非目标 | E1 | 是 |
| AC-2 契约优先与实施真实性 | Q240-A；Q246-B | 契约优先：完整架构与公共契约优先，MVP 只实现真实需要的能力；禁止空实现/占位/虚假支持 | E1 | 是 |
| AC-3 Web Renderer 主路径 | Q248-D | DOM/CSS 为语义 UI 主路径；Canvas/WebGPU 负责复杂绘制；现有 Canvas Backend 过渡 | E1 | 是 |
| AC-4 Plugin IDL 与 ABI | Q249-D | IDL 为契约事实来源，生成 C ABI、语言绑定及隔离域协议；现有 C ABI 作为 Backend 迁移 | E1 | 是 |
| AC-5 Plugin 执行与信任 | Q250-D | 按信任/风险分级；MVP 先验证可信 Provider 闭环；隔离执行域分阶段；静态链接不是沙箱 | E1 | 是 |
| AC-6 WebView / Native Composition | Q251-D | 能力矩阵 + 真实 Provider 认证；缺失明确 `Unsupported`；不阻塞其他平台交付 | E1 | 是 |
| AC-7 热重载边界 | Q252-D | 先做 UI/资源更新与状态保留；逻辑代码按可证明安全边界分类；原生代码可重建/重启 | E1 | 是 |
| AC-8 DevTools | Q253-D | 先稳定统一协议与桌面端，再按设备认证扩展；远程访问有认证、权限和生产禁用边界 | E1 | 是 |
| AC-9 Runtime 按需组合与成本证据 | Q241-D | 最小 Runtime 按需组合服务；以 Feature Graph、二进制与运行时成本验证无隐性依赖 | E1 | 是 |
| AC-10 开发反馈与测量 | Q242-D | 区分 UI/资源/逻辑/原生变更；定义参考环境与场景，保留原目标并如实报告未达标项 | E1 | 是 |
| AC-11 跨平台语义边界 | Q243-D | 共享应用语义、状态与契约；允许平台原生表现差异，以行为和语义测试为主 | E1 | 是 |
| AC-12 AI-first 权限与审计边界 | Q244-D | 可机器读取的项目模型、诊断与验证工具；写入和执行受权限、范围、审批及审计约束 | E1 | 是 |
| AC-13 源码审计与选型治理 | Q245-D | 先审计现有实现和依赖，建立 Keep/Refactor/Replace/Remove 台账；关键选型经 PoC、ADR 和 Owner 批准 | E1 | 是 |

## 3. Architecture Contract 条款

### 3.1 AC-1 Floom 2.0 Vision 的独立性与历史基线

1. Floom 2.0 必须有**独立 Vision**，不以 1.x 文档作为自动生效的规范性约束。
2. 2.0 Vision 继承以下目标：**性能、低资源、开发体验、AI-first、正确性、安全、无障碍**。
3. 与 2.0 方向冲突的 1.x 非目标**明确废止**；1.x 文档继续保留，作为历史基线。
4. 本草案不自行设定未恢复的目标数值；具体目标调整须由 Owner 批准；ADR 不得自行修改 Owner 确定的目标。
5. 本条只确立 Vision 的效力与继承边界，不自行填入未恢复 Q 中的具体数值、实现机制或路线图。

### 3.2 AC-2 契约优先与实现真实性（Q240-A 的澄清边界）

1. 长期架构和公共契约可以且应当**提前定义并保持完整性**。
2. 实现只交付 **MVP 真正需要且有真实场景的能力**；不要求提前实现全部基础设施或所有抽象。
3. **禁止**以空实现、占位接口、固定返回、硬编码演示或虚假能力声明冒充支持。
4. 任何模块在能力矩阵或文档中的 `Supported/Implemented` 声明，必须有真实实现与验收证据；没有证据的能力必须如实标为未实现、未审计或不支持（`Unsupported`）。
5. 本条来自 Q246-B 对 Q240-A 的明确澄清：Q240-A 的原始选择保留，但其含义不得扩展为「先实现全部抽象/全部基础设施」。

### 3.3 AC-3 Web Renderer 契约

1. Web 端的**语义 UI 主路径**是 DOM/CSS，而不是继续以 Canvas 作为唯一绘制路径。
2. Canvas/WebGPU 负责**复杂绘制**场景。
3. 保留现有 Canvas Backend 作为**过渡和特定场景实现**；不得把保留 Canvas Backend 直接等同于已交付 Web 主路径。
4. 具体 Renderer 契约测试设计移入 ADR/PoC（语义、可访问性、状态与交互证据方向）；具体 API、分层和迁移步骤待 ADR/PoC。
5. 本条不宣称 Web 平台当前已达到目标状态；实现状态是 `Not Audited`，需后续源码/测试/CI 证据。

### 3.4 AC-4 Plugin 契约与 IDL

1. Plugin **IDL 是契约事实来源**。
2. 由 IDL 生成：
   - C ABI；
   - 各支持语言的绑定；
   - 隔离执行域协议。
3. 现有 C ABI 作为一种 Backend **逐步迁移**，不再作为唯一且最终的契约形态。
4. IDL 生成一致性验证机制（生成器、IDL 语法与校验方式）移入 ADR/PoC。
5. 本条不确定具体 IDL 语法、代码生成工具、版本策略或受支持语言列表。

### 3.5 AC-5 Capability Plugin 执行与信任契约

1. Plugin 执行模型按**信任等级与风险**分级，不采用单一执行模式覆盖全部插件。
2. MVP 必须先验证**可信 Provider 闭环**。
3. 隔离执行域按平台能力**分阶段实现**；不能在架构或营销表述中提前承诺尚未落地的隔离。
4. **禁止把静态链接称为沙箱**；隔离、进程、WASM 或平台专用边界必须有真实的安全边界证据。
5. 本条不决定具体分级定义、隔离技术、性能阈值或各平台的时间表。

### 3.6 AC-6 WebView 与 Native Composition 能力契约

1. 建立 WebView / Native Composition 的**平台能力矩阵**。
2. 能力仅按**真实 Provider 认证**结果开放；认证按平台、Provider 和可追溯验证证据记录，不预先定义验证等级。
3. 平台缺失或未认证时必须明确标注 **`Unsupported`**，不得用空实现模拟支持。
4. 一个平台/Provider 的缺口不得冒充全平台结论，也不得阻塞其他平台已有真实 Provider 的交付。
5. 本条不宣称任何平台当前能力；具体平台清单、认证方法和发布门槛待 Owner Review 与后续证据补齐。

### 3.7 AC-7 热重载交付边界

1. 首个真实热重载交付边界优先是：**UI/资源更新与状态保留**。
2. 逻辑代码热更新必须按**可证明的安全边界**分类；不可证明安全的逻辑不得作为首个热更新承诺。
3. 原生代码仍允许**重建或重启**；现有重启式 `--watch` 不得被等同于「状态保留热重载」。
4. 本条不决定实现机制、代码分类器、缓存/状态快照格式或性能指标。

### 3.8 AC-8 DevTools 跨平台与安全契约

1. 先稳定**统一协议**和**桌面端**实现与验证。
2. 再按**设备认证**逐步扩展到移动与 Web；不以所有平台功能立即完全一致作为前置条件。
3. 远程访问必须始终具备：**认证、权限边界和生产禁用边界**。
4. 本地/远程调试协议、身份模型、权限粒度、审计和生产禁用机制的具体实现待安全 PoC 与 ADR；不得从本条自行发明默认端口、令牌流程或权限列表。


### 3.9 AC-9 Runtime 按需组合与成本证据

1. 最小 Runtime **按需组合服务**，不得把统一 Runtime 强制解释为加载全部服务。
2. 以 **Feature Graph、二进制大小和运行时成本证据**验证没有隐性依赖。
3. 按平台裁剪不能替代对无隐性依赖的验证。
4. 本条不自行确定具体服务清单、Feature Graph 格式或成本阈值；这些属于后续 ADR/PoC 与实现证据。

### 3.10 AC-10 开发反馈与测量

1. 区分 **UI、资源、逻辑和原生代码变更**，不得把所有 Rust 修改合并成同一个未定义目标的反馈口径。
2. 定义参考环境与场景，保留 **`<2s` 目标**，并如实报告未达标项。
3. 不得把 `<2s` 无条件套用于所有 Rust 修改，也不得隐藏未达标结果。
4. 本条不自行确定参考环境配置、场景矩阵或测量命令；这些必须经设计、证据与 Owner Review 补齐。

### 3.11 AC-11 Native 与 Web 的跨平台语义边界

1. 平台之间共享 **应用语义、状态与契约**。
2. 允许各平台采用**原生表现差异**；验证以行为和语义测试为主。
3. 不要求像素完全一致；不允许各平台独立设计业务逻辑。
4. 具体共享契约的格式、测试套件和可访问性基线待后续 ADR/PoC；本条不自行选定实现机制。

### 3.12 AC-12 AI-first 权限与审计边界

1. 为 Agent 与工具提供**可机器读取的项目模型、诊断与验证工具**。
2. 写入和执行受**权限、范围、审批及审计**约束。
3. 不是“Agent 只能读取文档”，也不是“所有操作均需人工确认”；不能以此二选一替代权限/范围/审批/审计。
4. 具体角色权限、审批节点、审计格式与自动化边界待安全 PoC 与 ADR，不自行设定策略细节。

### 3.13 AC-13 源码审计与技术选型治理

1. 在技术选型冻结前先**审计现有实现和依赖**。
2. 建立 **Keep / Refactor / Replace / Remove** 台账。
3. 关键选型必须经过 **PoC、ADR 和 Owner 批准**。
4. 不得直接按现有技术栈重写、全量采用新技术栈或让 Coding Agent 自主选择关键选型。
5. 本条是治理门槛，不是对现有实现、依赖或未来技术栈的已确认结论；审计与选型状态仍为 `Not Audited` / `Unknown`，Phase 1–5 历史 remediation 工作也不因此获得 Q 映射。

## 4. 明确排除/阻塞事项（冻结范围之外）

| 项目 | 当前处理 | 阻塞边界 |
|---|---|---|
| Q1–Q239 决策内容 | `Unknown`（排除在本版本契约范围之外，不阻止限定范围契约独立冻结） | 不得用推荐项、现有代码、文件名或路线图补全；涉及这些 Q 的实现规范不得以本草案名义推进；后续恢复时走正式修订流程 |
| Q240–Q253 契约归属 | Phase 0.3 已归入 AC-1–AC-13；Owner 2026-12-28 已逐条裁决（9 Approved / 4 Modified），归属确认 | 尚未获得 Architecture Contract Freeze 授权；不得把 Owner 裁决当作契约冻结或产品实现批准 |
| Q241–Q245 新增条款 | AC-9–AC-13 | 只复述 Owner 选项范围；具体机制、阈值与实施计划未定 |
| Owner Review / 架构冻结 | `Frozen v1`（G6 PASS：Owner Freeze Authorization Recorded 2026-12-28，“授权冻结。”；AC 9 Approved / 4 Modified；D 7 Approved / 2 Modified；Scope 5 Approved） | 冻结仅限 AC-1–AC-13 / Q240–Q253(E1) / D-01–D-09 已批准处置 / 五项 Scope Decisions 已批准范围；Q1–Q239 排除在外仍 Unknown。不构成产品实现授权；契约冻结后可另行启动只读源码与依赖审计，产品代码修改仍需单独授权 |
| Web Renderer 机制 | 仅方向确定；具体 Renderer 契约测试设计移入 ADR/PoC | 需具体设计、语义/行为验收与 PoC |
| Plugin IDL 语法与生成链 | 仅方向确定；IDL 生成一致性验证机制移入 ADR/PoC | 需 ADR/PoC；不得宣称生成链已实现 |
| 隔离执行域与信任分级 | 仅原则确定 | 需威胁建模、安全验证与平台能力证据 |
| WebView / Native Composition 认证 | 认证按平台、Provider 和可追溯验证证据记录，不预先定义验证等级 | 具体平台清单、认证方法和发布门槛待后续证据 |
| 热重载逻辑代码分类 | 仅优先级确定 | 需可证明的安全边界设计；不得提前承诺任意 Rust 热替换 |
| DevTools 统一协议/远程安全 | 仅推进顺序和边界确定 | 需认证方案、权限方案和生产禁用机制 |
| 实现状态 | **全部 Not Audited** | 需源码、测试、CI、平台/设备证据后才能更新为 Implemented/Partial/Stub 等 |

## 5. Owner Review 与冻结门槛（完成记录）

Owner 已于 2026-12-28 记录逐条裁决（[architecture-contract-approval.md](./architecture-contract-approval.md) §8），并于 2026-12-28 单独授权冻结（“授权冻结。”）。Architecture Contract v1 已冻结（G6 PASS），见 [architecture-contract-freeze.md](./architecture-contract-freeze.md)。

1. Owner 已确认 AC-1–AC-13 的语义、边界与 Q240-A/Q246-B 的关系；修改条款的最终文字已同步到 §3.1、§3.3、§3.4、§3.6，D-01 与 D-07 同步。
2. D-04、D-05 的机制移入 ADR/PoC；未批准机制仍须经 ADR/PoC 和后续证据，未验证项保持待验证，不得暗中写成已实现或已选型。
3. Q1–Q239 保持 `Unknown`，排除在本版本契约范围之外；后续恢复时走正式修订流程。
4. 依据源码、测试、CI 和设备证据建立实现状态基线；在此之前不得把任何条款标成 `Implemented`。
5. 冻结授权已记录（G6 PASS）；冻结不构成产品实现授权，也不授予 Runtime/Renderer/Plugin/Platform 实现批准。
6. 契约冻结后可另行启动只读源码与依赖审计；产品代码修改仍需单独授权。
## 6. 追溯关系

- 决策证据：[phase-0.2-evidence.md](../decisions/phase-0.2-evidence.md)
- 决策账本：[floom-2.0-decision-ledger.md](../decisions/floom-2.0-decision-ledger.md)
- 差距矩阵：[decision-gap-matrix.md](./decision-gap-matrix.md)
- Phase 0.3 契约评审记录：[architecture-contract-review.md](./architecture-contract-review.md)
- Phase 0.4 Owner Review & Approval 记录 / Phase 0.5 Owner Decision & Scope Resolution（Owner Adjudication Recorded / Not Frozen）：[architecture-contract-approval.md](./architecture-contract-approval.md)
- Phase 0.5 Coding Agent Prompt：[phase-0.5-coding-agent-prompt.md](./phase-0.5-coding-agent-prompt.md)
- Phase 0.1 历史核对与 remediation 证据：[remediation-status.md](./remediation-status.md)
