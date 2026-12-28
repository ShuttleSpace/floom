# Floom 2.0 Decision Gap Matrix

> 阶段：Remediation Phase 0.5 — Owner Decision & Scope Resolution（Owner Adjudication Recorded）
> 核对日期：2026-12-28
> Phase 0.5 执行基线：`main` @ `728600cf`
> Phase 0.5 结果提交：`2093e27d`
> 关联账本：[Floom 2.0 Owner Decision Ledger](../decisions/floom-2.0-decision-ledger.md)
> 决策证据：[Phase 0.2 决策恢复证据](../decisions/phase-0.2-evidence.md)
> 契约草案：[Architecture Contract 草案](./architecture-contract-draft.md)
> 契约评审：[Architecture Contract Review 记录](./architecture-contract-review.md)
> 审批记录 / Phase 0.5 执行记录：[Architecture Contract Approval 记录](./architecture-contract-approval.md)

## 1. 方法与限制

本矩阵把两个维度显式分开：

- **Decision Evidence（决策证据）**：是否有可核验的 Owner 目标、题目与选项。Phase 0.2 已从原始对话响应恢复 Q240–Q253（`E1`，题目完整），其余 Q1–Q239 仍为 `Unknown`。
- **Implementation Evidence（实现证据）**：源码、测试、CI 与平台/设备证据。Phase 0.2 **未做产品实现审计**，所有 Q 的该列均为 `Not Audited`（Q1–Q239 因无目标契约同时也是未映射/未知）。

因此：`Target Contract` 已恢复的 14 条只说明 Owner 选择存在，不说明已实现；`Implementation Status = Not Audited` 不等于未实现；`Unknown` 也不等于未实现。禁止仅根据 crate 目录名、文件名、类型名或历史提交反推 Q 映射或实现状态。

状态枚举：`Implemented / Partial / Stub / Planned / Unsupported / Not Audited / Unknown`。本阶段：Q1–Q239 `Unknown`；Q240–Q253 `Not Audited`。

### 1.1 Phase 0.3 契约归属与 Phase 0.5 Owner Decision 状态（Q240–Q253）

Phase 0.3 已将 Q241–Q245 新增归属到 AC-9–AC-13，并将 Q240–Q253 的 14 条决策分别映射到 AC-1–AC-13。Phase 0.4 已记录逐条 Owner Review 为暂缓；Phase 0.5（2026-12-28）已记录 Owner Adjudication：AC-1–AC-13 为 9 Approved / 4 Modified，D-01–D-09 为 7 Approved / 2 Modified（D-04、D-05 移入 ADR/PoC），五项 Scope Decisions 均为 Approved；G6 FAIL（Owner Freeze Authorization Missing），未冻结。映射与 Owner 裁决不等于实现批准；Q1–Q239 仍无决策条款映射，保持 `Unknown`。

| Q | 契约条款 | 归属审阅状态 |
|---|---|---|
| Q240 | AC-2 | Owner Verdict: Approved；Not Frozen（G6） |
| Q241 | AC-9 | Owner Verdict: Approved；Not Frozen（G6） |
| Q242 | AC-10 | Owner Verdict: Approved；Not Frozen（G6） |
| Q243 | AC-11 | Owner Verdict: Approved；Not Frozen（G6） |
| Q244 | AC-12 | Owner Verdict: Approved；Not Frozen（G6） |
| Q245 | AC-13 | Owner Verdict: Approved；Not Frozen（G6） |
| Q246 | AC-2 | Owner Verdict: Approved；Not Frozen（G6） |
| Q247 | AC-1 | Owner Verdict: Modified；Not Frozen（G6） |
| Q248 | AC-3 | Owner Verdict: Modified；Not Frozen（G6） |
| Q249 | AC-4 | Owner Verdict: Modified；Not Frozen（G6） |
| Q250 | AC-5 | Owner Verdict: Approved；Not Frozen（G6） |
| Q251 | AC-6 | Owner Verdict: Modified；Not Frozen（G6） |
| Q252 | AC-7 | Owner Verdict: Approved；Not Frozen（G6） |
| Q253 | AC-8 | Owner Verdict: Approved；Not Frozen（G6） |

## 2. Q1–Q253 差异矩阵

