# Phase 2 — AC-1–AC-13 架构对账矩阵

> 输入：`docs/architecture-2.0/phase-1-audit/implementation-evidence.md`、`keep-refactor-replace-remove-ledger.md`、`dependency-audit.md`、`workspace-inventory.md`。
> 契约：`docs/architecture-2.0/architecture-contract-draft.md` §3.1–§3.13（Frozen v1）。
> 口径：本表只做证据归并与架构对账，**不实施重构、不批准任何处置、不做技术选型**。`Existing/Partial/Stub/Missing/Evidence-Gap` 与 `Aligned asset/Transitional gap/Deviation candidate/Governance gap/Unverifiable` 的定义见 `README.md` §3。

## 0. 总览

| AC | 主题 | Phase 1 证据主索引 | Phase 2 能力分类结论 | 合同匹配判断 | 迁移成本 | 下一道门槛 |
|---|---|---|---|---|---|---|
| AC-1 | 独立 2.0 Vision | `phase-1-audit/implementation-evidence.md` AC-1；`docs/vision.md:1-60`；无独立 2.0 Vision | `Missing`（独立 Vision）+ `Existing`（旧文档历史资产） | `Governance gap`（旧规范文本与 AC-3/4/5 冲突） | `Low`（文档/治理） | `OD-01`；Vision Owner 批准；`DOC-01` 规范角色替换 |
| AC-2 | 契约优先与真实能力 | `implementation-evidence.md` AC-2；`gallery.rs` 占位检查；`capabilities.rs` web 能力；`accessibility.rs` 能力位 | `Partial`；缺冻结验收矩阵；存在 `Stub`/窄实现风险 | `Deviation candidate`（能力位先于真实 DOM/验收证据） | `Medium`（验收治理+声明修正） | `OD-02`/`OD-03`；`CAP-01`；`ADR-06` |
| AC-3 | Web DOM/CSS 主路径 + Canvas/WebGPU | `implementation-evidence.md` AC-3；`floom-platform-web/src/lib.rs:79-88,278-283`；`floom-renderer-web/src` | DOM/CSS 主路径 `Missing`；`DomBridge` `Stub`；Canvas `Existing` | `Deviation candidate`（主路径未建且有 stub/能力位风险）；Canvas 过渡资产合法保留 | `High` | `ADR-03` + PoC；`WEB-01/02/04` 需批准；保留 `WEB-03` |
| AC-4 | Plugin IDL/绑定/隔离域协议 | `implementation-evidence.md` AC-4；`floom-native-ffi/src/lib.rs:1-64`；22 plugins + `build.rs` | 手写 C ABI/静态插件 `Existing`（MVP 资产）；IDL/生成器/隔离协议 `Missing` | `Transitional gap`（合同允许 C ABI 作为迁移 Backend；缺少 IDL 事实源） | `High`（生成链/22 插件兼容） | `ADR-04` + PoC；`PLG-03`；`OD-04` |
| AC-5 | Plugin 执行与信任分级、非沙箱声明 | `implementation-evidence.md` AC-5；22 个插件 `Cargo.toml`/`build.rs`；无权限/隔离域证据 | 静态可信 Provider 链路 `Existing/Partial`；信任分级/隔离 `Missing` | `Transitional gap`（MVP 可信闭环允许）；未发现把静态链接称 sandbox 的声明 | `High`（隔离域/平台能力） | `ADR-04`/安全 PoC；`PLG-03`；`SEC-01`；`OD-04`/`OD-07` |
| AC-6 | WebView/Native 能力矩阵与真实 Provider 认证 | `implementation-evidence.md` AC-6；`floom-plugin-webview/tests/native_view.rs:115-124`；`gallery.rs:55-61`；`capabilities.rs` | 原生 arms `Partial`；参考屏/占位 `Stub`；skip-as-pass 测试 `Stub`；认证矩阵 `Missing` | `Deviation candidate`（skip-as-pass/占位不可作为支持证据）+ `Evidence-Gap` | `High`（真实设备/Provider） | `CAP-01`；`ADR-06`；`TEST-02`/`PLG-02`；`OD-02`/`OD-04` |
| AC-7 | 热重载边界/状态保留 | `implementation-evidence.md` AC-7；`floom-hot-reload`/`diff.rs`/`watch.rs` 测试；`cli/main.rs:57`；`run_app.rs:220-261` | keyed diff/remount/carry_state `Existing`（机制）；CLI 状态保留端到端 `Missing/Partial`；logic/native 分类 `Missing` | `Transitional gap`/`Governance gap`（机制层合法；`--watch` 已诚实标为重启用，不得等同 AC-7 目标） | `Medium–High`（接线+测量+状态覆盖） | `ADR-07` + PoC；`DEV-01`；`OD-06` |
| AC-8 | 统一 DevTools 协议与远端安全 | `implementation-evidence.md` AC-8；`drive/server.rs:161,279-288`；`devtools/transport.rs:90-146,447`；`mcp/src/lib.rs` | loopback 协议/MCP `Partial/Existing`；统一协议/设备认证 `Partial/Missing`；远端权限安全 `Missing` | `Transitional gap`（桌面/本地先行符合合同）；安全边界未完成 | `Medium–High`（多入口协议归一与安全） | `ADR-05` + PoC；`SEC-01`；`OD-07` |
| AC-9 | Runtime 按需组合与成本证据 | `implementation-evidence.md` AC-9；`feature_graph.rs:51-146`；`floom/Cargo.toml:115,123`；`floom-tsx/Cargo.toml:20-22` | Feature Graph/预算 `Partial`；服务注册/按需组合 `Missing`；`DEP-01` 默认依赖泄漏 `Deviation candidate` | `Deviation candidate`（scoped default dependency closure 违反无隐性依赖目标） | `Medium`（DEP-01 边界）→`High`（Runtime 服务组合） | `ADR-09` + feature/cost PoC；`DEP-01`；`OD-05` |
| AC-10 | 开发反馈测量与 `<2s` 诚实报告 | `implementation-evidence.md` AC-10；`developer-experience.md:16,30-40,128`；`run_app.rs:220-261`；`docs/performance.md` | 目标/日志 `Partial`；变化分类/参考环境/自动测量 `Missing` | `Transitional gap`（目标存在但未度量）；不能把热点日志当验收 | `Medium`（测量协议+参考环境） | `ADR-07`；`DEV-01`；`OD-06` |
| AC-11 | 跨平台共享语义/状态与行为测试 | `implementation-evidence.md` AC-11；`floom-accessibility/src/lib.rs:2-22`；host semantics 测试；各平台 tests | 共享 core/semantics/testkit `Existing`；统一跨平台行为/语义套件 `Missing`；平台能力漂移 `Evidence-Gap` | `Transitional gap` + `Evidence-Gap`（不要求像素相等） | `Medium–High`（矩阵/设备/容差策略） | `ADR-11` + PoC；`SEM-01`；`CAP-01` |
| AC-12 | AI-first 权限/范围/审批/审计 | `implementation-evidence.md` AC-12；`mcp/src/lib.rs`；`verify --host`；`devtools/transport.rs` | 机器接口/CLI 验证 `Partial/Existing`；权限/范围/审批/审计/生产禁用 `Missing` | `Coverage gap`（能力状态：安全能力缺失；未发现冒充完整安全模型的证据，若后续发现过宽宣称则升为 `Deviation candidate`） | `High`（跨多个入口与生命周期） | `ADR-05` + 安全 PoC；`SEC-01`；`OD-07` |
| AC-13 | 源码审计与选型治理 | `implementation-evidence.md` AC-13；`phase-1-audit/*`；`architecture-contract-freeze.md` | 审计交付/账本 `Existing`（文档治理资产）；处置实施 `Missing`；治理一致性 `Governance gap` | `Governance gap`（证据账本存在少量 ID/处置不一致；未批准不实施） | `Low–Medium`（文档治理） | Phase 2 Owner 审阅；`GAP-20`；后续 ADR/PoC 受控 |

