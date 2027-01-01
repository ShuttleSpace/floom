# Revision / Event / Identity 验证

**输入**：`certification-matrix-schema-v1-proposal.md` §3 Revision, identity, and duplicate rules；§4 Review events and lifecycle
**本轮检查**：B-REV 共 29 项：**29 pass / 0 fail**
**前置区分**：本轮验证 Schema v1 新增的 `event_kind` 与 revision 语义；POC-ADR06-A-01 的 32 项旧格式检查不重复计入。

## 1. 已验证规则

### 1.1 Revision 连续性

- `revision` 为十进制正整数、无符号、无前导零；
- 每个 `record_id` 的 revision 从 1 开始连续递增；
- 缺号、重复 revision、逆序行均拒绝；
- 同一 `record_id` 的行必须连续，不能与其它记录交错；
- revision 1 必须是 `Initial`，且 `lifecycle=active`。

### 1.2 身份不可变与重复三元组

- 同一 `record_id` 的 `(platform, capability, provider)` 在历史中不可变；后续 revision 若改变任一身份字段则拒绝；
- 同一三元组允许在同一 `record_id` 的后续 revision 重复，这是唯一允许的身份重复形式；
- 不同 `record_id` 使用相同三元组，即使其中一个已 deprecated，也拒绝；
- 已使用过的三元组保持 reserved，不能因 deprecation 被复用；
- revision > 1 必须相对前一行至少改变一个可变字段；完全相同的行拒绝。

### 1.3 `event_kind` 语义

| event_kind | 已验证行为 |
|---|---|
| `Initial` | 仅允许 revision 1；lifecycle 必须为 `active` |
| `StateTransition` | 仅允许 revision > 1；`implementation` 或 `certification`（或二者）必须变化；lifecycle 保持 `active`；变化经 C-01 `transition_certification` 并追加 C-01 历史 |
| `EvidenceRefresh` | 仅允许 revision > 1；state 与 lifecycle 不变；`evidence_reference` 和/或 `evidence_sha256` 必须变化 |
| `ReReview` | 仅允许 revision > 1；state 与 lifecycle 不变；至少一个 review fact（`reviewed_on`、`reviewer`、`reason`、`platform_version` 或证据字段）变化，且整行不得完全相同 |
| `Deprecation` | 仅允许 revision > 1；lifecycle 从 `active` 变为 `deprecated`；state 可保持不变或同时变化（变化时走 C-01 校验和 transition） |

非法 event/字段组合均按 fail-closed 拒绝：例如 revision 1 用 `StateTransition`、`Initial` 出现在后续 revision、`StateTransition` 未改变 state、`EvidenceRefresh` 改变 lifecycle、`ReReview` 完全重复上一行、`Deprecation` 后继续追加 revision。

### 1.4 状态不变而更新证据的合法路径

已验证 `EvidenceRefresh` 可以在 `implementation`、`certification`、`lifecycle` 都不变的前提下更新 `evidence_reference` 和 `evidence_sha256`，并保持 `record_id` 与身份三元组不变。该行仍通过 revision 连续性、日期非递减和证据完整性校验。

### 1.5 生命周期与历史

- deprecation 是终止状态，deprecated 行后禁止任何 revision，禁止 reactivation；
- 历史和 revision 不可删除或覆盖；C-01 `CertificationRecord.history` 保留 state transition 历史；
- C-01 本身只记录 state transition，因此本轮另验证了 Schema 层保留完整行历史、消费者可从矩阵层重建 lifecycle/evidence revision 历史；生产适配层的类型与存储方式仍是未决条件（见 `final-recommendation.md`）。

## 2. 检查结果与假设

- B-REV 29 项全部通过。
- 未验证生产持久化、并发写入、全量矩阵加载和真实 Provider 数据；本轮只验证合成行上的确定性状态机与 schema 规则。
- 未修改 C-01 状态机或新增 C-01 枚举；本轮没有把 lifecycle/evidence revision 历史强加到 C-01 现有 API 上。
