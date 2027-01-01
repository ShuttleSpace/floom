# D-04 Finding Assessment

> 文档状态：**COMPLETED / PENDING OWNER REVIEW**

## 1. 复核方法与判定口径

- 复核对象：D-03 `risk-register.md` 的 20 条 Finding。
- 输入范围：仅 D-03 治理文档与 `raw/` 原始证据；未获取新的扫描结果或外部数据。
- 证据存在性：20 条 Finding 引用的 D-03 文档和 `EV-*` 原始文件均存在，具体索引见 [evidence-index.md](evidence-index.md)。
- 事实分离口径：
  - **Confirmed Fact**：D-03 原始 metadata/tree/lock 统计、工具不可用记录或配置静态文本可直接确认。
  - **Risk Hypothesis**：由事实提出、但尚未被验证的风险可能性。
  - **Unknown**：现有证据不能判定的部分。
- 等级复核口径：依据 D-03 引用的已批准 D-02 风险分类规则，只检查“证据不足时是否为 Unknown / PX”及是否存在无依据降级；D-04 不重算为新的等级。
- 结论：20 条 Finding 均保持 D-03 的 `Unknown / PX`；没有已确认漏洞、许可证违规、来源篡改或构建期恶意行为。

## 2. 20 条 Finding 逐项评估

