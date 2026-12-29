# Phase 2 — 架构调整建议（Adjustment Proposals P-01–P-12）

> 性质：**架构调整建议**，不是实现方案或技术选型。每条只给出应当调整的架构边界、必须保留的资产、不变量、证据要求与待批准门槛；不选定 Web 框架/CSS 方案、IDL 语法/生成器、隔离技术、认证协议、权限模型、替换库、平台顺序或排期。
> 依据：`ac-reconciliation-matrix.md`、`capability-classification.md`、`gap-register.md` 与 Phase 1 五份审计文档。
> 状态：Phase 2 分析建议，等待 Owner 审阅/裁定；`P-*` 不自动转变更 Phase 1 ledger 的 `Keep/Refactor/Replace/Remove` 处置，也不授权实施。

## 0. 建议总览

| ID | 对应 AC/GAP | 建议主题 | 保留资产/不变量（不得误伤） | 需批准门槛 |
|---|---|---|---|---|
| P-01 | AC-1/2/13；GAP-01/02/19/20 | 规范与能力声明分层治理 | 旧 `docs/vision.md` 保留为历史基线；Q1–Q239 Unknown、Q240–Q253 E1 不变 | Owner（OD-01/02）；后续文档修订受控 |
| P-02 | AC-2/6/11；GAP-02/05/08/09/19 | 平台 × 能力 × Provider 验收矩阵与认证门禁 | 现有插件/平台适配源码；诚实占位检查；缺口平台显式 Unsupported | Owner（OD-02/04）+ ADR-06/CAP-01 |
| P-03 | AC-3；GAP-03/04 | Web DOM/CSS 主路径与 Canvas 混合边界 | **保留 `floom-renderer-web` Canvas**；保留现有可运行 Web/runtime 路径作为迁移参照 | Owner（OD-03）+ ADR-03 + PoC |
| P-04 | AC-4/5；GAP-06/07 | 插件契约收敛：C ABI 迁移基础 → IDL 单一事实源 + 生成 + 隔离协议 | 保留 22 插件、`floom-native-ffi`/`floom-native` 与 MVP 可信静态路径；不删现有插件 | Owner（OD-04）+ ADR-04 + PoC |
| P-05 | AC-5/8/12；GAP-07/12/17 | 信任/权限/审批/审计的执行边界模型 | 保留本地 loopback token/origin、MCP/Drive 既有工具与可调试性；不冒称静态=沙箱 | Owner（OD-07）+ 安全 ADR-05/PoC |
| P-06 | AC-7/10；GAP-10/11/14 | 热重载分层交付边界：先 UI/资源状态保留，逻辑按安全边界，原生重建/重启 | 保留 keyed diff/remount/carry_state/现有 watch 机制；保留 `--watch` 诚实语义 | Owner（OD-06）+ ADR-07 + PoC |
| P-07 | AC-8/12；GAP-12/17 | 统一 DevTools/Agent/Drive/MCP 契约与安全边界 | 保留既有 loopback 工具、MCP 适配、`floom verify` 与协议版本化资产 | Owner（OD-07）+ ADR-05 + 安全 PoC |
| P-08 | AC-9；GAP-13/15 | Runtime 按需组合与默认依赖闭包治理 | **保留 `floom-editor`/`floom-tsx`/`floom-tsx` swc 前端资产与公共 API 可达性**；不删 crates | Owner（OD-05）+ ADR-09 + feature/cost PoC |
| P-09 | AC-10/7；GAP-11/14 | 开发反馈测量协议（按变化类型、参考环境、失败可见） | 保留现有计时日志/性能预算资产；不把日志/单机数字当验收 | Owner（OD-06）；后续 PoC/测量 |
| P-10 | AC-11；GAP-16/19 | 共享语义/状态契约与行为/无障碍一致性验证 | 保留共享 core/accessibility 语义与分散测试；不要求像素相等 | Owner（OD-02/04）+ ADR-11 + PoC |
| P-11 | AC-13/9；GAP-21 | 供应链/多 workspace/构建耦合治理边界 | 保留根 + 3 satellite workspace、独立锁文件、`[patch]` vendor fork 与插件构建链 | Owner（OD-08/09）+ ADR-08 |
| P-12 | AC-13；GAP-18/20 | 审计到决策的治理闭环与 Phase 1 文档一致性修订 | 保留 Phase 1 审计与账本证据链；不修改已批准处置实质；不改变决策等级 | Owner 审阅（OD-10）；单独受控文档修订 |

