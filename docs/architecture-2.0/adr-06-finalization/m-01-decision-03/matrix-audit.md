<!-- SPDX-License-Identifier: MIT -->
# M-01-DECISION-03 — Schema v1 / Matrix Audit (summary)

**审计对象:** `draft-record.md`（初稿）与 `final-record-proposal.md`（复核后提案）。
**审计者:** 独立 `reviewer` Session，Run ID `2961f22a-988f-4014-a3fa-848a30c193a8`，原文
`raw/reviews/matrix-auditor.md`。

## 1. 检查表

| # | 检查 | 结论 | 依据 |
|---|---|---|---|
| A | 恰 16 列、列名与顺序精确 | **PASS** | Schema §2；`certification-matrix.tsv:1` 表头 |
| B | 字段合法性（语法） | **PASS** | `schema_version=1`、`record_id` 匹配 `^[a-z][a-z0-9_]*$`、`revision` 无前导零、枚举合法、日期为真实日历日、`evidence_sha256` 64 位小写十六进制 |
| C | `revision=1` ⇒ `event_kind=Initial` 且 `lifecycle=active` | **PASS** | Schema §3.1、§4 |
| D | `repo:` 引用必须指向 **tracked** 文件 | **FAIL** | 整个 `m-01-decision-03/` 未跟踪（`git ls-files` = 0） |
| E | 重算 `evidence_sha256` | **值正确，但不可用** | 主 Session `shasum` 复核匹配；但文件未跟踪，无 tracked blob 可绑定 |
| F | `nspasteboard` 是否注册 | **FAIL** | `identity-registry-proposal.md:82,103`：“no registry entry → Reject” |
| G | `Present/Partial` + `Pending` 是否被 C-01 允许 | **PASS** | C-01 仅拒绝 `Supported` 搭配 `Unknown/NotAudited/Stub/Absent` |
| H | 其他违规 | **FAIL** | 见 §2 |

## 2. 阻塞缺陷

1. **`evidence_reference` 指向未跟踪文件** —— Schema §5 只接受 tracked `repo:` / `git:`；证据解析
   失败时新 revision 必须被拒绝（fail closed）。
2. **`provider=nspasteboard` 未注册** —— 记录创建必须 rejected，不是 queued。
3. **`reviewer` 为占位符** —— `pending_owner_assignment` 过语法检查，但 C-01 契约要求每条状态
   都有 review record；本轮之前 `raw/reviews/` 为空。
4. **初稿的 `reason` 夸大证据** —— 已在 `final-record-proposal.md` 修正。

## 3. 对 auditor 一项 P0 的更正（EVIDENCE_UPDATE，非静默推翻）

auditor 依据 `c03-readiness-criteria.md:8-16`（条件 1/2 均 "Not met — all proposals pending"）
判定 **“Schema v1 未冻结，故任何行不可入矩阵”**。

该 readiness 表是 **proposal 阶段**的旧表；权威 Owner 决策记录已覆盖它：

- `or-06/c03-gate-status.md:9` — 条件 1 **MET**（D1/D2/D3 已批准）。
- `or-06/c03-gate-status.md:10` — 条件 2 **MET (conditional freeze)**。
- `or-06/owner-decision-record.md` — 同一记录来源。

因此 "Schema 完全未冻结" 不是当前事实；但 **Schema §7 的生产条件仍开放**（`event_kind`、
`evidence_sha256`、日期校验、证据解析均未实现，仅有 PoC），所以 auditor 的结论方向
（不能写入真实记录）**仍然成立**，只是理由改为 §2 的 1–4 与 Schema §7。

## 4. 裁定

**BLOCK。** 两版提案均不可写入权威矩阵。可写入的条件见 `final-record-proposal.md` §3。
