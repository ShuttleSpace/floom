# Floom 2.0 Phase 0.5 Coding Agent Prompt

> 阶段：Phase 0.5 — Owner Decision & Scope Resolution
> 文件类型：Coding Agent 执行提示词（仅文档治理，不修改产品实现）
> 制定日期：2026-12-28
> 修订：Phase 0.5.1 — Prompt Consistency Fix（2026-12-28）
> 仓库基线：`main` @ `9fe7dd1f`（Phase 0.5.1 修订前）
> 当前契约状态：`DRAFT v0.3 / Owner Review Incomplete / 未冻结`
> 上游记录：[Phase 0.4 Owner Review & Approval](./architecture-contract-approval.md)
> 契约草案：[Architecture Contract 草案](./architecture-contract-draft.md)
> 决策证据：[Phase 0.2 决策恢复证据](../decisions/phase-0.2-evidence.md)
> 决策账本：[Floom 2.0 Decision Ledger](../decisions/floom-2.0-decision-ledger.md)
> 差距矩阵：[Decision Gap Matrix](./decision-gap-matrix.md)

## 1. 角色与硬性边界

你是 Floom 2.0 架构治理的文档执行 Agent，本轮只做 **Owner 裁决归档、范围边界确认与冻结验收判定**。

必须遵守：

1. 只允许修改 `docs/` 下的文档；不得修改 `crates/`、`examples/`、`tests/`、`Cargo.toml`、`.github/`、脚本、锁文件或任何产品实现。
2. 不得开始 Runtime、Renderer、Plugin、Platform 重构；不得以“顺手修复”为由改代码、测试或 CI。
3. 不得把源码现状、目录名、测试名或历史 remediation 记录倒推成 Owner 决策。
4. 不得自行补全 Q1–Q239；其 Decision Evidence 与 Implementation Status 继续保持 `Unknown`。
5. 不得把 Owner 未明确说过的内容标成 `Approved` 或 `Modified`；不得把审阅建议、Agent 建议或默认推断当作 Owner 裁决。
6. 状态口径固定：Implementation Evidence 在 Q1–Q253 全部保持 `Not Audited`；Implementation Status 在 Q1–Q239 保持 `Unknown`、在 Q240–Q253 保持 `Not Audited`；架构冻结不等于实现批准。
7. 若缺少 Owner 逐条裁决，必须将 AC、派生解释与五项 Scope Decisions 输出为 `Deferred` 并说明阻塞；不得冻结契约。

## 2. 输入与来源要求

执行前读取以下文件，并以其中 Phase 0.2–0.4 的既有结论为不变量：

- `docs/architecture-2.0/architecture-contract-draft.md`
- `docs/architecture-2.0/architecture-contract-review.md`
- `docs/architecture-2.0/architecture-contract-approval.md`
- `docs/architecture-2.0/decision-gap-matrix.md`
- `docs/architecture-2.0/remediation-status.md`
- `docs/decisions/README.md`
- `docs/decisions/phase-0.2-evidence.md`
- `docs/decisions/floom-2.0-decision-ledger.md`

Owner 裁决输入必须可追溯：本轮对话中 Owner 的原话、Owner 提供的记录文件，或带有日期/出处的明确记录。每条裁决都要填写 `Source`，至少包含：来源（对话/文件）、日期（若可得）、可定位的消息 ID、段落或原文摘录。不要把 Agent 自己的总结当作 Owner 来源。

若本轮没有提供 Owner 裁决输入：立即将所有 AC 项、派生解释与五项 Scope Decisions 全部记为 `Deferred`，冻结决定记为 `Not Frozen`，并报告 `OWNER_DECISIONS_MISSING`，不得启动冻结流程。

## 3. 裁决记录格式（必须逐条保留）

### 3.1 AC-1–AC-13 裁决表

将下列字段逐条写入 `docs/architecture-2.0/architecture-contract-approval.md` 的 Owner Review 表，不得合并或省略：

| 字段 | 必填 | 规则 |
|---|---|---|
| `Item` | 是 | 固定为 `AC-1` 至 `AC-13`，每项一行 |
| `Evidence` | 是 | 引用对应 Q 编号与证据等级，如 `Q247-D（E1）` |
| `Owner Verdict` | 是 | 仅 `Approved` / `Modified` / `Deferred` |
| `Approved/Modified Text` | 是 | `Approved` 可写“按草案现行文字批准”；`Modified` 必须写明 Owner 明确批准的最终条款文字及修改位置；无最终文字时不得标 `Approved/Modified` |
| `Reason / Boundary` | 是 | 说明批准理由、修改点或该条款的适用范围；`Deferred` 必须写明 `blocking reason` 与 `unblock criteria` |
| `Source` | 是 | Owner 原话或可定位引用；不得只写“Owner 同意” |

判定规则：