| Q-ID | Decision Evidence | Target Contract（Owner 决策） | Implementation Evidence | Implementation Status | Existing Crate Mapping | Migration | Dependencies | Phase / Gate | Risk |
|---|---|---|---|---|---|---|---|---|---|
| Q1 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q2 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q3 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q4 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q5 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q6 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q7 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q8 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q9 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q10 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q11 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q12 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q13 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q14 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q15 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q16 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q17 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q18 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q19 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q20 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q21 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q22 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q23 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q24 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q25 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q26 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q27 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q28 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q29 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q30 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q31 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q32 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q33 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q34 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q35 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q36 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q37 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q38 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q39 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q40 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q41 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q42 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q43 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q44 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q45 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q46 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q47 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q48 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q49 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q50 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q51 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q52 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q53 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q54 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q55 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q56 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q57 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q58 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q59 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q60 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q61 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q62 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q63 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q64 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q65 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q66 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q67 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q68 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q69 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q70 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q71 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q72 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q73 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q74 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q75 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q76 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q77 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q78 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q79 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q80 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q81 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q82 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q83 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q84 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q85 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q86 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q87 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q88 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q89 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q90 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q91 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q92 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q93 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q94 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q95 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q96 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q97 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q98 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q99 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q100 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q101 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q102 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q103 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q104 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q105 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q106 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q107 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q108 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q109 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q110 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q111 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q112 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q113 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q114 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q115 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q116 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q117 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q118 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q119 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q120 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q121 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q122 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q123 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q124 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q125 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q126 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q127 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q128 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q129 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q130 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q131 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q132 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q133 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q134 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q135 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q136 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q137 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q138 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q139 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q140 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q141 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q142 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q143 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q144 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q145 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q146 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q147 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q148 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q149 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q150 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q151 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q152 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q153 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q154 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q155 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q156 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q157 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q158 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q159 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q160 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q161 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q162 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q163 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q164 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q165 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q166 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q167 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q168 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q169 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q170 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q171 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q172 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q173 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q174 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q175 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q176 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q177 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q178 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q179 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q180 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q181 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q182 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q183 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q184 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q185 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q186 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q187 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q188 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q189 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q190 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q191 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q192 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q193 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q194 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q195 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q196 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q197 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q198 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q199 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q200 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q201 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q202 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q203 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q204 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q205 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q206 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q207 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q208 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q209 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q210 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q211 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q212 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q213 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q214 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q215 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q216 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q217 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q218 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q219 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q220 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q221 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q222 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q223 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q224 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q225 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q226 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q227 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q228 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q229 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q230 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q231 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q232 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q233 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q234 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q235 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q236 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q237 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q238 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q239 | Unknown（无可靠历史原文） | Unknown（待可靠决策记录；不得用代码或推荐项反推） | Not Audited（未做实现核对；且无目标契约） | Unknown | Not Audited / 未映射 | Unknown（待目标契约） | Unknown（待目标契约） | Blocked — 待 Q1–Q239 可靠决策记录恢复 | High — 决策证据与实现证据均缺 |
| Q240 | Conversation-Recovered（E1；Round 40；题目完整=是） | Q240-A：提前实现全部抽象（原始选择保留；按后轮 Q246-B 限定：契约优先、只实现 MVP 所需能力）（契约条款 AC-2；Owner Verdict: Approved；Not Frozen（G6）） | Not Audited（本轮仅恢复决策证据，未核对源码/测试/CI/设备） | Not Audited | Not Audited（禁止按目录名推断） | 待实现审计（不因决策恢复而启动） | 待审计（需 ADR/PoC 与后续决策） | Owner Review 已记录；未冻结（G6）→ 架构冻结前不得进入实现批准 | Unknown（实现证据未审计）；契约方向已恢复 |
| Q241 | Conversation-Recovered（E1；Round 40；题目完整=是） | Q241-D：最小 Runtime 按需组合服务；以 Feature Graph、二进制与运行时成本验证无隐性依赖（契约条款 AC-9；Owner Verdict: Approved；Not Frozen（G6）） | Not Audited（本轮仅恢复决策证据，未核对源码/测试/CI/设备） | Not Audited | Not Audited（禁止按目录名推断） | 待实现审计（不因决策恢复而启动） | 待审计（需 ADR/PoC 与后续决策） | Owner Review 已记录；未冻结（G6）→ 架构冻结前不得进入实现批准 | Unknown（实现证据未审计）；契约方向已恢复 |
| Q242 | Conversation-Recovered（E1；Round 40；题目完整=是） | Q242-D：区分 UI、资源、逻辑与原生代码变更；定义参考环境与场景，保留原目标并如实报告未达标项（契约条款 AC-10；Owner Verdict: Approved；Not Frozen（G6）） | Not Audited（本轮仅恢复决策证据，未核对源码/测试/CI/设备） | Not Audited | Not Audited（禁止按目录名推断） | 待实现审计（不因决策恢复而启动） | 待审计（需 ADR/PoC 与后续决策） | Owner Review 已记录；未冻结（G6）→ 架构冻结前不得进入实现批准 | Unknown（实现证据未审计）；契约方向已恢复 |
| Q243 | Conversation-Recovered（E1；Round 40；题目完整=是） | Q243-D：共享应用语义、状态与契约；允许平台原生表现差异，以行为和语义测试为主（契约条款 AC-11；Owner Verdict: Approved；Not Frozen（G6）） | Not Audited（本轮仅恢复决策证据，未核对源码/测试/CI/设备） | Not Audited | Not Audited（禁止按目录名推断） | 待实现审计（不因决策恢复而启动） | 待审计（需 ADR/PoC 与后续决策） | Owner Review 已记录；未冻结（G6）→ 架构冻结前不得进入实现批准 | Unknown（实现证据未审计）；契约方向已恢复 |
| Q244 | Conversation-Recovered（E1；Round 40；题目完整=是） | Q244-D：可机器读取的项目模型、诊断与验证工具；写入和执行受权限、范围、审批及审计约束（契约条款 AC-12；Owner Verdict: Approved；Not Frozen（G6）） | Not Audited（本轮仅恢复决策证据，未核对源码/测试/CI/设备） | Not Audited | Not Audited（禁止按目录名推断） | 待实现审计（不因决策恢复而启动） | 待审计（需 ADR/PoC 与后续决策） | Owner Review 已记录；未冻结（G6）→ 架构冻结前不得进入实现批准 | Unknown（实现证据未审计）；契约方向已恢复 |
| Q245 | Conversation-Recovered（E1；Round 40；题目完整=是） | Q245-D：先审计现有实现和依赖，建立 Keep/Refactor/Replace/Remove 台账；关键选型经 PoC、ADR 和 Owner 批准（契约条款 AC-13；Owner Verdict: Approved；Not Frozen（G6）） | Not Audited（本轮仅恢复决策证据，未核对源码/测试/CI/设备） | Not Audited | Not Audited（禁止按目录名推断） | 待实现审计（不因决策恢复而启动） | 待审计（需 ADR/PoC 与后续决策） | Owner Review 已记录；未冻结（G6）→ 架构冻结前不得进入实现批准 | Unknown（实现证据未审计）；契约方向已恢复 |
| Q246 | Conversation-Recovered（E1；Round 41；题目完整=是） | Q246-B：契约优先，提前定义完整架构与公共契约，但只实现 MVP 所需能力，不允许空实现冒充支持（对 Q240-A 的澄清）（契约条款 AC-2；Owner Verdict: Approved；Not Frozen（G6）） | Not Audited（本轮仅恢复决策证据，未核对源码/测试/CI/设备） | Not Audited | Not Audited（禁止按目录名推断） | 待实现审计（不因决策恢复而启动） | 待审计（需 ADR/PoC 与后续决策） | Owner Review 已记录；未冻结（G6）→ 架构冻结前不得进入实现批准 | Unknown（实现证据未审计）；契约方向已恢复 |
| Q247 | Conversation-Recovered（E1；Round 42；题目完整=是） | Q247-D：独立 Floom 2.0 Vision；继承性能、低资源、开发体验、AI-first、正确性、安全和无障碍；废止冲突的 1.x 非目标，旧文档保留为历史基线（契约条款 AC-1；Owner Verdict: Modified；Not Frozen（G6）） | Not Audited（本轮仅恢复决策证据，未核对源码/测试/CI/设备） | Not Audited | Not Audited（禁止按目录名推断） | 待实现审计（不因决策恢复而启动） | 待审计（需 ADR/PoC 与后续决策） | Owner Review 已记录；未冻结（G6）→ 架构冻结前不得进入实现批准 | Unknown（实现证据未审计）；契约方向已恢复 |
| Q248 | Conversation-Recovered（E1；Round 43；题目完整=是） | Q248-D：DOM/CSS 为语义 UI 主路径，Canvas/WebGPU 负责复杂绘制；现有 Canvas Backend 为过渡和特定场景实现（契约条款 AC-3；Owner Verdict: Modified；Not Frozen（G6）） | Not Audited（本轮仅恢复决策证据，未核对源码/测试/CI/设备） | Not Audited | Not Audited（禁止按目录名推断） | 待实现审计（不因决策恢复而启动） | 待审计（需 ADR/PoC 与后续决策） | Owner Review 已记录；未冻结（G6）→ 架构冻结前不得进入实现批准 | Unknown（实现证据未审计）；契约方向已恢复 |
| Q249 | Conversation-Recovered（E1；Round 43；题目完整=是） | Q249-D：IDL 为契约事实来源，生成 C ABI、语言绑定及隔离域协议；现有 C ABI 作为一种 Backend 逐步迁移（契约条款 AC-4；Owner Verdict: Modified；Not Frozen（G6）） | Not Audited（本轮仅恢复决策证据，未核对源码/测试/CI/设备） | Not Audited | Not Audited（禁止按目录名推断） | 待实现审计（不因决策恢复而启动） | 待审计（需 ADR/PoC 与后续决策） | Owner Review 已记录；未冻结（G6）→ 架构冻结前不得进入实现批准 | Unknown（实现证据未审计）；契约方向已恢复 |
| Q250 | Conversation-Recovered（E1；Round 43；题目完整=是） | Q250-D：按信任和风险分级；MVP 先验证可信 Provider 闭环；隔离执行域按平台能力分阶段实现；禁止把静态链接误称为沙箱（契约条款 AC-5；Owner Verdict: Approved；Not Frozen（G6）） | Not Audited（本轮仅恢复决策证据，未核对源码/测试/CI/设备） | Not Audited | Not Audited（禁止按目录名推断） | 待实现审计（不因决策恢复而启动） | 待审计（需 ADR/PoC 与后续决策） | Owner Review 已记录；未冻结（G6）→ 架构冻结前不得进入实现批准 | Unknown（实现证据未审计）；契约方向已恢复 |
| Q251 | Conversation-Recovered（E1；Round 43；题目完整=是） | Q251-D：建立 WebView/Native Composition 能力矩阵；按真实 Provider 认证开放；缺失明确 Unsupported；不影响其他平台交付（契约条款 AC-6；Owner Verdict: Modified；Not Frozen（G6）） | Not Audited（本轮仅恢复决策证据，未核对源码/测试/CI/设备） | Not Audited | Not Audited（禁止按目录名推断） | 待实现审计（不因决策恢复而启动） | 待审计（需 ADR/PoC 与后续决策） | Owner Review 已记录；未冻结（G6）→ 架构冻结前不得进入实现批准 | Unknown（实现证据未审计）；契约方向已恢复 |
| Q252 | Conversation-Recovered（E1；Round 43；题目完整=是） | Q252-D：优先 UI/资源更新和状态保留；逻辑代码按可证明安全边界分类；原生代码仍允许重建或重启（契约条款 AC-7；Owner Verdict: Approved；Not Frozen（G6）） | Not Audited（本轮仅恢复决策证据，未核对源码/测试/CI/设备） | Not Audited | Not Audited（禁止按目录名推断） | 待实现审计（不因决策恢复而启动） | 待审计（需 ADR/PoC 与后续决策） | Owner Review 已记录；未冻结（G6）→ 架构冻结前不得进入实现批准 | Unknown（实现证据未审计）；契约方向已恢复 |
| Q253 | Conversation-Recovered（E1；Round 43；题目完整=是） | Q253-D：先稳定统一协议和桌面端，再按设备认证扩展移动与 Web；远程访问始终有认证、权限和生产禁用边界（契约条款 AC-8；Owner Verdict: Approved；Not Frozen（G6）） | Not Audited（本轮仅恢复决策证据，未核对源码/测试/CI/设备） | Not Audited | Not Audited（禁止按目录名推断） | 待实现审计（不因决策恢复而启动） | 待审计（需 ADR/PoC 与后续决策） | Owner Review 已记录；未冻结（G6）→ 架构冻结前不得进入实现批准 | Unknown（实现证据未审计）；契约方向已恢复 |

