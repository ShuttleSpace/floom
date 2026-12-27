# Floom 2.0 Architecture Contract Owner Review & Approval 记录

> 阶段：Remediation Phase 0.4 — Owner Review & Architecture Contract Approval
> 记录日期：2026-12-28
> 仓库基线：`main` @ `cf0f3d99`
> 评审状态：**Owner Review Incomplete / 未冻结**
> 契约草案：[architecture-contract-draft.md](./architecture-contract-draft.md)
> Phase 0.3 评审记录：[architecture-contract-review.md](./architecture-contract-review.md)
> Phase 0.5 执行提示词：[phase-0.5-coding-agent-prompt.md](./phase-0.5-coding-agent-prompt.md)
> 决策证据：[phase-0.2-evidence.md](../decisions/phase-0.2-evidence.md)
> 决策账本：[floom-2.0-decision-ledger.md](../decisions/floom-2.0-decision-ledger.md)
> 差距矩阵：[decision-gap-matrix.md](./decision-gap-matrix.md)

## 1. 本阶段范围与权限说明

Phase 0.4 逐条记录 AC-1–AC-13 及 Phase 0.3 标记的派生解释的 Owner Review 结果，并据此决定是否冻结架构契约。

- 本记录只使用 Phase 0.2 恢复的 Q240–Q253（E1）和 Phase 0.3 评审记录作为输入；不从源码、目录名、测试名或历史 remediation 文档反推 Owner 决策。
- **本轮没有收到 Owner 对 AC-1–AC-13 或派生解释的逐条明确裁决。** 因此，任何条款都不能被记作 Owner 已批准；下表的 `Owner 审批结果` 一律为 `暂缓（待 Owner 明确裁决）`。
- 下表的 `审阅建议` 是评审方基于已有证据提出的处置建议，不等于 Owner 批准，也不改变原条款的效力状态。
- Q1–Q239 仍为 `Unknown`；实现状态仍全部为 `Not Audited`。

## 2. AC-1–AC-13 逐条 Owner Review 记录

| 条款 | 对应 Owner 决策 | 审阅建议 | 建议理由与边界 | 派生解释处理建议 | Owner 审批结果 |
|---|---|---|---|---|---|
| AC-1 Vision | Q247-D | 建议批准（附后续动作） | 独立 Vision 与七项继承目标有 E1 依据；需后续补齐被废止的 1.x 非目标清单 | D-01 建议批准 | 暂缓（待 Owner 明确裁决） |
| AC-2 契约优先与实施真实性 | Q240-A；Q246-B | 建议批准 | Q246-B 已明确澄清 Q240-A；核心为契约完整、MVP 只做真实需要能力、禁止空实现 | D-02 建议批准 | 暂缓（待 Owner 明确裁决） |
| AC-3 Web Renderer 主路径 | Q248-D | 建议修改 | 核心方向有 E1 依据；D-04 将具体测试设计写成条款内容，超出 Owner 原选项 | D-03 建议批准；D-04 建议暂缓/移出条款 | 暂缓（待 Owner 明确裁决） |
| AC-4 Plugin IDL 与 ABI | Q249-D | 建议修改 | 核心方向有 E1 依据；D-05 是一致性工程方法，Owner 未明确规定生成一致性校验机制 | D-05 建议暂缓/移出条款 | 暂缓（待 Owner 明确裁决） |
| AC-5 Plugin 执行与信任 | Q250-D | 建议批准 | 信任分级、MVP 可信 Provider、分阶段隔离和静态链接边界均有 E1 依据 | D-06 建议批准 | 暂缓（待 Owner 明确裁决） |
| AC-6 WebView / Native Composition | Q251-D | 建议修改 | 能力矩阵、Provider 认证、Unsupported 有 E1 依据；D-07 的「验证等级」维度为派生且未定义 | D-07 建议修改或暂缓 | 暂缓（待 Owner 明确裁决） |
| AC-7 热重载边界 | Q252-D | 建议批准 | UI/资源与状态保留优先、逻辑受安全边界约束、原生可重建/重启均有 E1 依据 | D-08 建议批准 | 暂缓（待 Owner 明确裁决） |
| AC-8 DevTools | Q253-D | 建议批准 | 统一协议与桌面优先、按设备认证扩展、远程认证/权限/生产禁用有 E1 依据 | D-09 建议批准 | 暂缓（待 Owner 明确裁决） |
| AC-9 Runtime 按需组合与成本证据 | Q241-D | 建议批准 | 按需组合服务、Feature Graph、二进制与运行时成本验证均有 E1 依据；具体机制仍待 ADR/PoC | 无标记派生解释；未决机制暂缓 | 暂缓（待 Owner 明确裁决） |
| AC-10 开发反馈与测量 | Q242-D | 建议批准 | 变更分类、参考环境与场景、`<2s` 目标及如实报告均有 E1 依据；测量细节仍待 ADR/PoC | 无标记派生解释；未决机制暂缓 | 暂缓（待 Owner 明确裁决） |
| AC-11 跨平台语义边界 | Q243-D | 建议批准 | 共享语义/状态/契约、原生表现差异、行为与语义测试均有 E1 依据；共享格式与测试套件待 ADR/PoC | 无标记派生解释；未决机制暂缓 | 暂缓（待 Owner 明确裁决） |
| AC-12 AI-first 权限与审计边界 | Q244-D | 建议批准 | 可机器读取模型、诊断/验证工具、权限/范围/审批/审计四要素均有 E1 依据；策略细节待安全 PoC/ADR | 无标记派生解释；未决机制暂缓 | 暂缓（待 Owner 明确裁决） |
| AC-13 源码审计与选型治理 | Q245-D | 建议批准 | 先审计、Keep/Refactor/Replace/Remove 台账、PoC/ADR/Owner 批准均有 E1 依据；不宣称审计已完成 | 无标记派生解释；未决机制暂缓 | 暂缓（待 Owner 明确裁决） |

