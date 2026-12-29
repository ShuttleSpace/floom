# Phase 2 — 待 ADR / PoC 问题与待 Owner 裁定事项

> Owner 状态更新（2026-12-30）：OD-01–OD-10 已 **Adjudicated**，Phase 2 已 **CLOSED**；最终裁定与授权边界见 [`owner-closure.md`](./owner-closure.md)。以下问题清单作为 Phase 2 历史分析基线保留，不再是待 Owner 回答的开放请求。
>
> 性质：**问题清单与决策请求（历史分析基线）**，不是决定、不是实施授权、不是技术选型。Phase 2 不替 Owner 回答本文件中的任何问题，也不把审计建议自动转化为 ADR 结论或产品实现。
> 依据：`docs/architecture-2.0/architecture-contract-draft.md`（冻结 v1）、`docs/architecture-2.0/phase-1-audit/`（尤其 `keep-refactor-replace-remove-ledger.md` 的 ADR 关联表）、`ac-reconciliation-matrix.md`、`capability-classification.md`、`gap-register.md`、`adjustment-proposals.md`。
> 状态标记约定：
> - **Owner decision required**：必须由 Owner 明确裁定范围/政策/风险接受，审计与 ADR 均不能代替。
> - **ADR required**：需形成并批准架构决策记录；结果只能约束后续实现，不得在本阶段执行。
> - **PoC required**：需独立、可复现的证据验证；PoC 不是产品实现，也不自动等于批准。
> - **Evidence requirement**：无论决议如何，相关声明必须绑定真实证据才能标 `Supported`。
>
> Q1–Q239 继续 `Unknown`，Q240–Q253 继续 `E1`（Conversation-Recovered）；本文件不新增、不覆盖、不提升任何原决策证据等级。Phase 1 ledger 的 `Keep/Refactor/Replace/Remove/Needs ADR/PoC` 仍为未批准提案。

## 1. 待 Owner 裁定事项（OD-01–OD-10）

### OD-01 — 独立 2.0 Vision 与旧规范文档的权威角色

- **关联 GAP/AC**：GAP-01、GAP-20（文档治理）；AC-1/13。
- **为什么必须 Owner 裁定**：`docs/vision.md:1-60` 是 1.x 目标并含与 AC-3/4/5 冲突的非目标（如 WebView/CSS/绑定等表述）；是否以及如何制定独立 2.0 Vision、旧文档保留为何种规范角色，属于产品方向与治理决定，超出审计权限。
- **可选路径（不预选）**：
  A. Owner 指定独立 2.0 Vision 的编写主体/审阅流程，冻结后作为后续架构依据；
  B. 先以冻结合同作为唯一规范依据，待范围稳定后再编写 Vision；
  C. 以现有文件做受控拆分/重定位，保留历史基线并明确非规范来源。
- **裁定所需输出**：批准人、输入边界（不得补写 Q1–Q239）、旧 `docs/vision.md` 的角色/链接策略、何时冻结。
- **证据/完成门槛**：Owner 书面批准；文档变更可追溯；`implementation-evidence.md` AC-1 的 `Missing` 状态只有在真实产物存在并获批准后才可改变。
- **明显不可做**：本阶段不修改 `docs/vision.md`，不把旧文档自动标为删除，不改写历史审计。

### OD-02 — MVP 平台/能力范围与 `Supported` 的验收定义

- **关联 GAP/AC**：GAP-02、GAP-03、GAP-08、GAP-16、GAP-19；AC-2/6/11。
- **为什么必须 Owner 裁定**：冻结合同要求真实能力/Provider 认证，但可接受的最小 MVP 能力集合、优先平台、以及“什么证据才允许标 Supported/Unsupported”是产品范围与质量门禁决策；审计不能自行排平台顺序或降低证据要求。
- **可选路径**：按平台优先级收敛 MVP 能力；按能力优先跨平台验证；或明确全平台并行但逐项冻结认证门槛（不预选其一）。
- **裁定所需输出**：MVP 能力/平台列表；每项 `Supported` 所需最小证据类型/命令/设备/日期与审批者；`Partial/Stub/Missing/Evidence-Gap` 的公开表达口径。
- **证据/完成门槛**：批准的能力矩阵模板与验收门禁；无真实 Provider/行为证据时不得标 Supported；skip 与占位不得算 pass。
- **关联建议/ADR**：P-02、P-10；`ADR-06`、`CAP-01` PoC；`PLAT-03`/`DOC-02` 文档校准。

