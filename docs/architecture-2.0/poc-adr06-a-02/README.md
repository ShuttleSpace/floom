# POC-ADR06-A-02 — Certification Matrix Schema v1 Delta Validation

**任务性质**：定向架构 PoC
**前置**：POC-ADR06-A-01、OR-04
**结论**：**FEASIBLE WITH CONDITIONS**
**范围**：仅验证 Schema v1 新增约束；不实现生产 loader、不修改 ADR、不冻结 Schema、不实施 C-03。

## 1. 输入与边界

设计输入仅使用：

- `docs/architecture-2.0/adr-06-finalization/certification-matrix-schema-v1-proposal.md`
- `docs/architecture-2.0/adr-06-finalization/identity-registry-proposal.md`
- `docs/architecture-2.0/adr-06-finalization/compatibility-and-migration-policy.md`

实现基线使用当前工作区中的 C-01/C-02 源码与测试（`crates/platform/floom-platform/src/certification.rs`、`src/capabilities.rs`）。本轮没有重新设计 Schema，没有修改任何 ADR 或产品源码，也没有创建正式认证矩阵、真实 Provider 注册记录或运行时 Registry。

执行前基线：

- 分支：`main`
- HEAD：`4bec0234eecf9409fd9121a37de61336c275375e`
- 工作区原有改动（非本轮产生）：`crates/platform/floom-platform/src/lib.rs`、`docs/progress.md` 为 modified；`crates/platform/floom-platform/src/certification.rs`、`crates/platform/floom-platform/tests/certification.rs` 及 `docs/architecture-2.0/` 下历史证据目录为 untracked。
- 本轮只新增 `docs/architecture-2.0/poc-adr06-a-02/` 下的文档。合成 fixture、临时 Cargo 工程和中间输出均位于仓库外 `/tmp/poc-adr06a02`，完成后删除。

## 2. 第一轮与本轮的区分

| 轮次 | 输入基线 | 覆盖内容 | 结果 |
|---|---|---|---|
| POC-ADR06-A-01 | 旧 TSV 格式（无 `event_kind`、`evidence_sha256`） | 17 个 synthetic fixtures，32 项检查 | 32 pass / 0 fail；历史结论 **FEASIBLE WITH CONDITIONS** |
| POC-ADR06-A-02（本轮） | Schema v1 三份提案文档 | Schema v1 新增 16 列 TSV、事件与 revision、证据完整性、Deprecated、平台/能力身份、C-01/C-02 兼容 | **130 项新增检查：129 pass / 1 fail** |

第一轮的 32 项检查作为历史证据保留在 `docs/architecture-2.0/adr-06-finalization/raw/poc-evidence-reference.json`，不重复计入本轮 130 项；本轮重点是 Schema v1 相对旧 PoC 的新增约束。第一轮已证明的基本路径（`matrix -> CertificationRecord -> query_certification -> DeclaredSupport`）本轮作为回归兼容输入复核，不重新陈述为新增通过项。

## 3. 本轮验证结果摘要

| 验证分组 | 文档 | 检查数 | Pass | Fail |
|---|---|---:|---:|---:|
| 16 列 TSV 与日期 | `schema-v1-validation.md` | 29 | 29 | 0 |
| Revision / Event | `revision-event-validation.md` | 29 | 29 | 0 |
| Evidence 完整性 | `evidence-integrity-validation.md` | 34 | 34 | 0 |
| Deprecated | `deprecation-validation.md` | 7 | 7 | 0 |
| Platform / Capability / Provider 身份 | `platform-identity-validation.md` | 15 | 14 | **1** |
| C-01 / C-02 兼容与适配层 | `c01-c02-compatibility-validation.md` | 16 | 16 | 0 |
| **合计（本轮新增）** | | **130** | **129** | **1** |

唯一失败项不是 Schema 语法不可实现，而是设计输入之间的一致性错误：

- `identity-registry-proposal.md` §2 的 Capability 位表把 `webgpu/software_render/touch/native_view` 写成 `0x0010/0x0020/0x0040/0x0080`，并把列类型写为 `u16`；
- 实际 `crates/platform/floom-platform/src/capabilities.rs` 的 `Capability` 是 `u32`，对应位为 `0x0040/0x0080/0x0100/0x0400`；
- 前四项 `windowing/clipboard/ime/accessibility` 的位值一致；后四项全部不一致；`Capability::from_bits(0x0010)` 为 `None`，说明提案中的 `webgpu` 位本身在现有实现中属于未知 bit。

该问题导致 **FEASIBLE WITH CONDITIONS**（不是 `NOT FEASIBLE`：Schema 本身可验证且其余 129 项通过；修正设计文档位表是冻结前的必要条件）。

## 4. 未验证事项与假设

本轮保持以下事项为未验证/待 Owner 决策，未将其包装成通过：

1. **真实 HTTPS 取证未执行**：`https://` 只用合成 resolver 验证格式和哈希绑定；使用真实 resolver 时因不联网按 fail-closed 拒绝。生产环境的 HTTP 响应、缓存、重定向和来源可信度未验证。
2. **真实 Provider ID 未验证**：`identity-registry-proposal.md` 明确没有真实 Provider ID；本轮仅使用 `fixture_provider_*` 合成注册表。Provider 注册表与 Owner 批准流程未实施。
3. **Platform 注册表仍为提案**：`web/tui/embedded/ios/android/ohos` 和 `desktop_macos/desktop_linux/desktop_windows` 被作为候选人验证；裸 `desktop` 按 fail-closed 拒绝。若 Owner 希望裸 `desktop` 可用于非 `Supported` 记录，需要另行定义。
4. **生产 loader / 适配层 API 未实现**：本轮是临时合成校验器；opt-in API 的 Rust 类型、签名和生命周期/证据 revision 的承载方式尚未按 `compatibility-and-migration-policy.md` §6 定案。
5. **真实认证记录未创建**：没有创建任何真实 Provider、真实矩阵或已审查记录；本轮不能作为 C-03 前置条件 4 的满足证据。
6. **少量语法边界采用 fail-closed 假设**：例如行定位器 `#L<start>` / `#L<start>-L<end>` 要求正整数且 `end >= start`；哈希覆盖完整文件；路径 `.` 段和非标准分隔均拒绝；这些行为已在验证文档中记录，需在正式冻结时确认。
7. **基线的 C-01/C-02 源码状态**：当前工作区中的 C-01/C-02 文件是既有未提交改动；本轮没有修改它们，但基线不是干净 HEAD 单独可复现的源码树。

## 5. 文档索引

- `schema-v1-validation.md`：16 列 TSV、UTF-8/LF、字段、日期与 schema_version。
- `revision-event-validation.md`：revision 连续性与 event_kind 语义。
- `evidence-integrity-validation.md`：evidence reference、SHA-256、缺失/变更与过期处理。
- `deprecation-validation.md`：tombstone、历史保留、终止与防复用。
- `platform-identity-validation.md`：Platform/Capability/Provider ID、bitflag 映射和身份边界（含唯一失败项）。
- `c01-c02-compatibility-validation.md`：既有 API 语义、C-02 三态和 opt-in 适配层。
- `final-recommendation.md`：最终结论、条件与未授权范围。

## 6. 结论边界

本轮结论仅为定向 PoC 结论：**FEASIBLE WITH CONDITIONS**。本任务不授权 ADR-06 正式修改、Schema 冻结、生产实现或 C-03 实施；所有历史 ADR、产品源码、Cargo/CI/Vendor/供应链策略和历史证据均未被修改。
