<!-- SPDX-License-Identifier: MIT -->
# M-01-DECISION-03 — Final Record Proposal (post-review)

**Status: PROPOSED — NOT WRITTEN TO THE MATRIX.** 这是经两轮独立复核后的拟议记录，取代
`draft-record.md`（初稿保留为历史，标 SUPERSEDED）。它不是 `CertificationRecord`，不进入
`docs/architecture-2.0/certification/certification-matrix.tsv`，不声明 `Supported`。

**基线:** HEAD `ad6eeb331931723dbe981bc1b408b7ba6139a43d`，branch `main`。
**与初稿的差别:** `implementation` 由 `Present` 下调为 `Partial`；`reason` 改写；
`evidence_sha256` 因证据文件经一处更正而变更（见 §4）。

## 1. 拟议行（16 列）

| # | 列 | 拟议值 |
|---|---|---|
| 1 | `schema_version` | `1` |
| 2 | `record_id` | `desktop_macos_clipboard_nspasteboard`（Proposed；未分配，不得视为已保留） |
| 3 | `revision` | `1` |
| 4 | `event_kind` | `Initial` |
| 5 | `platform` | `desktop_macos` |
| 6 | `capability` | `clipboard` |
| 7 | `provider` | `nspasteboard`（候选身份，未注册） |
| 8 | `implementation` | **`Partial`** |
| 9 | `certification` | `Pending` |
| 10 | `reviewed_on` | `2027-01-02` |
| 11 | `reviewer` | `pending_owner_assignment` |
| 12 | `reason` | `read-only consumer path trace to NSPasteboard; this-round headless round trip skipped; product-path GUI evidence from M-01-DECISION-02 on a byte-identical chain; drive-level clipboard request not executed` |
| 13 | `evidence_reference` | `repo:docs/architecture-2.0/adr-06-finalization/m-01-decision-03/raw/verification-results.json`（**当前 untracked，引用无效**，见 §3.3） |
| 14 | `evidence_sha256` | `adf655036b9a3f803b8e991232be42fef102b562d6a7b31a7d7cbcd7f4fa6714` |
| 15 | `platform_version` | `macOS 26.7 (25G229) arm64` |
| 16 | `lifecycle` | `active` |

TSV 展示（不写入矩阵）：

```text
1	desktop_macos_clipboard_nspasteboard	1	Initial	desktop_macos	clipboard	nspasteboard	Partial	Pending	2027-01-02	pending_owner_assignment	read-only consumer path trace to NSPasteboard; this-round headless round trip skipped; product-path GUI evidence from M-01-DECISION-02 on a byte-identical chain; drive-level clipboard request not executed	repo:docs/architecture-2.0/adr-06-finalization/m-01-decision-03/raw/verification-results.json	adf655036b9a3f803b8e991232be42fef102b562d6a7b31a7d7cbcd7f4fa6714	macOS 26.7 (25G229) arm64	active
```

## 2. 为什么是 `Partial` 而不是 `Present`

独立 `evidence-reviewer`（Run ID `837a0578-26a8-45f0-a4e0-2dd696de3a48`）的裁定为
**`Partial`**，理由逐条对应本轮事实（原文 `raw/reviews/evidence-reviewer.md` Q5）：

1. 本轮**没有**执行产品路径 GUI 验证（`PRODUCT-PATH-ISOLATED-GUI = NOT_EXECUTED`）；
   唯一可能覆盖它的 headless 测试因 `changeCount=0` **提前 return**，断言未执行
   （`crates/platform/floom-platform-desktop/src/clipboard.rs:315`）。
2. 本轮命名 pasteboard 探针只证明**隔离可行**，不证明产品路径（产品路径写
   `generalPasteboard()`，`clipboard.rs:44,50`）。
3. `drive → Driver → Clipboard` 这一跳从未被任何测试或运行执行过：驱动层只覆盖
   "无剪贴板"分支（`crates/app/floom-app/tests/drive.rs:261,275-276`）。
4. 证据引用当前指向 **untracked** 文件，Schema v1 §5 只接受 tracked 的 `repo:` / `git:` 路径。
5. `provider` 未注册，Registry 规则要求拒绝此类记录。

支撑 `Partial` 的正向事实（不因上述缺口而消失）：

- `WinitPlatform::set_text` 无条件调用 `system_write_text` →
  `NSPasteboard::generalPasteboard()`（`winit_backend.rs:906-909`，`clipboard.rs:49-53`）。
- M-01-DECISION-02 在真实窗口得到过跨进程读取
  （`m-01-decision-02/raw/verification-results.json`：`matched=true`、
  `CROSS_PROCESS_ASSERT=pass`、`changeCount` 377 → 378）。
- 该结果的六条链文件在 `867c8677` 与 `ad6eeb33` 之间 `git diff` 为 **0 字节**
  （本轮 shell 复核，见 `gui-verification.md` §3），因此它确实描述当前 HEAD。

## 3. 写入正式矩阵的前置条件（全部未满足）

| # | 条件 | 状态 | 依据 |
|---|---|---|---|
| 3.1 | Provider Implementation Owner 落实并登记 `nspasteboard` | **未满足** | `identity-registry-proposal.md:82,103`；`or-05/raw/source-mapping.json` `real_ids_approved = []` |
| 3.2 | Record Proposer / Evidence Reviewer / Matrix Maintainer 落实 | **未满足** | `m-01-decision-02/role-assignment-status.md` 均为 `PENDING_OWNER_ASSIGNMENT` |
| 3.3 | `evidence_reference` 指向 tracked 文件或固定 `git:` commit | **未满足** | `git ls-files .../m-01-decision-03 \| wc -l` = `0`；本轮禁止 Git 操作 |
| 3.4 | 独立 Evidence Review 与 Matrix Audit 完成并记录 | **已满足（本轮）** | `raw/reviews/evidence-reviewer.md`、`raw/reviews/matrix-auditor.md` |
| 3.5 | `reason` 不夸大证据 | **已修正** | 初稿暗示执行了 round trip；本文件改为陈述实际执行范围 |
| 3.6 | Owner 明确授权写入 | **未满足** | 任务 §7 明确禁止写入矩阵 |

结论：**首条正式记录不满足全部写入条件。** 记录保持 Draft 状态，矩阵保持零数据行。

## 4. 证据自更正记录

`raw/verification-results.json` 在本轮复核后做了一次**自我更正**（不是 He 史证据修改，文件本轮新建）：

1. 删除两条错误的驱动调用点引用；本轮 shell 复核两文件 `answer_driver|server::answer` 命中数为 0
   （`raw/reviews/evidence-reviewer.md` P1-3）。
2. `raw_logs` 路径改为相对本文件的正确相对路径（P2-2）。
3. 删除孤儿 `raw/logs/nonce.txt`（P2-1）。

因此该文件 SHA-256 由 `42307f30…a3b924aa` 变为
`adf655036b9a3f803b8e991232be42fef102b562d6a7b31a7d7cbcd7f4fa6714`。初稿 `draft-record.md` 仍记录旧值，
保留为历史，不得作为当前证据引用。

## 5. 边界

- 未创建 `CertificationRecord`、未写矩阵、未注册 Provider、未声明 `Supported`。
- 未修改源码、测试、Cargo、lockfile、CI、供应链策略或历史证据。
- 未执行任何 Git commit / push / fetch / merge。