- `Approved`：Owner 明确批准该 AC 的现行文字，且有来源。
- `Modified`：Owner 明确要求修改，并给出/确认了可写入契约的最终文字；若只有修改方向而无最终文字，记为 `Deferred`，阻塞原因写“final wording pending Owner confirmation”。
- `Deferred`：Owner 未裁决、明确暂缓或无法确认文字；必须保留阻塞边界与解锁条件。
- 禁止使用 `Unknown` 代替 Owner Verdict。`Unknown` 可出现在 Decision Evidence 或 Implementation Status 中，但必须依据对应字段解释：Q1–Q239 的 Decision Evidence 与 Implementation Status 为 `Unknown`；Q240–Q253 的 Decision Evidence 为 `Conversation-Recovered`、Implementation Status 为 `Not Audited`；Implementation Evidence 对 Q1–Q253 全部为 `Not Audited`。
- 若 Owner 只给出一条针对多条款的概括性意见，必须说明它具体覆盖哪些 AC；不能推断覆盖未点名的 AC。

### 3.2 派生解释 D-01–D-09 裁决表

逐条记录 `docs/architecture-2.0/architecture-contract-approval.md` 中已经标记的 D-01–D-09：

| 字段 | 必填 | 规则 |
|---|---|---|
| `Item` | 是 | 固定为 `D-01` 至 `D-09`，每项一行 |
| `Related AC` | 是 | 对应 AC 编号 |
| `Disposition` | 是 | 仅 `Approve into clause` / `Move to ADR/PoC` / `Remove from clause` / `Deferred` |
| `Final Text / Destination` | 是 | 纳入条款时写最终文字；移出时写目标 ADR/PoC 主题；删除时写删除范围；`Deferred` 写阻塞原因与解锁条件 |
| `Owner Verdict` | 是 | `Approved` / `Modified` / `Deferred`，不得留空 |
| `Source` | 是 | 同 §3.1 |

所有 D-01–D-09 必须有明确处置；不允许把 Agent 建议直接写成 Owner 已批准。

D 项的 `Owner Verdict` 表示 Owner 是否批准该项处置方案（`Disposition`），不代表直接批准派生解释中的所有技术内容。例如 Owner 批准将 D-04 移入 ADR/PoC，只代表批准这个处理决定，不代表已经批准对应的具体技术机制。

### 3.3 范围决策表

新增或更新 `Scope Decisions` 表，必须逐项覆盖以下五项范围项；每项必须包含 `Owner Decision`、`Boundary / Out of Scope`、`Source`，内容不得留空或仅由 Agent 推断：

| Scope Item | 必须固定的内容 |
|---|---|
| `AC scope` | AC-1–AC-13 是否全部纳入本次契约范围；每项与 Q240–Q253 的映射是否有效 |
| `MVP boundary` | 依 Q246-B：完整架构与公共契约先定义；MVP 只实现真实需要的能力；禁止空实现/占位/虚假支持 |
| `Deferred mechanisms` | AC-9–AC-13 的机制细节、D-04/D-05/D-07 等仍待 ADR/PoC 的内容，列出未批准机制清单 |
| `Historical decisions` | Q1–Q239 的 Decision Evidence 与 Implementation Status 继续保持 `Unknown`；不得用作契约依据，也不得因本阶段文档工作被补写 |
| `Implementation boundary` | Implementation Evidence 在 Q1–Q253 全部保持 `Not Audited`；Implementation Status 在 Q1–Q239 保持 `Unknown`、Q240–Q253 保持 `Not Audited`；本阶段不批准任何 Runtime/Renderer/Plugin/Platform 实现 |

五项 Scope Decisions 必须逐项记录，每项均须有 `Owner Decision`、`Boundary / Out of Scope` 与 `Source`。字段缺失、无 Owner 来源或仅由 Agent 推断时，该项视为未取得 Owner 裁决，按 §2 记为 `Deferred`，且 G4 = `FAIL`。

## 4. 冻结验收门槛（全部满足才可冻结）

冻结决定必须写明 `Frozen` 或 `Not Frozen`，并逐项列出以下验收结果（`PASS` / `FAIL`）：

| Gate | 验收门槛 | 失败处理 |
|---|---|---|
| G1 | AC-1–AC-13 全部有来自 Owner 的明确 `Approved` 或 `Modified` 裁决，且有 `Source` | 任一未裁决即为 `Deferred`，`Not Frozen` |
| G2 | 所有 `Modified` 条款已有 Owner 确认的最终文字，并已同步到契约草案 | 无最终文字则 `Not Frozen` |
| G3 | D-01–D-09 全部有明确处置，且已反映为条款文字、ADR/PoC 去向或删除记录 | 任一空白或仅 Agent 建议则 `Not Frozen` |
| G4 | AC 范围、MVP 边界、暂缓机制、历史决策与实现边界五项 Scope Decisions 均有明确的 `Owner Decision`、`Boundary / Out of Scope` 与 `Source`，且与 Q240–Q253 证据无冲突；五项必须逐项记录 | 任一缺失、无来源、仅由 Agent 推断或存在冲突则 G4 = `FAIL`，记录 blocker，`Not Frozen` |
| G5 | 状态维度未被混写或越权改写：Q1–Q239 的 Decision Evidence 与 Implementation Status 保持 `Unknown`；Q240–Q253 的 Decision Evidence 保持 `Conversation-Recovered`、Implementation Status 保持 `Not Audited`；Q1–Q253 的 Implementation Evidence 保持 `Not Audited`；未产生实现批准或性能/平台承诺 | 违反则停止并修复文档，`Not Frozen` |
| G6 | Owner 明确授权冻结（逐条批准全部 AC 后仍需有明确冻结授权记录） | 无冻结授权则 `Not Frozen` |
| G7 | 文档一致性通过：相对链接有效、Markdown 表格列数一致、`git diff --check` 通过 | 任一失败则不得提交冻结结论 |
| G8 | 只修改允许的文档文件；无产品源码、测试、CI、依赖或脚本变更 | 有越界变更则停止并撤销越界修改 |

