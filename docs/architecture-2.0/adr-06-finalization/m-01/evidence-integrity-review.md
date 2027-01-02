<!-- SPDX-License-Identifier: MIT -->
# M-01 — Evidence Integrity Review

## 1. 证据引用与 SHA-256 实测

| 证据 | 引用/提交 | 实测 SHA-256 | 结果 |
|---|---|---|---|
| 主证据 | `git:a8f43afad392c323290d0c18840165aa953b5f82:docs/architecture-2.0/adr-06-finalization/m-01-decision-02/initial-record-verification.md` | `a039bb80095c50964b5f11068947b7f724c386f37ee910cfa1cc2c7d7a87cf28` | 文件 bytes 与提交 blob 一致 |
| 验证结果 | `docs/architecture-2.0/adr-06-finalization/m-01-decision-02/raw/verification-results.json`（提交 `867c8677` 记录，`a8f43afa` 提交后可用） | `7f77b879f4b8f09066ed38d956a55a4951f5363c72c38d72cccefaccc4e48fa9` | SHA-256 一致 |
| 矩阵文件 | `docs/architecture-2.0/certification/certification-matrix.tsv` | `eb29b8690b7768d573ebdda8d229f797049b6e83a6182a2b73a1b706ce08db0c` | 16 列 Header；0 行记录 |

- `git:a8f43afa...` 中主证据文件 SHA-256 经 `shasum -a 256` 与 `git show a8f43afa:<path> | shasum -a 256`
  核对一致。
- 证据文件记录验证基线 `867c8677`；证据文件本身在提交 `a8f43afa` 中；两提交均为 Git 对象且
  `867c8677` 是 `a8f43afa` 的祖先。
- 引用格式符合 Schema v1 §5：`git:<40-lowercase-hex>:<relative-path>`，哈希为 64 个小写十六进制字符。
- 未发现证据缺失、不可访问或哈希不匹配；本轮未修改历史证据文件。

## 2. Schema v1 与矩阵 Header 检查

已人工/现有工具核验 `certification-matrix.tsv`：

- 文件为 UTF-8、无 BOM；无 CRLF；末尾有 LF；无空行。
- 恰好 1 行 Header；单 TAB 分隔；恰好 16 列。
- 列名及顺序与 `or-06/schema-v1-freeze-record.md` 的 exact columns 完全一致：
  `schema_version`, `record_id`, `revision`, `event_kind`, `platform`, `capability`, `provider`,
  `implementation`, `certification`, `reviewed_on`, `reviewer`, `reason`, `evidence_reference`,
  `evidence_sha256`, `platform_version`, `lifecycle`。
- 0 条记录行；无重复 identity/revision/已弃用 tombstone 可检查（因为尚无记录行）。

**限制：** Schema v1 语法要求 Header 后“一条或多条”记录行；当前 Header-only 是 Stage 3 允许的
bootstrap 状态，尚不是完整 Schema v1 矩阵；不得把 Header-only 计为已有真实记录或 G4 MET。

## 3. Revision / 证据漂移规则（尚未写入）

- Draft 拟议 `record_id = desktop_macos_clipboard_nspasteboard`，`revision = 1`，`event_kind = Initial`，
  `lifecycle = active`；尚未分配为正式 record_id，不得视为已保留。
- 正式写入后：`record_id` 永不复用；revision 连续；identity 不可变；不同 record_id 不得共享同一
  三元组；重复 revision 拒绝；`EvidenceRefresh`/`ReReview` 等合法事件保留历史。
- Deprecated tombstone 保留，不重新激活、不复用身份；与 Missing 区分，对外声明 Unsupported。
- 证据内容改变导致哈希不匹配时必须 fail closed；不得自动把证据漂移解释为状态变化，也不得
  自动把 `Pending` 升级为 `Supported`。
- 当前未实现生产 parser、loader、校验工具或 CI；Schema v1 仍为 `FROZEN_WITH_CONDITIONS`，
  生产条件未宣称完成。

## 4. 边界

- 未创建正式 `CertificationRecord`，未写入记录行，未声明 `Supported`。
- 未使用新扫描、构建、依赖解析或供应链修复；仅人工复核/哈希/格式检查。
