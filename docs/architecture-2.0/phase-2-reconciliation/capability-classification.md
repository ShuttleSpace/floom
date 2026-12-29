# Phase 2 — 能力分类（Existing / Partial / Stub / Missing / Evidence-Gap）

> 依据：`docs/architecture-2.0/phase-1-audit/` 五份文档及其中引用的源码、测试源码、CI/脚本与文档。
> 本文件只做能力分类与证据归并，**不重跑任何测试/设备验证，不批准实现或技术选型**。
> 分类定义见 `README.md` §3；`Existing` 只表示“找到真实实现/机制资产”，不等于已通过验收；`Test` 只表示测试源码存在及断言意图。

## 1. 能力域总览

| 能力域 | 代表 crate / 路径 | 分类 | 证据与边界（Phase 1 基线 `7b848af1`） | 对 AC 的影响 |
|---|---|---|---|---|
| Core retained runtime / host | `crates/core/floom-runtime-core`、`crates/core/floom-core`、`crates/core/floom-scene`、`crates/app/floom-app` | `Existing` + `Partial` | 有 arena/dirty/event/scheduler、Element/Scene 契约、host 测试源码（如 `floom-runtime-core/tests/*`、`floom-app/tests/reconcile.rs` 等 44 个 test 文件）；未找到 2.0 服务注册/按需组合 Runtime 边界 | AC-9/11 强资产；Runtime 按需组合仍缺 |
| Signals / layout / style / types | `floom-signal`、`floom-layout`、`floom-style`、`floom-types` | `Existing` | 源码 + 测试源码（signal 6 test 文件、layout 2、style 1、types 102 个 src `#[test]` 计数近似）；未运行 | AC-9/11 可保留基础 |
| Primitive / data widgets & text | `floom-widgets`、`floom-widgets-data`、`floom-text`、`floom-virtual`、`floom-animation` | `Existing` | 多组件/文本 shaping/虚拟滚动/动画源码与测试源码；`floom-widgets/tests/carry_state.rs`、`text_input.rs` 等存在；未运行 | AC-7/9/11 可保留资产 |
| Design systems & composites | `crates/ecosystem/floom-ui/**`：`floom-cupertino`、`floom-fluent`、`floom-material`、`floom-ui-composites`、主题/设计核心 | `Existing` | 107/106/100 个 kit 测试文件，composites 34 个测试文件；属于独立 satellite workspace，未在根 `cargo test --workspace` 默认覆盖 | AC-11 设计系统资产，多平台语义测试缺口 |
| Editor | `crates/ecosystem/floom-editor/floom-editor` | `Existing` | 编辑器源码、4 个测试文件（editing/ime/paint/public_api）、src `#[test]` 计数约 77；独立 workspace；当前被 facade 默认依赖带入（见 `DEP-01`） | AC-9/11 真实资产；不因依赖治理删除 |
| DSL / TSX frontends | `floom-dsl`、`floom-tsx` | `Existing` + 边界偏差风险 | 解析/lowering/IR/TSX 源码与 4/14 个测试文件；`floom-tsx` 正常依赖精确版本 `swc_*` 且被 facade 默认带入，与 build-time-only 注释/AC-9 冲突（`DEP-01`） | 保留前端资产；默认依赖边界需 Refactor |
| Renderers | `floom-renderer-software`、`floom-renderer-vello`、`floom-renderer-tui`、`floom-renderer-web`、`floom-renderer`、`floom-scene` | `Existing` | 软件/GPU/TUI/Web canvas 渲染器源码与测试源码（software 10、vello gpu_pixels/gpu_time、tui_pixels、web_pixels/web_presenter）；Web 为 CPU rasterizer + canvas blit；未运行/未做跨平台像素一致认证 | AC-3 Canvas 必须保留；AC-11 只用行为/语义而非像素相等 |
| Desktop platform | `floom-platform`、`floom-platform-desktop`、`floom-ui-events-winit`、winit fork | `Partial` | 平台适配/窗口/事件/accessibility bridge 源码与测试源码；`winit_backend.rs:806-807` 动态加 ACCESSIBILITY，`capabilities.rs:19` 文档仍写旧状态；设备/窗口门槛未重测 | AC-6/11 有真实基础，需能力矩阵与认证 |
| Mobile/OHOS/Embedded/TUI platforms | `floom-platform-ios`、`-android`、`-harmony`、`-embedded`、`-tui` | `Partial` | 平台适配源码与 `native_sdk.rs` 等测试源码；TUI 有 renderer/backend 与 22 个 src tests；设备/平台认证为 `Evidence-Gap`；OHOS 为 N-API cdylib | AC-6/11 平台能力矩阵需要逐平台认证 |
| Web platform | `floom-platform-web`、`floom-renderer-web` | `Partial` + `Stub` + `Missing` | Canvas/输入路径有源码；`DomBridge` 为 stub；DOM/CSS 语义主路径缺失；DOM a11y 能力位与未接线实现冲突；`NATIVE_VIEW`/默认能力位存在过度声明风险 | AC-2/3/6 关键缺口与偏差候选 |
| Native composition / C ABI | `floom-native-ffi`、`floom-native`、`examples/floom-native-plugin` | `Existing` + `Partial` | 手写 C ABI/vtable/capabilities/c_layout/c_vtable/contract/negotiation/pool 测试源码与 golden example；无 IDL/生成器/隔离域协议 | AC-4/5 MVP 迁移基础；`PLG-03` 待 ADR/PoC |
| Plugins (22) | `crates/ecosystem/plugins/*` | `Existing`（可信静态）+ `Partial`（平台覆盖） | 22 个 opt-in crate 全带 `build.rs`/`cc`，各平台能力/拒绝分支；根 workspace 默认不链；无统一信任分级、审批、审计、隔离域；WebView 为 `Stub/Partial` | AC-4/5/6 保留资产；IDL/隔离/认证缺口 |
| WebView plugin | `floom-plugin-webview` | `Partial` + `Stub` | macOS/iOS/Linux/Windows arms 源码；Android/TUI/Web/OHOS 为拒绝/不支持；`tests/native_view.rs:115-124` skip-as-pass；gallery 参考屏是 `Phase 17` 占位 | AC-2/6 真实 Provider 认证缺口 |
| DevTools / driver / inspector | `floom-devtools`、`floom-inspector`、`floom-gallery`、`floom-app/src/drive*` | `Partial` + `Existing` | 本地 loopback token/origin 传输、tree/state/tap/type/key/跟拍协议、inspector/gallery 测试源码；未找到统一跨入口协议/权限/审计/生产禁用 | AC-8/12 现有基础 + 安全缺口 |
| Hot reload | `floom-hot-reload`、`floom-app` remount/carry_state、CLI watch | `Partial` + `Existing`(机制) + `Missing`(端到端) | keyed diff/watch/remount/carry_state 机制及测试源码；CLI `--watch` 明确是重建重启、状态丢失；LiveTree 只读镜像未回流 host | AC-7/10 状态保留交付缺口 |
| AI/agent/MCP/accuracy | `floom-mcp`、`floom-accuracy`、`floom-accuracy/src/agent`、CLI `verify` | `Partial` + `Existing` | 版本化 agent protocol、loopback bridge、MCP 适配、verify/benchmark/gallery 源码；无权限/审批/审计/生产禁用 | AC-12 机器工具资产 + 安全缺口 |
| Testkit / snapshots / perf | `floom-testkit`、`floom-snapshot`、`docs/performance.md`、`scripts/*` | `Partial` + `Existing` | headless testkit、golden/semantics/pixel snapshot 测试、体积/内存/分配预算脚本与基线；本地门禁/单机基线，未做全平台/`<2s` 自动测量 | AC-10/11 证据基础，但非运行通过证明 |
| Governance / design decisions | `docs/architecture-2.0/*`、`docs/decisions/*`、Phase 1 审计 | `Existing`（文档/账本）+ `Governance gap` | 冻结合同与决策证据、Phase 1 五份审计；部分 ID/处置表述不一致；Q1–Q239 Unknown、Q240–Q253 E1 | AC-13 治理基线与待修正项 |