## 3. 覆盖与统计

| 指标 | 数值 |
|---|---|
| Q1–Q253 矩阵覆盖 | 253 / 253 |
| 决策证据：Conversation-Recovered（E1） | 14（Q240–Q253） |
| 决策证据：Unknown | 239（Q1–Q239） |
| 已恢复题目的完整性 | 14 / 14 含标题 + 4 选项 + Owner 回答 |
| 已审计 Implementation Evidence | 0 / 253 |
| Implementation Status：Not Audited | 14（Q240–Q253） |
| Implementation Status：Unknown | 239（Q1–Q239） |
| Implementation Status：Implemented / Partial / Stub / Planned / Unsupported | 0 / 0 / 0 / 0 / 0 |
| 已验证实现差距分析 | 0 |
| Phase 0.3 契约条款覆盖 Q240–Q253 | 14 / 14（AC-1–AC-13；Owner 裁决 9 Approved / 4 Modified；未冻结，G6） |
| 架构契约冻结 / 实施批准 | 未冻结（G6 FAIL：Owner Freeze Authorization Missing）/ 未批准（当前不授权产品实现） |

## 4. Q240-A 与 Q246-B 的澄清关系（必须保留）

1. **Q240 的原始选择保留为 `A`（E1）**：长期架构与 MVP 范围题为「提前实现全部抽象」。不得删除、不得改写成其他字母。
2. **Q246 明确以该选择为前提提问（E1）**：题目为「你选择 Q240-A，希望采用哪种实施策略？」，Owner 选择 `B`：「契约优先：提前定义完整架构与公共契约，但只实现 MVP 所需能力，不允许空实现冒充支持」。
3. **澄清结论**：Q246-B 是对 Q240-A 的明确实施策略澄清；长期契约完整性保留，但「提前实现全部抽象」不得解释成「立即把全部基础设施/抽象落地」。只实现 MVP 真正需要的真实能力，禁止空实现、占位冒充支持和虚假能力声明。
4. **不扩大解释**：Q246-B 不自行决定模块、技术选型、数值目标或阶段交付清单；这些仍须 ADR/PoC、后续证据与 Owner Review。