### OD-03 — Web 的 MVP 承诺与 Canvas→DOM/CSS 迁移边界

- **关联 GAP/AC**：GAP-03、GAP-04；AC-3/6。
- **为什么必须 Owner 裁定**：AC-3 已确定 DOM/CSS 主路径与 Canvas/WebGPU 复杂绘制方向，但 Web 在 MVP 中的承诺等级、首期范围、以及现有 Canvas 资产在迁移期的角色/保留优先级需 Owner 定；不能由审计预设框架或迁移步骤。
- **裁定所需输出**：Web 首期能力范围；DOM/CSS 与 Canvas 边界/验收需求；Web 能力声明的诚实降级策略；是否将 `WEB-02`/`WEB-04` 等提案进入 ADR/PoC 阶段。
- **证据/完成门槛**：`ADR-03` 与 DOM+Canvas PoC 的证据通过 Owner/ADR 审阅；未批准前 Web 声明按现有证据标 Stub/Partial/Unsupported，不宣称 DOM/CSS 主路径已完成。
- **明显不可做**：不选框架/CSS 方案；不删除 `floom-renderer-web`（`WEB-03` 保留资产）。

### OD-04 — 首批插件/Provider 兼容、WebView 支持平台与隔离边界

- **关联 GAP/AC**：GAP-05、GAP-06、GAP-07、GAP-08、GAP-09；AC-4/5/6。
- **为什么必须 Owner 裁定**：22 个插件和静态可信 Provider 是现有资产；是否允许 MVP 仅可信静态插件、哪些平台/Provider 首期认证、WebView 缺平台如何标 Unsupported、何时进入 IDL/隔离域迁移，都是范围/风险政策决定。
- **可选路径（不预选）**：先收敛认证与测试语义，后做 IDL；或先做 IDL 兼容 PoC 再选插件范围；或按平台分批（由 Owner 选边界，Phase 2 不排序）。
- **裁定所需输出**：MVP 插件/Provider/WebView 的支持平台列表；明确不可用平台为 Unsupported/Evidence-Gap；隔离/信任边界的风险接受；是否授权 `ADR-04` PoC。
- **证据/完成门槛**：`native_view.rs:115-124` skip-as-pass 不能作为支持证据；WebView 占位屏只能标 Stub/Unsupported；IDL/隔离相关结论必须等 ADR/PoC；不得把静态链接称作 sandbox。
- **关联建议/ADR**：P-02/P-04/P-05；`ADR-04`、`ADR-06`；`PLG-03`、`PLG-02`、`CAP-01`。

### OD-05 — `DEP-01` 公共 feature/API 兼容策略与成本目标

- **关联 GAP/AC**：GAP-13、GAP-15、GAP-20；AC-9/10。
- **为什么必须 Owner 裁定**：Phase 1 已发现默认 facade 通过 `crates/app/floom/Cargo.toml:115,123` 带入 `floom-editor`/`floom-tsx`→普通依赖 `swc_*`；ledger 提 `Remove`（仅默认依赖边），`implementation-evidence.md` AC-9 写 `Refactor`。实际改动会影响公共 feature/API、二进制/编译成本与兼容承诺，处置口径与兼容策略必须由 Owner/ADR 决定。
- **可选路径（不预选）**：先做依赖/公共导出审计与经验证的兼容方案，再决定保留默认并加成本门禁，或将相应能力显式 opt-in；不预先选定 feature 命名/版本策略。
- **裁定所需输出**：默认/headless/opt-in 的边界与兼容窗口；公共 API/reexport 约束；成本/体积/运行时证据目标；最终统一 `DEP-01` 的处置口径（不得在未批准前自动改 ledger）。
- **证据/完成门槛**：`ADR-09` + feature/cost PoC 证明默认闭包可检测隐藏依赖、`EDIT-01`/`FRONT-02` crate 与能力仍保留且可达；`feature_graph.rs:51` 的断言缺口有证据方案。
- **明显不可做**：本阶段不改 Cargo.toml/lock、feature 名或公共导出；不删除 editor/tsx crate。

### OD-06 — 热重载首个交付边界、必须保留状态与 `<2s` 验收口径