**汇总计数（人工归并，非机械 AC 判定）**：找到真实多文件/测试源码的 `Existing` 资产集中在 Core/Widgets/设计系统/Editor/DSL-TSX/Renderers/Testkit；达到合同完整闭环的 `Existing` 能力域为 0；关键合同级目标（DOM/CSS 主路径、IDL、信任隔离、Provider 认证矩阵、统一跨平台语义套件、AI/DevTools 安全边界、状态保留端到端）均为 `Missing` 或仅 `Partial`。

## 2. 平台能力矩阵（静态证据视角）

> 说明：本表只记录 Phase 1 文档可追溯的静态能力与缺口；`Evidence-Gap` 表示“可能有适配实现但尚缺当前可复核的真实设备/认证证据”，**不是已通过**。未在本阶段做任何设备/构建验证。

| 平台 | 渲染/呈现 | 原生文本/IME 与输入证据 | 无障碍/语义 | 原生 Provider / 插件 | 分类与备注 |
|---|---|---|---|---|---|
| Desktop（macOS/Linux/Windows，经 `floom-platform-desktop`） | 软件/Vello 渲染器 + winit 窗口路径源码与测试源码 | 平台适配/事件/window smoke 源码与测试源码；`native_sdk`/生命周期测试源码存在 | 有 accessibility bridge 源码与 `tests/accessibility.rs`、动态加位 `winit_backend.rs:806-807`；缺统一语义矩阵 | native-ffi + native provider 资产；WebView plugin 有桌面 arms | `Partial`（有真实桌面基础）；真实窗口/设备认证需重跑 |
| iOS | `floom-platform-ios` 适配源码 + renderer 选择源码；测试源码 `native_sdk.rs` | 平台适配/文本 provider 源码记录存在（Phase 1 未逐项重测） | 平台语义/无障碍历史证据不完整，缺统一套件 | WebView plugin iOS arm；native provider 协议 | `Partial` / `Evidence-Gap` |
| Android | `floom-platform-android` 适配源码 + 测试源码 `native_sdk.rs` | 平台适配与 native text provider 源码记录存在；设备行为未重测 | 缺统一跨平台语义/a11y 验收 | WebView plugin 对 Android 为拒绝/不支持路径；native provider | `Partial` / `Evidence-Gap` |
| HarmonyOS / OHOS | `floom-platform-harmony` N-API cdylib + `native_sdk.rs`；`floom-winit-ohos` path 包 | 平台适配/文本 provider 源码记录存在；设备未重测 | 无统一 a11y 矩阵证据 | WebView plugin 对 OHOS 为拒绝/不支持路径 | `Partial` / `Evidence-Gap` |
| Web（WASM） | `floom-renderer-web` Canvas 路径 `Existing`；`floom-platform-web` canvas/overlay 路径 | `floom-platform-web` 源码/`native_sdk.rs`；完整 DOM/CSS 语义主路径与 a11y 闭环缺失 | `DomBridge` stub；`accessibility.rs` 能力位与未接线冲突；`web_default` 能力位风险 | WebView plugin 对 Web 为拒绝/不支持；`NATIVE_VIEW` 语义存疑 | `Partial`（Canvas） + `Stub`/`Missing`（DOM/CSS 主路径与 a11y）；AC-3 核心 Replace 候选 |
| TUI | `floom-renderer-tui` + `floom-platform-tui` 测试/源码；char-grid presenter | TUI 输入模型与平台测试源码 | 无统一语义矩阵证据 | WebView plugin 对 TUI 为拒绝/不支持 | `Existing`/`Partial`（现有资产，不纳入 Web 主路径替换） |
| Embedded | `floom-platform-embedded` + `tests/embedded.rs` | 以源码/测试意图为准，未重测 | 未建立统一矩阵 | 平台能力有限，无同一级别 Provider 认证证据 | `Partial`/`Evidence-Gap` |