---

## P-01 — 规范与能力声明分层治理

- **目标 AC/GAP**：AC-1/2/13；GAP-01、GAP-02、GAP-19、GAP-20。
- **问题边界**：`docs/vision.md` 仍作为 1.x 规范来源且含与 2.0 冲突的非目标；缺独立 2.0 Vision；能力声明同时在源码注释、`capabilities.rs`、平台文档与能力位中出现漂移；Phase 1 文档有少量 ID/处置口径不一致。
- **调整建议（架构层）**：
  1. 区分三类文档的权威角色：**2.0 Vision（待 Owner 批准）**、**冻结 Architecture Contract**、**1.x/当前实现现状与历史基线**；旧 `docs/vision.md` 保留为历史基线并在显式索引中标明非 2.0 规范来源（不在本阶段改写）。
  2. 能力/支持声明建立单一事实来源与校验流程：`Supported/Partial/Unsupported/Unknown` 必须指向验收矩阵/证据，不由单个源码注释或能力位决定；平台/Provider 文档从矩阵派生（后续实施）。
  3. Phase 1 审计文档的 `DEP-01`/`PLG-IDL` 等不一致单独做受控文档修订（GAP-20），不改变 Phase 1 证据结论与 ledger 处置实质。
- **保留/不变量**：保留历史文档与决策证据链；不补写 Q1–Q239 未知目标；不把 Phase 2 建议直接写成 Vision/规范；不改变冻结契约 AC。
- **证据/验收要求**：Owner 批准独立 Vision；文档索引验证旧 Vision 非规范；能力声明与矩阵/证据一一对应（后续阶段）；Phase 1 修订只允许文档差异并有变更记录。
- **明确不做**：不选技术栈、不改变产品范围、不修改任何源码/能力位。
- **下一步**：OD-01/OD-02；Owner 审定文档框架后再授权内容写作。

## P-02 — 平台 × 能力 × Provider 验收矩阵与认证门禁

- **目标 AC/GAP**：AC-2/6/11；GAP-02、GAP-05、GAP-08、GAP-09、GAP-19（关联 GAP-03）。
- **问题边界**：缺统一矩阵/认证流程；WebView 参考屏为占位且 `native_view.rs:115-124` 存在 skip-as-pass；Web a11y/DOM bridge 与能力位不一致；平台能力文档漂移；历史设备记录未重测。
- **调整建议（架构层）**：
  1. 定义并冻结一个**能力矩阵格式**：平台 × 能力/Provider × 实现路径 × 支持状态（`Supported`/`Partial`/`Stub`/`Unsupported`/`Unknown`）× 证据（命令/测试结果/设备/日期/版本）× Owner/审批记录；每行只有绑定可复核证据才能标 Supported。
  2. 定义**真实 Provider 认证门禁**：缺失/未认证平台显式 `Unsupported` 或 `Evidence-Gap`，不能沿用/跳过测试冒充通过；测试 skip 必须保留为 skip/failure，不得 pass；缺口平台不阻塞其他平台真实 Provider 交付。
  3. 将占位/窄实现单列：`DomBridge`、Web a11y adapter、`web_default` 能力位、WebView 占位参考屏只能以 `Stub/Unsupported` 形态进入矩阵，待 ADR/PoC 决定替换或收敛。
- **保留/不变量**：保留 `gallery.rs:55-61` 的诚实占位检查并扩展其用途；保留 `floom-accuracy` 参考屏/评估资产；保留平台适配源码；不删除任何未批准资产。
- **证据/验收要求**：矩阵能解释每个 `Supported` 的真实 Provider/行为证据；skip/占位不出现在通过证据链；至少一个平台验证矩阵生成/校验流程（PoC，非本阶段）。
- **明确不做**：不选 WebView 库、不决定平台优先顺序、不修改测试/能力位/文档（本阶段）。
- **下一步**：OD-02/04；ADR-06 + CAP-01 PoC；`TEST-02`/`PLG-02`/`WEB-04` 须经 Owner+ADR 后实施。