- **关联 GAP/AC**：GAP-10、GAP-11、GAP-14；AC-7/10。
- **为什么必须 Owner 裁定**：AC-7 允许状态保留热重载但原生代码可重建/重启，AC-10 有 `<2s` 目标；首个交付应覆盖 UI/资源还是逻辑、必须保留哪些状态、哪些变化类型/场景进入验收、参考环境与测量口径是产品验收政策；审计不能静默放宽或扩大承诺。
- **可选路径**：首个交付仅 UI/资源状态保留，逻辑/原生走诚实重建重启；或将逻辑安全边界与测量 PoC 并行；或先建立测量协议再扩状态范围（不预选）。
- **裁定所需输出**：首个交付边界；必须保留/可重置状态清单；UI/资源/逻辑/原生四类变化分类口径；参考环境/场景/统计方式；未达/未测的公开报告要求；是否授权 `ADR-07` PoC。
- **证据/完成门槛**：真实端到端状态保留、回滚、失败可见证据；`--watch` 的 hot restart 语义不被误写为已完成；逻辑热更新不得在安全边界未证明前宣称。
- **关联建议/ADR**：P-06/P-09；`ADR-07`、`DEV-01`。

### OD-07 — AI/DevTools/远端写执行的风险接受、权限/审批/审计与生产禁用政策

- **关联 GAP/AC**：GAP-07、GAP-12、GAP-17；AC-5/8/12。
- **为什么必须 Owner 裁定**：现有 loopback token/origin 只是本地传输守卫；哪些动作（tap/type/写文件/执行命令/插件能力/远端连接）允许谁在何种环境执行、是否强制审批、审计保留、生产构建禁用，属于安全政策与风险接受，不是审计可代定。
- **可选路径**：先冻结威胁模型/风险等级，再分阶段实现本地与远端；或将生产禁用设为所有写执行能力的先决门槛；或限定首批只读/桌面场景（不预选技术模型）。
- **裁定所需输出**：允许的动作分类与禁止项；审批人/策略；审计要求；生产/开发开关要求；移动/Web/远端设备的认证与支持边界；是否授权 `ADR-05` 安全 PoC。
- **证据/完成门槛**：威胁模型与安全 PoC 证据；任何“已认证/安全”声明需覆盖真实权限、边界负例、生产禁用证据；现有 loopback 控制作为保留基线而非完整模型。
- **明显不可做**：不选权限模型/认证协议/token 格式；不修改现有安全代码；不把静态插件称为沙箱。

### OD-08 — 供应链风险范围：多 workspace/lock、duplicate、advisory 与许可证

- **关联 GAP/AC**：GAP-21；AC-9/13。
- **为什么必须 Owner 裁定**：`deny.toml` 只覆盖根图；plugins/floom-ui/floom-editor 独立 workspace/lock；36 个跨 target 重复包名、4 个 RUSTSEC ignore、22 个插件 `build.rs`/`cc` 与平台 SDK 耦合；哪些重复/升级/忽略风险可接受、覆盖范围到何种程度需 Owner 决策。
- **可选路径**：先建立全 workspace 可见台账与 advisory 评估再定升级/接受；或先限定根/facade 高风险路径；或把插件构建链作为独立治理对象（不预选依赖替换/合并）。
- **裁定所需输出**：覆盖范围（根/卫星/vendor fork/插件）；advisory ignore 的风险接受与复核周期；哪些重复/版本差异可保留；供应链证据/工具要求；是否授权 `ADR-08`。
- **证据/完成门槛**：ADR-08 定义范围与例外审批；后续工具证据覆盖所有纳入 workspace/lock；本阶段不改变 ignore/依赖/workspace。
- **关联建议/ADR**：P-11；`ADR-08`（及 `ADR-02` 构建/vendor 治理边界）；`DEP-02`/`DEP-03`/`BLD-01`/`VND-01`。

### OD-09 — 构建耦合与 vendor fork / 22 插件原生构建的治理边界

- **关联 GAP/AC**：GAP-21（并关联 GAP-06/07）；AC-4/5/9/13。
- **为什么必须 Owner 裁定**：`crates/vendor/floem-winit`（11 path crates，经 `[patch]` 跨 workspace 重复声明）与 22 插件 `build.rs`/`cc` 是现存真实平台能力基础；是否维持 fork/何时同步上游/是否合并或统一锁文件/如何定义跨平台构建支持的治理边界，需要 Owner 与 ADR 决定，不能因“供应链整洁”贸然替换。
- **裁定所需输出**：vendor fork 保留/升级/补丁政策；插件构建支持平台/CI 覆盖与失败策略；多锁文件与 `[patch]` 的治理归属；风险接受。
- **证据/完成门槛**：`ADR-02`（与 `ADR-08` 协同）记录策略与验证计划；本阶段保留 `VND-01`、`BLD-01` 资产，不做替换/合并。
- **明显不可做**：不合并 workspace、不替换 vendor fork、不删插件构建链。

