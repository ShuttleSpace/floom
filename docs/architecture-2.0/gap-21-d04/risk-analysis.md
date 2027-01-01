# D-04 Risk Analysis

> 文档状态：**COMPLETED / PENDING OWNER REVIEW**

本文件仅基于 D-03 `docs/architecture-2.0/gap-21-d03/` 的记录，对跨 Finding 观察事项进行事实、假设和缺口分离分析。所有观察均不是新增 Finding，也不改变 D-03 的 20 条登记及其 Unknown / PX 状态。

## 1. Root lock 与 metadata 多一个 package entry

- **Confirmed Fact**：D-03 `workspace-inventory.md` 记录 Root metadata 为 497 packages、`Cargo.lock` 为 498 package entries，差异为 lock 中存在 `floom-winit-ohos 0.4.11`，当前 metadata 解析结果中不存在；未修改 lock，未推断为缺陷。
- **Risk Hypothesis**：lock entry 与当前 metadata graph 不完全对应，可能造成构建解析差异、遗留项或来源追溯歧义；也可能只是工具/target 解析上下文差异，尚不能定性。
- **Evidence Gap**：缺少产生该差异的根因证据（该 package 是否被 target/feature/可选依赖排除，或 lock 是否包含过期条目）；D-03 未提供针对该条目的独立依赖路径解释。
- **Assessment**：可确认“存在 1 个 entry 差异”，不能确认其安全、许可证或完整性影响；不构成已确认漏洞，也不应仅凭差异重算 20 条 Finding 的等级。
- **Recommended Next Action**：在 Owner 另行授权的只读核查中，解析该条目与 metadata/lock 的关系并记录原因；不得在本阶段修改或刷新 lock。
- **相关 Finding / Evidence**：`SEC-ROOT-01`、`LIC-ROOT-01`、`SRC-ROOT-01`；`EV-ROOT`、`EV-ANALYSIS`；D-03 `workspace-inventory.md` 第 2–3 节。

## 2. floom-plugins 的 12 个 Git package、revision 与 checksum 缺失

- **Confirmed Fact**：Plugins metadata/lock 有 12 个 git package（`dpi` 0.1.2 与 11 个 `floem-winit*` 25.10.0），均指向 `git+https://github.com/lapce/winit?rev=133268de675a4fda70816d78a7a1435eb972fea1#133268de675a4fda70816d78a7a1435eb972fea1`；D-03 记录 12 个 git lock entry 均无 checksum。
- **Risk Hypothesis**：虽然 URL 与 revision 固定，但若上游内容、revision 真实性或本地获取结果未被验证，可能存在来源完整性或可复现性风险；缺少 checksum 字段本身不等于已篡改。
- **Evidence Gap**：没有核查上游仓库真实性、revision 内容、补丁差异、获取缓存内容或构建时的实际使用路径；也没有将 git 来源与 vendor/patch 关系核对。
- **Assessment**：可确认来源类型、固定 revision 和 checksum 字段缺失；不能据此认定为供应链攻击、漏洞或来源失效。`SRC-PLUGINS-01` 保持 Unknown / PX。
- **Recommended Next Action**：由 Owner 授权后在只读范围内核对 revision、上游内容与缓存/本地路径的一致性，并与 VND-01 的 vendor 治理边界协调；不得修改 patch、lock 或依赖。
- **相关 Finding / Evidence**：`SRC-PLUGINS-01`，关联 `SEC-PLUGINS-01`、`LIC-PLUGINS-01`、`BLD-PLUGINS-01`；`EV-PLUGINS`、`EV-ANALYSIS`；D-03 `dependency-sources.md`。

## 3. 四个 Workspace 的 external path dependencies

- **Confirmed Fact**：D-03 统计 external path package 为 Root 21、UI 20、Editor 37、Plugins 7；其中 Root 含 12 个 vendor、8 个 UI、1 个 editor，Editor 含 12 个 vendor，Plugins 的 7 个为本地 platform crates。Path 条目在 lock 中按 path/workspace 记录，无 registry checksum。
- **Risk Hypothesis**：本地 path 内容可在 lock 不变时变化；若缺少内容一致性或修改基线核验，可能导致构建输入漂移、来源不可追溯或未被审查的本地修改。
- **Evidence Gap**：未验证 path 目录内容一致性、是否含未跟踪修改、与预期上游/版本的关系，也未逐个确认构建入口；UI 的 path 依赖与 3 个未使用 patch 的关系尚未解释。
- **Assessment**：可确认 path 依赖的存在和校验形式缺口；不能确认内容被修改或存在供应链风险。Path 类型本身不构成 High；相关 Finding 保持 Unknown / PX。
- **Recommended Next Action**：Owner 授权后执行 path/vendor 一致性证据采集，vendor 部分与 VND-01 分界；先做只读比对，不修改内容或 patch。
- **相关 Finding / Evidence**：`SRC-ROOT-01`、`SRC-UI-01`、`SRC-EDITOR-01`、`SRC-PLUGINS-01`；`EV-ROOT`、`EV-UI`、`EV-EDITOR`、`EV-PLUGINS`、`EV-ANALYSIS`。