**矩阵结论**：

1. 不能从“crate 存在/测试文件存在”推导任一平台已通过 AC-2/AC-6/AC-11；所有运行态通过证据均为 `Evidence-Gap`。
2. 平台缺口必须独立记录（例如 WebView 的 Android/TUI/Web/OHOS 不支持路径），不能扩展为数落其他平台的实现结论，也不能阻塞其他平台真实 Provider 交付。
3. Web 的平台能力声明（`web_default` 与 a11y 位）需要先收敛为真实 Provider/验收证据后再对外表达。

## 3. 空壳、占位与误导性证据登记表

| 项 | 位置 | 现状 | 风险/分类 | 建议归属（不执行） |
|---|---|---|---|---|
| Web DOM 桥接 | `crates/platform/floom-platform-web/src/lib.rs:79-88,278-283` | `DomBridge` 明确标注 stub，`attach()` 不做桥接；仅自测钩子引用 | `Stub`；不能作为 DOM/CSS 主路径或 NATIVE_VIEW 证据 | GAP-04；`WEB-02`/`WEB-04` 评估后替换或删除，须 Owner+ADR |
| Web 无障碍适配器 | `crates/platform/floom-platform-web/src/accessibility.rs:1-16,27-55` | 注释明确 DOM bridge 未接线；仍返回 `SCREEN_READER\|ACTION_INVOKE\|VALUE_SET\|LIVE_REGION` 能力位；仅断言动作不可用 | `Stub` + `Deviation candidate`（能力位先于实现） | GAP-03/09；`WEB-04`/`CAP-01`，不得标 Supported |
| Web 默认能力位 | `crates/platform/floom-platform/src/capabilities.rs:124-135` | `web_default` 默认含 `WINDOWING\|SOFTWARE_RENDER\|IME\|NATIVE_VIEW`，并以“form element 算 native participant、当前只支持 TextInput”说明 | 过度/窄实现声明风险（AC-2/3/6） | GAP-03/09；`PLAT-03` 文档/声明校准，需 ADR/证据 |
| WebView 参考屏 | `crates/system/floom-accuracy/src/screens.rs:80,130,134-143,264-276`；`tests/gallery.rs:55-61` | 屏幕内容为 `"External content placeholder."`，测试断言 `placeholder_note` 含 `"Phase 17"` | 诚实占位 `Stub`（**不是**真实 WebView 证据） | GAP-08；`PLG-01` 保留 WebView 源码，但认证/参考屏不能当已实现 |
| WebView skip-as-pass | `crates/ecosystem/plugins/floom-plugin-webview/tests/native_view.rs:115-124` | 缺失主线程/未构建等场景打印 `SKIP: a WKWebView must be created on the main thread...` 后测试通过 | 误导性 `Test` 语义（skip 当 pass），不能作 Provider 验收 | GAP-05；`TEST-02`（`PLG-02`）改测试语义，需 Owner+ADR+PoC |
| Gallery 占位检查 | `crates/system/floom-accuracy/tests/gallery.rs:55-61` | 明确断言 WebView 是占位 | 正面治理资产（诚实占位检查）；但若矩阵把该屏当 Supported 则产生偏差 | 保留为可信度资产；接入 `CAP-01` 矩阵 |
| 平台能力文档漂移 | `crates/platform/floom-platform/src/capabilities.rs:19,23`；`crates/platform/floom-platform-desktop/src/winit_backend.rs:806-807` | `capabilities.rs:19` 注释称 ACCESSIBILITY none yet，但 desktop 在 bridge 存在时动态加位；`:23` NATIVE_VIEW 仅桌面 bridge 安装时加位 | 文档/实现漂移 `Governance gap` | GAP-19；`DOC-02`/`PLAT-03` 文档校准 |
| Phase 1 账本/证据不一致 | `phase-1-audit/implementation-evidence.md` AC-9；`keep-refactor-replace-remove-ledger.md` DEP-01/PLG-03 | AC-9 写 `DEP-01 Refactor`，ledger `DEP-01` 为 `Remove`；AC-13 引用 `PLG-IDL` 而 ledger 行 ID 为 `PLG-03` | 文档治理不一致（非源码缺陷） | GAP-20；单独受控文档修订，不在 Phase 2 擅改 Phase 1 已提交文件 |
| 窄实现被当成通用能力风险 | 同上 `web_default`、`DomBridge`、`NATIVE_VIEW` | 当前 web 仅 TextInput 等窄路径，不能自动证明完整 DOM/CSS 语义 UI | AC-2/3/6 偏差风险 | GAP-03/04/09；需能力矩阵与真实 evidence 门槛 |