### OD-10 — 后续阶段授权范围、批准人/角色与阶段门槛

- **关联 GAP/AC**：全部 GAP；AC-13 治理闭环。
- **为什么必须 Owner 裁定**：Phase 2 只产生分析基线与问题；是否进入 ADR 撰写、PoC 验证、文档修订或任何实现阶段，以及谁批准 ADR/PoC/实施、如何记录决策与复核证据，必须由 Owner 明确授权，不能由本文件自动推进。
- **裁定所需输出**：
  1. 批准人/角色与决策记录载体（Owner/ADR/PoC 批准顺序、是否允许并行）；
  2. 下一步授权范围（只做 ADR、只做 PoC、先做 Phase 1 文档一致性修订、或暂缓）；
  3. 阶段门槛：何谓 ADR 完成、PoC 通过/失败/未测、证据复核与实施前批准；
  4. 任何 `Replace/Remove` 处置对 Phase 1 ledger 的批准规则（必须逐项显式决定，不因本文件存在而生效）。
- **完成门槛**：Owner 书面记录范围、批准人、进入/退出条件；未批准项继续标记未批准；不改变 Q1–Q239 Unknown / Q240–Q253 E1。
- **明显不可做**：本文件不给出批准，不默认启动 Phase 3，不对任何 ledger 项生效。

## 2. 待 ADR / PoC 问题清单

> ADR 编号沿用 Phase 1 `keep-refactor-replace-remove-ledger.md` §ADR 关联表中的编号；`ADR-01`/`ADR-10` 未在 Phase 1 发现独立证据支撑的对应事项，本阶段不强行补号。每项均须 **Owner 批准 + ADR/PoC 证据**，不得仅凭本文件进入实现。

| ADR | 问题（待决定） | 关联资产/证据项 | 所需 PoC/证据（不选技术） | 出口条件 |
|---|---|---|---|---|
| `ADR-02` | 插件构建/依赖与 vendor fork 治理如何收敛：22 个 `build.rs`/`cc`、多 workspace 锁、`[patch]` fork 的维护/兼容/风险边界？ | `BLD-01`、`VND-01`、`DEP-03` | 构建依赖拓扑证据；跨平台/锁/重复 patch 校验方案；fork 更新与兼容证据；至少一个代表性插件构建验证 | Owner 批准策略；PoC 证明覆盖/兼容边界；不要求本阶段实施 |
| `ADR-03` | Web 主路径 DOM/CSS 与现有 Canvas 渲染器如何分工、合成、共享输入/语义/无障碍？ | `WEB-01`、`WEB-03`、`WEB-04`、`REND-03` | DOM/CSS 语义路径 + Canvas 混合 PoC；语义/无障碍/键盘/IME 契约证据；Canvas 保留边界证据 | Owner 批准；PoC 验证边界与 `WEB-03` 保留；不选框架/CSS 方案 |
| `ADR-04` | 插件 IDL 覆盖范围、绑定生成路径、与现有手写 C ABI 兼容及隔离域协议如何设计？ | `PLG-03`、`NAT-01`、`BLD-01`、`PLG-01` | IDL schema 草案 + 生成绑定与 C ABI 兼容 PoC；代表性插件/隔离边界负例；不删 22 插件 | Owner 批准范围；PoC 验证兼容/生成/安全边界；隔离技术待 ADR 决定 |
| `ADR-05` | 统一 DevTools/Agent/Drive/MCP 协议安全与生产禁用：权限、审批、审计、远端/移动认证如何建模？ | `SEC-01`、`APP-01`、`DEV-02`、`PLG-03` | 威胁模型 + 跨入口共享契约为证据的 PoC；权限/审批/禁止/生产禁用负例；loopback token/origin 保留基线验证 | Owner 批准安全政策；PoC 证明边界；不选权限模型/协议 |
| `ADR-06` | 平台 × capability × provider 的认证矩阵/Supported 定义与证据流程？ | `CAP-01`、`PLG-02`、`PLAT-01`、`PLAT-02`、`TEST-02` | 矩阵模板/校验流程；至少一个真实 Provider 认证 PoC；skip-as-pass/占位转 Stub/Unsupported 的证据 | Owner 批准矩阵门槛；真实证据通过；不声称历史测试当前有效 |
| `ADR-07` | 热重载端到端状态保留边界、逻辑/原生变化分类、LiveTree/host 接线与开发反馈测量协议？ | `HOT-01`、`DEV-01` | 状态保留 PoC（至少 UI/资源边界）；回滚/失败/未测报告；按四类变化分场景的测量协议与参考环境定义 | Owner 批准首交付边界/口径；PoC 验证并诚实报告未达/未测；不选实现技术 |
| `ADR-08` | 重复依赖、advisory ignore、许可证、多 workspace/lock 供应链治理范围与风险接受？ | `DEP-02`、`DEP-03`、`BLD-01` | 全纳入范围依赖/锁/许可证台账；advisory 风险评估；覆盖范围 PoC（可含多 workspace/多锁检查）；不得以“重复”直接替换 | Owner 批准范围/风险接受；证据覆盖纳入范围；本阶段不改依赖 |
| `ADR-09` | Runtime 按需组合/feature 边界与默认 facade 公共兼容策略（含 `DEP-01` 统一处置）？ | `DEP-01`、`CORE-02`、`APP-02`、`PERF-01`、`EDIT-01`、`FRONT-02` | feature graph 断言 PoC；默认/按需依赖闭包与二进制/运行时成本证据；负例检测隐藏依赖；公共 API 兼容证据 | Owner 批准口径/兼容窗口；PoC 证明 `DEP-01` 边界与资产保留；不改默认前需 ADR |
| `ADR-11` | 跨平台共享语义/行为/无障碍一致性验证边界与容差（像素非验收门槛）？ | `SEM-01`、`A11Y-01`、`PLAT-01`、`PLAT-02`、`TEST-01` | 代表性能力跨至少两个平台/后端的共享行为/语义用例 PoC；a11y 名称/角色/动作/状态真实证据；Unsupported/Evidence-Gap 记录 | Owner 批准 MVP 平台/语义口径；PoC 验证一致性与差异容忍；不要求像素相等 |