---

## AC-1 — 独立 Floom 2.0 Vision 的效力与历史基线

- **契约要求（摘要）**：建立独立 2.0 Vision；继承性能、低资源、开发体验、AI-first、正确性、安全、无障碍；废止与 2.0 冲突的 1.x 非目标，旧文档保留为历史基线。契约本身不填入 Q1–Q239 的未知目标或数值。
- **Phase 1 证据映射**：
  - `docs/vision.md:1-12` 仍是 1.x 目标/baseline；`:26-40` 是 1.0 收尾快照；`:49-60` 将 WebView、CSS 样式层等列为非目标，与 AC-3/4/5 冲突（`Documentation`）。
  - `docs/architecture-2.0/architecture-contract-draft.md` §3.1 已规定独立 Vision 与历史基线边界；`docs/decisions/floom-2.0-decision-ledger.md:17-45` 记录 Q240–Q253 与 AC 归属（`Documentation`）。
  - 未找到独立 2.0 Vision 成稿（`Missing`）。
- **能力分类**：`Missing`（2.0 Vision 交付物）；旧文档为 `Existing` 历史资产，但规范角色需替换。
- **合同匹配/偏差**：`Governance gap` + `DOC-01` 规范角色 Replace 候选；没有证据可自行补写 Vision 目标数值。
- **依赖/架构约束**：无代码依赖；下游文档、能力矩阵、验收阈值、平台承诺和优先级都不得以旧非目标作为 2.0 规范依据。
- **迁移成本**：`Low`（文档/治理），但 Owner 决策是内容合法性的前提。
- **下一步**：Owner 裁定 `OD-01`；形成独立 2.0 Vision（内容由 Owner 批准）；随后按 `DOC-02` 同步现状/历史标记，不删除旧文档。

## AC-2 — 契约优先、MVP 真实能力、禁止空实现/占位冒充