## 4. 证据不足（Evidence-Gap）清单

| 缺口 | 为什么是 Evidence-Gap 而非 Missing | Phase 1 已有静态线索 | 后续需要（不指定技术） |
|---|---|---|---|
| 各平台真实窗口/设备行为 | 有平台适配/测试源码与历史记录，但本轮未运行/未重测 | `ci-platform.yml`、`docs/gates/*.md`、各平台 `native_sdk.rs` | 真实设备/模拟器认证流程与可追溯证据（`CAP-01`） |
| WebView 真实 Provider | arms 源码存在，但无当前设备通过证明；参考屏是占位、测试 skip-as-pass | `floom-plugin-webview`、`native_view.rs:115-124`、`gallery.rs:55-61` | 逐平台真实 Provider PoC/认证；缺平台记录 `Unsupported` |
| 文本输入/IME/原生控件跨平台一致性 | 平台 provider 与测试源码存在；统语义套件缺失/未验证 | 各平台 `native_sdk.rs`、Phase 1 平台证据记录 | 行为/语义测试矩阵（AC-11/`ADR-11`） |
| 所有 `Test` 文件是否通过 | Phase 1 只读，未运行任何 build/test | workspace 172 个 root 集成测试文件 + 各 satellite 测试源码 | 后续受控执行/CI 结果绑定基线（本阶段不做） |
| 性能/资源/`<2s` | 有目标、基线脚本与计时日志；无全平台自动测量、参考环境 | `docs/performance.md`、`run_app.rs:220-261`、`scripts/*` | `DEV-01`/`ADR-07` 测量协议与参考环境 |
| 无障碍语义跨平台 | desktop bridge 源码/测试及历史记录存在，缺统一语义矩阵与当前运行证据 | `floom-accessibility`、`floom-platform-desktop` tests、capabilities 漂移 | `ADR-11`/`SEM-01` 行为语义证据 |
| DevTools/Agent 安全边界 | 有 loopback token/origin 源码与测试源码，未找到权限/审批/审计/生产禁用 | `devtools/transport.rs`、`agent/transport.rs`、`mcp/src/lib.rs` | `ADR-05` + 安全 PoC；`SEC-01` |
| 依赖供应链完整范围 | 根 metadata/deny/lock 可静态审查，但 satellite/多锁文件与许可证/安全通告未逐包运行工具验证 | `dependency-audit.md` §1–§9 | 后续供应链工具与范围治理（ADR） |

