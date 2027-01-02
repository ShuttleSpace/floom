<!-- SPDX-License-Identifier: MIT -->
# M-01 — Unresolved Items

| ID | 未解决事项 | 当前状态与证据 | 影响/需 Owner 决策 |
|---|---|---|---|
| U-01 | Provider Implementation Owner 未明确 | `PENDING_OWNER_ASSIGNMENT`（`role-assignment.md`） | 阻塞首条记录写入门槛 #1；需 Owner 指定 macOS 平台实现负责人 |
| U-02 | Evidence Reviewer 未明确且独立于 Proposer | `PENDING_OWNER_ASSIGNMENT` | 阻塞门槛 #2；需 Owner 指定独立审核人/流程 |
| U-03 | 独立 Reviewer 尚未实际审阅 | 无 Review Record；`reviewer=PENDING`，无真实日期 | 阻塞门槛 #3/#4；不得伪造 reviewer 或 `reviewed_on` |
| U-04 | 首条记录未写入正式矩阵 | `certification-matrix.tsv` 仅 Header，0 行；仅 `initial-record-review.md` Draft | G4 NOT MET；满足门槛并获相应授权后再写入 |
| U-05 | Periodic Re-reviewer 与复查 cadence 未落实 | `PENDING_OWNER_ASSIGNMENT`；无 cadence 政策 | G3 仍未完全满足；需 Owner 明确角色与复查政策 |
| U-06 | C-03 G5：真实消费者未承诺 | 仅 drive channel 候选路径；无 opt-in 接入承诺 | C-03 不能启动；需 Owner 决定/承诺 |
| U-07 | C-03 G6：opt-in API、文件范围、测试验收条件未批准 | OD-M01-5 仅批准 caller-supplied slice 方向 | 需单独授权/设计批准 |
| U-08 | Headless 私有 pasteboard round-trip 仍未验证 | 本轮未重跑；历史 `cargo test` 退出 0 但 `changeCount=0` 跳过 | 不得将 headless 作为实现证据；后续仅用隔离私有 pasteboard |
| U-09 | 通用系统剪贴板残留探针内容 | 探针写入 `floom-macos clipboard probe 3e7b`；原内容未保存/未恢复 | 不得声称已恢复；不再使用覆盖通用剪贴板的探针 |
| U-10 | Schema v1 生产实现与条件未完成 | 无 parser/loader/CI；`FROZEN_WITH_CONDITIONS` | 不得宣称生产验证完成 |
| U-11 | Matrix Header-only 非完整 Schema v1 文件 | Schema 要求至少一条记录行；当前 0 条 | 首条经审查记录写入前，不得视作完整矩阵或 G4 证据 |
| U-12 | C-03 整体仍 BLOCKED | 2/6 MET；G3～G6 NOT MET | M-01 完成不自动授权 C-03 |