- **契约要求（摘要）**：长期契约可完整先行，但 MVP 只实现真实需要能力；禁止空实现、占位接口、固定返回、硬编码演示或虚假能力声明冒充支持；任何 Supported/Implemented 必须有真实实现和验收证据。
- **Phase 1 证据映射**：
  - 正面：`docs/architecture-2.0/architecture-contract-draft.md` 区分 AC 目标与待 ADR/PoC 机制；`crates/system/floom-accuracy/tests/gallery.rs:55-61` 明确检查 WebView 占位标签是“诚实占位”（`Test`/`Documentation`）。
  - 风险：`crates/platform/floom-platform-web/src/accessibility.rs:1-16,27-55` 声明四类 a11y 能力位，但注释明确 DOM bridge 未接线且 `perform_action` 不可用（`Source`）；`crates/platform/floom-platform-web/src/lib.rs:79-88` 的 `DomBridge` 是 stub（`:278-283` 仅自测）；`crates/platform/floom-platform/src/capabilities.rs:124-135` 的 web 默认能力包含 `NATIVE_VIEW` 等，且 `:19` 与 desktop a11y 动态加位存在文档漂移（`Source`）。
  - 缺口：没有冻结的 capability/acceptance matrix 或“无实现不得 Supported”门禁（`Missing`）。
- **能力分类**：整体 `Partial`；存在 `Stub`/窄实现能力位风险；缺验收矩阵 `Missing`。
- **合同匹配/偏差**：`Deviation candidate`——能力位先于真实实现/证据可能构成虚假支持风险；是否面向用户公开、影响范围多大需 `CAP-01`/Owner 进一步确认。
- **依赖/架构约束**：能力声明必须与平台/Provider/验收证据分离；不把 Web form element/窄 `TextInput` 解释直接扩展为完整 `NATIVE_VIEW`/DOM 语义路径；验收矩阵不能由本阶段选型。
- **迁移成本**：`Medium`（治理门禁 + 声明收敛 + 契约测试；不是重写核心）。
- **下一步**：`OD-02`（MVP 能力范围）→ `ADR-06`/`CAP-01` 定义矩阵与证据门槛；`PLAT-03`/`DOC-02` Refactor；`WEB-04` 替换需 `ADR-03`/PoC；不要把占位屏或 stub 当 Supported。

## AC-3 — Web Renderer 主路径 DOM/CSS + Canvas/WebGPU 复杂绘制

- **契约要求（摘要）**：Web 语义 UI 主路径是 DOM/CSS，Canvas/WebGPU 负责复杂绘制；保留现有 Canvas Backend 作为过渡/特定场景；具体 API/分层/迁移与契约测试待 ADR/PoC。
- **Phase 1 证据映射**：
  - `crates/platform/floom-platform-web/src/lib.rs:79-88,278-283`：`DomBridge` 是 stub，无 DOM/CSS 语义树桥接/生产调用（`Source`）。
  - `crates/platform/floom-platform-web/src/accessibility.rs:1-16,27-55`：DOM bridge 未接线，a11y 动作不可用但声明能力位（`Source`）。
  - `crates/render/floom-renderer-web/src`：存在 CPU scene rasterizer + canvas blit 与 `tests/{web_pixels,web_presenter}.rs`，属现役 Canvas 资产（`Source/Test`）。
  - `crates/platform/floom-platform/src/capabilities.rs:124-135`：web 默认能力位未证明 DOM 主路径闭环（`Source`）；`docs/vision.md:49-60` 仍把 CSS 列为非目标（`Documentation`，AC-1 冲突）。
  - 未找到 DOM/CSS 主路径契约测试、语义到 DOM 映射实现或无障碍 DOM 验证（`Missing`）。
- **能力分类**：DOM/CSS 主路径 `Missing`；`DomBridge` `Stub`；Web a11y 适配器 `Stub/Partial`；Canvas 渲染器 `Existing`。
- **合同匹配/偏差**：主路径缺口为 `Deviation candidate`（连同能力位/ stub 风险）；Canvas 保留方向明确为 `Aligned asset`，**不得**把 Canvas 后端并入 Replace。
- **依赖/架构约束**：`wasm-bindgen`/`js-sys`/`web-sys`/`web-time` 仅在 wasm32；`floom-platform-web` 现为 canvas+overlay 路径；与 DOM/CSS 主路径的输入、IME、文本、无障碍、布局边界未定义；Web 任务不阻塞其他平台（AC-6）。
- **迁移成本**：`High`（新主路径、语义树/DOM 映射、a11y、输入/IME 合成、契约测试、与 Canvas 混合呈现及兼容迁移）；不能以“删 Canvas”实现。
- **下一步**：`WEB-01` 主路径替换提案经 Owner+ADR+PoC（`ADR-03`）；`WEB-02` stub 小范围清理与 `WEB-04` a11y 适配器替换同批评估公共 API；`WEB-03` Canvas 保留；`OD-03` 明确 Web 在 MVP 的交付承诺/优先级（不改 AC-3 方向）。

## AC-4 — Plugin IDL 单一事实源、生成 C ABI/绑定/隔离协议