| Finding ID | Evidence 引用与支持情况 | Fact / Hypothesis / Unknown | 等级与优先级复核 | 重复/关联、影响范围 | 证据充分性结论 |
|---|---|---|---|---|---|
| `SEC-ROOT-01` | `EV-ROOT`（metadata/tree）、`EV-ANALYSIS`、`EV-TOOLS` 存在；支持 Root 依赖图解析成功且无 advisory 数据 | Fact：Root 有 497 metadata packages / 498 lock entries，`cargo audit` 不可用。Hypothesis：锁图内可能存在未发现 advisory。Unknown：受影响包、直接/传递路径、修复版本与 yanked 状态 | `cargo audit` 未执行，Unknown / PX 符合 D-02；不得降为 Low | 与 `LIC-ROOT-01`、`SRC-ROOT-01`、`BLD-ROOT-01` 共享 Root lock 但维度不同；影响 Root 全依赖图 | 证据足以确认“检查缺口”，不足以判定漏洞；Security 保持 NOT VERIFIED |
| `SEC-UI-01` | `EV-UI`、`EV-ANALYSIS`、`EV-TOOLS` 存在；支持 UI 图解析成功且工具不可用 | Fact：133 metadata/lock packages，无 advisory 数据。Hypothesis：UI lock 可能有未发现 advisory。Unknown：受影响包与路径 | 未扫描，Unknown / PX 合理，不得降级 | 与 UI License/Source/Build Finding 关联；影响 floom-ui 全依赖图，不因未使用 patch 而排除 | 证据仅证明缺口；不足以判定漏洞，保持 NOT VERIFIED |
| `SEC-EDITOR-01` | `EV-EDITOR`、`EV-ANALYSIS`、`EV-TOOLS` 存在；支持 Editor 图解析成功且工具不可用 | Fact：378 metadata/lock packages，无 advisory 数据。Hypothesis：Editor 依赖图可能有未发现 advisory。Unknown：直接/传递路径与影响范围 | 未扫描，Unknown / PX 合理，不得降级 | 与 Editor License/Source/Build Finding 关联；影响 floom-editor 全依赖图 | 证据仅证明缺口；不足以判定漏洞，保持 NOT VERIFIED |
| `SEC-PLUGINS-01` | `EV-PLUGINS`、`EV-ANALYSIS`、`EV-TOOLS` 存在；支持 Plugins 图解析成功且工具不可用 | Fact：271 metadata/lock packages（含 12 git），无 advisory 数据。Hypothesis：registry/git/path 依赖均可能有未发现 advisory。Unknown：按来源和直接/传递路径的受影响范围 | 未扫描，Unknown / PX 合理，不得降级 | 与 Plugins 的 git/path 来源、22 个 build-script 相关联；影响 floom-plugins 全图 | 证据仅证明缺口；不足以判定漏洞，保持 NOT VERIFIED |
| `LIC-ROOT-01` | `EV-ROOT`、`EV-ANALYSIS`、`EV-TOOLS`、`EV-DENY`；metadata 支持 0 missing license；D-03 记录 `deny.toml` 仅覆盖 Root 图且未执行 | Fact：497 packages 均有 license 字段；存在非标准写法；`cargo deny` 不可用。Hypothesis：规则外或非标准表达式可能影响兼容性判断。Unknown：许可证兼容性、义务和例外 | 未执行工具，Unknown / PX 合理；“0 missing”不是合规结论 | 与 Root Security/Source/Build 关联；`deny.toml` 仅 Root 图，不影响其他 satellite 的独立缺口 | 足以确认声明字段完整性，远不足以判定合规；保持 NOT VERIFIED |
| `LIC-UI-01` | `EV-UI`、`EV-ANALYSIS`、`EV-TOOLS`、`EV-DENY`；支持 133 packages 无 missing 字段且工具不可用 | Fact：license 字段均存在；D-03 记录 `deny.toml` 未声明覆盖 UI。Hypothesis：卫星 workspace 的表达式与义务未按规则核对。Unknown：兼容性、规则适用性和例外 | 未执行工具且规则范围未覆盖，Unknown / PX 合理 | 与 UI 其他 findings 关联；需要独立规则/工具范围，不能借用 Root 结论 | 不足以判定许可证合规；保持 NOT VERIFIED |
| `LIC-EDITOR-01` | `EV-EDITOR`、`EV-ANALYSIS`、`EV-TOOLS`、`EV-DENY`；支持 378 packages 无 missing 字段，工具不可用 | Fact：字段完整；`r-efi` 等出现复合表达式。Hypothesis：复合表达式的实际义务或非标准写法可能被分类器误读。Unknown：法务义务、兼容性与例外 | 缺少工具与法务判断，Unknown / PX 合理 | 与 Editor 其他 findings 关联；`r-efi` 亦出现在 Root/Plugins 的重复观察中，但不据此断言 LGPL 义务触发 | 不足以判定合规；保持 NOT VERIFIED |
| `LIC-PLUGINS-01` | `EV-PLUGINS`、`EV-ANALYSIS`、`EV-TOOLS`、`EV-DENY`；支持 271 packages 无 missing 字段且工具不可用 | Fact：license 字段完整；含非标准表达式与 `r-efi` 多版本记录。Hypothesis：插件及 git/path 依赖的许可兼容性未判定。Unknown：逐包/逐路径义务和例外 | 未执行工具，Unknown / PX 合理 | 与 Plugins 的 12 git、22 build-script 关联；需要规则与目标覆盖 | 不足以判定合规；保持 NOT VERIFIED |
| `SRC-ROOT-01` | `EV-ROOT`、`EV-ANALYSIS`；支持 21 个 external path package、lock path 条目无 registry checksum | Fact：12 vendor + 8 UI + 1 editor path 依赖存在；未做内容一致性验证。Hypothesis：path/vendor 内容漂移或本地修改可能影响可追溯性。Unknown：内容与上游/预期基线的一致性 | 来源完整性未验证，Unknown / PX 符合 D-02；path 类型本身不判 High | 与 `SEC/LIC/BLD-ROOT-01` 共享依赖图；涉及 `crates/vendor/floem-winit*` 与本地 workspace path | 足以确认来源形态与校验缺口；不足以判定篡改或来源风险，保持 NOT VERIFIED |
| `SRC-UI-01` | `EV-UI`、`EV-ANALYSIS`；支持 20 个 external path package、lock 无 registry checksum | Fact：UI 从 root 路径引用依赖；未验证目录一致性。Hypothesis：本地路径变更可能改变实际构建输入。Unknown：内容完整性与修改痕迹 | 未验证完整性，Unknown / PX 合理 | 与 UI 3 个未使用 patch 警告相关但不同：patch 未使用不证明 path 安全；影响 UI 构建图 | 足以确认缺口；不足以判定风险，保持 NOT VERIFIED |
| `SRC-EDITOR-01` | `EV-EDITOR`、`EV-ANALYSIS`；支持 37 个 external path package（含 12 vendor） | Fact：存在 vendor 与 root/UI path 依赖，无 registry checksum；未核对上游。Hypothesis：vendor/path 内容与来源可能漂移。Unknown：完整性、来源时点和本地修改 | 未验证来源，Unknown / PX 合理 | 与 Editor 其他 findings 关联；与 VND-01 的 vendor 治理边界相邻，D-04 不进入 VND 整改 | 足以确认缺口；不足以判定风险，保持 NOT VERIFIED |
| `SRC-PLUGINS-01` | `EV-PLUGINS`、`EV-ANALYSIS`；支持 12 个 git + 7 个 external path，git lock 无 checksum | Fact：12 个 git 包指向 lapce/winit revision `133268de...`，无 checksum；7 个 path 包无 registry checksum。Hypothesis：上游内容、revision 真实性或 path 一致性未验证可能影响完整性。Unknown：上游与本地内容是否与记录一致 | 未验证来源，Unknown / PX 合理；有 URL/rev 不等于内容完整性已验证 | 与 `SEC/LIC/BLD-PLUGINS-01` 关联；影响插件 workspace 的 git/path 输入；VND-01 负责 vendor/上游同步口径 | 足以确认缺口；不足以判定风险，保持 NOT VERIFIED |
| `BLD-ROOT-01` | `EV-ROOT`、`EV-ANALYSIS`；支持 77 个 external build-script 与 32 个 external proc-macro 的静态计数 | Fact：存在外部构建期表面；出现 `cc`、`pkg-config`、`autocfg` 名称。Hypothesis：未审查的构建脚本/宏可能在构建期执行外部命令或依赖工具链。Unknown：脚本行为、调用链、平台失败模式 | 仅静态表面、未执行，Unknown / PX 符合 D-02；不因 build-script 存在升级等级 | 与 Root 其他 findings 关联；影响 Root 外部构建输入与受控构建链 | 足以确认表面存在；不足以判定构建期风险，保持 NOT VERIFIED |
| `BLD-UI-01` | `EV-UI`、`EV-ANALYSIS`；支持 20 个 external build-script、5 个 proc-macro 及 3 个未使用 patch 警告 | Fact：外部构建期表面存在；UI metadata/tree stderr 警告 `dpi`、`floem-winit`、`floem-winit-core` patch 未使用。Hypothesis：patch 配置可能与实际依赖图漂移；外部脚本行为未审查。Unknown：脚本行为、patch 是否应使用、平台构建影响 | 未审查/未执行，Unknown / PX 合理；patch 警告本身不是漏洞 | 与 `SRC-UI-01` 相关；影响 UI 构建输入与配置一致性，未修改 patch | 足以确认表面与警告；不足以判定风险，保持 NOT VERIFIED |
| `BLD-EDITOR-01` | `EV-EDITOR`、`EV-ANALYSIS`；支持 58 个 external build-script、23 个 proc-macro 与 `cc` 等名称 | Fact：外部构建期表面和构建辅助包名称存在。Hypothesis：外部脚本/宏或 vendor path 构建输入可能触发未审查行为。Unknown：具体脚本调用、工具链与平台影响 | 未审查/未执行，Unknown / PX 合理 | 与 Editor Source/License/Security findings 关联；影响 Editor 全构建图 | 足以确认表面；不足以判定构建期风险，保持 NOT VERIFIED |
| `BLD-PLUGINS-01` | `EV-PLUGINS`、`EV-ANALYSIS`；支持 22 个 workspace 插件 build-script、22 个 build dependency、40 external build-script、18 proc-macro | Fact：22 个插件均有 build-script 与 build dependency；未审查内容、未执行原生构建/SDK 验证。Hypothesis：插件构建可能依赖平台 SDK/工具链或执行未掌握的外部动作。Unknown：逐插件行为、平台兼容性、原生构建成功与否 | 未审查/未执行，Unknown / PX 合理；不因 22 个脚本数量升级等级 | 与 Plugins Security/License/Source findings 关联；影响 22 个插件原生链与多平台构建 | 足以确认表面；不足以判定风险，保持 NOT VERIFIED |
| `DUP-ROOT-01` | `EV-ROOT`、`EV-ANALYSIS`；支持 35 个重复 package name，如 `bitflags`、`hashbrown`、`syn`、`windows*` | Fact：同名多版本并存。Hypothesis：可能带来版本分歧、feature 组合或维护负担，但无证据表明是漏洞。Unknown：是否可合并、具体传递路径和 feature/target 影响 | 仅观察、影响评估未完成，保持 Unknown / PX；观察状态保留，不能据此降为 Low | 与其他 workspace DUP 是独立图，不当作同一缺陷；后续与 DEP-03 边界协调 | 足以确认观察，不足以评价风险；保持 Observed（风险评估未完成） |
| `DUP-UI-01` | `EV-UI`、`EV-ANALYSIS`；支持 5 个重复 package name：`font-types`、`miniz_oxide`、`read-fonts`、`skrifa`、`syn` | Fact：5 个同名多版本。Hypothesis：版本差异可能影响兼容性或体积，但不自动构成安全风险。Unknown：依赖路径、target 与合并可行性 | 影响评估未完成，保持 Unknown / PX；不自行去重 | 与 UI 其他 findings 关联；与 Root/Editor 共享部分包名但不是同一 Finding | 足以确认观察，不足以评价风险；保持 Observed（风险评估未完成） |
| `DUP-EDITOR-01` | `EV-EDITOR`、`EV-ANALYSIS`；支持 26 个重复 package name，如 `font-types`、`read-fonts`、`skrifa`、`syn`、`windows*` | Fact：26 个同名多版本。Hypothesis：版本分歧或传递依赖可能增加复杂度。Unknown：是否能统一、feature/target 影响及安全相关性 | 影响评估未完成，保持 Unknown / PX；不自动去重或判为缺陷 | 与 Editor 其他 findings 关联；与 DEP-03 重复依赖治理边界相邻 | 足以确认观察，不足以评价风险；保持 Observed（风险评估未完成） |
| `DUP-PLUGINS-01` | `EV-PLUGINS`、`EV-ANALYSIS`；支持 8 个重复 package name：`getrandom`、`jni-sys`、`r-efi`、`redox_syscall`、`syn`、`thiserror`、`thiserror-impl`、`windows-sys` | Fact：8 个同名多版本；含 `r-efi` 多版本。Hypothesis：版本差异可能与 target/feature 选择相关。Unknown：具体依赖路径、是否可合并、许可证和安全影响 | 影响评估未完成，保持 Unknown / PX；重复数量不构成 High | 与 Plugins 的 `r-efi` license 表达式观察相关，但不将重复直接等同于 LGPL 触发 | 足以确认观察，不足以评价风险；保持 Observed（风险评估未完成） |