**硬门禁**：G1、G3、G4 或 G6 任一为 `FAIL`，最终必须为 `Not Frozen`，即使其他门禁通过。

## 5. 执行步骤

1. 检查 `git status` 与当前基线，确认只从文档基线开始；记录工作树已有变更，不得覆盖无关修改。
2. 读取 §2 的全部上游文档；核对当前 AC 数量 13、D 数量 9、Q240–Q253 共 14 条映射；核对 Decision Evidence：Q1–Q239 为 `Unknown`、Q240–Q253 为 `Conversation-Recovered`；Implementation Evidence：Q1–Q253 全部为 `Not Audited`；Implementation Status：Q1–Q239 为 `Unknown`、Q240–Q253 为 `Not Audited`。
3. 收集并规范化 Owner 裁决输入；为 AC-1–AC-13、D-01–D-09 与五项范围决策建立记录。
4. 按 §3 更新 `docs/architecture-2.0/architecture-contract-approval.md`；保留 Phase 0.4 历史结论，不篡改已记录的历史事实。
5. 若存在 `Modified`，按 Owner 确认的最终文字更新 `docs/architecture-2.0/architecture-contract-draft.md`；若尚未冻结，状态保持 `DRAFT / Owner Review Incomplete / 未冻结`。
6. 计算 G1–G8 验收结果并记录。
7. 若全部通过并获 Owner 冻结授权：
   - 创建 `docs/architecture-2.0/architecture-contract-freeze.md`，至少记录：契约版本、冻结日期、仓库基线、Owner、批准范围、暂缓机制清单、G1–G8 结果、后续实现审计前置条件。
   - 将契约草案状态改为 `FROZEN` 并写入冻结版本与日期。
   - 同步更新 `docs/decisions/README.md`、`docs/decisions/floom-2.0-decision-ledger.md`、`docs/architecture-2.0/decision-gap-matrix.md`、`docs/architecture-2.0/remediation-status.md` 中的状态引用。
8. 若任一门槛失败：
   - 在 `architecture-contract-approval.md` 记录 `Not Frozen` 与具体 blocker；
   - 不创建冻结记录，不把未获 Owner 明确批准的 AC 标成已批准；
   - 如记录了部分 Owner 裁决，只更新裁决记录与必要的状态引用。
9. 执行验证：检查相对链接目标存在、Markdown 表格列数一致、AC 为 13 行、D 为 9 行、五项 Scope Decisions 均有 `Owner Decision` / `Boundary / Out of Scope` / `Source`（缺少 Owner 输入时必须全部记为 `Deferred`）、矩阵状态口径一致（Q1–Q239 的 Decision Evidence 与 Implementation Status 为 `Unknown`；Q240–Q253 的 Decision Evidence 为 `Conversation-Recovered`、Implementation Status 为 `Not Audited`；Q1–Q253 的 Implementation Evidence 为 `Not Audited`）、所有裁决与来源非空、`git diff --check` 通过，并确认没有 `crates/` 等非文档变更。
10. 只有验证通过后才允许提交文档改动。提交信息建议：
    - 冻结成功：`docs: resolve owner decisions and freeze architecture contract`
    - 未冻结：`docs: record phase 0.5 owner decisions and freeze blockers`
    仅在当前任务明确要求推送时执行 `git push`；不要改写历史。

## 6. 结果报告格式

完成后在最终回复中用中文报告：

- 五项 Scope Decisions 的逐项状态（`Owner Decision`、`Boundary / Out of Scope`、`Source`，或 `Deferred`）；
- 状态维度核对结果：Decision Evidence、Implementation Evidence、Implementation Status；
- AC-1–AC-13 的 `Approved / Modified / Deferred` 数量与逐条状态；
- D-01–D-09 的处置数量与逐条状态；
- G1–G8 每项 `PASS / FAIL`；
- 最终冻结状态：`Frozen` 或 `Not Frozen`；若未冻结，列出 blocker；
- 修改文件清单；
- 验证命令与结果；
- 提交哈希（若已提交）及是否已推送。

不得在报告中把 `Not Frozen` 表述为已冻结，也不得把 `Not Audited` 表述为已实现或未实现。