- **契约要求（摘要）**：Plugin IDL 是契约事实来源；由 IDL 生成 C ABI、语言绑定和隔离执行域协议；现有 C ABI 作为 Backend 逐步迁移；IDL 语法/工具/版本策略/支持语言待 ADR/PoC。
- **Phase 1 证据映射**：
  - `crates/native/floom-native-ffi/src/lib.rs:1-64` 定义手写 `NativeViewProvider` C ABI/vtable/`NativeCapabilities`；`crates/native/floom-native` 有 participant/provider/lifecycle 与 `tests/{c_layout,c_vtable,contract,negotiation,pool}.rs`（`Source/Test`）。
  - `crates/ecosystem/plugins/*` 共 22 个插件，全部带 `build.rs`+`cc` 原生构建；`docs/plugins.md` 记录现有手写插件体系（`Source/Documentation`）。
  - 全仓未找到插件 IDL 文件、parser/generator、生成绑定产物或隔离域协议实现（`Missing`；Phase 1 搜索结论）。
- **能力分类**：手写 C ABI/静态插件生态 `Existing`（MVP 可保留资产）；IDL/生成器/隔离域协议 `Missing`。
- **合同匹配/偏差**：`Transitional gap`。合同明确允许现有 C ABI 作为迁移 Backend，因此当前不是必须立刻推翻的偏差；缺 IDL 事实源是目标缺口。
- **依赖/架构约束**：22 个插件依赖 `cc`/多平台原生 SDK；跨 `floom-native-ffi`/`floom-native`/22 插件/生成链；需兼容现有 C ABI、版本化、线程/生命周期语义；不得把静态链接当隔离。
- **迁移成本**：`High`（IDL 覆盖范围、生成器与绑定一致性、22 插件逐个兼容/迁移、跨平台原生构建与测试，且不可破坏可信 MVP 插件）。
- **下一步**：`ADR-04` + `PLG-03` PoC（先定义范围与兼容路径，不选 IDL 语法/工具）；`NAT-01` 保留为迁移基础；`OD-04` 明确首批必须兼容/认证的插件范围与 WebView 优先级。

## AC-5 — Plugin 执行与信任分级、隔离域分阶段、静态链接≠沙箱

- **契约要求（摘要）**：按信任等级/风险分级；MVP 先验证可信 Provider 闭环；隔离执行域按平台能力分阶段；禁止把静态链接称为沙箱，隔离必须有真实安全边界证据。
- **Phase 1 证据映射**：
  - 22 个插件均为 opt-in Rust crate + 原生胶水，经编译期静态组合；根 workspace 默认不链 ecosystem plugins（`Source`/`dependency-audit.md` §5）。
  - 现有插件有各自错误/能力检查，但没有统一信任分级、权限申明、审批、审计日志或运行时隔离域；全仓未发现将静态链接称 sandbox 的声明（`Source/Missing`）。
  - 插件原生能力依赖 OS API（相机/位置/存储等），平台能力覆盖不同；`floom-plugin-webview` 的缺平台分支为拒绝/不支持（`Source/Partial`）。
- **能力分类**：可信静态 Provider 闭环 `Existing/Partial`；信任分级/隔离执行/统一权限审计 `Missing`。
- **合同匹配/偏差**：`Transitional gap`（MVP 可信路径先行符合 AC-5 方向）；若未来声明“沙箱”则成为偏差，当前未发现。隔离域不是 MVP 立即全平台承诺。
- **依赖/架构约束**：22 个 `build.rs`/`cc` 原生构建与平台 SDK 是隔离域/绑定迁移的耦合面；移动/桌面/鸿蒙对进程、动态库、WASM 等隔离边界的平台能力不同（本阶段不选技术）；需与 `PLG-03` 的隔离域协议、`SEC-01` 权限模型协同。
- **迁移成本**：`High`（跨平台安全边界、威胁建模、插件迁移/兼容与证据认证）。
- **下一步**：`ADR-04`（IDL/隔离域协议）+ 后续安全 PoC；`PLG-03`/`SEC-01` Needs ADR/PoC；`OD-04` 确认 MVP 可信插件边界；`OD-07` 确认 AI/DevTools/权限风险政策（与 AC-12 共享）。

## AC-6 — WebView / Native Composition 能力矩阵与真实 Provider 认证

- **契约要求（摘要）**：建立平台能力矩阵；能力只按真实 Provider 认证开放并可追溯；缺失/未认证明确 `Unsupported`；一个平台缺口不冒充全平台结论，也不阻塞其他平台真实 Provider 交付。
- **Phase 1 证据映射**：
  - `crates/ecosystem/plugins/floom-plugin-webview` 有 macOS/iOS/Linux/Windows 等原生 arms 与平台拒绝分支（`Source/Partial`）；但 `crates/ecosystem/plugins/floom-plugin-webview/tests/native_view.rs:115-124` 在缺主线程/平台时打印 `SKIP` 并**通过**（skip-as-pass，`Test` 误导语义）。
  - `crates/system/floom-accuracy/src/screens.rs:80,130,134-143,264-276` 与 `crates/system/floom-accuracy/tests/gallery.rs:55-61`：WebView 参考屏是 `"External content placeholder."`，测试明确断言占位（`Stub/Test`）。
  - `crates/platform/floom-platform/src/capabilities.rs:19,23,124-135` 与 `crates/platform/floom-platform-desktop/src/winit_backend.rs:806-807`：a11y 文档/动态位漂移，web default 位可能过度声明（`Source`）。
  - 缺平台 × 能力 × Provider × 证据的统一矩阵与真实设备认证（`Missing/Evidence-Gap`）。
