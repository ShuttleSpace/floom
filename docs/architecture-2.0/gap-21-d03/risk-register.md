# D-03 Risk Register

## 1. 适用规则

本登记表采用已批准的 [D-02 风险分类政策](../gap-21-d02-supply-chain-risk-classification.md)。**Evidence、Assessment、Severity、Priority 和 Verification Status 分开记录**；Unknown 不是 Low，未执行工具检查不等于通过。本轮没有修复授权、没有风险接受或关闭决定。

本表共 **20** 条记录。所有记录在补证前保持 `Unknown / PX`；其中重复版本只构成观察证据，不构成缺陷或漏洞确认。

### 1.1 Evidence 引用图例

| 引用 ID | 实际路径 |
|---|---|
| `EV-ROOT` | [`raw/root-metadata.out`](raw/root-metadata.out)、[`raw/root-tree.out`](raw/root-tree.out)、[`raw/root-tree-duplicates-all.out`](raw/root-tree-duplicates-all.out) |
| `EV-UI` | [`raw/ui-metadata.out`](raw/ui-metadata.out)、[`raw/ui-tree.out`](raw/ui-tree.out)、[`raw/ui-tree-duplicates-all.out`](raw/ui-tree-duplicates-all.out) |
| `EV-EDITOR` | [`raw/editor-metadata.out`](raw/editor-metadata.out)、[`raw/editor-tree.out`](raw/editor-tree.out)、[`raw/editor-tree-duplicates-all.out`](raw/editor-tree-duplicates-all.out) |
| `EV-PLUGINS` | [`raw/plugins-metadata.out`](raw/plugins-metadata.out)、[`raw/plugins-tree.out`](raw/plugins-tree.out)、[`raw/plugins-tree-duplicates-all.out`](raw/plugins-tree-duplicates-all.out) |
| `EV-ANALYSIS` | [`raw/analysis-summary.json`](raw/analysis-summary.json) |
| `EV-TOOLS` | [`raw/tool-versions.txt`](raw/tool-versions.txt) |
| `EV-DENY` | `deny.toml`（静态配置文本，未执行） |

## 2. 风险登记表

