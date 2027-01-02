<!-- SPDX-License-Identifier: MIT -->
# Raw review — matrix-auditor (independent Session)

| 字段 | 值 |
|---|---|
| Role | `matrix-auditor` |
| Agent | `reviewer`（pi-subagents） |
| Model / version | `AutoSwitch · Auto`，id `free-switch/auto`，provider `magpie`；harness 未暴露独立 agent version 字段 |
| Run ID | `2961f22a-988f-4014-a3fa-848a30c193a8` |
| Mission | `36083618-3402-4cf9-b4e8-cf3d81115856`（2/64 fan-out slots） |
| Independence | fresh Session；仅接收 artifacts 路径，不接收 proposer 推理 |
| Tools available | `read` / `ls` / `grep` / `find`（无 shell、无 hash 工具、无 git） |
| Writes performed | none |
| 采集时间 (UTC) | 2027-01-02T11:50Z 前后完成 |

以下为 auditor 输出（保留检查表、引用与阻塞缺陷；仅删除 harness 的 ACP 检索提示行）。

---

## Review — Schema v1 audit of `draft-record.md`

**Identity:** `reviewer` subagent（AutoSwitch · Auto，provider magpie），fresh independent session；read-only，
只做文件读取、`grep`、`ls`；未写入、未执行 git/cargo/网络。

### Check table (A–H)

| # | Check | Verdict | Evidence / schema citation |
|---|---|---|---|
| A | Exactly 16 columns, exact names + order | **PASS** | `draft-record.md` §1 列 1–16 与 Schema §2 顺序一致；展示 TSV 恰好 16 个 TAB 字段；对应 `certification-matrix-schema-v1-proposal.md` §2 与 `certification-matrix.tsv:1` 表头。 |
| B | Field legality (syntax) | **PASS（两项缺陷转 D/F）** | `schema_version=1`；`record_id=desktop_macos_clipboard_nspasteboard` 匹配 `^[a-z][a-z0-9_]*$`；`revision=1` 为 `[1-9][0-9]*`；`event_kind=Initial`；`implementation=Present`；`certification=Pending`；`reviewed_on=2027-01-02` 为真实日历日期且非未来；`reviewer`/`reason`/`platform_version` 非空且无控制字符/TAB；`evidence_sha256` 恰为 64 位小写十六进制；`lifecycle=active`。 |
| C | revision=1 ⇒ `Initial` + `active` | **PASS** | 符合 Schema §3.1 与 §4 `Initial` 行。 |
| D | `repo:` 引用必须是 **tracked** 文件 | **FAIL** | 引用为 `repo:docs/architecture-2.0/adr-06-finalization/m-01-decision-03/raw/verification-results.json`。检查 `.git/index` 明文路径记录（正向对照命中了 `docs/architecture-2.0/certification/certification-matrix.tsv` 与整个 `m-01-decision-02/raw/`）：`m-01-decision-03` → 无匹配；`decision-03` → 无匹配；`draft-record` → 无匹配；`verification-results.json` → 仅命中 `m-01-decision-02`、`m-01`、`or-06`、`gap-21-owner-review/or-02-followup`。整个 `m-01-decision-03/` 未跟踪。Schema §5 要求 “a tracked file in the repository tree”，未跟踪 ⇒ 引用对权威矩阵**无效**；Draft §4.3 自己也承认这一点。 |
| E | 重算被引用字节的 SHA-256 | **UNVERIFIED** | `42307f30037add9ffbf3a0a63ebef17f01af8c14a0dd611f912d7fbea3b924aa` 语法有效，但全树只在该 Draft 内出现两次，无独立副本；auditor 无 hash 工具、shell 被禁止，无法重算。Schema §5 还要求哈希绑定**已跟踪 blob**；文件未跟踪则没有 blob，值按构造不可验证。 |
| F | `nspasteboard` 是否注册？未注册是否拒绝？ | **FAIL** | 未注册。`identity-registry-proposal.md` §4 明言 “There are currently no canonical real Provider IDs approved”；:82 “a matrix record without a registered provider ID is rejected”；§6 :103 “Provider has no registry entry → Reject certification record creation”。`nspasteboard` 仅通过语法正则。 |
| G | `implementation=Present` + `certification=Pending` 是否被 C-01 允许？ | **PASS** | C-01 `validate_state` 只拒绝 `Supported` 搭配 `Unknown/NotAudited/Stub/Absent`（`crates/platform/floom-platform/src/certification.rs:297-315`）；`Present × Pending` 未被拒绝，`declared_support()` 将 `Pending → Unsupported`（:243-250）。 |
| H | 其他 schema/registry 违规 | **FAIL** | 见下 H1–H3。 |

