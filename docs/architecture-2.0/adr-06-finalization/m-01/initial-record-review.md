<!-- SPDX-License-Identifier: MIT -->
# M-01 — Initial Record Review

**结论：DRAFT / PROPOSED RECORD；未能写入正式矩阵；独立 Evidence Review 未完成。**

首条记录的身份为 `desktop_macos` × `clipboard` × `nspasteboard`。证据已完成收集与哈希核验，
但 Provider Implementation Owner 与独立 Evidence Reviewer 尚未指定，Reviewer 未实际审阅，
无真实 `reviewed_on`；按 Stage 3 门槛保留为独立 Draft，不写入 `certification-matrix.tsv`。

## 1. 拟议记录（非正式行）

| 字段 | 拟议值 / 状态 |
|---|---|
| schema_version | `1` |
| record_id | `desktop_macos_clipboard_nspasteboard`（Proposed；尚未分配/写入） |
| revision | `1` |
| event_kind | `Initial` |
| platform | `desktop_macos` |
| capability | `clipboard` |
| provider | `nspasteboard` |
| implementation | `Present` |
| certification | `Pending` |
| reviewed_on | **未设置（待独立 Reviewer 与真实审查日期）** |
| reviewer | `PENDING_OWNER_ASSIGNMENT`（非真实审核人） |
| reason | `Initial GUI cross-process clipboard evidence; pending independent review`（拟议） |
| evidence_reference | `git:a8f43afad392c323290d0c18840165aa953b5f82:docs/architecture-2.0/adr-06-finalization/m-01-decision-02/initial-record-verification.md` |
| evidence_sha256 | `a039bb80095c50964b5f11068947b7f724c386f37ee910cfa1cc2c7d7a87cf28` |
| platform_version | `macOS 26.7 (build 25G229), Darwin arm64, Apple M4 Pro (Metal)` |
| lifecycle | `active` |

> 因为 `reviewed_on` 未设置、`reviewer` 不是真实审核人，本表不是合法的正式矩阵行；不得据此创建
> 认证事实或声明 Supported。

## 2. 证据范围与实现事实

- **实际 write：** GUI 应用日志 `clipboard write=true read_back=Some("floom-macos clipboard probe 3e7b")`。
- **NSPasteboard 变化：** 通用系统剪贴板 `changeCount` 从 377 变为 378；types 包含
  `public.utf8-plain-text` 与 `NSStringPboardType`。
- **独立跨进程读取：** `/tmp/floom-macos-drv pb-read` 返回
  `pasteboard=floom-macos clipboard probe 3e7b`；shell 比较 `CROSS_PROCESS_ASSERT=pass`。
- **内容匹配：** 应用内 `matched=true`（读回值与探针字符串比较）；跨进程值相等。
- **macOS 版本：** macOS 26.7 (build 25G229)，Darwin arm64，Apple M4 Pro (Metal)。
- **验证程序：** 复用 `docs/gates/macos.md:10` item 4、现有 `floom-macos` example、driver
  `scripts/manual/macos-gate/drv.swift`（SHA-256 `251326bb...`）。
- **证据路径：**
  - `docs/architecture-2.0/adr-06-finalization/m-01-decision-02/initial-record-verification.md`
  - `docs/architecture-2.0/adr-06-finalization/m-01-decision-02/raw/verification-results.json`
  - `docs/gates/macos.md:10`（历史 gate 行）
- **证据 SHA-256：** 主证据 `git:a8f43afa...:.../initial-record-verification.md` =
  `a039bb80095c50964b5f11068947b7f724c386f37ee910cfa1cc2c7d7a87cf28`；
  `raw/verification-results.json` = `7f77b879f4b8f09066ed38d956a55a4951f5363c72c38d72cccefaccc4e48fa9`。
- **未验证范围：** 仅当前 macOS 26.7 / Apple M4 Pro；未验证其他 macOS 版本、硬件或其他
  OS/平台；headless 私有 pasteboard round-trip 因 `changeCount=0` 跳过（NOT VERIFIED）；
  未验证其他 feature/target/构建链。
- **通用剪贴板副作用：** 本次 GUI 验证曾向通用系统剪贴板写入
  `floom-macos clipboard probe 3e7b`；原内容未保存、未恢复。**不得声称系统剪贴板已恢复。**
  后续测试只能使用隔离的私有 pasteboard，严禁再次使用会覆盖用户通用剪贴板的探针。

## 3. 历史 GUI gate 与本次验证的差异

- `docs/gates/macos.md:10` 的历史 item 4 是 **pass**，记录 example 写入/读回 `matched=true`、
  driver 跨进程读回，并称两个 unit tests 在私有 pasteboard 上覆盖 round-trip（含 CJK）。
- 本次在相同 example/driver 路径上重新执行了 GUI 验证，并记录了实际 `changeCount` 377→378、
  明确的 `matched=true` 与跨进程比较 `CROSS_PROCESS_ASSERT=pass`。
- 本次 headless 单元测试虽退出 0，但私有 pasteboard round-trip 被跳过（`write=true,
  changeCount=0`）；因此不能把历史 gate 中的“单元测试覆盖”表述为本次已复验。
- 本次 GUI 验证使用通用系统剪贴板（既有 example 行为），并留下了上述副作用；历史 gate 文本
  强调私有 pasteboard 不干扰用户剪贴板。该差异必须保留记录，不能声称本次使用了私有
  pasteboard 进行 GUI 跨进程验证。
- 本次证据绑定到明确证据文件 SHA-256 与提交 `a8f43afa`；历史 gate 行没有同等证据哈希绑定。

## 4. Review Record（未完成）

| 项目 | 状态 |
|---|---|
| 记录身份 | `desktop_macos` × `clipboard` × `nspasteboard`（Proposed） |
| 证据范围 | 见 §2；仅上述 macOS/硬件范围 |
| ImplementationEvidence | **Present**（拟议） |
| CertificationStatus | **Pending**（拟议） |
| Supported 批准 | **未请求、未批准、不得声明** |
| 审核结论 | **NOT REVIEWED / NOT APPROVED** |
| Reviewer | `PENDING_OWNER_ASSIGNMENT` |
| 审查日期 | **未设置**（无真实 `reviewed_on`） |
| 后续复查条件 | 独立 Reviewer 完成证据审查并记录真实日期后，方可决定是否写入；后续还需明确 Periodic Re-reviewer/复查 cadence；OS、Provider、证据或语义变化时按新 revision/新证据处理；不得自动升级 Supported |

## 5. 矩阵写入门槛（Stage 3）

| # | 条件 | 状态 |
|---|---|---|
| 1 | Provider Implementation Owner 已明确 | **NOT MET** — PENDING_OWNER_ASSIGNMENT |
| 2 | Evidence Reviewer 已明确 | **NOT MET** — PENDING_OWNER_ASSIGNMENT |
| 3 | Reviewer 已实际审阅证据 | **NOT MET** — 无独立审查记录 |
| 4 | `reviewed_on` 使用真实审查日期 | **NOT MET** — 未设置 |
| 5 | `evidence_reference` 可追溯 | **MET（Draft）** — `git:a8f43afa...` 路径存在且为该提交中的 tracked 文件 |
| 6 | `evidence_sha256` 已实际计算并核验 | **MET** — 实际 SHA-256 与记录一致（见 `evidence-integrity-review.md`） |
| 7 | TSV Schema v1 字段和 revision 合法 | **NOT MET（正式行）** — 缺真实 reviewer/reviewed_on；尚未写入；矩阵仅 Header |

**结果：** 仅存在独立 Draft / Proposed Record；`certification-matrix.tsv` 无记录行；G4 不满足。