## P-03 — Web DOM/CSS 主路径与 Canvas 混合边界

- **目标 AC/GAP**：AC-3；GAP-03、GAP-04（关联 GAP-02/09）。
- **问题边界**：Web 语义 UI 主路径 DOM/CSS 未实现，`DomBridge` stub，缺 DOM 语义/无障碍/契约测试；Web 默认能力位存在过宽/窄实现风险；现有 Canvas renderer 是现役资产。
- **调整建议（架构层）**：
  1. 明确 Web 双路径边界：**DOM/CSS 承载语义 UI 主路径**；**Canvas/WebGPU 保留给复杂绘制/特定场景**；定义两者合成、事件/无障碍/焦点/文本输入边界的最小架构契约（不选实现）。
  2. 以语义树/DOM 映射与行为契约测试为验收核心，先立 `Unsupported/Stub` 的真实状态，再做迁移；`DomBridge` 和 Web a11y 适配器按证据清理或替换，不沿用空壳能力位。
  3. Canvas 路径明确为迁移/特定场景保留，不把 Replace 主路径扩大为删除 `floom-renderer-web`。
- **保留/不变量**：`WEB-03` Canvas Keep；保留现有 Web runtime/输入/渲染源码为迁移参照；不把 Canvas 像素一致当作 DOM/CSS 主路径验收；不决定框架/CSS 语言/渲染库。
- **证据/验收要求**：PoC 需覆盖 DOM/CSS 语义路径与 Canvas 混合的边界场景、无障碍语义/键盘/IME 闭合证据、契约测试；矩阵中明确 Supported/Stub/Unsupported；本阶段仅提出要求。
- **明确不做**：不选 DOM 框架、CSS 方案、WASM 绑定工具或 WebGPU 方案；本阶段不改 Web 平台源码。
- **下一步**：OD-03；ADR-03 + PoC；`WEB-01/02/04` 仅在有批准后实施，`WEB-03` 保留。

## P-04 — 插件契约收敛：C ABI 迁移基础 → IDL 单一事实源 + 生成 + 隔离协议

- **目标 AC/GAP**：AC-4/5；GAP-06、GAP-07。
- **问题边界**：现有 `floom-native-ffi` C ABI/vtable、`floom-native` lifecycle 与 22 个静态可信插件是真实资产；但缺 IDL 单一事实源、绑定生成器、隔离执行域协议；22 个插件都有 `build.rs`+`cc` 原生产物。
- **调整建议（架构层）**：
  1. 把**现有 C ABI 明确为迁移 Backend/契约边界**而非废弃对象；在兼容边界内定义 IDL 单一事实源最终覆盖的接口、版本化/生成物与隔离域协议关系（机制由 ADR/PoC 决定）。
  2. 生成/绑定/隔离域分阶段：先验证相容路径与代表插件（不预设插件顺序，由 Owner OD-04 定范围），保持 22 插件可继续构建/运行；不做一次性全量重写。
  3. 隔离/信任等级与权限/审批/审计边界在架构上分账（见 P-05），不得把静态链接描述为沙箱；隔离执行域需真实安全边界证据。
- **保留/不变量**：保留 `floom-native-ffi`、`floom-native`、22 插件及现有 `native` 测试资产；保留 MVP 可信静态 Provider 路径；不删插件、不合并 workspace、不改变现有 C ABI 语义无语义证据。
- **证据/验收要求**：ADR-04 PoC 需验证 IDL→C ABI/绑定一致性与至少一个代表性迁移/兼容闭环、隔离协议与静态可信差别的安全边界证据；未批准前 ledger `PLG-03` 仍为 Needs ADR/PoC。
- **明确不做**：不选 IDL 语法/生成工具、隔离技术（进程/WASM/动态库等）、首批插件清单；本阶段不改 Cargo/源码。
- **下一步**：OD-04；ADR-04 + PoC；`NAT-01`/`PLG-01` 保留为迁移基础。

