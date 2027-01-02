<!-- SPDX-License-Identifier: MIT -->
# M-01-DECISION-03 — Initial Record Draft (record-proposer output)

**Status: SUPERSEDED — 保留为 proposer 初稿历史，不作为当前提案。**
独立复核后由 [`final-record-proposal.md`](final-record-proposal.md) 取代：`implementation` 由初稿的
`Present` 下调为 `Partial`，`reason` 已改写（初稿的 `reason` 暗示本轮执行了产品路径 round trip，
实际为 `SKIPPED` / `NOT_EXECUTED`，见 `raw/reviews/evidence-reviewer.md` P1-1 与
`raw/reviews/matrix-auditor.md` H1）。本文件内容不覆盖、不删除，用于保留历史状态。

**原文（proposer 初稿）如下，未修改：** 本文件只记录拟议的首条认证记录，供
`evidence-reviewer` 与 `matrix-auditor` 独立复核。它不是 `CertificationRecord`，不进入
`docs/architecture-2.0/certification/certification-matrix.tsv`，不声明 `Supported`。

**基线:** HEAD `ad6eeb331931723dbe981bc1b408b7ba6139a43d`，branch `main`。
**拟议 record_id:** `desktop_macos_clipboard_nspasteboard`（Proposed；尚未分配，不得视为已保留）。

## 1. 拟议行（16 列）

| # | 列 | 拟议值 |
|---|---|---|
| 1 | `schema_version` | `1` |
| 2 | `record_id` | `desktop_macos_clipboard_nspasteboard`（Proposed） |
| 3 | `revision` | `1` |
| 4 | `event_kind` | `Initial` |
| 5 | `platform` | `desktop_macos` |
| 6 | `capability` | `clipboard` |
| 7 | `provider` | `nspasteboard`（候选身份，未注册） |
| 8 | `implementation` | `Present`（拟议；见 §3） |
| 9 | `certification` | `Pending` |
| 10 | `reviewed_on` | `2027-01-02` |
| 11 | `reviewer` | `pending_owner_assignment`（角色未落实） |
| 12 | `reason` | `initial certification proposal; code path and NSPasteboard round trip; pending independent review and provider registration` |
| 13 | `evidence_reference` | `repo:docs/architecture-2.0/adr-06-finalization/m-01-decision-03/raw/verification-results.json`（文件当前 untracked，见 §4） |
| 14 | `evidence_sha256` | `42307f30037add9ffbf3a0a63ebef17f01af8c14a0dd611f912d7fbea3b924aa` |
| 15 | `platform_version` | `macOS 26.7 (25G229) arm64` |
| 16 | `lifecycle` | `active` |

TSV 形式（单行，TAB 分隔，仅作 Draft 展示，不写入矩阵）：

```text
1	desktop_macos_clipboard_nspasteboard	1	Initial	desktop_macos	clipboard	nspasteboard	Present	Pending	2027-01-02	pending_owner_assignment	initial certification proposal; code path and NSPasteboard round trip; pending independent review and provider registration	repo:docs/architecture-2.0/adr-06-finalization/m-01-decision-03/raw/verification-results.json	42307f30037add9ffbf3a0a63ebef17f01af8c14a0dd611f912d7fbea3b924aa	macOS 26.7 (25G229) arm64	active
```

## 2. Proposer 的证据主张（仅主张，待独立复核）

- **消费者身份:** `drive/server.rs` 的 `Request::ClipboardGet` / `Request::ClipboardSet` →
  `serve()` → `Driver::new(runner, platform, window)` → `Driver::clipboard_get` / `clipboard_set`
  → `P::clipboard()`；真实调用点的具体 `P` 是 `WinitPlatform`，其 `clipboard()` 返回 `Some(self)`，
  经 `system_read_text` / `system_write_text` 落到 `NSPasteboard::generalPasteboard()`。
- **实现证据:** 代码路径已闭合；NSPasteboard 的写入、`changeCount`、同进程回读、跨进程读取
  在本轮隔离命名 pasteboard 探针中成立；产品路径的真实 GUI round-trip 见 M-01-DECISION-02，
  且自该基线以来消费者链 `git diff` 为空。
- **认证状态:** `Pending`；未声明 `Supported`。

## 3. 为什么 `implementation = Present` 仍是拟议而不是结论

- 本轮**未能**在隔离环境中重新执行**产品路径**（`generalPasteboard()`）的端到端 GUI 验证：
  没有独立 macOS 用户会话/虚拟机，且产品路径硬编码通用 pasteboard。
- 因此 `Present` 的支撑是「既有产品路径 GUI 证据 + 链未变 + 本轮 NSPasteboard 语义与隔离可行性
  证据」，不是「本轮隔离产品路径 GUI 通过」。是否足以支撑 `Present` 由独立 Reviewer 判定。
- 若 Reviewer 认为既有证据不足以支撑 `Present`，应降为 `Partial` 或 `Unknown`；不得强行升级。

## 4. 写入正式矩阵的前置条件（当前均未满足，故本 Draft 不写入）

1. Provider Implementation Owner 落实并登记 `nspasteboard` → **未满足**（PENDING_OWNER_ASSIGNMENT）。
2. Record Proposer / Evidence Reviewer / Matrix Maintainer 落实 → **未满足**。
3. `evidence_reference` 指向 tracked 文件或固定 `git:` commit；当前证据目录 untracked 且本轮禁止
   Git 操作 → **未满足**（`repo:` 解析规则要求 tracked 文件）。
4. 独立 Evidence Review 与 Matrix Audit 完成并记录 → 本轮进行中。
5. Owner 明确授权写入 → **未满足**。

## 5. 结论边界

- 本 Draft **不**创建 `CertificationRecord`，**不**写矩阵，**不**注册 Provider，**不**声明 `Supported`。
- 未修改源码、测试、Cargo、lockfile、CI、供应链策略或历史证据。
