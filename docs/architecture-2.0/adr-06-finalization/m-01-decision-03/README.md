<!-- SPDX-License-Identifier: MIT -->
# M-01-DECISION-03 — Evidence Closure & Consumer Identity Reconciliation

**Status: COMPLETED / PENDING OWNER REVIEW.**
**基线:** HEAD `ad6eeb331931723dbe981bc1b408b7ba6139a43d`，branch `main`，采集于 2027-01-02T11:27Z–11:57Z（UTC）。
**权威矩阵:** `docs/architecture-2.0/certification/certification-matrix.tsv`，SHA-256
`eb29b8690b7768d573ebdda8d229f797049b6e83a6182a2b73a1b706ce08db0c`，1 行（仅表头），0 数据行，**本轮未修改**。

本轮只读核对 + 新增文档；未写矩阵、未注册 Provider、未创建 `CertificationRecord`、未声明 `Supported`、
未修改源码/测试/Cargo/lockfile/CI/供应链策略/历史证据，未执行任何 Git 写操作。

## 1. 本轮回答的六个问题

| 问题 | 回答 | 依据 |
|---|---|---|
| 消费者身份是否闭合？ | **静态闭合，运行时未闭合** | `consumer-identity.md` §1–§3；U-05 |
| 是否存在身份不匹配？ | **否**；驱动通道的真实 `P` 是 `WinitPlatform`，最终落到 `NSPasteboard::generalPasteboard()` | `consumer-identity.md` §2–§3 |
| GUI 验证是否真正通过？ | **本轮产品路径未执行**（无隔离环境，按要求停止并报告）；隔离命名 pasteboard 探针通过，但**不是**产品证据 | `gui-verification.md` §2 |
| Reviewer / Auditor 结果？ | evidence-reviewer：**`Partial`**，13 项不得隐藏；matrix-auditor：check A/B/C/G PASS，D/F/H FAIL，裁定 **BLOCK** | `subagent-governance.md`；`raw/reviews/` |
| 首条正式记录是否满足全部写入条件？ | **否**，5 个前置未满足（Provider 未注册、角色未落实、证据 untracked、Owner 未授权；`reason` 已修正） | `final-record-proposal.md` §3 |
| C-03 门禁更新？ | **仍 2/6 MET，BLOCKED / NOT AUTHORIZED** | `c03-gate-update.md` |

## 2. 关键事实

- **链自 M-01-DECISION-02 以来未变**：`git diff --stat 867c8677..ad6eeb33` 覆盖六条链文件，
  `DIFF_BYTES=0`，因此 D-02 的产品路径 GUI 结果（`matched=true`、`CROSS_PROCESS_ASSERT=pass`、
  `changeCount` 377→378）事实描述当前 HEAD。
- **本轮未写用户通用剪贴板**：`general_changeCount` 476→476，内容 SHA-256 前后一致。
- **headless 测试退出码 0 不等于通过**：`clipboard.rs:315` 提前 return，round-trip 断言未执行，
  记 **SKIPPED / NOT VERIFIED**。
- **拟议记录为 `ImplementationEvidence = Partial` + `CertificationStatus = Pending`**，不是 `Present`，
  更不是 `Supported`。

## 3. 文件清单

| 文件 | 内容 |
|---|---|
| `consumer-identity.md` | 逐层调用链证据、`DesktopPlatform` 排除、相邻能力位缺陷 |
| `gui-verification.md` | 隔离判定、已执行项、停止项、链未变证明 |
| `subagent-governance.md` | 分工、Reviewer/Auditor 身份（Agent/Model/Run ID/原始输出）、Owner 边界 |
| `draft-record.md` | proposer 初稿（**SUPERSEDED**，保留历史） |
| `final-record-proposal.md` | 复核后的拟议行 + 写入前置条件 |
| `matrix-audit.md` | Schema v1 审计结论与一项 P0 的 EVIDENCE_UPDATE 更正 |
| `c03-gate-update.md` | 六项门禁条件与附加阻塞项 |
| `unresolved-items.md` | U-01..U-13 |
| `raw/baseline.json` | HEAD / 环境 / 矩阵 / 引用文件哈希 / 边界 |
| `raw/verification-results.json` | 本轮各项检查结果（含自更正记录） |
| `raw/logs/` | 原始执行日志（cargo 测试、命名 pasteboard 探针、nonce、探针源码） |
| `raw/reviews/` | 两份独立 Reviewer 原始输出 |
| `raw/evidence-manifest.sha256` | 上述全部文件的哈希清单 |

## 4. 完成标准核对

1. **输入证据可读:** 是。
2. **数字/计数差异:** 本轮无历史数字对账任务；发现的数字差异为 `evidence_sha256` 自更正
   （`42307f30…` → `adf65503…`），已在 `final-record-proposal.md` §4 记录。
3. **来源身份差异:** 无身份不匹配；发现 `Capability::CLIPBOARD` 位由进程内实现也声明（U-09）。
4. **Finding 状态:** 本轮不涉及 GAP-21 Findings 变更；未修改任何历史状态。
5. **已验证 / 未解决 / 待 Owner 决策:** 见 `unresolved-items.md` 与 `c03-gate-update.md`。
6. **是否存在可关闭的维度:** 无。G1/G2 维持上轮 MET，G3–G6 未变。
7. **工作区最终状态:** 仅新增本目录（untracked）；无跟踪文件修改；临时目录 `/tmp/m01d03` 已清理。

**本轮结束，等待 Owner Review。未启动 C-03。**