## 3. PoC 清单（仅问题与出口，不是实现任务）

| PoC（建议） | 对应 ADR | 验证问题 | 最小证据/负例 | 明确非目标 |
|---|---|---|---|---|
| PoC-WEB-01 | ADR-03 | DOM/CSS 语义 UI 与现有 Canvas 能否在明确边界内组合并保留语义/无障碍/输入行为？ | 混合边界场景、语义/键盘/IME/无障碍证据、Canvas 保留对照；缺 DOM 实现或语义失败需可见 | 不选框架/CSS；不移除 Canvas；不宣称全套 Web 完成 |
| PoC-PLG-01 | ADR-04 | IDL 生成绑定与现有 C ABI/代表性插件兼容路径能否成立？隔离协议边界是否可验证？ | schema→生成→C ABI/插件兼容闭环、隔离/静态可信负例；失败/缺口可见 | 不选 IDL 语法/隔离技术；不全量改写 22 插件 |
| PoC-SEC-01 | ADR-05 | 跨 DevTools/Agent/Drive/MCP 的共享契约与权限/审批/审计/生产禁用边界是否有真实证据？ | 跨入口一致性、权限/审批拒绝/生产禁用负例；现有 loopback token/origin 保持有效 | 不选认证协议/权限模型；不开放远程；不将静态插件称沙箱 |
| PoC-CAP-01 | ADR-06 | 能力矩阵/Supported 认证是否能阻止占位/skip/Evidence-Gap 被误标？ | 一个真实 Provider 认证证据；WebView skip/占位转 Stub/Unsupported；矩阵校验负例 | 不重新声称历史 gate 全部通过；不决定全部平台顺序 |
| PoC-HOT-01 | ADR-07 | UI/资源状态保留热重载与回滚/失败可见是否成立，及测量协议能否诚实报告？ | 至少 UI/资源状态保留端到端证据；回滚/不兼容/未测失败证据；参考环境记录 | 不承诺逻辑/原生热更新；不静默放宽 `<2s` |
| PoC-DEP-01 | ADR-09 | 默认 facade 依赖闭包能否被检测/验证，`DEP-01` 边界是否可处理且保留 editor/tsx 资产？ | feature graph/隐藏依赖负例；默认/按需闭包差异与成本证据；公共导出兼容证据 | 不选依赖/feature 最终命名；不删 crate；本阶段不改 Cargo |
| PoC-SUP-01 | ADR-02/08 | 多 workspace/多锁/重复版本/advisory/许可证台账能否覆盖纳入范围并显示风险？ | 覆盖根+3 satellite/纳入范围清单、advisory 评估、构建/patch 边界证据；不允许只扫根图误报完整 | 不合并 workspace/升级库/替换 fork；不自动接受 ignore |
| PoC-SEM-01 | ADR-11 | 共享语义/行为/无障碍用例能否跨平台验证并区分平台呈现差异？ | 两个平台/后端代表性用例、a11y 语义真实证据、差异容忍/Unsupported 记录 | 不要求像素相等；不选测试框架/设备农场 |
| PoC-GOV-01 | OD-10/P-12 | Phase 1 账本/证据/ID 一致性修订与“审计→决定→实施”门禁是否可追溯？ | 受控修订清单/diff 审阅；证据→批准→实施状态分离样例；Q 证据等级不变核验 | 不擅自改 ledger 处置；不推进产品实现 |

