# C-01 / C-02 兼容与消费适配层验证

**输入**：
- `docs/architecture-2.0/adr-06-finalization/compatibility-and-migration-policy.md`
- `docs/architecture-2.0/adr-06-finalization/certification-matrix-schema-v1-proposal.md` §6
- 现有 C-01/C-02 实现：`crates/platform/floom-platform/src/certification.rs`、`tests/certification.rs`

**本轮检查**：F-COMPAT 共 16 项：**16 pass / 0 fail**
**基线说明**：C-01/C-02 文件在当前工作区是既有未提交改动，本轮未修改；验证针对现有 API 语义与 schema 消费适配层的组合。

## 1. 既有 API 未被修改或绕开

以下既有 API 的名称、参数语义和返回类型在本轮保持原样：

- `ImplementationEvidence::{Unknown, NotAudited, Present, Partial, Stub, Absent}`；
- `CertificationStatus::{Pending, Supported, Unsupported, NeedsRecheck}`；
- `DeclaredSupport::{Supported, Unsupported}`；
- `CertificationState`、`ReviewRecord`、`TransitionRecord`、`CertificationRecord`；
- `CertificationRecord::new(...)`、状态转换路径与状态合法性校验；
- `CertificationLookup::{Missing, Found(&CertificationRecord), Conflict}`；
- `query_certification(records, platform, capability, provider)` 的精确、区分大小写匹配；
- `CertificationLookup::declared_support()` 与 C-02 的 `Missing / Found / Conflict` 语义。

本轮没有新增 C-01 字段/枚举，没有让 C-01 依赖 schema 列名，也没有修改 C-02 查询行为。Schema 的 `event_kind`/lifecycle/证据引用由消费适配层解释；C-01 的 `ReviewRecord.evidence_reference` 仍按既有方式携带不透明组合字符串。

## 2. 已验证的兼容映射

| 场景 | 验证结果 |
|---|---|
| Schema row → C-01 `CertificationRecord` | 合法 row 构造记录；初始 review 与后续 state transition 追加 C-01 历史 |
| 状态转换 | 走既有 C-01 校验；非法 state/空字段/无变化 transition 仍由 C-01 拒绝 |
| C-02 精确查询 | 精确匹配三元组；不同大小写、缺失字段、未知 provider 不匹配 |
| C-02 三态 | 无行 → `Missing`；唯一匹配 → `Found`；重复记录 → `Conflict`，不乐观声明 Supported |
| `Missing` 与 `Absent` | 保持分离：C-02 Missing 不转换成 `ImplementationEvidence::Absent` |
| Schema 证据解析失败 | 不产生 `Absent`；已有 state 不重写；对外不满足 `Supported`，形成有效 `NeedsRecheck` / `Unsupported` + 诊断 |
| Deprecated 记录 | C-02 底层仍可观察到 `Found`（记录确实存在），但外部声明为 `Unsupported`；不折叠为 `Missing` |
| C-01 现有 `declared_support` | 仅在满足既有状态/审查条件时声明 `Supported`；非 Supported 状态均投影为 `Unsupported` |
| opt-in 适用条件 | legacy bit 存在 + active record + 精确三元组 + C-01 Supported + 证据可解析且哈希匹配 + 无结构/身份/冲突错误，才对外 `Supported` |
| legacy bit 存在但无记录 | 不自动产生认证；诊断 `SourceDrift`（Bit without record），结果为 `Unsupported` |
| 记录存在但 legacy bit 缺失 | 不对外 `Supported`；诊断 `SourceDrift`（Record without bit），兼容查询本身仍为 `Found` |
| 两侧都缺失 | 不声明 Supported；诊断 `Both absent`，不伪造记录 |
| 证据缺失/不可访问/哈希不符 | 新 revision 拒绝；已有 active row 有效 `NeedsRecheck` + 诊断，不重写历史行 |
| 结构/身份/重复/未知版本错误 | fail-closed；不产生 Supported 声明 |
| 合成 Provider 身份 | 仅注册合成 `fixture_provider_*`；未注册 Provider 被拒绝，未创建真实 Provider 记录 |
| C-02 `Conflict` | 保持冲突结果，任何适配层不得把冲突提升为 Supported |
| SourceDrift 独立表示 | 作为消费适配层诊断，不加入 C-01 枚举、不改变 C-02 `Missing/Found/Conflict` 语义 |
| 外部 Supported 的唯一路径 | 只有完整满足 policy 条件且证据通过校验的 active Supported 记录才可声明；本轮未创建真实记录 |

## 3. 未验证 / 待决事项

1. **opt-in API 的精确 Rust 类型和签名未定案**：`compatibility-and-migration-policy.md` §6 明确该 API 尚未最终确定；本轮只在临时 PoC 内部实现了一个合成校验器，没有把它当作已批准的公开 API。
2. **完整生命周期/证据历史的承载方式未定案**：C-01 只记录 state transition 历史；生产适配层需要保存 schema 行历史、evidence refresh/re-review/deprecation tombstone。其类型（包装 C-01 record 还是独立结果类型）留待正式设计批准。
3. **SourceDrift 与无效证据同时发生时的优先级未在政策中完全枚举**：本轮按 fail-closed 实现（证据无效不能 `Supported`，同时不自动产生 C-01 记录）；正式实现需明确诊断优先级。
4. **真实 Provider / real record / 生产查询层未验证**：本轮没有真实认证记录，不满足 C-03 前置条件 4。

## 4. 结果

F-COMPAT 16/16 通过。现有 C-01/C-02 语义无需因 Schema v1 改变；新增语义应全部留在消费适配层，且遵循 fail-closed、不自动创建认证记录和不把证据缺失转成 `Absent` 的边界。
