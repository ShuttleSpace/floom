<!-- SPDX-License-Identifier: MIT -->
# M-01-DECISION-02 — Matrix Authority Approval

**Approved path:** `docs/architecture-2.0/certification/certification-matrix.tsv`

**Status: PATH AND RETENTION APPROVED.** 本轮未创建该文件；`docs/architecture-2.0/certification/`
目录当前不存在。

## 已批准规则

- 单一权威版本化声明式矩阵；不引入运行时全局 Registry 或数据库（OR-06 D1 Option A）。
- Schema v1，16 列 TSV，严格列顺序、UTF-8 与严格解析；未知 `schema_version` fail closed
  （`docs/architecture-2.0/adr-06-finalization/certification-matrix-schema-v1-proposal.md:7-40`）。
- 每个 `record_id` 保留完整 revision 历史与连续 revision；同身份不可变，重复三元组/重复事件拒绝
  （同上文件 :44-69）。
- Deprecated 以 tombstone 保留，历史不丢失，不允许重新激活或身份复用；与 Missing 可区分
  （同上 :54-69）。
- `evidence_reference` + `evidence_sha256` 绑定证据，哈希不匹配/缺失/不可访问必须 fail closed
  （同上 :70-95）。
- `query_certification` 只对显式传给调用方的记录集合工作；不从 bitflag 自动创建记录
  （`crates/platform/floom-platform/src/certification.rs:83-139`；OR-06 D1/D3）。

## 未授权事项

- 创建矩阵文件、生成正式行、运行生产 parser/loader、建立存储或 Registry 均未获本轮授权。
- Schema v1 只处于 OR-06 的条件冻结（`FROZEN_WITH_CONDITIONS`）；生产验证条件仍开放
  （`certification-matrix-schema-v1-proposal.md:104`；`or-06/c03-gate-status.md`）。
- OD-M01-2 明确区分路径批准与执行授权：矩阵建立仍需单独 M-01 执行授权。
