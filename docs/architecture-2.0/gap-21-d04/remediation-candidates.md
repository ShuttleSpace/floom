# D-04 Remediation Candidates

> 文档状态：**COMPLETED / PENDING OWNER REVIEW**

## 1. 分类定义与边界

本文件只提出候选方案，不执行、不授权、不接受风险、不关闭 Finding 或 GAP-21。

- **Evidence Completion（EC）**：补齐证据以判定 Unknown；不默认伴随依赖或配置变更。
- **Risk Mitigation Proposal（RM）**：针对已确认风险或需要临时控制的缺口提出缓解方案；当前没有已确认风险，因此只有关键路径 Unknown 临时控制的决策候选。
- **Dependency Remediation Proposal（DR）**：针对已确认的漏洞、许可证违规、来源完整性或依赖缺陷提出变更；当前没有满足提出条件的 DR。

## 2. 优先级与推荐顺序

D-03 的 20 条 Finding 均为 `Unknown / PX`，没有 P0–P3 项。因此以下顺序是证据缺口处理顺序，不是风险等级重判。

| 顺序 | 候选 ID | 类型 | 关联 Finding | 当前优先级 | 影响范围 | 主要依赖 |
|---:|---|---|---|---|---|---|
| 1 | `EC-01` | Evidence Completion | `SEC-ROOT-01`、`SEC-UI-01`、`SEC-EDITOR-01`、`SEC-PLUGINS-01` | PX / 先补证 | 四个 workspace 全锁图 | Owner 授权工具与数据库；`OD-02` |
| 2 | `EC-02` | Evidence Completion | `LIC-ROOT-01`、`LIC-UI-01`、`LIC-EDITOR-01`、`LIC-PLUGINS-01` | PX / 先补证 | 四个 workspace 全依赖图及规则范围 | Owner 授权工具/规则；`OD-03` |
| 3 | `EC-03` | Evidence Completion | `SRC-ROOT-01`、`SRC-UI-01`、`SRC-EDITOR-01`、`SRC-PLUGINS-01` | PX / 来源完整性 | 21/20/37 path 包与 12 git 包 | Owner 授权只读核验；VND-01 边界；`OD-05` |
| 4 | `EC-04` | Evidence Completion | `BLD-ROOT-01`、`BLD-UI-01`、`BLD-EDITOR-01`、`BLD-PLUGINS-01` | PX / 构建期 | 外部 build-script/proc-macro、22 个插件原生链 | 静态源码审查权限；原生构建需单独授权；`OD-06` |
| 5 | `EC-05` | Evidence Completion | `DUP-ROOT-01`、`DUP-UI-01`、`DUP-EDITOR-01`、`DUP-PLUGINS-01` | PX / 观察补证 | 35/5/26/8 个重复包名 | 依赖路径/feature/target 分析；与 DEP-03 协调；`OD-07` |
| 6 | `EC-06` | Evidence Completion | 跨 Finding：Root 锁差异、UI patch 警告、非标准 license 表达式 | PX / 证据一致性 | Root、UI，及 license 输入 | 只读比对；与 EC-02/EC-03/EC-04 协调 |

## 3. Evidence Completion 候选详情

### EC-01 Security advisory evidence completion

- **目标**：补齐四个 workspace 的 advisory 扫描证据，回答“是否存在已知漏洞及暴露路径”。
- **预期证据**：受控 `cargo audit` 或批准替代工具的版本/数据库时间、命令、原始输出、退出码；每个 advisory 的 ID、package/version、直接/传递路径、target/feature 相关性、修复版本与 yanked 状态；工具/网络限制说明。
- **影响范围**：Root 498 lock entries、UI 133、Editor 378、Plugins 271；包括 registry、path、git 来源。
- **依赖关系**：需 `OD-02` 授权；如工具未安装，需先决定安装/隔离执行方式；不依赖 EC-02 但可与 EC-02 同批受控执行。
- **风险与收益**：收益是把 Security 从 NOT VERIFIED 变为有数据依据；风险是工具/数据库版本、网络访问或配置污染；证据采集不等于修复。
- **是否需要 Owner 额外决策**：是（工具来源、安装/升级、网络/数据库策略、可接受限制）。

