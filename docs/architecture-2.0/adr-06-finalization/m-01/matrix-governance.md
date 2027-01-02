<!-- SPDX-License-Identifier: MIT -->
# M-01 — Matrix Governance

**权威矩阵路径:** `docs/architecture-2.0/certification/certification-matrix.tsv`
**Schema:** v1（OR-06 S1 `FROZEN_WITH_CONDITIONS`）
**当前矩阵状态:** HEADER-ONLY bootstrap；0 条记录；尚未成为完整 Schema v1 矩阵（§1 要求至少一条记录行）。

## 1. 单一权威源

- 矩阵只有一个权威文件：`docs/architecture-2.0/certification/certification-matrix.tsv`。
- 本文件是声明式治理制品，不是运行时 Registry、数据库或自动发现机制；不存在第二份权威矩阵。
- 未实现生产 parser、loader、CI 校验或运行时服务；本轮仅以人工复核和现有工具核验 Header 格式。

## 2. 精确 Schema v1

依据 `docs/architecture-2.0/adr-06-finalization/or-06/schema-v1-freeze-record.md` 与
`docs/architecture-2.0/adr-06-finalization/certification-matrix-schema-v1-proposal.md`：

- UTF-8、无 BOM；仅 LF；文件末尾必须有换行；单 TAB 分隔；无引号/转义/多行字段；无空字段。
- 恰好一行表头，16 列，顺序固定为：
  `schema_version`, `record_id`, `revision`, `event_kind`, `platform`, `capability`, `provider`, `implementation`, `certification`, `reviewed_on`, `reviewer`, `reason`, `evidence_reference`, `evidence_sha256`, `platform_version`, `lifecycle`。
- `schema_version` 必须为字面量 `1`；未知版本 fail closed。
- `revision` 从 1 连续递增，同一 `record_id` 的 identity 三元组不可变；不同 `record_id` 不可共享同一三元组；完全重复的 revision 被拒绝。
- `event_kind` ∈ `Initial`, `StateTransition`, `EvidenceRefresh`, `ReReview`, `Deprecation`；deprecation 终止，不得重新激活或复用 identity。
- `reviewed_on` 为严格 `YYYY-MM-DD` 真实日期；`reviewer`、`reason`、`platform_version` 非空；`evidence_reference` 与 `evidence_sha256` 必须可解析且哈希匹配。
- `implementation` ∈ `Unknown/NotAudited/Present/Partial/Stub/Absent`；`certification` ∈ `Pending/Supported/Unsupported/NeedsRecheck`；`lifecycle` ∈ `active/deprecated`。`Supported` 不能与 `Unknown/NotAudited/Stub/Absent` 组合。
- 证据缺失、不可访问或哈希不匹配必须 fail closed；不得把证据漂移自动解释为状态变化。

## 3. 本轮写入状态

- 已创建矩阵文件与正确 Header（16 列，0 条记录行）。
- 按 Stage 3 门槛，因 Provider Implementation Owner 与独立 Evidence Reviewer 尚未指定、未发生独立审核，
  **首条记录未写入矩阵**；仅保留为 `initial-record-review.md` 中的 Draft / Proposed Record。
- 未创建第二份矩阵；未创建运行时 Registry；未修改 C-01/C-02 API 或源码。

## 4. Governance 流程

1. Provider ID 与 Platform/Capability ID 按已批准身份登记；不得从 bitflag、诊断字符串或自动发现推导。
2. Record Proposer 起草记录及证据引用/哈希。
3. Evidence Reviewer 独立核验证据引用、SHA-256、状态与 revision 规则。
4. 只有全部记录创建门槛满足后，才向权威 TSV 追加行；支持状态 `Supported` 需另行明确批准，不得由
   `Pending`、测试通过或静态代码存在自动升级。
5. 任何状态变化、证据刷新、复审或弃用都作为新 revision 追加，保留全部历史；不覆盖旧行。
6. 角色未落实前，不能把角色名称写入文档等同于责任分配完成。

## 5. 角色与未决

角色分配见 `role-assignment.md`；未落实项见 `unresolved-items.md`。C-03 的 G3/G4 仍为 NOT MET。
