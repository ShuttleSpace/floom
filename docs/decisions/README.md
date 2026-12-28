# Floom 2.0 决策索引

> 阶段：Remediation Phase 0.5 — Owner Decision & Scope Resolution（Owner Adjudication Recorded）
> 核对日期：2026-12-28
> Phase 0.5 执行基线：`main` @ `728600cf`
> Phase 0.5 结果提交：`2093e27d`
> Phase 0.3 评审：[Architecture Contract Review 记录](../architecture-2.0/architecture-contract-review.md)
> Phase 0.4 审批 / Phase 0.5 执行：[Architecture Contract Approval 记录](../architecture-2.0/architecture-contract-approval.md)

## 1. 证据声明（必须先读）

Phase 0.1 保留，但其「Q1–Q253 全部 Unknown」的结论已按 Phase 0.2 修正：**原始 Round 归档缺失，不等于此前对话中已经确认的 Owner 选择不存在**。

本轮从本机 Chrome HTTP 缓存离线恢复 ChatGPT 对话响应（`/backend-api/conversations/<id>`），恢复了：

- **Q240–Q245**：Round 40，Owner 原始回答 `Q240: A / Q241: D / Q242: D / Q243: D / Q244: D / Q245: D`；
- **Q246**：Round 41，Owner 回答 `Q246: B`（对 Q240-A 的明确实施策略澄清）；
- **Q247**：Round 42，Owner 回答 `Q247: D`（独立 Floom 2.0 Vision）；
- **Q248–Q253**：Round 43，Owner 全部选择 `D`（Web Renderer、Plugin IDL、插件执行模型、WebView/Native Composition、热重载、DevTools）。

这些是**对话来源的决策证据**（证据等级 `E1`：原始提问 + 完整选项 + Owner 回答消息；消息 ID、时间、来源与原文见 [phase-0.2-evidence.md](./phase-0.2-evidence.md)），不是原始 Round 归档本身。Q1–Q239 未在本轮恢复，继续保留 `Unknown`。

## 2. 状态维度与图例

决策证据与实现证据必须分开记录，不能因为拿到目标契约就推断实现状态，也不能因为实现未审计就否认已恢复的 Owner 选择。

### 决策证据状态

| 状态 | 含义 |
|---|---|
| `Original` | 存在原始 Round 归档或可核验的原始文件 |
| `Conversation-Recovered` | 从原始对话响应恢复出完整题目与 Owner 回答 |
| `Partial` | 只有摘要/复述或缺少完整题目/选项 |
| `Unknown` | 没有可用可靠来源，禁止自行补全 |

### 实现状态

| 状态 | 含义 |
|---|---|
| `Implemented` | 有源码、测试、CI 或平台证据 |
| `Partial` / `Stub` / `Planned` / `Unsupported` | 均须有对应实现证据 |
| `Not Audited` | 本轮尚未完成实现核对；不等于已实现或未实现 |
| `Unknown` | 无目标契约或实现证据，不能判断 |

## 3. 主题索引

| 主题 | 已恢复的编号 | 决策证据状态 | 说明 |
|---|---|---|---|
| Product Vision | Q247-D | Conversation-Recovered (E1) | 独立 Floom 2.0 Vision，旧文档为历史基线 |
| Architecture Contract & MVP 范围 | Q240-A、Q246-B | Conversation-Recovered (E1) | Q246-B 澄清 Q240-A：契约优先，只实现 MVP 需要的能力；禁止空实现冒充支持 |
| Runtime / 工程质量边界 | Q241–Q245 | Conversation-Recovered (E1) | 最小 Runtime、反馈目标、Native/Web 语义一致性、AI 安全边界、源码审计与选型；已归属 AC-9–AC-13（Owner 裁决 9 Approved / 4 Modified；未冻结，G6） |
| Renderer | Q248-D | Conversation-Recovered (E1) | Web 语义 UI 主路径 DOM/CSS；Canvas/WebGPU 复杂绘制 |
| Plugin / Security | Q249-D、Q250-D | Conversation-Recovered (E1) | IDL 契约来源；分级信任与分阶段隔离执行 |
| Platform / Native Composition | Q251-D | Conversation-Recovered (E1) | 能力矩阵与真实 Provider 认证；缺失明确 Unsupported |
| Developer Experience / DevTools | Q252-D、Q253-D | Conversation-Recovered (E1) | 热重载优先 UI/资源与状态保留；统一协议与桌面优先，远程安全边界 |
| Release | 未提供 | Unknown | Q1–Q239 中未恢复 |
| Migration | 未提供 | Unknown | Q1–Q239 中未恢复 |