- **能力分类**：原生 WebView arms `Partial`；参考屏 `Stub`；skip-as-pass 测试语义 `Stub/Misleading`；认证矩阵 `Missing`；各平台真实 Provider 结果 `Evidence-Gap`。
- **合同匹配/偏差**：`Deviation candidate`（skip-as-pass 与占位不能作为支持证明；能力位与实际不符风险）+ `Evidence-Gap`（历史设备记录未在本阶段重测）。
- **依赖/架构约束**：`floom-plugin-webview` 依赖各平台 WebView/原生 SDK（macOS/Windows/Linux 等）；TUI/Web/OHOS/Android 等平台能力不同；跨平台 CI 不能替代真实设备；平台缺口必须独立记录，不阻塞其他平台。
- **迁移成本**：`High`（逐平台真实 Provider/设备认证、能力矩阵流程、占位/假通过清理、平台适配修复）。
- **下一步**：`CAP-01`/`ADR-06` 定义矩阵与验收格式；`TEST-02` 去除 skip-as-pass 语义、`PLG-02` Refactor（`Owner+ADR+PoC`）；`OD-04` 明确 WebView/Provider MVP 覆盖平台与可接受 `Unsupported` 清单；不得在本阶段声称任何 Provider 已认证。

## AC-7 — 热重载边界：UI/资源状态保留优先，逻辑分类，原生重建/重启

- **契约要求（摘要）**：首个真实交付边界是 UI/资源更新与状态保留；逻辑热更新按可证明安全边界分类；原生代码允许重建/重启；现有重启式 `--watch` 不得等同状态保留热重载；实现机制/分类器/快照格式待 ADR/PoC。
- **Phase 1 证据映射**：
  - `crates/devtools/floom-hot-reload/src/{lib.rs,diff.rs,watch.rs}` 有 `NodeKey`/`UiPatch` keyed diff、watch mtime 轮询与 `tests/hot_reload.rs`（状态/键保持、重命名不保留、回滚、dirty、子树删除）和 `watch.rs` 测试（`Source/Test`，未运行）。
  - `crates/app/floom-app/src/lib.rs:1874,1889` 有 `remount`/`carry_state_from`；widgets `carry_state.rs` 测试存在（`Source/Test`）；`crates/app/floom/src/lib.rs:374` 有 `run_desktop_software_watched`（`Source`）。
  - `docs/developer-experience.md:30-40` 明确 `floom run --watch` 是文件级重启、状态丢失、LiveTree 仅只读镜像未回流 host；`crates/app/floom-cli/src/main.rs:57` 与 `run_app.rs:220-261` 显示 watch 是重建/重启并打印计时（`Source/Documentation`）。
- **能力分类**：keyed diff/remount/carry_state 机制 `Existing`；端到端 UI/资源状态保留 `Partial/Missing`（两棵树未接线）；logic/native 安全边界分类 `Missing`；当前 `--watch` 重启路径 `Existing`（明确非 AC-7 目标态）。
- **合同匹配/偏差**：`Transitional gap` + `Governance gap`。`--watch` 已被文档诚实标记为 hot restart，不构成“假称状态保留”；但若产品或文档把它当状态保留热重载即构成偏差。
- **依赖/架构约束**：host runtime/WidgetHost 与 CLI watch/runner 的边界；LiveTree 只读镜像与 host 两棵树关系未定；carry_state 覆盖范围有限；logic 热更新需要编译器/模块/安全边界证据（本阶段不选技术）；native 重建/重启必须保留为退路。
- **迁移成本**：`Medium–High`（把机制接到 CLI/runner、定义并验证状态保留范围、跨组件重建/回滚、逻辑分类安全 PoC；首个 MVP 若仅做 UI/资源可分期降低）。
- **下一步**：`ADR-07` + 状态保留 PoC；`DEV-01` Needs ADR/PoC/A Owner；`HOT-01` Keep；`OD-06` 批准首个交付边界与必须保留的 UI/资源状态清单/验收场景；不要重写 keyed diff 机制。

## AC-8 — DevTools 统一协议、桌面优先、设备认证与远端安全