## 4. 重复 package name（35 / 5 / 26 / 8）

- **Confirmed Fact**：D-03 metadata 统计重复名称数为 Root 35、UI 5、Editor 26、Plugins 8；示例见 `DUP-*` 记录。UI 包括 `font-types`、`miniz_oxide`、`read-fonts`、`skrifa`、`syn`；Root、Editor 含 `bitflags`、`hashbrown`、`syn`、`windows*` 等；Plugins 包括 `getrandom`、`jni-sys`、`r-efi`、`redox_syscall`、`syn`、`thiserror`、`thiserror-impl`、`windows-sys`。
- **Risk Hypothesis**：多版本可能带来 feature 组合分歧、构建体积/维护复杂度或传递依赖暴露面，但重复本身不是漏洞、缺陷或自动修复理由。
- **Evidence Gap**：缺少逐包直接/传递路径、feature 激活、target 过滤、版本差异原因和合并可行性分析；未评估多版本是否影响安全或许可证结论。
- **Assessment**：`DUP-*` 仅是观察证据；D-03 的 `Observed（风险评估未完成）` 与 `Unknown / PX` 保留。无法据此提出去重整改或认定风险已关闭。
- **Recommended Next Action**：Owner 授权后与 DEP-03 边界协调，进行依赖上下文分析；在任何去重前单独评估兼容性与变更影响，不自行升级/删除依赖。
- **相关 Finding / Evidence**：`DUP-ROOT-01`、`DUP-UI-01`、`DUP-EDITOR-01`、`DUP-PLUGINS-01`；`EV-ROOT`、`EV-UI`、`EV-EDITOR`、`EV-PLUGINS`、`EV-ANALYSIS`。

## 5. 22 个插件 workspace build-script

- **Confirmed Fact**：floom-plugins 的 22 个 workspace member 全部带 build-script，且每个插件有一个 build dependency；D-03 列出完整插件名单，确认未审查 `build.rs` 行为、未执行 22 个原生构建/SDK 验证。
- **Risk Hypothesis**：插件构建可能调用平台 SDK、工具链或外部命令，存在构建期环境依赖、失败模式或未审查动作；但尚未发现具体恶意或可利用行为。
- **Evidence Gap**：缺少逐个插件的 build.rs 静态审查、命令/SDK 探测逻辑、依赖映射、手动与自动构建结果，以及平台兼容性证据。
- **Assessment**：可确认插件构建期表面存在；不能将 22 个 build-script 的数量当作风险等级依据。`BLD-PLUGINS-01` 保持 Unknown / PX、NOT VERIFIED。
- **Recommended Next Action**：先做静态构建脚本审查和证据清单；仅在 Owner 单独授权下再进行受控原生构建/SDK 验证，不与 D-04 合并执行。
- **相关 Finding / Evidence**：`BLD-PLUGINS-01`，关联 `SRC-PLUGINS-01`、`SEC-PLUGINS-01`、`LIC-PLUGINS-01`；`EV-PLUGINS`、`EV-ANALYSIS`；D-03 `build-time-risks.md`。

## 6. 外部 build-script、proc-macro 与构建辅助依赖

- **Confirmed Fact**：D-03 统计 external build-script / external proc-macro 为 Root 77/32、UI 20/5、Editor 58/23、Plugins 40/18；metadata package 集合中出现 `cc`（Root、Editor、Plugins）、`pkg-config` 与 `autocfg`（四个 workspace），UI 未出现 `cc`。本轮未审查脚本或宏，也未执行构建。
- **Risk Hypothesis**：构建脚本或过程宏可能在构建期执行外部命令、探测工具链或依赖系统库；`cc`、`pkg-config`、`autocfg` 的出现在理论上与原生构建辅助相关，但不能证明被哪些脚本调用。
- **Evidence Gap**：缺少 build.rs/proc-macro 源码审查、脚本到 native 工具/系统库的调用链、目标平台与工具链验证，以及受控构建证据；没有网络/外部命令行为证据。
- **Assessment**：仅能确认构建期表面与辅助包名称；不能确认它们实际被调用或产生风险。`BLD-ROOT-01`、`BLD-UI-01`、`BLD-EDITOR-01`、`BLD-PLUGINS-01` 保持 Unknown / PX。
- **Recommended Next Action**：Owner 授权后按先静态、后受控构建的顺序补证；记录 build-script/proc-macro 依赖边、外部命令和平台需求，不做未授权的依赖替换或构建。
- **相关 Finding / Evidence**：四个 `BLD-*`；`EV-ROOT`、`EV-UI`、`EV-EDITOR`、`EV-PLUGINS`、`EV-ANALYSIS`；D-03 `build-time-risks.md`。