### EC-02 License compliance evidence completion

- **目标**：对四个 workspace 分别取得许可证分类与规则匹配证据，明确 Root 规则不覆盖卫星 workspace 的缺口。
- **预期证据**：受控 `cargo deny` 或批准等价工具的规则配置、原始输出、退出码；非标准 SPDX 与复合表达式的解析；逐包/逐路径结果；需要法务判断的问题清单。
- **影响范围**：4 个 workspace 全部 packages；UI/Editor/Plugins 规则范围需单独确认；`deny.toml` 仅 Root 图。
- **依赖关系**：需 `OD-03` 授权；与 EC-06 的非标准表达式核对联动；法务复核需单独 Owner 安排。
- **风险与收益**：收益是消除“0 missing 字段即合规”的误读；风险是规则配置改变或例外被静默引入，因此本阶段不修改 `deny.toml`。
- **是否需要 Owner 额外决策**：是（规则集、卫星 workspace 配置方式、例外与法务边界）。

### EC-03 Dependency source integrity evidence completion

- **目标**：验证 git/path/vendor 输入与记录的可追溯性，区分来源形态风险与实际完整性结论。
- **预期证据**：12 个 git package 的 revision/上游内容/缓存一致性与时间记录；Root 21、UI 20、Editor 37、Plugins 7 个 external path 的一致性/修改状态；vendor 与 VND-01 边界记录；UI patch parity 事实。
- **影响范围**：Root/UI/Editor/Plugins；特别是 Plugins 的 lapce/winit fork 与 vendor path。
- **依赖关系**：需 `OD-05` 授权；vendor 部分需与 VND-01 协调；如涉及网络访问，网络授权需明确；EC-06 提供 patch/差异核对。
- **风险与收益**：收益是把 SRC-* 从仅计数推进到完整性证据；风险是误把本地 path 正常开发状态判为篡改，或访问不可用上游；只读核查不修改内容。
- **是否需要 Owner 额外决策**：是（范围、网络/缓存访问、与 VND-01 的职责分界）。

### EC-04 Build-time static review and controlled build evidence

- **目标**：补足 build-script/proc-macro 行为与 22 个插件构建链证据，将“存在构建表面”与“已审查/已验证”区分开。
- **预期证据**：逐包 build.rs/proc-macro 源码清单与外部命令、网络/工具链依赖；`cc`/`pkg-config`/`autocfg` 的实际调用链；22 个插件 build.rs 与 SDK/平台需求；若获授权，受控目标构建的原始日志、工具链版本与失败模式。
- **影响范围**：四个 workspace 的外部构建期 surface；22 个插件原生构建链与多平台。
- **依赖关系**：需 `OD-06`；先静态审查，原生构建为独立授权；与 EC-03 的 vendor/path 构建输入有接口；不与 D-04 同批执行。
- **风险与收益**：收益是识别真实构建行为与平台阻塞；风险是静态存在被误解为恶意、构建可能触发外部工具或改变产物但不改源代码；本阶段不执行构建。
- **是否需要 Owner 额外决策**：是（静态审查范围、是否允许构建、平台/SDK/工具链、网络限制）。

### EC-05 Duplicate / target context assessment

- **目标**：解释重复 package 的路径、版本、feature/target 与合并可行性，避免把重复数量误当漏洞。
- **预期证据**：DUP-* 每个重复包的依赖路径、版本差异、target/feature 条件、是否可合并与潜在影响；与 DEP-03 的边界说明。
- **影响范围**：Root 35、UI 5、Editor 26、Plugins 8 个重复名称；`r-efi` 等跨许可证观察项需分开处理。
- **依赖关系**：需 `OD-07` 授权，并与 DEP-03 协调；先于任何去重/升级决定。
- **风险与收益**：收益是明确重复是维护/构建问题还是安全/许可证问题；风险是分析后仍不足以证明可安全合并；不修改依赖。
- **是否需要 Owner 额外决策**：是（是否纳入 DEP-03、是否允许后续变更提案）。