## 5. 历史 Remediation 证据（不冒充 Q 映射）

以下工作有独立仓库/脚本/测试证据，但没有可靠 Q 映射，不能用于填写上表 Q 的 Target Contract 或实现状态：

| 历史阶段 | 提交 | 当前可核对产物 | 当前状态 |
|---|---|---|---|
| Phase 1 Repository Governance | `16443465` | `scripts/check-workspace-governance.py`、`AGENTS.md`、workspace 元数据 | Implemented（历史测试记录可查，本轮未重跑全门禁） |
| Phase 2 Shared Accessibility Algorithms | `59fa2d6f` | `AccessibilityFrame::apply_diff` / `reading_order`、ADR 0002 | Implemented（源码入口存在） |
| Phase 3 Agent Governance | `1902a727` | `docs/agent-governance.md`、证据/依赖/rustdoc 检查脚本 | Implemented（历史记录可查） |
| Phase 4 Standalone DevTools | `20145a7e` | `HostSnapshots`、`TcpTransport`、`HttpServer`、浏览器前端、ADR 0003 | Implemented / 验证 Partial（浏览器交互未自动化） |
| Phase 5 Component Gallery | `c75f7523` | `PreviewHost`、`PreviewRenderer`、夹具、快照、ADR 0004 | Implemented（后续 stories/tolerance 为额外演进） |