## P-05 — 信任/权限/审批/审计的执行边界模型

- **目标 AC/GAP**：AC-5/8/12；GAP-07、GAP-12、GAP-17（与 P-04/P-07 共享安全威胁模型）。
- **问题边界**：插件缺信任分级/权限/审批/审计/隔离，AI/DevTools 缺权限/范围/审批/审计/生产禁用；现有 loopback token/origin 只是本地传输守卫；静态插件未声称 sandbox。
- **调整建议（架构层）**：
  1. 在架构上定义统一“动作/风险边界”：区分只读观察、UI 交互、写文件/执行命令、原生/外部能力、生产暴露等风险等级，并明确每级需要的权限/范围/审批/审计与隔离要求——**只列维度，不选模型**。
  2. 将插件能力调用与 AI/DevTools 写执行放入同一威胁模型讨论，输出需 Owner 裁定的安全政策；要求生产构建对调试/写执行能力有显式禁用/批准机制（实现待 ADR/PoC）。
  3. 不允许以“静态编译/受信任代码”替代隔离声明；隔离执行域按平台能力分阶段，缺平台显式 Unsupported。
- **保留/不变量**：保留现有可信静态 Provider 路径与本地开发体验（loopback token/origin、MCP/Drive/verify）；保留现有错误/能力检查；不把 `SEC-01` 变成全平台立即隔离要求。
- **证据/验收要求**：安全 PoC/威胁模型需覆盖权限/审批/审计/生产禁用的证据要求与平台差异；任何 Supported 安全声明必须有真实边界验证；Owner 风险接受明确记录。
- **明确不做**：不选权限模型、认证协议、加密/隔离技术、审计存储格式；不修改现有安全代码或插件。
- **下一步**：OD-07（及 OD-04 插件范围）；安全 ADR-05/PoC；`SEC-01`/`PLG-03` 仍待批准。

## P-06 — 热重载分层交付边界

- **目标 AC/GAP**：AC-7/10；GAP-10、GAP-11、GAP-14（关联 GAP-13 的测量证据）。
- **问题边界**：keyed diff/watch/remount/carry_state 机制存在，但 CLI `--watch` 是重建重启、LiveTree 只读未回流 host；缺 UI/资源状态保留端到端交付、逻辑安全边界分类、原生重建/重启政策与验收。
- **调整建议（架构层）**：
  1. 明确三层边界：**第一层 UI/资源更新且保留状态**（含需保留/可重置状态清单）；**第二层逻辑热更新**只在可证明安全边界内（否则重建/重启）；**第三层原生代码**允许重建/重启。`--watch` 保持“hot restart”诚实命名，不得冒充第一层完成。
  2. 定义 host 与编辑/编译侧的状态契约：LiveTree 是否回流 host、按 key 重挂入口、carry_state 覆盖与失败回滚的架构边界（机制不选实现）。
  3. 为每层定义验收场景/测量边界（与 P-09 共用），未达 `<2s` 或失败必须显式报告，不静默放宽。
- **保留/不变量**：保留 `floom-hot-reload` keyed diff/watch、`remount`/`carry_state`（`HOT-01`）与现有回滚/dirty 测试；保留原生重建/重启为合法退路；不要求全语言逻辑热更新。
- **证据/验收要求**：ADR-07 PoC 需演示第一层状态保留对代表性组件/资源成立、回滚/不兼容边界、失败可见；明确逻辑分类安全证据缺口；本阶段不写实现。
- **明确不做**：不选热更新实现技术、快照/序列化格式、watch 工具、语言分类器；本阶段不改 CLI/hot-reload 代码。
- **下一步**：OD-06；ADR-07 + PoC；`DEV-01` 仍为 Needs ADR/PoC。

## P-07 — 统一 DevTools/Agent/Drive/MCP 契约与安全边界

