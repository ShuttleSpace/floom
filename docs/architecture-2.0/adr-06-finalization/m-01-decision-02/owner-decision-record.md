<!-- SPDX-License-Identifier: MIT -->
# M-01-DECISION-02 — Owner Decision Record

**Status: RECORDED.** 本文件独立记录 Owner 对 OD-M01-1～OD-M01-7 的正式批准，不覆盖历史
`m-01-prep`、`m-01-decision`、OR-05 或 OR-06 文件。依据：M-01-DECISION-02 Owner 任务指令
（2027-01-02，基线 HEAD `867c8677e14e61f946080fc7fd19cf1197ebb205`）。

| ID | 决定 | 本次授权边界 |
|---|---|---|
| OD-M01-1 | 批准 Provider 候选身份 `nspasteboard`，仅限 `desktop_macos` × `clipboard` × `nspasteboard` | 仅批准候选身份；不注册 Provider，不写入正式 Provider Registry，不创建记录 |
| OD-M01-2 | 批准单一权威矩阵路径 `docs/architecture-2.0/certification/certification-matrix.tsv`；Schema v1；保留所有 revision | 不创建该矩阵文件；矩阵建立需另获 M-01 执行授权 |
| OD-M01-3 | 角色：Matrix Maintainer、Record Proposer、Evidence Reviewer、Supported Approver、Periodic Re-reviewer、Provider Implementation Owner；Owner 担任 Supported Approver | 其余角色未提供姓名，均为 `PENDING_OWNER_ASSIGNMENT`；不得虚构人员或把 G3 记为完成 |
| OD-M01-4 | 先对 `desktop_macos` × `clipboard` × `nspasteboard` 做定向 GUI 复验；成功后仅提出 `ImplementationEvidence::Present` + `CertificationStatus::Pending` 记录建议 | 本轮不创建正式 CertificationRecord，不进入矩阵，不声明 Supported |
| OD-M01-5 | 消费者通过调用方传入 `&[CertificationRecord]` 获取记录；不设运行时 Registry、不自动探测、不从 bitflag 推断 | 不新增 API，不接入消费者，不修改公共签名 |
| OD-M01-6 | `Capability::ACCESSIBILITY` 保持现有值与行为，不做代码修改 | 不据此推导认证记录，不授权后续产品修改 |
| OD-M01-7 | 接受独立 EC-04 errata 作为更正记录 | 不覆盖、不修改历史 raw JSON |

## 结果边界

- 未创建 `docs/architecture-2.0/certification/` 目录、矩阵文件、正式记录或 Provider 注册。
- 未修改任何源码、测试、Cargo 清单、lockfile、CI、供应链策略或历史证据。
- C-03 仍未授权；门禁状态见 `c03-gate-assessment.md`（G1、G2 MET；G3～G6 NOT MET，2/6）。
- EC-04 errata：`docs/architecture-2.0/gap-21-errata/EC-04-build-dependency-edge-count.md`；原始
  `docs/architecture-2.0/gap-21-ec-04/raw/build-script-inventory.json` 保持原样。

## 追溯

- OD 原文与选项：`docs/architecture-2.0/adr-06-finalization/m-01-prep/readiness/owner-decisions-required.md`（OD-M01-1..7）。
- OR-06 权威决策：`docs/architecture-2.0/adr-06-finalization/or-06/owner-decision-record.md:4,12`。
- 当前受控身份映射：`docs/architecture-2.0/adr-06-finalization/or-05/raw/source-mapping.json`（`provider_ids.real_ids_approved = []`，`bare_desktop` 未批准）。