## 4. Owner 裁定与 ADR/PoC 的先后关系

- **先裁定的政策层**：OD-01（Vision/文档权威）、OD-02（MVP/Supported 定义）、OD-04（插件/Provider/WebView 范围）、OD-05（公共 feature/API 与 `DEP-01` 口径）、OD-06（热重载/测量范围）、OD-07（安全风险政策）、OD-08/09（供应链/构建治理范围）、OD-10（后续批准机制）会决定 ADR/PoC 的边界；OD-03 影响 Web 迁移 PoC 范围。它们可在并行审阅，但 **不得由 ADR/PoC 代替 Owner 做范围/风险裁定**。
- **可立即进入证据验证但仍需 Owner 同意的**：P-02 矩阵模板、P-03 Web 混合边界、P-04 IDL 兼容性、P-05/P-07 安全威胁模型、P-06/P-09 热重载与测量、P-08 依赖闭包、P-10 语义一致性、P-11 供应链台账。所有 PoC 都受 `OD-10` 授权与资源边界约束，且不得作为产品实现偷偷落地。
- **不得并行的越权动作**：修改源码/Cargo/CI/测试/平台声明、删除或合并 crates/插件/workspace、将 `Replace/Remove` 自动执行、定技术栈或供应商。

## 5. Phase 2 无法回答、需后续实测/批准的事项（不伪装成结论）

| 问题 | 为什么在 Phase 2 不能定论 | 需要的后续证据 | 当前状态 |
|---|---|---|---|
| 每个平台/Provider 是否真正 Supported | Phase 2 只读静态证据，历史 gate/设备记录未重测；WebView skip/占位不能作证 | 真实认证矩阵 + 设备/CI 运行证据 | `Evidence-Gap`/`Stub`/`Unsupported`，不得声称通过 |
| DOM/CSS+Canvas 组合性能与兼容性 | 未实现/未运行；不能从静态源码证明 | Web PoC 与契约/性能证据 | 需 ADR-03/PoC |
| IDL 与 C ABI 兼容、隔离安全边界 | IDL/隔离实现缺失；无 PoC | 生成/兼容/隔离负例证据 | 需 ADR-04/PoC |
| 热重载状态保留端到端与 `<2s` | 机制存在但接线/测量未完成；本阶段未运行 | 端到端状态保留 + 测量协议证据 | 需 ADR-07/PoC；`--watch` 仍是 hot restart |
| 供应链完整性与风险接受 | `deny.toml` 仅根；未逐包运行许可证/安全工具；风险接受属 Owner | 多 workspace 台账 + 风险评估/批准记录 | 需 OD-08/09 + ADR-08 |
| 跨平台行为/无障碍一致 | 只有分散测试源码/历史证据，无统一语义套件运行证据 | 跨平台语义/a11y 用例与结果 | 需 ADR-11/PoC |

## 6. 明确不构成本文件内容的授权

- 本文件不是 Owner 批准，不授权任何 ADR 结论、PoC 执行、文档修订或产品实现。
- 不修改 Phase 1 冻结合同、审计文档、账本处置或 Q1–Q253 决策等级。
- 不选定任何技术（Web/CSS 框架、IDL 工具、隔离机制、权限/认证模型、热更新实现、依赖替换、测试工具/设备矩阵）。
- 未获 `OD-10` 与相应 Owner/ADR/PoC 批准前，所有 `Needs ADR/PoC` 项与 `Replace/Remove` 提案维持**未批准/未实施**。