## 4. 重点引用关系

- `Q240-A`：Owner 原始选择 `A`（「提前实现全部抽象」），保留为原始记录。
- `Q246-B`：对 Q240-A 的**后轮澄清**。Q246 明确问「你选择 Q240-A，希望采用哪种实施策略？」，Owner 选择 B「契约优先：提前定义完整架构与公共契约，但只实现 MVP 所需能力，不允许空实现冒充支持」。因此 Q240-A 不得再解释为「立即实现全部基础设施」。
- `Q247-D`：独立的 Floom 2.0 Vision；旧文档保留为历史基线。
- `Q248–Q253`：Round 43 的六项衔接决策，全部为 D；本阶段据此形成 [Architecture Contract 草案](../architecture-2.0/architecture-contract-draft.md)。Phase 0.4 已逐条记录 Owner Review 为暂缓；Phase 0.5 已记录 Owner Adjudication（2026-12-28）：AC 9 Approved / 4 Modified，D 7 Approved / 2 Modified（D-04、D-05 移入 ADR/PoC），五项 Scope Decisions 均为 Approved；G6 FAIL（Owner Freeze Authorization Missing），**未冻结**。

## 5. 覆盖与门禁

| 检查项 | 结果 |
|---|---|
| Q1–Q253 账本行数 | 253 / 253 |
| 已恢复决策（Conversation-Recovered，E1） | 14 / 253（Q240–Q253） |
| 决策证据 `Unknown` | 239 / 253（Q1–Q239） |
| 恢复题目完整性（标题 + 4 选项 + Owner 回答） | 14 / 14 |
| 实现证据已审计 | 0 / 253 |
| Q240–Q253 实现状态 | `Not Audited`（14 / 14） |
| Phase 0.3 契约条款覆盖 | Q240–Q253 → AC-1–AC-13（14 / 14；Owner 已裁决 9 Approved / 4 Modified；未冻结，G6） |
| Phase 0.5 Owner 裁决输入 | Owner Adjudication Recorded（2026-12-28）：AC 9 Approved / 4 Modified / 0 Deferred；D 7 Approved / 2 Modified（7 Approve into clause，2 Move to ADR/PoC）；Scope Decisions 5 Approved |
| 架构契约冻结 / 实施批准 | 未冻结（G6 FAIL：Owner Freeze Authorization Missing）/ 未批准（当前不授权产品实现；契约冻结后可另行启动只读源码与依赖审计，产品代码修改仍需单独授权） |
| Q1–Q239 决策/实现状态 | `Unknown`（239 / 239） |
| 架构冻结 / 进入实施批准 | Owner Review 已记录；冻结未批准（G6 FAIL）；产品实现未批准 |

## 6. 相关文档

- [Phase 0.2 决策恢复证据](./phase-0.2-evidence.md)
- [Floom 2.0 决策账本](./floom-2.0-decision-ledger.md)
- [Decision Gap Matrix](../architecture-2.0/decision-gap-matrix.md)
- [Architecture Contract 草案](../architecture-2.0/architecture-contract-draft.md)
- [Phase 0.3 Architecture Contract Review 记录](../architecture-2.0/architecture-contract-review.md)
- [Phase 0.4 Architecture Contract Owner Review & Approval 记录](../architecture-2.0/architecture-contract-approval.md)
- [Phase 0.5 Owner Decision & Scope Resolution 执行记录（§8）](../architecture-2.0/architecture-contract-approval.md)
- [Phase 0.5 Coding Agent Prompt](../architecture-2.0/phase-0.5-coding-agent-prompt.md)
- [Remediation Phase 1–5 状态核对](../architecture-2.0/remediation-status.md)
- [仓库基线审计 2026-12](../audits/2026-12.md)

> 后续：Q1–Q239 保持 `Unknown`，直到找到可靠历史对话记录并逐条核对；Q240–Q253 的实现状态只有在源码/测试/CI/设备证据完成后才可更新。不得以本索引直接驱动 Runtime、Renderer、Platform 或 Plugin 改动。