- **契约要求（摘要）**：先稳定统一协议与桌面端；移动/Web 按设备认证扩展；远端访问必须认证、权限边界、生产禁用；具体协议/身份/权限粒度待安全 PoC 与 ADR，不自行发明端口/令牌/权限列表。
- **Phase 1 证据映射**：
  - Drive：`crates/app/floom-app/src/drive.rs:114` Driver、`src/drive/server.rs:31` `enum Request`、`:161` serve、`:279-288` loopback TCP bind；`tests/{drive,drive_server}.rs` 存在（`Source/Test`）。
  - DevTools：`crates/devtools/floom-devtools/src/transport.rs:2,90-146,192-219,447` loopback-only bind、每会话 token、origin 检查；`tests/standalone.rs` 覆盖部分 loopback/token/origin/protocol（`Source/Test`）。
  - Agent：`crates/system/floom-accuracy/src/agent/{protocol.rs:15-52,transport.rs:10,35-79,109-147,189}` loopback + dev token；`tests/agent_loopback.rs` 等（`Source/Test`）。
  - MCP：`crates/app/floom-mcp/src/lib.rs:24-35,84-168` 将 MCP tool call 映射到 Tap/TypeText 等；不启动 app（`Source/Documentation`）。
  - 未找到统一跨入口协议规范、权限/审批/审计/远端认证/生产禁用开关（`Missing`）；移动/Web 只存在历史平台记录（`Evidence-Gap`）。
- **能力分类**：本地 loopback 协议/工具 `Partial/Existing`；统一协议与设备认证 `Partial/Missing`；远端安全/权限/生产禁用 `Missing`。
- **合同匹配/偏差**：`Transitional gap`（本地/桌面优先符合 AC-8 推进顺序）；安全边界未完成；不能把 loopback token/origin 当作完整的 AC-8/AC-12 权限模型。
- **依赖/架构约束**：Drive/DevTools/Agent/MCP 目前是多入口/适配器；共享传输与请求语义、平台能力矩阵、UI/CLI/MCP 生命周期；移动/Web 需要设备认证；安全机制不能由本阶段选协议或 token 设计。
- **迁移成本**：`Medium–High`（统一协议抽象、跨入口能力/错误语义、远端认证与权限/审计、生产禁用验证、设备认证矩阵）；桌面 MVP 可先收敛本机入口。
- **下一步**：`ADR-05` + 安全 PoC；`SEC-01`/`DEV-02`/`APP-01` 关联；`OD-07` 明确权限/审批/遥感风险政策与 MVP 远程范围；本阶段不决定认证/授权技术。

## AC-9 — Runtime 按需组合与 Feature Graph/二进制/运行成本证据

- **契约要求（摘要）**：最小 Runtime 按需组合服务；用 Feature Graph、二进制大小和运行时成本证明无隐性依赖；按平台裁剪不等于证明无隐性依赖；服务清单/格式/阈值待 ADR/PoC。
- **Phase 1 证据映射**：
  - `crates/app/floom/tests/feature_graph.rs:13-18,36,43,51,93,111,129,146`：通过 `cargo tree` 对 headless/默认及 desktop/GPU/software/devtools bundle 做断言；但 `:51 default_features_are_headless_and_backend_free` 未断言 `floom-editor`/`floom-tsx`/`swc`（`Test` 源码存在，未运行）。
  - `crates/app/floom/Cargo.toml:115,123` 默认依赖含 `floom-editor`、`floom-tsx`；`crates/frontend/floom-tsx/Cargo.toml:20-22` 普通依赖 `swc_ecma_parser = "=43.0.0"`、`swc_ecma_ast = "=27.0.0"`、`swc_common = "=24.0.0"`，与 `floom-tsx/src/lib.rs:1-12` 的 build-time-only 注释及 AC-9 冲突（`Source`）。
  - `crates/app/floom/src/lib.rs:57-160` reexport 面（含 editor/tsx）存在；`crates/core/floom-runtime-core/src/lib.rs:12-26` 有 arena/dirty/event/scheduler 基础；未找到 2.0 服务注册/按需组合边界的实现证据（`Missing`）。
  - `docs/performance.md:12-25` 有体积基线/资源门禁/预算脚本证据，但单机基线、部分本地/CI 范围限制（`Documentation/Test/CI`）。
- **能力分类**：Runtime 核心/预算与 feature graph `Partial/Existing`；默认依赖隔离 `Deviation candidate`（`DEP-01`）；2.0 按需服务组合/成本证据 `Missing/Partial`。
- **合同匹配/偏差**：`Deviation candidate`（明确隐藏依赖泄漏：默认 facade → editor/tsx → swc normal deps）；但修复是依赖边界/feature 治理，**不删除 `EDIT-01`/`FRONT-02`**。
- **依赖/架构约束**：根/三个 satellite 独立锁文件与 `[patch]`、公共 facade reexports、feature 命名与公共 API 兼容；`floom-editor`/`floom-tsx` 是真实资产；`swc_*` 精确版本与正常依赖 kind 需要边界重构决策；feature graph 测试需扩展但不指定新工具。
- **迁移成本**：`Medium`（DEP-01 依赖边/feature 边界与公共 API 兼容、feature graph 断言、二进制/成本复测）；`High`（若要做完整 Runtime 服务组合/全平台成本证明）。
- **下一步**：`ADR-09` + feature/cost PoC；`DEP-01` 处置需 Owner+ADR（公共 feature/API 影响）；`OD-05` 明确兼容策略；不是本阶段改 Cargo.toml。

## AC-10 — 开发反馈测量：变化类型区分、参考环境/场景与 `<2s` 如实报告

