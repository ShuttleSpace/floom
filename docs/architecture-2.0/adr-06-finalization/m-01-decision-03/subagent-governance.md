<!-- SPDX-License-Identifier: MIT -->
# M-01-DECISION-03 — Subagent Governance Record

**基线:** HEAD `ad6eeb331931723dbe981bc1b408b7ba6139a43d`。
**原则:** Reviewer 不得继承或复制 Proposer 的结论；Owner 保留最终治理接受与 `Supported` 批准权。

## 1. 本轮分工与执行身份

| 角色 | 本轮执行者 | 状态 |
|---|---|---|
| provider-scout（只读事实采集） | 主 Session（shell + read） | 已执行 |
| record-proposer（只生成 Draft） | 主 Session | 已执行；产物 `draft-record.md`（已标 SUPERSEDED） |
| evidence-reviewer（独立 Session 技术复核） | 独立 `reviewer` Session | 已完成，见 §2 |
| matrix-auditor（Schema / 矩阵审计） | 另一独立 `reviewer` Session | 已完成，见 §3 |
| periodic-auditor | — | **暂缓**（后续安排周期性复核） |
| Provider Implementation Owner | — | **PENDING_OWNER_ASSIGNMENT** |
| Supported Approver | Owner | 已分配（`m-01-decision-02/role-assignment-status.md`） |

## 2. evidence-reviewer

| 字段 | 值 |
|---|---|
| Role | `evidence-reviewer` |
| Agent | `reviewer`（pi-subagents） |
| Model / version | `AutoSwitch · Auto`，id `free-switch/auto`，provider `magpie`；harness 未暴露独立 agent version 字段 |
| Run ID | `837a0578-26a8-45f0-a4e0-2dd696de3a48` |
| Mission | `36083618-3402-4cf9-b4e8-cf3d81115856` |
| 独立性 | fresh Session；只收到 artifacts 路径，未收到 proposer 推理 |
| 工具 | `read` / `ls` / `grep` / `find`（无 shell、无 hash 工具、无 git） |
| 写入 | 无 |
| 原始输出 | `raw/reviews/evidence-reviewer.md` |

结论：消费者链静态闭合；`Present` **不成立**，综合建议 **`Partial`**；13 项不得隐藏的失败/未验证项。

## 3. matrix-auditor

| 字段 | 值 |
|---|---|
| Role | `matrix-auditor` |
| Agent | `reviewer`（pi-subagents） |
| Model / version | 同上 |
| Run ID | `2961f22a-988f-4014-a3fa-848a30c193a8` |
| Mission | `36083618-3402-4cf9-b4e8-cf3d81115856` |
| 独立性 | 另一 fresh Session；未继承 proposer 或 evidence-reviewer 的结论 |
| 工具 | `read` / `ls` / `grep` / `find`（无 shell、无 hash 工具、无 git） |
| 写入 | 无 |
| 原始输出 | `raw/reviews/matrix-auditor.md` |

结论：check A/B/C/G **PASS**；D（`repo:` 必须是 tracked）**FAIL**；E（SHA-256 重算）**UNVERIFIED**；
F（Provider 未注册）**FAIL**；H **FAIL**；合并裁定 **BLOCK**。

## 4. 主 Session 对 Reviewer 结论的独立核对

两个 Reviewer 均无 shell / hash 工具，以下由其提出但由主 Session 实际执行：

| 核对项 | 命令 | 结果 |
|---|---|---|
| 链自 D-02 以来是否变化 | `git diff --stat 867c8677..ad6eeb33`（六文件） | `DIFF_BYTES=0` —— **成立** |
| 证据目录是否 tracked | `git ls-files .../m-01-decision-03 \| wc -l` | `0` —— **未跟踪，成立** |
| 两条额外调用点引用是否真实 | `grep -c 'answer_driver\|server::answer'` | 两文件均为 `0` —— **引用错误，成立** |
| `nonce.txt` 是否为孤立孤儿 | 对比 `nonce.txt` / `nonce3.txt` | `971f81ce..` 不出现在任何其他 raw 文件 —— **成立** |
| `evidence_sha256` 是否匹配 | `shasum -a 256 raw/verification-results.json` | `42307f30..a3b924aa` —— **格式与整文件哈希匹配**（auditor 的 E 由 UNVERIFIED 升为"值正确"，但因文件未跟踪，Schema 仍不接受） |
| Schema 是否"未冻结" | 读 `or-06/c03-gate-status.md:9-10` 与 `or-06/owner-decision-record.md` | G1 **MET**、G2 **MET (conditional freeze)** —— auditor 的 P0#1 已被 OR-06 覆盖，属 EVIDENCE_UPDATE |

## 5. Owner 责任边界

- 本轮**不**产生任何 `Supported` 批准；`Supported` 只能由 Owner 在独立记录中给出。
- 本轮**不**登记 Provider；`nspasteboard` 仍只是候选身份
  （`m-01-decision-02/provider-candidate-approval.md`；`or-05/raw/source-mapping.json`
  `provider_ids.real_ids_approved = []`）。
- 本轮**不**创建正式矩阵条目；矩阵仍只有表头
  （`docs/architecture-2.0/certification/certification-matrix.tsv`，1 行，0 数据行）。
- Reviewer 的 Session 身份由 Run ID 固定；若后续更换 Reviewer，必须重新开新 Session，不得复用本记录
  的结论代替新一轮审核。
