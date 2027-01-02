<!-- SPDX-License-Identifier: MIT -->
# Floom 2.0 / M-01 — Formal Certification Matrix Bootstrap

**基线:** `main` @ `a8f43afad392c323290d0c18840165aa953b5f82`（工作区干净；本轮未提交/推送）
**状态:** Matrix Header established；Provider `nspasteboard` governance registration；首条记录 **NOT WRITTEN**（独立审核门槛未满足）；C-03 **2/6 MET / NOT AUTHORIZED**。

## 本轮结果

- 创建唯一权威矩阵：`docs/architecture-2.0/certification/certification-matrix.tsv`
  - Schema v1 exact 16 列 Header；UTF-8 无 BOM、LF、末尾换行；0 条记录行。
- 登记唯一 Provider 身份：`desktop_macos` × `clipboard` × `nspasteboard`（仅治理记录；无运行时 Registry）。
- 角色：
  - Matrix Maintainer = Owner；Supported Approver = Owner。
  - Record Proposer / Provider Implementation Owner（macOS 平台实现负责人）/ Evidence Reviewer /
    Periodic Re-reviewer 均为 `PENDING_OWNER_ASSIGNMENT`（未提供姓名，不虚构）。
- 首条记录：证据已验证，但未满足 Stage 3 门槛（责任人未明确、无独立审核、无真实 `reviewed_on`），
  保留为 `initial-record-review.md` Draft / Proposed Record；**未写入矩阵，G4 仍 NOT MET**。
- C-03 门禁：G1 MET；G2 MET（条件冻结）；G3～G6 NOT MET；共 **2/6 MET**，C-03 仍 BLOCKED。
- 未创建 C-03 代码/API/loader/parser/Registry；未修改源码、测试、Cargo、CI 或历史证据；未执行
  Git commit/push/fetch/pull/merge/rebase。

## 重要证据与边界

- 首条候选证据：`m-01-decision-02/initial-record-verification.md`（提交 `a8f43afa`）
  SHA-256 `a039bb80095c50964b5f11068947b7f724c386f37ee910cfa1cc2c7d7a87cf28`。
- 验证程序：existing `floom-macos` example + `scripts/manual/macos-gate/drv.swift`；
  macOS 26.7 (25G229) / Apple M4 Pro；`changeCount` 377→378；跨进程读回成功；`matched=true`。
- 未验证：其他 OS/版本/硬件；headless 私有 pasteboard round-trip（`changeCount=0` 跳过）。
- 通用剪贴板副作用：探针写入 `floom-macos clipboard probe 3e7b`，原内容未保存/恢复；
  **不得声称已恢复**；后续测试只能用隔离私有 pasteboard。
- 历史 GUI gate 与本次差异见 `initial-record-review.md` §3。

## 文件

- `matrix-governance.md` — 唯一权威矩阵、Schema v1 规则与流程
- `role-assignment.md` — 角色与实际承担状态
- `provider-registration.md` — Provider 身份登记
- `initial-record-review.md` — Draft/Proposed Record 与门槛检查
- `evidence-integrity-review.md` — 证据哈希、矩阵 Header 检查
- `unresolved-items.md` — 未解决事项与 Owner 决策需求
- `c03-gate-assessment.md` — C-03 六项门禁
- `raw/baseline.json` — 基线、Git 对象、锁文件
- `raw/verification-results.json` — 格式/哈希/门槛核验结果
- `raw/evidence-manifest.sha256` — 本包与引用证据哈希清单
