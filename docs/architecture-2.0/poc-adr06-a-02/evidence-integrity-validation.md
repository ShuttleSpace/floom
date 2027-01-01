# Evidence 完整性验证

**输入**：`certification-matrix-schema-v1-proposal.md` §5 Evidence references and hash binding；§6 C-01/C-02 mapping and validation stages
**本轮检查**：C-EVIDENCE 共 34 项：**34 pass / 0 fail**
**前置区分**：POC-ADR06-A-01（旧格式，32 项检查）没有 `evidence_sha256` 列；本文件只报告本轮新增的证据格式、解析、哈希和失败关闭验证。

## 1. 已验证规则

### 1.1 Reference 语法

合法形式仅限：

1. `repo:<relative-path>`；
2. `git:<40-lowercase-hex-commit>:<relative-path>`；
3. `https://<host>/<path>`。

已验证的拒绝条件包括：

- 相对路径带前导 `/`、包含 `..`、重复 `/`、尾随 `/`（对 `repo:`/`git:` 路径）；
- 使用 `file://`、绝对本地路径或 `/tmp/...`；
- `git:` 使用缩写 commit、非 40 位小写十六进制 commit；
- `https:` 使用明文 `http://`、凭据（用户信息）、localhost/loopback 或私有网络地址；
- `repo:`/`git:` 的行定位器语法错误，以及非法 `#L` 形式；
- 空 reference、缺少 `;sha256=` 绑定、多个 primary reference 或不支持的 scheme。

`repo:`/`git:` 支持 `#L<start>` 与 `#L<start>-L<end>`；本轮将定位器解析为正整数行号并要求 `end >= start`。哈希始终覆盖完整文件/blob 字节，不截取定位器选中的行（该语义已按提案记录，并在下节作为假设再次列出）。

### 1.2 SHA-256 格式与计算

- `evidence_sha256` 必须严格为 64 位小写十六进制；短值、长值、大写、非十六进制均拒绝；
- 使用独立实现的 SHA-256 对已知向量（`""`、`"abc"`）验证，结果与标准测试向量一致；
- 合成证据工具计算真实文件内容哈希，矩阵行哈希匹配时通过，修改任一字节后哈希不匹配并拒绝；
- 哈希绑定到 `repo:`/`git:` 的完整文件/blob 字节；`https:` 绑定到声明的精确响应体字节。

### 1.3 缺失、不可访问、变更与失败关闭

本轮验证了以下结果：

- `repo:` 指向不存在、未跟踪或路径不在仓库树中的文件：解析失败，避免把缺失证据当成通过；
- `git:` 指向不存在的 commit 或该 commit 下不存在的 path：解析失败；
- 证据文件内容变化导致记录的 `evidence_sha256` 与解析结果不匹配：新 revision 被拒绝；已有 active row 失去外部声明资格，以有效 `NeedsRecheck`/`Unsupported` + 诊断呈现，且不重写历史行；
- 证据解析失败不会被当作 `ImplementationEvidence::Absent`；本轮明确区分“证据不可用”与“实现证据缺失”两种语义（见 `c01-c02-compatibility-validation.md` 的兼容测试）；
- 新 revision 只有通过证据解析和哈希匹配后才能进入 authoritative matrix；active row 的证据失效会影响 eligibility，但不会自动删除或覆盖历史记录。

### 1.4 过期与时间

- Schema v1 不定义自动日历过期；旧的 `reviewed_on` 若证据仍可解析且哈希匹配，不会被仅因日期而拒绝；
- 需要失效时，通过显式 `NeedsRecheck`/`ReReview`/`StateTransition`/`Deprecation` 或证据解析失败的 `effective NeedsRecheck` 处理；
- 日期型失效策略属于操作性政策，不是 schema 的隐式计时器。

### 1.5 真实仓库只读可追溯性

临时 PoC 只读访问当前仓库，验证了真实跟踪文件 `repo:rust-toolchain.toml` 与 `git:<HEAD>:rust-toolchain.toml` 能通过路径存在性和 SHA-256 匹配检查；`HEAD` 为 `4bec0234eecf9409fd9121a37de61336c275375e`。该检查只读，不写入仓库，也不把任何真实仓库文件用于创建正式认证记录。

## 2. 失败关闭限制与未验证项

1. **HTTPS 未联网**：`https://` 仅通过内存合成 resolver 验证格式、哈希和不联网时的失败关闭；使用真实 resolver 时，因禁止本轮网络访问，`https` 证据按“不可访问”失败关闭。真实 HTTP 响应体、重定向、缓存、TLS/来源可信度未执行验证。
2. **本地路径限制**：`file://`、绝对路径和 `/tmp` 均按提案拒绝；本轮没有实现或验证文件系统外部下载。
3. **行定位器**：`end >= start`、正整数是 fail-closed 假设；提案给出语法但未单独展开全部数值边界，本轮已记录行为，建议冻结时确认。
4. **哈希范围**：按提案“hash of complete file/blob bytes”实现对整文件计算，即使 reference 带行定位器也不截断；需在正式 schema 文档中保持这一明确语义。
5. **并发与资源上限**：未验证大文件、超长字段、并发读取或恶意资源耗尽情形。

## 3. 结果

C-EVIDENCE 34/34 通过。未发现证据格式或哈希绑定规则不可实现；真实 HTTPS 取证和生产 resolver 仍属未验证范围。