- **目标 AC/GAP**：AC-8/12；GAP-12、GAP-17（与 P-05 共享威胁模型）。
- **问题边界**：Drive/DevTools/Agent/MCP 各自有协议/传输/工具适配；本地 loopback token/origin 已有资产；缺统一协议、移动/Web 设备认证、远端认证/权限/审批/审计/生产禁用。
- **调整建议（架构层）**：
  1. 先在架构上抽取共享的**能力/命令/诊断/错误/结果语义**与生命周期契约，明确各入口（CLI/Drive/DevTools/MCP/agent）是同一协议语义的适配器还是兼容子集；不要求本阶段选传输/编码。
  2. 明确桌面优先与移动/Web 设备认证的边界；远端连接必须认证、权限受限且生产禁用；本地 loopback 守卫保留但不当作完整安全模型。
  3. 机器可读项目模型/诊断/验证工具（`floom verify`、inspector、agent protocol）作为 AI-first 资产保留，写入/执行工具必须挂接 P-05 的权限/审批/审计政策。
- **保留/不变量**：保留现有 loopback token/origin、Drive 请求/响应、agent protocol 版本化、MCP 工具映射、inspector/gallery/verify 资产；不破坏本地开发闭环；不改变现有公共协议语义无语义证据。
- **证据/验收要求**：ADR-05 PoC 需验证一处共享契约跨入口一致性、权限/审批/生产禁用证据、设备认证缺口显式标注；安全边界不由本阶段宣称完成。
- **明确不做**：不选协议编码/RPC/HTTP、认证协议、token 格式、权限模型或远程部署方案；本阶段不改源码。
- **下一步**：OD-07；ADR-05 + 安全 PoC；`SEC-01`/`DEV-02` 等按批准推进。

## P-08 — Runtime 按需组合与默认依赖闭包治理

- **目标 AC/GAP**：AC-9；GAP-13、GAP-15（关联 GAP-21）。
- **问题边界**：已有 core runtime/feature graph/体积/内存/分配资产；但 facade 默认带入 `floom-editor`/`floom-tsx` + `swc_*` normal deps（`DEP-01` 偏差候选），`feature_graph.rs:51` 未断言，2.0 Runtime 服务注册/按需组合边界缺失。
- **调整建议（架构层）**：
  1. 先收敛 facade/依赖闭包边界：明确“headless/默认/按需 bundle”的边界不变量与公共 reexport 兼容策略，使编辑器/前端编译器等非默认需要的能力可显式选择且不隐性带入（`DEP-01` 统一处置口径，需 Owner+ADR）。
  2. 定义 2.0 Runtime 按需组合的服务边界概念：哪些基础能力常驻、哪些按需组合、如何用 feature graph/二进制大小/运行时成本证明无隐性依赖；不预设服务注册格式或实现。
  3. 保留 `floom-editor`、`floom-tsx`、swc 前端与现有公共 API 资产；不得用删 crate/降级功能换取体积。
- **保留/不变量**：保留现有 core/runtime/editor/TSX crates 与所有真实能力；保留 feature graph 与性能基线的审计价值；不直接修改 Cargo.toml/feature 名称在 Phase 2。
- **证据/验收要求**：ADR-09 PoC 需给出默认/按需闭包的依赖图证据（含公平的二进制/成本对比）、兼容/迁移路径与至少一条负例（隐藏依赖被检测）；未批准前 `DEP-01` 处置冲突由 GAP-20 统一记录。
- **明确不做**：不选 Runtime 框架、服务注册方案、依赖合并策略；本阶段不改依赖/feature/公共导出。
- **下一步**：OD-05；ADR-09 + feature/cost PoC；Phase 1 文档一致性由 P-12 单独处理。

## P-09 — 开发反馈测量协议

- **目标 AC/GAP**：AC-10/7；GAP-11、GAP-14。
- **问题边界**：有 `<2s` 目标和日志计时，但缺变化类型分类（UI/资源/逻辑/原生）、参考环境/场景矩阵、自动化测量、失败/未达标可见与中位数口径；`docs/performance.md` 的交互延迟不等同开发反馈。
- **调整建议（架构层）**：
  1. 定义开发反馈测量协议：变化类型 × 状态保留语义 × 场景/项目规模 × 参考环境与版本记录 × 指标/统计口径（如中位数） × 失败/未测报告；区分“改代码→窗口可见结果”和各运行性能指标。
  2. 将测量结果绑定到真实构建/运行链路与证据记录；`<2s` 保留为目标而非静默放宽，未达标/不适用类别如实显示（不把 `<2s` 无条件套用所有 Rust 原生修改）。
  3. 与 P-06 共享状态保留验收场景；与 P-02 的矩阵/证据机制共享“声明必须有证据”的原则。