### EC-06 Cross-cutting evidence discrepancy reconciliation

- **目标**：解释 Root lock/metadata 多 1 个 entry、UI 3 个未使用 patch、非标准 license 表达式的证据一致性问题。
- **预期证据**：`floom-winit-ohos 0.4.11` 差异根因；UI `dpi`/`floem-winit`/`floem-winit-core` patch 未使用原因与影响；非标准表达式清单及解析路径。
- **影响范围**：Root、UI；license 部分影响全部 workspace 的工具解析。
- **依赖关系**：与 EC-02、EC-03、EC-04 有输入关系；需 `OD-05`/`OD-06` 或 `OD-07` 的范围确认；不修改 lock/patch/配置。
- **风险与收益**：收益是消除证据基线的歧义；风险是解释可能被误当成修改授权；本阶段只做核对。
- **是否需要 Owner 额外决策**：是（纳入哪个后续轨道、是否允许只读核查）。

## 4. Risk Mitigation Proposal 候选

### RM-01 关键路径 Unknown 临时控制决策（建议性、未批准）

- **类型**：Risk Mitigation Proposal。
- **背景**：D-03 `risk-register.md` 记录四个 workspace 的锁文件/默认构建图属于 D-02 所称受控构建链范围，而 Security、License、来源和构建期存在 Unknown；D-03 第 4 节建议 Owner 在决定下一步前明确是否登记关键路径 Unknown 临时控制。D-04 不登记、不接受任何控制。
- **候选内容**：由 Owner 决定是否登记临时控制及其范围、限制/补偿动作、责任人、到期/复核条件；重点覆盖 `SEC-*` / `LIC-*` 等关键路径 Unknown，但不在本文件自行扩展范围。
- **预期证据**：Owner 决策记录、适用 Finding 清单、控制期限与复核触发条件。
- **影响范围**：四个 workspace 的受控构建链决策；不改变代码或依赖。
- **依赖关系**：`OD-04`；与 EC-01、EC-02 可并行。
- **风险与收益**：收益是避免在证据缺口下被误读为“安全通过”；风险是临时控制被误解为风险接受或永久措施，需明确边界。
- **是否需要 Owner 额外决策**：是，且是本阶段唯一需要 Owner 先行确认的缓解性事项。

## 5. Dependency Remediation Proposal 候选

当前 **0 项**。原因：

- 没有任何已确认 advisory、许可证违规、来源篡改或构建期恶意行为；
- 22 个插件 build-script、重复 package 数量、git/path 来源和 `cc` 等名称本身不是整改依据；
- 在 EC-01 至 EC-06 之前提出升级、删除、替换或去重，会违反“不为了有工作量而制造整改”的原则。

只有在后续 Owner 授权的证据工作确认具体风险后，才可另行提出 DR 候选；本文件不预填修复方案，也不授权任何依赖变更。

## 6. 合并执行建议

为减少重复 Preflight，若 Owner 授权，建议按以下批次组织而非每个文件/Finding 单独启动：

1. **批次 A（证据工具）**：EC-01 与 EC-02 可在同一受控环境中分别执行并各自保存原始证据；仍需独立授权工具/规则。
2. **批次 B（输入完整性）**：EC-03 与 EC-06 的 Root/UI 一致性部分可共用只读材料，但 vendor/git/网络边界需先确认。
3. **批次 C（构建期）**：EC-04 先静态清单与源码审查；任何原生构建另开授权，不与工具扫描合并。
4. **批次 D（重复/维护上下文）**：EC-05 与 DEP-03 协调，避免与安全/许可证证据混为一体。

所有批次均需单独的范围、证据保留和验收标准；不得将本文件的候选清单当作已批准计划。