## 7. UI 的 3 个未使用 patch 警告

- **Confirmed Fact**：UI 的 metadata/tree stderr 均报告 3 个 patch 未在当前 crate graph 使用：`dpi` 0.1.2、`floem-winit` 25.10.0、`floem-winit-core` 25.10.0，路径均指向 `crates/vendor/floem-winit/...`；D-03 未修改 manifest/patch。
- **Risk Hypothesis**：patch 配置与当前依赖图可能不一致，存在“以为使用 vendor 代码但实际未使用”的配置漂移风险，或只是版本/feature 不匹配；尚未确认是缺陷。
- **Evidence Gap**：缺少 patch 未使用原因、UI 实际依赖来源与版本、patch 是否在其他 workspace 生效、以及是否存在预期行为差异的证据；未执行 patch parity 验证。
- **Assessment**：可确认 3 条 warning 是事实；不能据此认定依赖受损或安全风险。与 `BLD-UI-01` / `SRC-UI-01` 相关，但属于独立配置一致性观察。
- **Recommended Next Action**：Owner 授权后做只读 patch parity 与依赖图解释，记录每条 warning 的原因和影响；不得自行删除或修改 patch。
- **相关 Finding / Evidence**：`BLD-UI-01`、`SRC-UI-01`；`EV-UI`、`EV-ANALYSIS`；D-03 `dependency-sources.md`、`workspace-inventory.md`。

## 8. License 表达式与非标准 SPDX 写法

- **Confirmed Fact**：四个 workspace metadata 的 package 均无缺失 `license`/`license_file` 字段（0 missing）；统计中包含 `MIT/Apache-2.0`、`Apache-2.0/MIT`、`Unlicense/MIT` 等非标准写法；`r-efi` 在 Root、Editor、Plugins 某些版本声明 `MIT OR Apache-2.0 OR LGPL-2.1-or-later`。D-03 明确仅凭字段不能断言 LGPL 义务，且未执行分类工具。
- **Risk Hypothesis**：非标准表达式可能被许可证分类器误解析或难以自动判定；复合 alternatives 的实际义务取决于选择与分发方式，可能带来合规评估不确定性；尚未确认任何违规。
- **Evidence Gap**：缺少 `cargo deny`/批准的等价许可证检查、解析器结果、许可证规则对 satellite workspace 的覆盖、逐包/逐路径义务与法务判断；`deny.toml` 静态文本不覆盖三个 satellite workspace。
- **Assessment**：可确认声明字段完整性及表达式存在；不能得出许可证兼容或不合规结论。四个 `LIC-*` 保持 Unknown / PX、NOT VERIFIED；该观察不触发依赖删除或例外接受。
- **Recommended Next Action**：Owner 授权后分别对四个 workspace 运行受控许可证检查（或批准等价证据来源），由工具结果与法务/合规复核共同判定；本阶段不修改 `deny.toml`、不增加例外。
- **相关 Finding / Evidence**：`LIC-ROOT-01`、`LIC-UI-01`、`LIC-EDITOR-01`、`LIC-PLUGINS-01`；`EV-ROOT`、`EV-UI`、`EV-EDITOR`、`EV-PLUGINS`、`EV-ANALYSIS`、`EV-DENY`；D-03 `license-compliance.md`。

## 9. 其他记录约束（不新增 Finding）

D-03 还记录了以下环境/工具警告：四个 workspace 的 Cargo metadata/tree 提示 `~/.cargo/config` 与 `~/.cargo/config.toml` 同时存在并选择前者；metadata 未显式指定 `--format-version`；Plugins 默认 host `--duplicates` 输出过 `nothing to print`，随后以 `--target all --duplicates` 成功。这些属于可复现性/解析环境记录，现有证据不足以归为供应链风险；建议在后续授权证据任务中保持原始输出完整，并由 Owner 决定是否需要进一步处理。