- **保留/不变量**：保留现有计时日志、性能脚本/基线与 CLI 诊断工具；保留本机手工探针作为参考，但不得当自动验收；不隐藏失败结果。
- **证据/验收要求**：后续 PoC 需固定参考环境定义、测量命令/结果格式与可复现性证据；场景至少覆盖 UI/资源、逻辑、原生三类变更的区分；本阶段只提出协议框架。
- **明确不做**：不指定硬件型号/CI runner、不选基准框架、不修改 CLI/性能脚本；不承诺具体毫秒验收值。
- **下一步**：OD-06 确认口径；后续 `ADR-07`/测量 PoC（不在 Phase 2 执行）。

## P-10 — 共享语义/状态契约与跨平台行为/无障碍一致性验证

- **目标 AC/GAP**：AC-11；GAP-16、GAP-19（关联 GAP-08）。
- **问题边界**：共享 core/accessibility 语义/状态抽象与分散测试是强资产；缺统一跨平台行为/语义测试套件与 a11y 认证矩阵；平台能力文档/实现漂移；像素 golden 仅平台容差。
- **调整建议（架构层）**：
  1. 明确**共享应用语义/状态契约**与**平台原生呈现差异**的边界：行为/语义（焦点、键盘、输入、无障碍角色/名称/动作/状态、布局/状态约束）是跨平台一致性对象；像素不是一致性的验收门槛。
  2. 建立跨平台行为/语义测试套件与平台能力/无障碍矩阵的架构要求：用例按能力/平台/证据分层，支持平台子集和显式 Unsupported；与 P-02 矩阵联动，不把历史设备证据自动当当前通过。
  3. 收敛 `capabilities.rs`/platform 文档/桥接实现的漂移为单一矩阵来源，禁止用静态文档宣称无障碍支持先于真实 bridge/测试证据。
- **保留/不变量**：保留 `floom-core`/`floom-accessibility`/`floom-testkit`/platform 适配/现有语义测试；保留各平台原生呈现自由；不要求像素完全相同。
- **证据/验收要求**：ADR-11 PoC 需在代表性能力上演示共享用例跨至少两个平台/后端的行为/语义一致性及差异容忍/Unsupported 记录；a11y 语义需真实动作/名称/状态证据。
- **明确不做**：不选测试框架/设备农场/无障碍基线具体范围（由 Owner/ADR 定）；不在本阶段修改测试或平台实现。
- **下一步**：OD-02/04；ADR-11 + `SEM-01` PoC；`A11Y-01`/`TEST-01` 保留基础。

## P-11 — 供应链与多 workspace 构建耦合治理

- **目标 AC/GAP**：AC-13/9；GAP-21（关联 GAP-15）。
- **问题边界**：`deny.toml` 仅根图，plugins/floom-ui/floom-editor 独立 workspace/lock；36 个跨 target 重复包名、4 个 RUSTSEC ignore、22 插件 build.rs/cc 原生构建与平台 SDK 耦合、vendor fork path patch；缺统一供应链治理边界。
- **调整建议（架构层）**：
  1. 明确供应链检查的覆盖范围：根 + 三 satellite + vendor fork 的 lock/policy/advisory ignore 归属与风险接受流程；重复包名/多版本/构建脚本纳入可见台账，不直接合并或替换依赖。
  2. 将插件原生构建（`build.rs`/`cc` + 平台 SDK）视为跨平台构建边界的一部分，与 P-04 IDL/隔离协议协同评估，但不以治理为名破坏现有 22 插件构建/运行。
  3. 明确 vendor fork（`floem-winit`）的维护/升级/补丁边界归 ADR 决定，保留当前 fork 资产直到有证据的替代决策。