| Finding ID | Workspace | Package | Version | Direct / Transitive | Risk Dimension | Evidence Reference | Assessment | Severity | Priority | Affected Path | Recommended Next Action | Verification Status |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `SEC-ROOT-01` | Root | 全部锁定 package（lock 级） | Root `Cargo.lock` 中 498 个 entry | 两者皆有；暴露路径未验证 | R-01, C-01 | `EV-ROOT`, `EV-ANALYSIS`, `EV-TOOLS` | `cargo audit` 不可用，未取得 advisory 数据；无法判定是否存在已知漏洞 | Unknown | PX | `Cargo.lock` 依赖图全部 package | Owner 另行授权受控 `cargo audit` 或等价证据来源后扫描 Root lock | NOT VERIFIED |
| `SEC-UI-01` | floom-ui | 全部锁定 package（lock 级） | floom-ui `Cargo.lock` 中 133 个 entry | 两者皆有；暴露路径未验证 | R-01, C-01 | `EV-UI`, `EV-ANALYSIS`, `EV-TOOLS` | `cargo audit` 不可用，未取得 advisory 数据；无法判定是否存在已知漏洞 | Unknown | PX | `crates/ecosystem/floom-ui/Cargo.lock` 依赖图 | Owner 另行授权受控扫描后检查 UI lock | NOT VERIFIED |
| `SEC-EDITOR-01` | floom-editor | 全部锁定 package（lock 级） | floom-editor `Cargo.lock` 中 378 个 entry | 两者皆有；暴露路径未验证 | R-01, C-01 | `EV-EDITOR`, `EV-ANALYSIS`, `EV-TOOLS` | `cargo audit` 不可用，未取得 advisory 数据；无法判定是否存在已知漏洞 | Unknown | PX | `crates/ecosystem/floom-editor/Cargo.lock` 依赖图 | Owner 另行授权受控扫描后检查 Editor lock | NOT VERIFIED |
| `SEC-PLUGINS-01` | floom-plugins | 全部锁定 package（lock 级） | floom-plugins `Cargo.lock` 中 271 个 entry | 两者皆有；暴露路径未验证 | R-01, C-01 | `EV-PLUGINS`, `EV-ANALYSIS`, `EV-TOOLS` | `cargo audit` 不可用，未取得 advisory 数据；无法判定是否存在已知漏洞 | Unknown | PX | `crates/ecosystem/plugins/Cargo.lock` 依赖图 | Owner 另行授权受控扫描后检查 Plugins lock，并区分直接/传递路径 | NOT VERIFIED |
| `LIC-ROOT-01` | Root | 全部锁定 package（license 规则级） | Root metadata 497 packages | 两者皆有；路径未分类 | R-03, C-01 | `EV-ROOT`, `EV-ANALYSIS`, `EV-TOOLS`, `EV-DENY` | `cargo deny` 不可用；仅有 license 声明字段（0 missing）与 `deny.toml` 静态规则；兼容性、例外适用与义务未判定 | Unknown | PX | Root metadata/license 声明；`deny.toml`（仅 Root 图） | Owner 另行授权受控 `cargo deny`；对例外与法务判断单独记录 | NOT VERIFIED |
| `LIC-UI-01` | floom-ui | 全部锁定 package（license 规则级） | floom-ui metadata 133 packages | 两者皆有；路径未分类 | R-03, C-01 | `EV-UI`, `EV-ANALYSIS`, `EV-TOOLS`, `EV-DENY` | `cargo deny` 不可用；0 missing license 声明不等于合规；`deny.toml` 未声明覆盖该 satellite workspace | Unknown | PX | UI 各 `Cargo.toml` / `Cargo.lock` license 声明 | Owner 另行授权受控许可证检查，并确认适用规则范围 | NOT VERIFIED |
| `LIC-EDITOR-01` | floom-editor | 全部锁定 package（license 规则级） | floom-editor metadata 378 packages | 两者皆有；路径未分类 | R-03, C-01 | `EV-EDITOR`, `EV-ANALYSIS`, `EV-TOOLS`, `EV-DENY` | `cargo deny` 不可用；0 missing license 声明不等于合规；未判定 `r-efi` 等复合表达式的实际义务 | Unknown | PX | Editor 各 manifest/lock license 声明 | Owner 另行授权受控许可证检查与法务复核 | NOT VERIFIED |
| `LIC-PLUGINS-01` | floom-plugins | 全部锁定 package（license 规则级） | floom-plugins metadata 271 packages | 两者皆有；路径未分类 | R-03, C-01 | `EV-PLUGINS`, `EV-ANALYSIS`, `EV-TOOLS`, `EV-DENY` | `cargo deny` 不可用；0 missing license 声明不等于合规；22 插件依赖的许可证兼容性未验证 | Unknown | PX | Plugins 各 manifest/lock license 声明 | Owner 另行授权受控许可证检查，按包/依赖路径记录结果 | NOT VERIFIED |
| `SRC-ROOT-01` | Root | 21 个 external path package（12 vendor + 8 UI + editor） | 依赖当前 manifest 版本（path） | 两者皆有；直接/间接混合 | R-04, R-05, C-01 | `EV-ROOT`, `EV-ANALYSIS` | Path 条目无 registry checksum；未验证 vendor/path 内容完整性或上游追溯性 | Unknown | PX | `Cargo.lock` path/workspace 条目；`crates/vendor/floem-winit*` 与本地 workspace path | 后续在授权范围内做 vendor/path 完整性核查（VND-01 / 后续证据任务） | NOT VERIFIED |
| `SRC-UI-01` | floom-ui | 20 个 external path package | 依赖当前 manifest 版本（path） | 两者皆有；直接/间接混合 | R-04, R-05, C-01 | `EV-UI`, `EV-ANALYSIS` | Path 条目无 registry checksum；未验证 UI 所引用本地 crate 与源目录一致性 | Unknown | PX | UI `Cargo.lock` path/workspace 条目 | 后续授权检查 path 内容一致性与构建入口 | NOT VERIFIED |
| `SRC-EDITOR-01` | floom-editor | 37 个 external path package（含 12 vendor） | 依赖当前 manifest 版本（path） | 两者皆有；直接/间接混合 | R-04, R-05, C-01 | `EV-EDITOR`, `EV-ANALYSIS` | Path/vendor 条目无 registry checksum；未验证内容与上游来源 | Unknown | PX | Editor `Cargo.lock` path/workspace 条目 | 后续在 VND-01 / 授权范围内核查 vendor/path 来源与完整性 | NOT VERIFIED |
| `SRC-PLUGINS-01` | floom-plugins | 12 个 git + 7 个 external path package | git：`dpi 0.1.2`、`floem-winit* 25.10.0`；path 为本地 crate | 两者皆有；直接/间接混合 | R-04, R-05, C-01 | `EV-PLUGINS`, `EV-ANALYSIS` | 12 个 git lock entry 无 checksum，虽有 URL/rev `133268de...`；未验证上游真实性、补丁或 path 内容 | Unknown | PX | Plugins `Cargo.lock` git/path 条目；lapce/winit fork；本地 platform crates | 后续授权核查 git revision/上游内容与 path 一致性，记录来源时点 | NOT VERIFIED |
| `BLD-ROOT-01` | Root | 77 个 external build-script + 32 个 external proc-macro package | 随锁文件解析版本 | 间接依赖为主；未逐包区分 | R-06, R-07, C-01 | `EV-ROOT`, `EV-ANALYSIS` | 仅确认构建期 surface 存在；未审查 build.rs/proc-macro，未执行构建或平台验证 | Unknown | PX | external package 的 `build.rs`、proc-macro crate、target 依赖 | 后续授权做静态构建期审查与受控构建证据采集 | NOT VERIFIED |
| `BLD-UI-01` | floom-ui | 20 个 external build-script + 5 个 external proc-macro package | 随锁文件解析版本 | 间接依赖为主；未逐包区分 | R-06, R-07, C-01 | `EV-UI`, `EV-ANALYSIS` | 仅确认构建期 surface；另有无使用 patch 警告；未执行构建脚本或平台验证 | Unknown | PX | UI external build/proc-macro package；UI Cargo patch 配置 | 后续授权审查 patch 警告与构建期依赖 | NOT VERIFIED |
| `BLD-EDITOR-01` | floom-editor | 58 个 external build-script + 23 个 external proc-macro package | 随锁文件解析版本 | 间接依赖为主；未逐包区分 | R-06, R-07, C-01 | `EV-EDITOR`, `EV-ANALYSIS` | 仅确认构建期 surface；未审查构建脚本/proc-macro，未执行平台构建 | Unknown | PX | Editor external build/proc-macro package；vendor path 构建输入 | 后续授权做静态构建期审查与平台证据采集 | NOT VERIFIED |
| `BLD-PLUGINS-01` | floom-plugins | 22 个 workspace 插件 build-script + 40 external build-script + 18 external proc-macro | 插件 workspace 0.2.0；外部随锁文件版本 | 直接插件 build 22；外部间接为主 | R-06, R-07, C-01 | `EV-PLUGINS`, `EV-ANALYSIS` | 22 个插件 build-script 与 22 个 build dependency 已确认；未审查脚本内容，未执行 22 个原生构建/SDK 验证 | Unknown | PX | `crates/ecosystem/plugins/*/build.rs`、插件 `Cargo.toml` build 依赖、平台 native/SDK | 后续分插件静态审查；仅在单独授权下做受控原生构建验证 | NOT VERIFIED |
| `DUP-ROOT-01` | Root | 35 个重复 package name（如 `bitflags`、`hashbrown`、`syn`、`windows*` 等） | 多版本并存（见 `EV-ANALYSIS`） | 两者皆有；依赖路径未逐项评估 | R-08, C-01 | `EV-ROOT`, `EV-ANALYSIS` | 观察到多版本并存；重复本身不是漏洞/缺陷，需结合 feature/target 与传递路径评估 | Unknown | PX | Root `Cargo.lock` 中同名多版本 package 及其依赖路径 | 交由后续 DEP-03 / 授权任务做上下文与重复版本治理审查 | Observed（风险评估未完成） |
| `DUP-UI-01` | floom-ui | 5 个重复 package name（`font-types`、`miniz_oxide`、`read-fonts`、`skrifa`、`syn`） | 多版本并存（见 `EV-ANALYSIS`） | 间接依赖为主；未逐项评估 | R-08, C-01 | `EV-UI`, `EV-ANALYSIS` | 观察到 5 个重复名；未判断是否可合并或其风险 | Unknown | PX | UI lock 中同名多版本 package | 后续授权评估版本差异与兼容性，不自行去重 | Observed（风险评估未完成） |
| `DUP-EDITOR-01` | floom-editor | 26 个重复 package name（如 `font-types`、`read-fonts`、`skrifa`、`syn`、`windows*`） | 多版本并存（见 `EV-ANALYSIS`） | 两者皆有；依赖路径未逐项评估 | R-08, C-01 | `EV-EDITOR`, `EV-ANALYSIS` | 观察到 26 个重复名；未判断是否可合并或其风险 | Unknown | PX | Editor lock 中同名多版本 package | 后续授权评估版本差异与传递路径 | Observed（风险评估未完成） |
| `DUP-PLUGINS-01` | floom-plugins | 8 个重复 package name（`getrandom`、`jni-sys`、`r-efi`、`redox_syscall`、`syn`、`thiserror`、`thiserror-impl`、`windows-sys`） | 多版本并存（见 `EV-ANALYSIS`） | 两者皆有；依赖路径未逐项评估 | R-08, C-01 | `EV-PLUGINS`, `EV-ANALYSIS` | 观察到 8 个重复名；未判断是否可合并或其风险 | Unknown | PX | Plugins lock 中同名多版本 package | 后续授权评估版本差异、插件 target 与依赖路径 | Observed（风险评估未完成） |


