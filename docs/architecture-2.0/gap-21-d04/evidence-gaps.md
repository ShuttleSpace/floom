# D-04 Evidence Gaps

> 文档状态：**COMPLETED / PENDING OWNER REVIEW**

## 1. 结论摘要

- Security：四个 workspace 的 advisory 检查均 **NOT VERIFIED**；`cargo audit` 不可用，未取得任何 advisory 数据。
- License：四个 workspace 的许可证合规检查均 **NOT VERIFIED**；`cargo deny` 不可用，`deny.toml` 静态规则只覆盖 Root 图且未被执行。
- Source / Build：已有 metadata/tree 证据，但来源完整性、构建期行为和平台构建均未验证。
- DUP：已有重复名称观察，但缺少依赖路径、feature/target 上下文和影响评估。
- 所有缺口保持 Unknown / PX；补证本身不等于修复授权，也不代表执行后会自动关闭 Finding。

## 2. 按 Finding 的补证清单

| Gap ID / Finding | 已确认证据 | 缺失证据 | 补证方式（需 Owner 授权） | 完成标准 |
|---|---|---|---|---|
| `EG-SEC-ROOT` / `SEC-ROOT-01` | Root 497 metadata / 498 lock entries；`cargo audit` 不可用 | Root 全依赖图的 advisory 匹配、直接/传递暴露路径、受影响版本/修复版本/yanked 状态 | 授权受控 `cargo audit` 或批准的等价工具，保存版本、数据库时间、原始输出和错误 | 有完整原始输出与工具/数据库元数据；确认扫描覆盖 Root lock；对发现项有可追溯记录 |
| `EG-SEC-UI` / `SEC-UI-01` | UI 133 packages；无 advisory 数据 | UI lock 的 advisory 匹配和依赖路径 | 同上，针对 UI lock 独立执行 | 覆盖 UI 全锁图，原始证据可追溯，失败/警告不省略 |
| `EG-SEC-EDITOR` / `SEC-EDITOR-01` | Editor 378 packages；无 advisory 数据 | Editor lock 的 advisory 匹配和依赖路径 | 同上，针对 Editor lock 独立执行 | 覆盖 Editor 全锁图，原始证据可追溯 |
| `EG-SEC-PLUGINS` / `SEC-PLUGINS-01` | Plugins 271 packages（含 12 git）；无 advisory 数据 | Plugins 全图 advisory 匹配，按 registry/git/path 和直接/传递路径区分 | 同上，针对 Plugins lock 独立执行；保留来源分类 | 覆盖 Plugins 全锁图；对 git/path 来源的处理限制明确记录 |
| `EG-LIC-ROOT` / `LIC-ROOT-01` | Root 497 packages 均有 license 字段；`cargo deny` 不可用；`deny.toml` 仅 Root 图 | 许可证兼容性、义务、例外、非标准表达式解析结果 | 授权受控 `cargo deny` 或等价证据来源；记录规则版本与例外；必要时法务复核 | 有规则应用结果、原始输出与人工/法务判断边界；非标准表达式有明确处理结论 |
| `EG-LIC-UI` / `LIC-UI-01` | UI 133 packages 无 missing 字段；规则未声明覆盖 UI | UI 适用规则、许可证分类、兼容性与例外 | 授权针对 UI 的许可证检查并确认规则适用范围 | 明确 UI 使用的规则集及结果；不将 Root 规则结果外推至 UI |
| `EG-LIC-EDITOR` / `LIC-EDITOR-01` | Editor 378 packages；存在复合表达式如 `r-efi` | Editor 许可证分类、义务判定（含复合 alternatives）与非标准表达式结果 | 授权许可证检查 + 法务/合规复核；输出逐包/逐路径结果 | 每条可疑表达式有解析与义务结论；未擅自接受例外 |
| `EG-LIC-PLUGINS` / `LIC-PLUGINS-01` | Plugins 271 packages；存在非标准表达式及 `r-efi` 多版本 | Plugins 许可证分类、插件/git/path 依赖的规则覆盖与义务 | 授权许可证检查；按包与依赖来源记录；与 VND-01 协调 vendor 许可证边界 | 逐包/逐来源结果有证据；许可证合规状态明确但不由 D-04 预判 |
| `EG-SRC-ROOT` / `SRC-ROOT-01` | Root 21 个 external path 依赖无 registry checksum | path/vendor 内容与来源基线的一致性、是否有本地修改、内容哈希/来源时点 | 授权只读 path/vendor 完整性核查；与 VND-01 分界，保留原始记录 | 每个 path 类别有可核验的来源与一致性结论；不修改内容 |
| `EG-SRC-UI` / `SRC-UI-01` | UI 20 个 external path 依赖；另有 3 个未使用 patch 警告 | UI path 内容一致性、实际依赖来源、patch 未使用原因 | 授权只读来源与 patch parity 核查；记录 warning 原因 | UI path/patch 关系有证据解释；不修改 manifest/patch |
| `EG-SRC-EDITOR` / `SRC-EDITOR-01` | Editor 37 个 external path（含 12 vendor）无校验和 | vendor/path 内容完整性、上游/本地来源对应关系 | 授权只读完整性核查；vendor 与 VND-01 协调 | 覆盖 vendor 与 root/UI path 分组；结论可追溯至具体路径 |
| `EG-SRC-PLUGINS` / `SRC-PLUGINS-01` | Plugins 12 git + 7 external path；git 条目无 checksum；有 URL/revision | git revision 内容、上游真实性/补丁差异、path 一致性、本地/缓存来源 | 授权只读 git/path 来源核验；网络/缓存访问边界需 Owner 明确；与 VND-01 协调 | 12 个 git 包和 7 个 path 包均有逐项核验或明确限制记录 |
| `EG-BLD-ROOT` / `BLD-ROOT-01` | 77 external build-script、32 proc-macro；出现 `cc` 等名称 | build.rs/proc-macro 行为、调用链、外部工具/平台需求、受控构建证据 | 先授权静态源码/依赖审查；如需要构建，再单独授权具体目标和命令 | 构建期表面逐项归类；每条未审查项有明确状态；不夸大静态名称证据 |
| `EG-BLD-UI` / `BLD-UI-01` | 20 external build-script、5 proc-macro；3 个 patch 警告 | UI 外部构建脚本/过程宏行为、patch 未使用原因、平台构建需求 | 先静态审查；patch 与 build 证据分开记录；必要时单独授权构建 | UI 构建期行为有源码级证据或明确未验证范围；patch 警告有解释 |
| `EG-BLD-EDITOR` / `BLD-EDITOR-01` | 58 external build-script、23 proc-macro；`cc` 等名称 | Editor build-script/proc-macro 行为与平台/工具链依赖 | 静态审查优先；受控构建需单列授权 | 依赖边和外部行为有可追溯记录；未执行的目标明确列出 |
| `EG-BLD-PLUGINS` / `BLD-PLUGINS-01` | 22 插件 build-script、22 build deps、40 external build-script、18 proc-macro | 22 个插件 build.rs 内容、平台 SDK/工具链、原生构建结果与失败模式 | 先分插件静态审查；原生构建/SDK 验证必须另行授权 | 22 个插件均有静态审查记录；如获授权，逐插件构建结果和限制完整保存 |
| `EG-DUP-ROOT` / `DUP-ROOT-01` | 35 个重复 package name | 逐包依赖路径、版本差异原因、feature/target 上下文、合并可行性 | 授权与 DEP-03 协调的上下文分析；不执行去重 | 每个重复具有路径/版本说明；明确是否与风险或维护问题相关 |
| `EG-DUP-UI` / `DUP-UI-01` | 5 个重复 package name | 5 个同名包的路径、feature/target 影响与合并可能 | 授权上下文分析；与 UI font/text 相关依赖分开评估 | 5 个重复均有解释；不以数量推断漏洞 |
| `EG-DUP-EDITOR` / `DUP-EDITOR-01` | 26 个重复 package name | Editor 重复依赖路径、版本差异、target/feature 上下文 | 授权上下文分析；与 DEP-03 协调 | 重复名有可追溯路径与风险相关性结论 |
| `EG-DUP-PLUGINS` / `DUP-PLUGINS-01` | 8 个重复 package name | Plugins target/feature 与依赖路径，`r-efi` 等包的上下文 | 授权上下文分析；与许可证证据分开处理 | 8 个重复均有解释；不把重复与 LGPL 义务直接绑定 |

