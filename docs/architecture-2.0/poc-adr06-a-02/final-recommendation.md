# Final Recommendation — POC-ADR06-A-02

## 1. 结论

**FEASIBLE WITH CONDITIONS**

Schema v1 新增约束在合成 fixtures 上可验证：本轮 130 项检查中 129 项通过，1 项失败；另外有多项真实环境事项未执行验证。没有证据支持“Schema 不可实现”，也不能无条件冻结 Schema 或直接进入 C-03。

## 2. 检查汇总

| 分组 | 检查数 | Pass | Fail |
|---|---:|---:|---:|
| A. 16-column TSV / dates | 29 | 29 | 0 |
| B. Revision / Event | 29 | 29 | 0 |
| C. Evidence | 34 | 34 | 0 |
| D. Deprecated | 7 | 7 | 0 |
| E. Platform / Identity | 15 | 14 | **1** |
| F. C-01 / C-02 compatibility | 16 | 16 | 0 |
| **Total (new this round)** | **130** | **129** | **1** |

第一轮 POC-ADR06-A-01 的 17 个 fixtures / 32 项通过检查是历史基线，未重复计入上表；本轮只把旧格式基本路径作为兼容回归背景，不声称重新执行了 32 项。

### 唯一失败

`8 capability ID-to-bitflag mappings match actual Capability constants`：

- 提案 `identity-registry-proposal.md` §2 把 `webgpu/software_render/touch/native_view` 写为 `0x0010/0x0020/0x0040/0x0080`，列为 `u16`；
- 实际 `crates/platform/floom-platform/src/capabilities.rs` 的 `Capability` 为 `u32`，对应位为 `0x0040/0x0080/0x0100/0x0400`；
- 前四个 capability 位值一致；`Capability::from_bits(0x0010)` 为 `None`。按提案表实现会错误映射 8 个中的 4 个并访问未知 bit。

该问题属于设计输入文档与实现常量的**一致性错误**，可通过修正提案或经批准的迁移解决，故结论是 FEASIBLE WITH CONDITIONS，而非 NOT FEASIBLE。

## 3. 必须满足的条件（在冻结 Schema / 进入实现前）

1. **修正 Capability 位表并复核**：在 `identity-registry-proposal.md` 中把列类型改为实际 `u32`，把四个值改为 `0x0040/0x0080/0x0100/0x0400`；需经正式文档流程更新并由 Owner 复核，PoC 不自行改提案。若 Owner 反而决定迁移实际常量，必须有明确迁移/兼容方案和单独授权。
2. **Owner 批准完整 Platform 列表与裸 `desktop` 语义**：九项候选 `web/tui/embedded/ios/android/ohos/desktop_macos/desktop_linux/desktop_windows` 只是提案；裸 `desktop` 当前按 fail-closed 拒绝。需确认是否始终禁止裸 `desktop`（包括非 Supported 诊断/草稿），并正式批准平台列表。
3. **正式批准 Provider ID 注册规则**：本轮只使用合成 `fixture_provider_*`；真实 Provider 列表与注册/审批流程仍为空，不能基于 PoC 创建任何真实记录。
4. **定义生产 HTTPS 证据策略**：本轮未联网，真实 `https://` 获取、TLS/缓存/重定向、响应体哈希和来源可信度未验证；正式实现必须明确获取策略、失败关闭行为与审计记录。
5. **批准消费适配层 API 与历史模型**：确定 opt-in API 的 Rust 类型/签名、生命周期/证据 revision 的存储方式，并明确 `SourceDrift` 与证据无效同时出现时的优先级；C-01 只保留 state transition history，不能假设它保存完整 schema 历史。
6. **在授权后实现并测试正式 loader/parser/evidence resolver**，包括边界资源保护和真实（non-synthetic）验证；PoC 不构成生产验证，也不满足 C-03 前置条件 4（真实已审查记录）。

## 4. 未验证与假设（不得按通过处理）

- 真实 HTTPS 取证未执行；真实网络 resolver 的不可访问情形只验证了 fail-closed。
- 真实 Provider ID、真实平台认证、真实认证矩阵和真实已审查记录均未创建。
- 生产 loader、持久化、并发写入、迁移工具和外部声明 API 未实现。
- 未验证行定位器的全部数值边界；本轮采用 `L` 正整数且 `end >= start` 的 fail-closed 假设，哈希覆盖完整文件。
- 未验证超大字段/行/文件的资源上限；schema 未定义这些限制。
- 未重新验证第一轮 32 项；它们来自既有 PoC 证据记录。
- 基线中的 C-01/C-02 源文件为既有未提交改动（HEAD `4bec0234eecf9409fd9121a37de61336c275375e`，`main`）；本轮未修改它们。

## 5. 不授权事项

本结论仅是 PoC 建议，不授权：

- ADR-06 正式修改、Schema v1 冻结或 C-03 实施；
- 修改产品源码、Cargo.toml/Cargo.lock、Cargo/CI/Vendor/供应链策略；
- 创建正式认证矩阵、真实 Provider 认证记录、真实 loader 或运行时 Registry；
- 忽略失败项或将未验证事项标为通过。

等待 Owner Review 与后续明确授权。