- **保留/不变量**：保留 4 个 workspace/独立锁结构与 `[patch]` 现状；保留 22 插件与现有构建路径；不自动接受/忽略安全通告，不把静态元数据审计当完整法律/供应链结论。
- **证据/验收要求**：ADR-08 需定义范围、例外审批与证据要求；后续工具 PoC 验证多 workspace/多锁覆盖；风险接受由 Owner 显式记录。
- **明确不做**：不合并 workspace、不替换/升级依赖、不改变 deny ignore 清单、不选 vendor 方案；本阶段无 Cargo 变更。
- **下一步**：OD-08/OD-09；ADR-08；`DEP-02`/`BLD-01` 仍为持续治理项。

## P-12 — 审计到决策的治理闭环与 Phase 1 文档一致性修订

- **目标 AC/GAP**：AC-13；GAP-18、GAP-20（与 P-01 文档治理关联）。
- **问题边界**：Phase 1 账本处置仍为未批准提案、未实施；`implementation-evidence.md` AC-9 与 ledger 的 `DEP-01` 处置口径不一致（Refactor vs Remove），AC-13 引用 `PLG-IDL` 而 ledger 行为 `PLG-03`；缺后续批准/实施/复核门槛。
- **调整建议（架构层）**：
  1. 为 ledger 处置建立“证据 → 建议 → Owner 决定/ADR/PoC → 实施 → 复核”的受控流程，处置状态与实际实现分离；任何 Replace/Remove 未经 `Required Approval` 不执行。
  2. 对 Phase 1 已提交文档做一次**单独受控一致性修订**（仅 GAP-20 所列问题），记录变更理由，不篡改历史审计证据；`DEP-01` 最终处置由 OD-05/ADR-09 决定后再统一。
  3. Phase 2 分析基线与后续 ADR/PoC 结果分开保存版本/批准记录；Q1–Q239 Unknown、Q240–Q253 E1 不作静默修改。
- **保留/不变量**：保留 Phase 1 审计五份文档证据链与既有处置（除经批准的文档一致性修订外不改）；不把 Phase 2 提交自动视为批准；不改变决策证据等级或实现状态。
- **证据/验收要求**：一致性修订需清单化 diff/说明与 Owner 审阅；后续每项 ADR/PoC/实施均有可追溯批准记录；GAP-18/20 关闭有文档/流程证据。
- **明确不做**：不实施任何 ledger 项、不决定 DEP-01/PLG-IDL 实际处置、不改源码/Cargo/CI；不自行裁定 OD。
- **下一步**：Owner 审阅 Phase 2 + OD-10 明确后续阶段范围/批准门；先决定是否授权 GAP-20 文档修订。

---

## 1. 建议优先级与依赖关系（不含排期承诺）

- **前置治理/不阻塞分析**：P-01（Vision/文档权威）、P-12（审计到决策/一致性）；两者低迁移成本，需 Owner 决定后才执行文档修订。
- **证据门禁基础**：P-02（能力矩阵/认证门禁）与 P-10（语义一致性）依赖 OD-02/04 的 MVP 范围，可并行定义格式/PoC，不要求先决定技术。
- **高影响架构主线**：P-03（Web DOM/CSS+Canvas）、P-04（IDL/隔离）、P-05/P-07（安全/协议）、P-06（热重载边界）、P-08（依赖/Runtime）、P-11（供应链）；每条都需独立 ADR/PoC 与 Owner 批准，不互相替代。
- **测量与验收**：P-09 与 P-06 共用场景；P-02/P-10 共用矩阵/证据；P-08 依赖 GAP-15 的口径统一。

## 2. 建议明确不做（防止越权）

- 不把任何 P-* 转成对 Phase 1 ledger 的自动修改；`Keep/Refactor/Replace/Remove` 的实际变更须走 `Required Approval`。
- 不将“建议 Refactor/Replace”理解为选定了 React/Angular/Vue、DOM diff 库、CSS 方案、IDL 语法、WASM/插件沙箱、OAuth/mTLS、权限模型、状态热更新技术或任何第三方库。
- 不修改产品源码、Cargo.toml/Cargo.lock、CI workflow、测试、平台能力声明或脚本；不运行 build/test/bench/设备验证。
- 不自行补写 Q1–Q239 的 Unknown 答案，不把 Q240–Q253 E1 提升为已实现或改变决策等级。