## 3. 重复记录与关联关系

- 20 条 Finding 并非简单重复：四个 workspace 的同一风险维度分别登记，因为各自的锁文件、依赖图、工具执行状态和 Owner 决策对象不同。
- 跨维度关联存在但不合并：
  - Root/UI/Editor/Plugins 的 `SEC-*`、`LIC-*`、`SRC-*`、`BLD-*` 共享同一 workspace 的依赖图证据基础；
  - `BLD-UI-01` 的 patch 警告与 `SRC-UI-01` 的 path 一致性同属 UI 输入可信度，但一个是配置/构建面，一个是来源完整性；
  - `SRC-PLUGINS-01` 的 12 个 git 包与 `SEC/LIC/BLD-PLUGINS-01` 交叠于同一包集合；`r-efi` 的重复版本与 `LIC-PLUGINS-01` 的表达式观察相关，但未触发许可证结论；
  - `DUP-*` 是观察型记录，不与 `SRC-*` 或 `BLD-*` 混同为“来源缺陷”或“构建缺陷”。
- 未发现同一 Finding 的重复登记；未发现应以观察事项为由关闭的 Finding。

## 4. 结论

20 条 Finding 的 D-03 证据引用均存在，支持 D-03 记录的事实；D-03 对证据不足项保持 `Unknown / PX` 符合已批准规则。D-04 不将任何 Finding 降级、不把观察事项写成确认风险，也不把证据缺口写成修复授权。证据充分性结论统一为：**足以确认缺口/观察，不足以确认实际风险**。
