<!-- SPDX-License-Identifier: MIT -->
# M-01 — Role Assignment

依据 M-01 Stage 1 角色要求与 OD-M01-3；未提供具体人员的角色一律保留
`PENDING_OWNER_ASSIGNMENT`，不得虚构姓名或审批记录。

| 角色 | Owner 指定 | 实际人员 | 状态 |
|---|---|---|---|
| Matrix Maintainer | Owner | Owner | ASSIGNED |
| Supported Approver | Owner | Owner | ASSIGNED |
| Record Proposer | macOS Provider Implementation Owner | 未提供 | PENDING_OWNER_ASSIGNMENT |
| Provider Implementation Owner | macOS 平台实现负责人 | 未提供 | PENDING_OWNER_ASSIGNMENT |
| Evidence Reviewer | 独立于 Proposer 的审核人 | 未提供 | PENDING_OWNER_ASSIGNMENT |
| Periodic Re-reviewer | 独立复审角色 | 未提供 | PENDING_OWNER_ASSIGNMENT |

## 影响

- G3 要求维护和审查责任已落实；虽然 `Matrix Maintainer`、`Supported Approver` 已由 Owner 承担，
  但独立审查者、Provider 实现负责人、Record Proposer、Periodic Re-reviewer 仍未指定，故
  **G3 = NOT MET**。
- 首条记录创建门槛第 1、2 条（Provider Implementation Owner 明确、Evidence Reviewer 明确）未满足，
  第 3 条（Reviewer 已实际审阅）也未满足；因此不得写入正式矩阵记录。
- 角色名称不能替代责任分配；后续需 Owner 明确人员与复审流程。