- **契约要求（摘要）**：区分 UI、资源、逻辑、原生变更；定义参考环境与场景；保留 `<2s` 目标并如实报告未达标；不把 `<2s` 无条件套用于所有 Rust 修改，不隐藏未达标结果。
- **Phase 1 证据映射**：
  - `docs/developer-experience.md:16,20-35,40,128`：目标“改一行两秒内看见结果”，`:128` 明确 `文件改动 → 窗口重绘 ≤ 2 s（--watch，中位）`；同时说明 `--watch` 当前重启/login 已知限制（`Documentation`）。
  - `crates/app/floom-cli/src/run_app.rs:220-261`：watch/restart 循环记录 detect/debounce/rebuild/relaunch 等计时日志，但无自动化测量、无参考环境/版本记录、无中位数/失败报告（`Source`）。
  - `docs/performance.md` 的 P9/P10/P11 是帧预算/首帧/点击延迟，不等同开发反馈 `改代码→看见结果`；`scripts/manual/probe-frame-budget.sh` 等是手工探针；未找到自动 `<2s` 测量（`Documentation/Source`）。
- **能力分类**：目标/计时日志 `Partial`；变化类型矩阵、参考环境、自动测量/失败报告 `Missing`。
- **合同匹配/偏差**：`Transitional gap`；当前没有宣称 `<2s` 已达成，故不构成“虚假达标”，但不得把日志计时当验收。
- **依赖/架构约束**：CLI watch/runner、hot reload 机制、平台设备/硬件差异、测量环境固定；与 AC-7（状态保留边界）、AC-9（成本证据）共享证据要求。参考环境具体配置/场景矩阵待 ADR/ Owner。
- **迁移成本**：`Medium`（定义并运行测量协议/参考环境/报告格式；若要求跨平台/多机型则更高）。
- **下一步**：`ADR-07` 与 `DEV-01`；`OD-06` 批准参考环境与验收场景/失败报告口径；后续授权 PoC 不预设技术实现。

## AC-11 — 跨平台共享语义/状态契约与行为/语义测试（非像素相等）

- **契约要求（摘要）**：平台间共享应用语义、状态与契约；允许原生呈现差异；验证以行为和语义测试为主；不要求像素完全一致，不允许各平台独立设计业务逻辑；格式/测试套件/无障碍基线待 ADR/PoC。
- **Phase 1 证据映射**：
  - 共享契约：`crates/core/floom-core`（Widget/Element）、`floom-types`、`floom-runtime-core`、`floom-accessibility/src/lib.rs:2-22` 语义树/动作/适配器 ABI；`crates/app/floom-app/src/lib.rs:3568,4790-4802` 语义节点构建/刷新；`floom-testkit` headless 驱动（`Source/Test`）。
  - 已有分散测试：`crates/app/floom-app/tests/{semantics,interaction,native}.rs`、`crates/core/floom-accessibility/tests/semantics.rs`、各平台 tests；`floom-snapshot`/renderer 像素基线为平台容差而非跨平台像素相等（`Test/Documentation`）。
  - 平台能力/语义漂移：`crates/platform/floom-platform/src/capabilities.rs:19,23,124-135` 与 `crates/platform/floom-platform-desktop/src/winit_backend.rs:806-807`；文档 a11y/平台声明与实现不完全一致（`Source`）。
  - 未找到单一跨平台语义/行为契约套件与统一 a11y 语义矩阵在 CI 中逐平台运行（`Missing/Evidence-Gap`）。
- **能力分类**：核心语义/状态抽象与 host semantics `Existing`；分散测试 `Partial`；统一跨平台套件/a11y 矩阵 `Missing`；平台能力/设备结果 `Evidence-Gap`。
- **合同匹配/偏差**：`Transitional gap`（共享 core 与部分语义测试已存在）；`Evidence-Gap`（不能从历史 gate 或像素 golden 推断语义一致）；无证据显示各平台独立业务逻辑（不做推断）。
- **依赖/架构约束**：各平台渲染/原生控件/IME/a11y bridge 能力差异；测试 runner/设备/容差/平台矩阵；不能强制像素相等；与 `CAP-01` Provider 认证、`SEC-01`/`PLG-03` 平台能力无关部分可并行。
- **迁移成本**：`Medium–High`（定义共享语义契约测试/容差与平台子集、接入 CI/设备、修复漂移与可访问性语义）。
- **下一步**：`ADR-11` + `SEM-01` PoC；`A11Y-01`/`TEST-01` 保留基础；`OD-02`/`OD-04` 决定 MVP 平台/Provider 范围；后续以行为/语义证据而非像素 golden 作为跨平台验收。

## AC-12 — AI-first 机器可读模型/诊断/验证工具与写执行权限审计