## 3. 派生解释逐条审批结果

下表覆盖草案中所有标记为派生/待确认的解释；审阅建议不构成批准，Owner 审批结果均待明确裁决。

| 编号 | 条款 | 草案位置 | 派生/待确认内容 | 审阅建议 | Owner 审批结果 |
|---|---|---|---|---|---|
| D-01 | AC-1 | 草案 §3.1 第 4 条 | 具体目标调整须待后续 Owner 决策或 ADR | 建议批准（治理边界） | 暂缓（待 Owner 明确裁决） |
| D-02 | AC-2 | 草案 §3.2 第 4 条 | `Supported/Implemented` 声明必须有真实实现与验收证据，否则如实标未实现/未审计/`Unsupported` | 建议批准（Q246-B 的自然边界） | 暂缓（待 Owner 明确裁决） |
| D-03 | AC-3 | 草案 §3.3 第 3 条 | 保留 Canvas Backend 不得等同于已交付 Web 主路径 | 建议批准（过渡定位限制） | 暂缓（待 Owner 明确裁决） |
| D-04 | AC-3 | 草案 §3.3 第 4 条 | Web Renderer 契约测试围绕语义、可访问性、状态和交互证据设计 | 建议暂缓；具体测试设计移至 ADR/PoC，不写成 Owner 契约条款 | 暂缓（待 Owner 明确裁决） |
| D-05 | AC-4 | 草案 §3.4 第 4 条 | 避免手写多地漂移的契约并进行生成一致性验证 | 建议暂缓；作为工程实现要求待 ADR/PoC 确认 | 暂缓（待 Owner 明确裁决） |
| D-06 | AC-5 | 草案 §3.5 第 3 条 | 隔离执行域分阶段实现，不得提前承诺尚未落地隔离 | 建议批准（与 Q250-D 一致的限制） | 暂缓（待 Owner 明确裁决） |
| D-07 | AC-6 | 草案 §3.6 第 2 条 | 认证需覆盖平台、实现证据和验证等级 | 建议修改或暂缓；保留平台/实现证据，删除或另定义未确定的「验证等级」 | 暂缓（待 Owner 明确裁决） |
| D-08 | AC-7 | 草案 §3.7 第 3 条 | 现有重启式 `--watch` 不得等同于状态保留热重载 | 建议批准（边界澄清） | 暂缓（待 Owner 明确裁决） |
| D-09 | AC-8 | 草案 §3.8 第 4 条 | 不得从本条自行发明默认端口、令牌流程或权限列表 | 建议批准（治理边界） | 暂缓（待 Owner 明确裁决） |

## 4. AC-9–AC-13 未决机制清单（非派生解释）

这些内容已被草案明确留给后续 ADR/PoC，不构成已批准的机制选择；Owner 审批结果同样为暂缓。

| 条款 | 未决机制 |
|---|---|
| AC-9 | 服务清单、Feature Graph 格式、成本指标与阈值、平台裁剪策略 |
| AC-10 | 参考环境配置、场景矩阵、测量命令、未达标报告格式 |
| AC-11 | 共享契约格式、行为/语义测试套件、可访问性基线 |
| AC-12 | 角色权限模型、审批节点、审计格式、自动化边界 |
| AC-13 | 审计范围与顺序、Keep/Refactor/Replace/Remove 台账格式、PoC/ADR 批准流程 |

## 5. 冻结决定

**决定：不冻结 Architecture Contract。**

依据：

1. AC-1–AC-13 的 Owner 逐条审批结果全部为 `暂缓（待 Owner 明确裁决）`，不存在 Owner 对契约的批准。
2. 9 项派生解释均未获得 Owner 明确确认；其中 D-04、D-05、D-07 审阅建议修改或移出条款。
3. Q1–Q239 仍为 `Unknown`，全部实现状态仍为 `Not Audited`。
4. 根据 Phase 0.3 评审门槛，Owner 批准是冻结前置条件；本记录不构成冻结，也不构成实现批准。

架构契约继续保持 `DRAFT v0.3 / Owner Review Incomplete / 未冻结`。

## 6. Owner 后续动作与冻结条件

> Phase 0.5 执行格式见 [phase-0.5-coding-agent-prompt.md](./phase-0.5-coding-agent-prompt.md)。

Owner 需对下表逐项给出明确结论后，方可形成冻结决定：

- 对 AC-1–AC-13 逐条选择：`批准` / `修改（附修改文字）` / `暂缓（附解锁条件）`。
- 对 D-01–D-09 逐条选择：`批准` / `修改（附修改文字）` / `暂缓（附解锁条件）`。
- 若同意冻结，另行记录冻结日期、契约版本、批准范围及剩余暂缓项；若任一条款仍为暂缓，契约保持未冻结。
- 冻结前不启动 Q240–Q253 的实现审计规划，也不把草案当作实现批准。

## 7. 追溯关系

- Phase 0.3 评审记录：[architecture-contract-review.md](./architecture-contract-review.md)
- 契约草案：[architecture-contract-draft.md](./architecture-contract-draft.md)
- 决策证据：[phase-0.2-evidence.md](../decisions/phase-0.2-evidence.md)
- 决策账本：[floom-2.0-decision-ledger.md](../decisions/floom-2.0-decision-ledger.md)
- 差距矩阵：[decision-gap-matrix.md](./decision-gap-matrix.md)
- 历史 remediation 记录：[remediation-status.md](./remediation-status.md)
