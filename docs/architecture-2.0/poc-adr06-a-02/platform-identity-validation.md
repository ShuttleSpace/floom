# Platform / Capability / Provider 身份与位映射验证

**输入**：
- `docs/architecture-2.0/adr-06-finalization/identity-registry-proposal.md`
- `docs/architecture-2.0/adr-06-finalization/certification-matrix-schema-v1-proposal.md`
- `crates/platform/floom-platform/src/capabilities.rs`

**本轮检查**：E-PLATFORM 共 15 项：**14 pass / 1 fail**
**失败项**：`8 capability ID-to-bitflag mappings match actual Capability constants`（详见第 3 节）

## 1. 已验证身份边界

- **Platform ID 必须是显式候选值**：`web`、`tui`、`embedded`、`ios`、`android`、`ohos`、`desktop_macos`、`desktop_linux`、`desktop_windows` 均通过精确匹配；不再从 `std::env::consts`、诊断字符串、`platform_version` 或 target triple 推导为认证身份。
- **裸 `desktop` 不得隐式归一化**：`desktop` 被按 fail-closed 拒绝，不映射到任一 `desktop_*` 候选值。`identity-registry-proposal.md` 明确裸 `desktop` 不代表单一 OS，在 Owner 决策前不能据此声明 `Supported`；本轮未将其当作合法身份。
- **ID 精确、大小写敏感**：错误大小写、前后空格、未知 Platform ID、未注册 Provider ID 均拒绝。
- **Platform / Provider 独立**：Provider ID 与 Platform 分开匹配；同一 Provider 可在多个 Platform 出现，但认证记录仍以三元组 `Platform × Capability × Provider` 定位；Provider ID 注册表与 Platform 注册表分别校验。
- **Capability ID 显式映射**：`windowing`、`clipboard`、`ime`、`accessibility`、`webgpu`、`software_render`、`touch`、`native_view` 必须与显式 bit/记录绑定，不从任意 bitflag 自动创建认证记录。
- **Legacy bitflag 不自动生成记录**：bit 存在本身不能生成认证记录；只有矩阵中已存在对应记录才有记录。反之，记录存在但无 legacy bit 时也不能对外声明 `Supported`（`SourceDrift` 诊断）。
- **`platform_version` 非身份**：版本仅作为 review fact/schema 字段，不改变 `(platform, capability, provider)` 身份，也不能替代 `reviewed_on`/revision 校验。
- **Platform 列表仍为提案**：六项基础候选和三项 `desktop_*` 已在合成验证中确认稳定、互不混淆，但 Owner 尚未在最终 Schema 冻结记录中批准完整列表；本轮未创建真实 Provider 或认证记录。

## 2. 8 个 Capability ID 与 bitflag 结果

通过项覆盖：8 个 ID 均可解析、精确匹配、拒绝大小写/未知值；legacy bit 缺失不会自动创建认证记录；Provider/Platform 独立；诊断字符串不被当作 Platform ID。

**未通过的一致性检查**：

| Capability ID | 提案 `identity-registry-proposal.md` §2 值 | 实际 `Capability` 常量（`capabilities.rs`） | 结果 |
|---|---:|---:|---|
| `windowing` | `0x0001` | `1 << 0 = 0x0001` | 一致 |
| `clipboard` | `0x0002` | `1 << 1 = 0x0002` | 一致 |
| `ime` | `0x0004` | `1 << 2 = 0x0004` | 一致 |
| `accessibility` | `0x0008` | `1 << 3 = 0x0008` | 一致 |
| `webgpu` | `0x0010` | `1 << 6 = 0x0040` | **不一致** |
| `software_render` | `0x0020` | `1 << 7 = 0x0080` | **不一致** |
| `touch` | `0x0040` | `1 << 8 = 0x0100` | **不一致** |
| `native_view` | `0x0080` | `1 << 10 = 0x0400` | **不一致** |

补充事实：

- 提案表中列头标注 `Legacy bit (u16)`；实际 `Capability` 位集合使用 `u32`（`capabilities.rs` 的 bitflags 类型与位定义）。
- 实际实现中 `0x0010` 不是已定义的 `Capability` 位；`Capability::from_bits(0x0010)` 返回 `None`（本轮已检查）。
- 若直接按提案表实现映射，`webgpu` 会被映射到未知 bit，其余三个高能力项会落到错误的实际 bit；8 项中 4 项错误，足以造成认证/bitflag 查询错配。因此本轮判定该检查失败，并把“修正提案位表/类型并重新验证”列为 Schema 冻结前条件。

## 3. Provider 身份与未决边界

- 本轮仅使用合成 `fixture_provider_*` Provider ID；`identity-registry-proposal.md` 明确 **当前没有真实 Provider ID**，Provider ID 必须经过注册和审批流程才能进入真实记录。
- Provider 注册表尚未由 Owner 批准；本轮验证的是“未注册 ID 拒绝”和“注册后才能匹配”的机制，不是任何真实 Provider 的认证。
- 裸 `desktop`：本轮按 fail-closed 拒绝所有 bare desktop 行（包括非 Supported 行）。提案说在 `Supported` 声明前应拒绝；对于仅作为非 `Supported` 诊断/草稿行是否允许，尚未有明确决策，本文件将其记录为待澄清项，不宣称已验证。
- Platform/Provider 的新增或弃用规则、ID 保留期限和跨版本迁移未实施；它们属于后续正式身份注册表工作，不在本轮 PoC 范围。

## 4. 结论

身份边界与 Provider 独立机制在合成矩阵上可验证；唯一失败是设计提案与现有 `Capability` 位定义不一致。该失败不是不可避免的 Schema 缺陷，但必须先把提案位表改为实际值（或由 Owner 明确进行真实 bit 迁移），再冻结 Schema/实现适配层。