- **契约要求（摘要）**：提供可机器读取的项目模型、诊断、验证工具；写入和执行受权限、范围、审批和审计约束；不是“只读文档”或“全部人工确认”的二选一；角色/审批/审计格式/自动化边界待安全 PoC/ADR。
- **Phase 1 证据映射**：
  - 已有机器接口：`crates/devtools/floom-devtools/src/transport.rs:2,90-146,447`（loopback+token+origin）；`crates/system/floom-accuracy/src/agent/protocol.rs:15-52`（版本化 agent protocol）；`crates/app/floom-mcp/src/lib.rs:24-35,84-168`（MCP 适配 Tap/TypeText 等）；`crates/app/floom-cli/src/main.rs:837-882`（`floom verify --host` 真实窗口驱动验证）；`docs/ai-first.md:26,57,87`（`Documentation`）。
  - 安全缺口：全仓未找到 permission/scope/approval/audit 枚举或执行门；未找到生产构建强制禁用 devtools/agent/drive 的编译期或配置开关；CLI `create/run/package/drive` 无审批/权限分级；MCP tool call 直接转 Command（`Missing`/风险）。
  - `floom-accuracy` 有 benchmark/evaluation/gallery，可作为验证工具基础（`Source/Test`）。
- **能力分类**：机器可读接口/CLI 验证/agent benchmark `Partial/Existing`；权限/范围/审批/审计/生产禁用 `Missing`；安全策略 `Unverifiable in Phase 2`（需 PoC）。
- **合同匹配/偏差**：`Coverage gap`——能力状态上，机器接口/CLI 验证为 `Partial/Existing`，权限/范围/审批/审计/生产禁用为 `Missing`；合同匹配上，AC-12 明确要求的安全能力尚未覆盖，未发现冒充完整安全模型的证据（若后续发现过宽宣称则改列 `Deviation candidate`）；不能把 loopback token/origin 当完整模型。是否相关工具已面向外部/生产暴露需后续确认，本阶段不做产品声明推断。
- **依赖/架构约束**：DevTools/Drive/Agent/MCP/CLI 多入口；生命周期/权限模型需跨桌面/移动/Web；与 AC-8 安全/生产禁用同一威胁模型；与 AC-5 插件权限/隔离、AC-13 选型治理相关但不能互相替代。
- **迁移成本**：`High`（多入口统一策略、权限/审批/审计基础设施、生产禁用与跨平台验证；但现有协议/工具资产保留）。
- **下一步**：`ADR-05` + 安全 PoC；`SEC-01`；`OD-07` 确定 Owner 风险接受/审批政策与 MVP 远程/写入边界；本阶段不选权限模型/加密/协议细节。

## AC-13 — 源码审计与选型治理（Keep/Refactor/Replace/Remove + ADR/PoC/Owner）

- **契约要求（摘要）**：技术选型冻结前先审计现有实现和依赖；建立 Keep/Refactor/Replace/Remove 账本；关键选型经 PoC、ADR、Owner 批准；不得按现有栈盲目重写、全量采用新栈或让 Coding Agent 自主选型。
- **Phase 1 证据映射**：
  - `docs/architecture-2.0/phase-1-audit/{workspace-inventory,dependency-audit,implementation-evidence,keep-refactor-replace-remove-ledger}.md`：完成 86 个第一方 package、测试/CI/脚本、依赖/重复/构建耦合、AC 证据与 46 行处置账本（`Documentation/Audit`）。
  - `docs/architecture-2.0/architecture-contract-freeze.md`：G1–G8 / contract hash / 冻结记录；`docs/decisions/floom-2.0-decision-ledger.md:26-45` 与 `docs/decisions/README.md`：Q240–Q253/E1 与 Q1–Q239/Unknown 的治理边界（`Documentation`）。
  - 缺口：46 行处置仍是提案，无批准/实施；Phase 1 文档存在局部不一致：`implementation-evidence.md` AC-9 把 `DEP-01` 写为 Refactor，而 ledger `DEP-01` 为 Remove；AC-13 引用 `PLG-IDL` 而 ledger 行 ID 为 `PLG-03`；`VND-01` Keep 但 vendor 同步策略等待 ADR（`Documentation` 对账发现，非源码缺陷）。
- **能力分类**：Phase 1 审计交付/账本 `Existing`（文档治理资产）；处置执行/批准 `Missing`；治理一致性 `Governance gap`；后续验证 `Unverifiable in Phase 2`。
- **合同匹配/偏差**：`Governance gap`（文档 ID/处置口径需统一），不是产品实现偏差；审计前置已完成静态部分，但关键选型未经 PoC/ADR/Owner 批准前不得推进实现。
- **依赖/架构约束**：账本覆盖 root + 3 satellite + vendor；`deny.toml` 仅根图、22 plugin `cc` 构建、多锁文件/重复 patch；审计与后续 ADR/PoC 必须保留证据链和批准边界；Phase 2 新增建议不替换 Phase 1 证据，只增加对账层。
- **迁移成本**：`Low–Medium`（文档对账/治理/证据门禁；真正的迁移成本在 GAP-03/04/05/06/07/13/14/15 等架构项）；不得因“审计完成”跳过 Phase 3/ADR/PoC 批准。
- **下一步**：`GAP-20` 统一 Phase 1 文档不一致（单独受控文档修订，不改源码）；Owner 审阅并接受 Phase 2 分析基线；依据 `adr-poc-and-owner-decisions.md` 逐项授权 ADR/PoC；本阶段不执行任何 ledger 处置。
