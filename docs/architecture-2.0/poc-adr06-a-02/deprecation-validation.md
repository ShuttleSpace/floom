# Deprecated / Tombstone 验证

**输入**：`certification-matrix-schema-v1-proposal.md` §4 Review events and lifecycle；§5 Evidence references and hash binding；`compatibility-and-migration-policy.md`
**本轮检查**：D-DEPRECATED 共 7 项：**7 pass / 0 fail**（另有 B-REV 中 deprecation 终止与复用检查，见 `revision-event-validation.md`）
**前置区分**：本轮验证 Schema v1 对 deprecation 的新增约束；不把第一轮旧格式的 32 项检查重复计入。

## 1. 已验证行为

1. **terminal lifecycle**：`Deprecation` 只允许 revision > 1；一旦 lifecycle 为 `deprecated`，后续任何 revision（包括 ReReview、EvidenceRefresh、再次 Deprecation）均拒绝，不能 reactivate。
2. **历史保留**：deprecated record 的完整历史行仍保留；禁止删除、改写历史或把 deprecated tombstone 变成从未存在过的行。
3. **身份保留**：已使用过的 `(platform, capability, provider)` 三元组保持 reserved；deprecated 后不能用于另一个 `record_id`。
4. **与 Missing 区分**：tombstone 被识别为 `deprecated`/`Unsupported` 的独立结果，不等价于 `Missing`；对外声明必须为 `Unsupported`。
5. **与 active 区分**：deprecated record 绝不能声明外部 `Supported`，即使历史曾支持或实现状态仍为 `Implemented`。
6. **history integrity**：deprecation 后的状态若同时改变，仍须满足 C-01 状态机校验并保留 transition 历史；不允许用 Deprecation 绕过状态合法性。
7. **外部映射**：C-02 自身 `Missing / Found / Conflict` 语义不变；适配层可对 deprecated 记录返回 `Found`（底层记录存在）但对外 `Unsupported`，并保留 lifecycle=tombstone 与诊断/决策信息；不得把 deprecated 折叠成 `Missing` 或 `Supported`。

## 2. 检查结果

7 项 D-DEPRECATED 全部通过。没有发现 tombstone/lifecycle 规则在 Schema v1 层面不可实现。

## 3. 未验证与条件

- 本轮没有实施生产查询层或正式外部声明 API；“deprecated + Found”与“外部 Unsupported”的具体 Rust 返回类型需由兼容性策略和后续批准的实现确定（见 `c01-c02-compatibility-validation.md` 与 `final-recommendation.md`）。
- 未验证并发下 tombstone 持久化、审计归档和删除防护实现；这些属于生产实现要求。
- 历史保留在 C-01 层仅覆盖 state transition 历史；完整行历史由 schema/适配层负责，生产实现不能只依赖 C-01 的历史。