## 5. 证据支撑的保留结论（非技术选型）

- **真实可保留资产（`Keep`/`Refactor` 的候选）**：Core retained runtime/host、Widgets/Text/Layout/Signals、三套设计系统与 composites、Editor、DSL/TSX 前端、软件/Vello/TUI/Web Canvas 渲染器、桌面/移动/OHOS 平台适配源码、手写 C ABI/native provider + 22 插件（MVP 可信静态路径）、keyed hot-reload 机制、testkit/gallery/snapshot/accuracy/性能基线、Phase 1 审计与治理文档。
- **不能被静态资产掩盖的空缺**：DOM/CSS 主路径、真实 WebView/Provider 认证、插件 IDL/绑定生成/隔离域、统一跨平台语义套件、AI/DevTools 权限/审批/审计/生产禁用、端到端状态保留热重载、独立 2.0 Vision。
- **需要 Owner 或 ADR/PoC 才能改变分类的项**：Web 主路径替换、WebView 支持平台与参考屏处置、插件 IDL/隔离协议、热重载交付边界、统一协议安全策略、默认依赖/公共 feature 兼容策略、供应链风险接受。
- **禁止本阶段推导**：不把以上 `Existing` 推导为“通过验收”；不把 `Partial/Stub` 推导为“应整体 Replace/Remove”；不把静态检查推导为技术选型或排期承诺。
