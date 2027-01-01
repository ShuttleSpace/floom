# GAP-21 D-03 — Controlled Rust Supply Chain Evidence Collection

| 项目 | 内容 |
|---|---|
| 基线分支 | `main` |
| 基线 HEAD | `4bec0234eecf9409fd9121a37de61336c275375e` |
| 执行日期 | 2026-12-31（CST） |
| Owner 授权 | D-03 只读技术证据采集；不包含风险修复 |
| D-03 状态 | **COMPLETED / PARTIALLY VERIFIED** |
| GAP-21 | **OPEN** |
| Technical Coverage | **NOT VERIFIED**（等待 D-03 证据独立验收） |
| Remediation | **NOT AUTHORIZED** |

## 1. 范围

本证据集仅覆盖 D-01 批准的四个受控 Rust Workspace：

| Workspace | Manifest | Lockfile | 验收状态 |
|---|---|---|---|
| Root | `Cargo.toml` | `Cargo.lock` | **PARTIALLY VERIFIED** |
| floom-ui | `crates/ecosystem/floom-ui/Cargo.toml` | `crates/ecosystem/floom-ui/Cargo.lock` | **PARTIALLY VERIFIED** |
| floom-editor | `crates/ecosystem/floom-editor/Cargo.toml` | `crates/ecosystem/floom-editor/Cargo.lock` | **PARTIALLY VERIFIED** |
| floom-plugins | `crates/ecosystem/plugins/Cargo.toml` | `crates/ecosystem/plugins/Cargo.lock` | **PARTIALLY VERIFIED** |

不纳入正式覆盖统计：其他 workspace、Vendor workspace、示例项目。Vendor 与 22 个插件构建链仅按可见静态证据记录，未执行原生构建或 SDK 验证。

## 2. 执行摘要

- 使用 Cargo 1.99.1 / rustc 1.99.1，在四个 workspace 分别执行 `cargo metadata --locked`、`cargo tree --locked --workspace`、`cargo tree --locked --workspace --duplicates` 与 `cargo tree --locked --workspace --target all --duplicates`；共 16 条 Cargo 证据命令全部退出 0。
- 四个 workspace 的 Cargo package、workspace member、外部依赖、注册表/path/git 来源、重复版本、构建脚本与 proc-macro 静态计数均已采集；详见 [workspace-inventory.md](workspace-inventory.md)。
- 当前环境没有安装 `cargo audit` 或 `cargo deny`；未安装、未升级工具，也未修改工具配置。Security Advisories 与 License Compliance 的四个 workspace 检查均为 **NOT VERIFIED**；详见 [security-advisories.md](security-advisories.md) 与 [license-compliance.md](license-compliance.md)。
- 未发现缺失许可声明的 package；License 表达式覆盖统计已记录，但不构成法律结论，也不能替代 `cargo deny` 或法务判断。
- 来源证据显示 registry、path 与（仅 floom-plugins）12 个 git source package；12 个 git lock 条目没有 checksum 字段，path 条目无 registry checksum；未执行来源真实性或完整性判定。详见 [dependency-sources.md](dependency-sources.md)。
- 构建期证据：floom-plugins 的 22 个插件均为 workspace build-script package；各 workspace 外部依赖中存在 build-script 与 proc-macro package；未执行任何构建脚本、原生构建或跨平台验证。详见 [build-time-risks.md](build-time-risks.md)。
- 按 D-02 政策登记 20 个风险记录：**Critical 0、High 0、Medium 0、Low 0、Unknown 20**；**P0 0、P1 0、P2 0、P3 0、PX 20**。全部记录保持 Unknown，未无证据降级；详见 [risk-register.md](risk-register.md)。
- 原始命令输出、工具版本与统计文件位于 [raw/](raw/)，命令与证据映射见 [evidence-index.md](evidence-index.md)。

## 3. 结论与限制

D-03 的证据足以描述四个受控 workspace 的 Cargo 解析基线、依赖图统计、来源类型与构建期静态表面，但不足以证明供应链安全或合规：

1. `cargo audit` 缺失，advisory 覆盖未验证；
2. `cargo deny` 缺失，许可证规则与兼容性未验证；
3. 未检查上游维护状态、真实来源完整性、构建脚本行为、原生 SDK/工具链或跨平台构建；
4. 未执行完整 `build`、`test`、`benchmark`、CI 或任何插件原生构建；
5. `cargo metadata --locked` 与 `cargo tree --locked` 的成功只证明当前锁定解析与图构建成功，不代表安全通过。

## 4. 未执行事项

本任务未修改 `Cargo.toml`、`Cargo.lock`、`deny.toml`、源码、Vendor、CI、Gate、脚本或产品代码；未安装/升级扫描工具；未执行完整 build/test/benchmark/CI；未执行 22 个插件的原生构建；未启动 PoC-SUP-01、D-04–D-08、VND-01 或 DEP-03；未 commit、push、fetch 或 pull。

## 5. 下一阶段建议

- 由 Owner 独立验收 D-03 证据，再决定是否更新 Technical Coverage；在此之前 GAP-21 保持 OPEN，Technical Coverage 保持 NOT VERIFIED。
- 若要补齐安全与许可证覆盖，需要单独授权安装/使用受控的 `cargo audit` 与 `cargo deny`（或批准替代证据来源）；本任务未自行启动 D-04。
- 来源完整性、构建脚本人审、原生构建链和重复版本治理分别由后续授权与 VND-01 / DEP-03 等轨道处理，不得因 D-03 采集而自动视为已批准修复。