## 3. 跨 Finding 证据缺口

| Gap ID | 相关 Finding / EV | 缺失证据 | 补证方式（需授权） | 完成标准 |
|---|---|---|---|---|
| `EG-OBS-01` Root lock/metadata 差异 | 关联 Root `SEC/LIC/SRC`；`EV-ROOT`、`EV-ANALYSIS` | `floom-winit-ohos 0.4.11` 仅存在于 lock 的原因与关系 | 授权只读 comparison/解释，不修改 lock | 差异根因有原始证据，明确是否影响解析与覆盖范围 |
| `EG-OBS-02` Git 来源完整性 | `SRC-PLUGINS-01`；`EV-PLUGINS`、`EV-ANALYSIS` | 12 个 git package 的上游内容、revision 真实性、缓存一致性 | 授权受控来源核验；明确网络、缓存与时间记录 | 12 个包逐项记录核验结果或限制；不改写依赖 |
| `EG-OBS-03` Path/vendor 一致性 | `SRC-*`；`EV-*` | 内容基线、哈希/改动痕迹、path 构建输入映射 | 只读完整性核查；vendor 与 VND-01 分界 | 各组路径有可审计的来源/一致性记录 |
| `EG-OBS-04` 重复版本上下文 | `DUP-*`；`EV-*`、`EV-ANALYSIS` | 传递路径、feature/target、版本差异原因 | 授权上下文分析；与 DEP-03 边界协调 | 重复项有解释和后续建议，不自动整改 |
| `EG-OBS-05` 22 个插件构建脚本 | `BLD-PLUGINS-01`；`EV-PLUGINS`、`EV-ANALYSIS` | 22 个 build.rs 内容、SDK/工具调用、原生构建结果 | 先静态审查；构建需单独授权 | 22 个插件均有静态记录；未执行项明示 |
| `EG-OBS-06` 外部 build-script/proc-macro 与辅助包 | `BLD-*`；`EV-*`、`EV-ANALYSIS` | 脚本/宏源码、`cc`/`pkg-config`/`autocfg` 调用链、平台依赖 | 先静态依赖/源码审查；受控构建另批 | 调用链/工具链需求有证据或明确 Unknown |
| `EG-OBS-07` UI 3 个未使用 patch | `BLD-UI-01`、`SRC-UI-01`；`EV-UI` | patch 版本/feature 不匹配原因、是否在其他 workspace 使用 | 只读 patch parity 分析；不修改 patch | 3 个警告均解释清楚，记录对 UI 依赖图的影响 |
| `EG-OBS-08` License 表达式解析 | `LIC-*`；`EV-*`、`EV-DENY` | 非标准 SPDX 解析、复合 alternatives 义务、卫星规则覆盖 | 受控工具 + 法务/合规复核；规则变更需单独决定 | 有工具输出及人工复核结论；无未记录例外 |

