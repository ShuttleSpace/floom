<!-- SPDX-License-Identifier: MIT -->
# GAP-21 / ADR-06 — M-01-DECISION-02

**任务：** Owner Decision Recording + Authorized Targeted GUI Verification
**基线：** `main` @ `867c8677e14e61f946080fc7fd19cf1197ebb205`（2027-01-02，工作区干净）
**状态：** OWNER DECISIONS RECORDED；GUI VERIFICATION PASS；**C-03 仍 2/6 MET / NOT AUTHORIZED**

## 1. 本轮结果

- 正式记录 Owner 已批准的 OD-M01-1～OD-M01-7：`owner-decision-record.md`。
- Provider 候选身份批准：`desktop_macos` × `clipboard` × `nspasteboard`；“候选批准”不是 Provider 注册
  （`provider-candidate-approval.md`）。
- 矩阵路径批准：`docs/architecture-2.0/certification/certification-matrix.tsv`，Schema v1，保留所有
  revision；**该文件与目录未创建**（`matrix-authority-approval.md`）。
- 角色：Owner 担任 Supported Approver；其余角色 `PENDING_OWNER_ASSIGNMENT`
  （`role-assignment-status.md`）。
- 真实消费者路径确认：`floom-app` drive channel 的 `clipboard_get`/`clipboard_set`，不是
  `TuiPlatform::set_text`；opt-in API 与接入未实现（`consumer-alignment.md`）。
- GUI clipboard 验证通过：真实写入、变更计数、独立跨进程读取与 `matched=true` 断言均成立。
  仅提出 `ImplementationEvidence::Present` + `CertificationStatus::Pending` 的记录建议；
  **未声明 Supported，未创建记录**（`initial-record-verification.md`）。
- C-03 条件：G1、G2 MET；G3～G6 NOT MET（`c03-gate-assessment.md`）。
- 未解决项：`unresolved-items.md`。

## 2. 验证摘要

- 显式工具链 1.99.1；环境 macOS 26.7 / Apple M4 Pro；TCC 可用（`ax trusted=true`，
  Screen Recording 可用）。
- `cargo test -p floom-platform-desktop --features winit --offline --locked clipboard -- --nocapture`
  退出码 0，但私有 pasteboard 的 round-trip 因 `changeCount=0` 被跳过 → headless 路径
  **SKIPPED / NOT VERIFIED**，未计为 PASS。
- `cargo build --package=floom-macos --features real --offline --locked` 退出码 0；仅有既有警告。
- GUI 应用运行 8 秒：`clipboard write=true ... matched=true`；独立 driver 读回相同探针字符串；
  `changeCount` 377 → 378。
- 副作用：通用系统剪贴板保留探针字符串，原内容未保存/恢复（见 unresolved-items U-06）。
- `/tmp` 临时产物（应用日志、构建日志、测试日志、driver、pbinfo helper）已清理。

## 3. 严格边界（本轮均未执行）

未创建正式矩阵、Provider 注册或 CertificationRecord；未修改源码、测试、公共 API、Cargo 清单、
lockfile、Vendor、构建脚本、CI 或供应链策略；未关闭/接受 GAP-21 Finding；未执行 Git commit /
push / fetch / merge / rebase。所有历史证据保持原样。

## 4. 文件

- `owner-decision-record.md` — OD-M01-1..7 正式记录
- `role-assignment-status.md` — 角色承担状态
- `provider-candidate-approval.md` — Provider 候选身份
- `matrix-authority-approval.md` — 矩阵路径与权威
- `initial-record-verification.md` — GUI/headless 验证证据与结论
- `consumer-alignment.md` — 真实调用链与 opt-in 语义
- `c03-gate-assessment.md` — C-03 门禁状态
- `unresolved-items.md` — 未解决事项
- `raw/baseline.json` — 基线、锁文件、边界
- `raw/verification-results.json` — 命令、退出码、断言、副作用
- `raw/evidence-manifest.sha256` — 本包文件哈希清单

## 5. 关键引用

- `docs/architecture-2.0/adr-06-finalization/or-06/owner-decision-record.md:4,12`
- `docs/architecture-2.0/adr-06-finalization/or-06/c03-gate-status.md`
- `docs/architecture-2.0/adr-06-finalization/m-01-prep/readiness/owner-decisions-required.md`（OD-M01-1..7）
- `crates/platform/floom-platform-desktop/src/clipboard.rs:43,49,56,62,70,303,315-322`
- `crates/platform/floom-platform-desktop/src/winit_backend.rs:831-833`
- `crates/app/floom-app/src/drive.rs:340,345`；`drive/server.rs:225-229`；`drive/server.rs:95-98`
- `docs/gates/macos.md:10,75-97`；`scripts/manual/macos-gate/drv.swift`
