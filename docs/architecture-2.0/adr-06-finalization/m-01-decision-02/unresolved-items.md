<!-- SPDX-License-Identifier: MIT -->
# M-01-DECISION-02 — Unresolved Items

| ID | 未解决事项 | 当前状态/证据 | 阻塞或后续 |
|---|---|---|---|
| U-01 | Matrix Maintainer、Record Proposer、Evidence Reviewer、Periodic Re-reviewer、Provider Implementation Owner 未指定人员 | 仅 Owner = Supported Approver；其余 `PENDING_OWNER_ASSIGNMENT`（`role-assignment-status.md`） | G3 NOT MET；需 Owner 指定具体责任人 |
| U-02 | 正式矩阵文件与正式认证记录尚未创建 | `docs/architecture-2.0/certification/` 不存在；本轮仅验证并建议（`owner-decision-record.md`、`matrix-authority-approval.md`） | G4 NOT MET；需单独 M-01 执行授权 |
| U-03 | Provider `nspasteboard` 仅为批准候选，未正式注册 | `or-05/raw/source-mapping.json`：`provider_ids.real_ids_approved=[]`；`provider-candidate-approval.md` | 注册流程与授权未定义 |
| U-04 | Consumer 的 opt-in 认证入口未实现、未批准 API/测试范围 | OD-M01-5 批准 caller-supplied slice 方向；`drive.rs:340,345` 目前不查询认证记录（`consumer-alignment.md`） | G5、G6 NOT MET；需 C-03 另行授权 |
| U-05 | Headless 私有 pasteboard 的 round-trip 断言仍被跳过 | 环境无 pasteboard daemon：`write=true, changeCount=0`；测试退出 0 但断言未执行（`initial-record-verification.md`） | 仅 headless 路径 NOT VERIFIED；GUI 证据已独立成立 |
| U-06 | 通用系统剪贴板被 GUI 探针修改，原内容未保存/恢复 | 写入 `floom-macos clipboard probe 3e7b`，`changeCount` 377→378（`initial-record-verification.md`） | 本轮操作副作用；需用户知晓，未擅自再改剪贴板 |
| U-07 | C-03 启动门禁仍未满足 | 2/6 MET；G3～G6 NOT MET（`c03-gate-assessment.md`） | C-03 保持 BLOCKED / NOT AUTHORIZED |
| U-08 | Schema v1 生产条件仍开放 | OR-06 S1 条件冻结；无生产 parser/loader/证据摄取实现（`certification-matrix-schema-v1-proposal.md:104`） | 不能把条件冻结表述为生产实现完成 |
| U-09 | Accessibility bit 保持既有值与行为 | OD-M01-6 已记录；未修改代码，未据此推导记录 | 如未来要变更，需单独产品授权 |
| U-10 | 历史证据中既有错误状态保持原样 | 未编辑历史文件；更正仅存在于独立记录（`m-01-decision/owner-decision-record.md` 与本轮记录） | 历史证据追溯保留，不得原地改写 |

## Not open in this round

- 无新的供应链扫描、依赖解析、构建链或上游下载。
- 无 Git commit / push / fetch / merge / rebase。
- 无对 GAP-21 Finding 的关闭、风险接受或重新分类。