## 4. Security / License 专项缺口与所需证据

### 4.1 Security（保持 NOT VERIFIED）

目前没有任何 advisory ID、受影响 package、修复版本、yanked 状态或路径信息；这些空项均是“未取得证据”，不是“无漏洞”。

完成证据至少需要：

1. Owner 授权使用受控 `cargo audit` 或批准的等价 advisory 数据来源，并说明工具安装/网络/数据库更新边界。
2. 对四个 workspace 分别扫描对应 lockfile，保留命令、工具版本、数据库版本/时间、原始输出、退出码和警告。
3. 对每个 advisory 记录 package/version、直接或传递路径、影响的目标/feature、修复/缓解可用状态与上游引用；无法解析的路径按 Unknown 记录。
4. 明确未覆盖的目标、无法访问的 registry/git 来源和工具错误，不得把部分结果写成全量通过。

### 4.2 License（保持 NOT VERIFIED）

目前只确认“0 个 package 缺少 license 字段”；这不等于许可证兼容、义务已满足或例外有效。`deny.toml` 是静态配置文本，注释限定 Root 图，不覆盖 `crates/vendor/*` 与 `crates/ecosystem/*` 独立 workspace，且本轮未执行。

完成证据至少需要：

1. Owner 授权受控 `cargo deny` 或批准的等价许可证检查，明确安装/更新与规则配置边界。
2. 对 Root、UI、Editor、Plugins 分别记录适用规则、配置来源、原始输出与退出状态；卫星 workspace 不得复用 Root 的“通过”假设。
3. 处理非标准表达式（如 `MIT/Apache-2.0`、`Apache-2.0/MIT` 等）和复合表达式（如 `r-efi` 的 alternatives），由工具结果与法务/合规复核共同判断，不自行断言 LGPL 义务触发。
4. 任何例外、allow/deny 或义务接受都需单独 Owner 决定并记录，不在证据阶段静默添加。

## 5. 工具/环境警告缺口

D-03 已记录 `~/.cargo/config` 与 `~/.cargo/config.toml` 同时存在、metadata 未指定 `--format-version`、Plugins 默认 host duplicates 输出提示后改用 `--target all`。这些不是供应链 Finding，但会影响后续证据采集的可复现性；后续任务应保留完整 stderr/exit code，并由 Owner 决定是否清理或规范化环境。