### Findings

**P0 — Schema v1 未冻结，故任何行都不可入矩阵。** auditor 依据的是
`c03-readiness-criteria.md:8-16`（条件 1、2 均记 “Not met — all proposals pending”）。

> **主 Session 核对（补充，不作为推翻 auditor 的静默处理）：** 该判断依据的 readiness 表是
> proposal 阶段的旧表；权威 Owner 决策记录 `or-06/owner-decision-record.md` 与
> `or-06/c03-gate-status.md:9-10` 已记 **G1 MET（D1/D2/D3 批准）**、**G2 MET（conditional freeze）**。
> 因此 “Schema v1 完全未冻结” 这一条已被后续 Owner 决策覆盖，属 **EVIDENCE_UPDATE**，不是当前
> 事实。Schema 仍带生产条件（schema §7），这一点 auditor 的结论方向仍成立。详见
> `matrix-audit.md` §3。

**P0 — `evidence_reference` 指向未跟踪路径（D）。** Schema §5 与 §5 “fails closed” 条款。

**P0 — Provider `nspasteboard` 未注册（F）。** `identity-registry-proposal.md:82,103`。

**P1 — H1：`reason` 夸大了本轮证据。** `reason` 写 “code path and NSPasteboard round trip”，
但被引证据文件自身记 `HEADLESS-PRIVATE-PASTEBOARD-TEST → SKIPPED_NOT_VERIFIED`、
`ISOLATED-NAMED-PASTEBOARD-PROBE → scope: isolation feasibility only`、
`PRODUCT-PATH-ISOLATED-GUI → NOT_EXECUTED`；只有 `CHAIN-UNCHANGED-SINCE-D02` 为 PASS。
`Present` 依赖的是 D-02 的前序运行 + 链未变，本轮未执行产品路径 round trip。

**P1 — H2：`reviewer` 是占位符，`raw/reviews/` 为空，初始评审事实不存在。** `pending_owner_assignment`
通过语法与非空检查，但 C-01 契约要求每条状态都有 review record。

**P2 — H3：当前无法出现重复三元组/版本连续性冲突，且这是正确的**：矩阵仅表头，§3.5–3.6 保留规则
在此为空。仅报告，无需动作。

### Blocking defects（任一条都阻止该 Draft 写入权威矩阵）

1. Schema v1 未完全冻结 / D1–D3 未批准（该项已被 OR-06 覆盖，见上）。
2. `provider=nspasteboard` 未注册 → 记录创建必须 **rejected**。
3. `evidence_reference` 指向未跟踪文件。
4. `evidence_sha256` 按构造不可验证（无 tracked blob）。
5. `reason` 声明了本轮并未执行的产品路径 round trip。
6. `reviewer` 占位符且 `raw/reviews/` 曾为空。

**Merge verdict: BLOCK.** Draft 自身已声明 5/6 前置未满足（§4），自评诚实；唯一未自标的是第 5 条。

---

Skipped: auditor 无法重算 SHA-256（无 hash 工具、shell 禁止），故 E 为 UNVERIFIED；`.git/index`
检查为只读明文扫描而非 `git ls-files`。风险：若 `m-01-decision-03/raw/` 在 auditor 读取后被提交，
第 3、4 条需复查。