## 6. 解读与下一步
1. 本矩阵不是开始架构重构或产品实现的批准；Q240–Q253 仅恢复到决策证据层，实现证据全部未审计。
2. Q240–Q253 已形成 Architecture Contract 草案与 Phase 0.3 评审记录（见 [architecture-contract-draft.md](./architecture-contract-draft.md)、[architecture-contract-review.md](./architecture-contract-review.md)）；Phase 0.5（2026-12-28）已记录 Owner Adjudication（AC 9 Approved / 4 Modified；D 7 Approved / 2 Modified；Scope 5 Approved），但 G6 FAIL（Owner Freeze Authorization Missing），仍未冻结；必须另行取得 Owner Freeze 授权后才能冻结。
3. Q1–Q239 继续保留 Unknown，直到找到可靠历史对话记录；不得用 Q240–Q253 的选择、代码现状或推荐项自动补全。
4. 在 Owner Review 通过并完成架构冻结之后，下一步才对 Q240–Q253 逐条执行源码/测试/CI/设备实现审计，先填 `Implementation Evidence`，再更新 `Implementation Status`；在此之前保持全部 `Not Audited`。
5. Phase 1–5 工作不重复实施，也不误标为 Q1–Q253 结果；对 Q 实现差距的判断必须有实际代码与验证证据。