## 3. 计数汇总

### 3.1 按 Severity

| Critical | High | Medium | Low | Unknown | 合计 |
|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 0 | 0 | 20 | 20 |

### 3.2 按 Priority

| P0 | P1 | P2 | P3 | PX | 合计 |
|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 0 | 0 | 20 | 20 |

### 3.3 按维度/类别

| 类别 | 维度 | 数量 | 全部等级 |
|---|---|---:|---|
| Security advisory 覆盖缺口 | R-01, C-01 | 4 | Unknown / PX |
| License 合规覆盖缺口 | R-03, C-01 | 4 | Unknown / PX |
| 来源与完整性 | R-04, R-05, C-01 | 4 | Unknown / PX |
| 构建期/原生构建 | R-06, R-07, C-01 | 4 | Unknown / PX |
| 重复/传递包观察 | R-08, C-01 | 4 | Unknown / PX |

## 4. 关键路径 Unknown 与临时控制

四个受控 workspace 的锁文件/默认构建图属于 D-02 所称的受控构建链范围，而 advisory、license、来源与构建期均存在 Unknown。按 D-02 §5.2，这要求在 Owner 决策前记录并考虑临时控制；本轮只读证据采集**没有登记或接受任何风险控制**，也没有修改锁文件或配置。

建议 Owner/后续治理记录在决定下一步前明确：

- 是否将 `SEC-*` / `LIC-*` 的覆盖缺口登记为关键路径 Unknown 临时控制；
- 控制范围、限制/补偿动作、责任人与到期/复核条件由 Owner 明确记录；
- 在补证前，不将当前未扫描状态表述为“安全通过”或“低风险”。

## 5. 验收边界

- 所有记录均为 **Evidence / Assessment 初始登记**，不是修复提案或风险接受；
- `Observed` 不代表已评估风险等级或已关闭；
- 未经 Owner 授权，不执行任何依赖变更、工具执行、风险接受、修复或关闭；
- GAP-21 保持 **OPEN**，D-03 状态为 **COMPLETED / PARTIALLY VERIFIED**。

