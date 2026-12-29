# Floom 2.0 Phase 1 — 实现证据（AC-1–AC-13）

> 基线：`HEAD = 7b848af1`；只读源码/文档/CI 审计，**未运行 build、test、平台设备验证或性能测量**。
> 契约来源：`docs/architecture-2.0/architecture-contract-draft.md:31-42`（摘要）与 `:47-146`（逐条）；冻结记录 `docs/architecture-2.0/architecture-contract-freeze.md`。
> 证据类型：`Source`（源码/配置/文档静态检查）、`Test`（测试代码存在及断言范围，不代表已通过）、`CI`（workflow/脚本定义）、`Platform`（平台适配代码/门槛清单）、`Device`（仅历史记录，本轮未重测）、`Documentation`（说明/报告）、`Missing`（未找到）。`Partial` 表示有能力/证据但存在明确缺口，`Stub` 表示占位实现，`Unsupported` 表示当前无真实能力。

## 0. 总表

| AC | 结论 | 主要证据（路径:行，类型） | 关键缺口 |
|---|---|---|---|
| AC-1 | `Partial` | `docs/vision.md:1-60`（Documentation）；`docs/decisions/floom-2.0-decision-ledger.md:26-45`（Documentation） | 2.0 独立 Vision 未建立；1.x 非目标仍在规范性文档中 |
| AC-2 | `Partial` | 契约/审批/冻结文档；`crates/system/floom-accuracy/tests/gallery.rs:55-61`（Test）；`crates/platform/floom-platform/src/capabilities.rs:124-135`（Source） | 未冻结验收矩阵；WebView/Web 能力存在占位和过度声明风险 |
| AC-3 | `Partial` / 关键路径 `Replace` 候选 | `crates/platform/floom-platform-web/src/lib.rs:79-88`（Source）；`crates/platform/floom-platform/src/capabilities.rs:124-135`（Source）；`crates/render/floom-renderer-web/src`（Source） | DOM/CSS 主路径、语义/无障碍、契约测试未实现 |
| AC-4 | `Partial`（MVP ABI）/ `Missing`（IDL） | `crates/native/floom-native-ffi/src/lib.rs:1-64`（Source）；`crates/native/floom-native`（Source）；`docs/plugins.md`（Documentation） | 无插件 IDL、无生成器、无隔离域协议 |
| AC-5 | `Partial`（MVP 静态信任）/ `Missing`（隔离） | `crates/ecosystem/plugins/*`、22 个 `build.rs`（Source）；`crates/app/floom/Cargo.toml:115,123`（Source） | 无风险分级执行模型；静态链接不称 sandbox（源码中也未发现此声明） |
| AC-6 | `Stub` / `Partial` | `crates/ecosystem/plugins/floom-plugin-webview`（Source）；`crates/system/floom-accuracy/tests/gallery.rs:55-61`（Test）；`crates/platform/floom-platform/src/capabilities.rs:23,124-135`（Source） | 无真实 WebView 设备证明；WebView 参考屏是带标签占位；部分 skip 测试把未验证当通过 |
| AC-7 | `Partial`（机制层）/ `Not implemented`（CLI 路径） | `crates/devtools/floom-hot-reload/src/lib.rs:1-40`（Source）；`docs/developer-experience.md:30-40`（Documentation）；`crates/app/floom-cli/src/main.rs:57`（Source） | `floom run --watch` 仍是进程重启；LiveTree/host 两棵树未接线；无 UI/资源状态保留端到端验收 |
| AC-8 | `Partial` | `crates/app/floom-app/src/drive.rs`、`src/drive/server.rs:161,279-288`（Source）；`crates/devtools/floom-devtools/src/transport.rs:90-146,447`（Source）；`crates/app/floom-mcp/src/lib.rs:84-168`（Source） | 统一协议只覆盖部分入口；无远端认证、权限/审批/审计、生产禁用 |
| AC-9 | `Partial` | `crates/app/floom/tests/feature_graph.rs:51-146`（Test）；`crates/app/floom/Cargo.toml:115,123`（Source）；`crates/frontend/floom-tsx/Cargo.toml:20-22`（Source）；`docs/performance.md:12-25`（Documentation） | 默认依赖图含编辑器和 TSX/swc；Feature Graph 未断言；runtime 组合边界未验证 |
| AC-10 | `Partial` | `docs/developer-experience.md:128`（Documentation）；`crates/app/floom-cli/src/run_app.rs:247-261`（Source）；`docs/performance.md`（Documentation） | 只有目标与日志计时；无自动化 `<2s` 测量、参考环境、变化类型矩阵 |
| AC-11 | `Partial` | `crates/core/floom-accessibility/src/lib.rs:2-22`（Source）；`crates/app/floom-app/src/lib.rs:4790-4802,3568`（Source）；`crates/platform/*/tests`（Test） | 无跨平台行为/语义一致性套件；像素基线不等于语义一致性 |
| AC-12 | `Partial` | `crates/app/floom-mcp`（Source/Test）；`floom verify --host`（`crates/app/floom-cli/src/main.rs:837-882`）；`crates/devtools/floom-devtools/src/transport.rs`（Source） | 机器可读模型/诊断工具，但写/执行无权限、范围、审批、审计；agent 协议无生产禁用 |
| AC-13 | `Partial`（本审计交付） | 本目录五份文档；`docs/architecture-2.0/phase-1-audit/keep-refactor-replace-remove-ledger.md` | 处置项仍为提案；关键项需 ADR/PoC/Owner 批准，未实施任何重构 |

**统计**：13 条 AC 中 `Partial` 12 条，`AC-6` 为 `Stub/Partial`；无 AC 达到 `Implemented`（本轮未运行验证，且多条目标能力仅处于文档/机制层）。AC-4/AC-5 另含 `Missing` 子能力（IDL/隔离域），`AC-6` 含 `Stub` 子能力（WebView 占位/未认证 Provider），已在对应条目单列，不能被汇总表掩盖。

---

## AC-1 — 独立 Floom 2.0 Vision

- **契约要求**：建立独立 2.0 Vision；继承 1.x 的性能、低资源、开发体验、AI-first、正确性、安全、无障碍目标；废止冲突的 1.x 非目标；旧文档仅作历史基线。
- **现状证据**：
  - `docs/vision.md:1-12`：仍是 1.x 目标/baseline 叙述；`:26-40` 以“当前状态（2026-12-18 1.0 收尾快照）”列现状；`:49-60` 明确写“非目标：系统原生控件/WebView 路线、Tailwind/CSS 样式层、签名沙箱动态模块、6 语言绑定……”以及“自绘 + 无浏览器依赖”护城河。这些与 Q247-D 的独立 2.0 Vision、Q248-D Web 路径和 Q253-D 方向冲突。
  - `docs/decisions/floom-2.0-decision-ledger.md:17-24`：Q240–Q253 有恢复依据，Q1–Q239 保持 `Unknown`；`:26-45` Phase 0.3 只做 AC 归属；文档开头标明实现状态 `Not Audited`。这是决策证据账本，不是 2.0 Vision 成稿。
  - `docs/architecture-2.0/architecture-contract-draft.md:31-42`：AC-1 要求独立 Vision 与 1.x 历史基线；目前没有找到独立的 `docs/vision-2.0.md` 或等价规范性 Vision 文件（`docs/architecture-2.0/` 下只有契约/审批/冻结/提示词与本审计目录，无独立 Vision）。
  - 证据类型：`Documentation` + `Missing`。
- **结论**：`Partial`。已有合同条款、决策证据和旧文档可作历史基线；**独立 2.0 Vision 尚未成稿**，旧 `docs/vision.md` 仍是规范性目标并保留冲突非目标。需 Owner 批准的独立 Vision，不能把契约草案直接当 Vision。
- **不推断**：不从源码实现反推 Vision 目标值；不补写 Q1–Q239 的未知答案。

## AC-2 — 契约优先但 MVP 只实现真实能力，禁止空实现冒充

- **契约要求**：契约完整优先、MVP 只实现真实需要的能力；没有真实实现与验收证据的能力不得标 Supported；占位/空实现必须诚实暴露。
- **现状证据**：
  - 正面：`docs/architecture-2.0/architecture-contract-draft.md:31-42,47-146` 与冻结文档已区分契约目标、MVP 和需 PoC/ADR；本轮未发现源码中把“契约目标”直接当作已实现能力的全面清单，但也没有冻结逐能力验收矩阵。
  - 反例/风险 1：`crates/platform/floom-platform-web/src/accessibility.rs:1-16,27-55` 的注释说 DOM bridge 未接线，`accessibility_capabilities()` 仍返回 `SCREEN_READER|ACTION_INVOKE|VALUE_SET|LIVE_REGION` 位；实测式测试只断言 `!perform_action(Activate)`，没有真实 DOM/无障碍结果。这属于“能力位先于真实能力”的风险，AC-2/AC-3/AC-6 交叉。
  - 反例/风险 2：`crates/system/floom-accuracy/tests/gallery.rs:55-61` 明确用 `placeholder_note().contains("Phase 17")` 证明 WebView 屏是带标签占位；这是诚实占位（好），但需在能力矩阵中保持 `Stub/Unsupported`，不能因屏存在而标 Supported。
  - 反例/风险 3：`crates/platform/floom-platform/src/capabilities.rs:124-135` 的 `web_default` 无条件带 `WINDOWING|SOFTWARE_RENDER|IME|NATIVE_VIEW`（仅 `WEBGPU` 依赖参数），且理由文字以“浏览器 form element 算 native participant、当前只支持 TextInput”解释 NATIVE_VIEW；需要验证这是契约允许的 MVP 语义还是把窄实现推广成平台能力。源码 `crates/platform/floom-platform-web/src/lib.rs:79-88` 的 `DomBridge` 只是 stub，表明 NATIVE_VIEW/DOM 桥并未真正闭环。
  - **Missing**：一份冻结的 capacity/acceptance matrix（每项能力的状态、真实实现、平台、验收命令/设备证据），以及统一的“无实现不得 Supported”门禁。`docs/gates/*.md` 有历史平台记录，但本轮未重测且有明确 device-gated/fail 项。
- **结论**：`Partial`。诚实占位机制在 `floom-accuracy` 里存在，契约也写了原则；但平台能力位、Web stub、缺冻结矩阵构成“空实现/窄实现冒充能力”的风险。需要先冻结 MVP 能力矩阵与验收口径（不新增实现（本阶段只读））。

## AC-3 — Web 主路径 DOM/CSS，Canvas/WebGPU 复杂绘制

- **契约要求**：DOM/CSS 为语义 UI 主路径；Canvas/WebGPU 用于复杂绘制；既有 Canvas 后端可作为迁移/特定绘制保留；需契约测试与 PoC/ADR。
- **现状证据**：
  - `crates/platform/floom-platform-web/src/lib.rs:79-88`：`DomBridge` 注释 `(stub)`，字段只有 `root_selector`，`attach()` 不做桥接；`:278-283` 仅作为自测钩子被引用，生产无 DOM bridge。
  - `crates/platform/floom-platform/src/capabilities.rs:124-135`：web 默认能力包含 `WINDOWING|SOFTWARE_RENDER|IME|NATIVE_VIEW`，并解释 form element 是 native participant、当前只有 TextInput；这与“DOM/CSS 语义 UI 主路径”尚不是同一件事，且 NATIVE_VIEW 易被误读。
  - `crates/platform/floom-platform-web/src/accessibility.rs:1-16,27-55`：显式“DOM bridge itself is not wired”，有四类 a11y 能力位，但目前无法执行真实 DOM 语义动作；属于空实现风险。
  - `crates/render/floom-renderer-web/src`（先前盘点：CPU scene rasterizer + canvas blit）与 `crates/platform/floom-platform-web` 的 canvas 运行路径存在，说明 Canvas 路径是现役而非待删除资产；可作为迁移/复杂绘制基础，但需要证明其边界与 DOM 主路径如何合成。
  - 未发现 DOM/CSS 主路径的契约测试/语义树到 DOM 的映射实现/无障碍 DOM 验收；`docs/vision.md:49-60` 甚至把 CSS 样式层列为非目标（与 AC-3 冲突）。
- **结论**：`Partial`，关键路径处置为 **`Replace` 候选（Web 主 UI/语义路径）**，但必须保留 `floom-renderer-web` 的 Canvas/复杂绘制资产（`Keep`/`Refactor`），不能一刀切删除。缺 DOM/CSS 桥接、语义映射、契约测试与无障碍验证。

## AC-4 — 插件 IDL 单一事实源、生成绑定/ABI/隔离域协议

- **契约要求**：以插件 IDL 为单一事实源，生成 C ABI/绑定与隔离域协议；现有 C ABI backend 迁移；插件是能力单元而不是无约束动态库。
- **现状证据**：
  - `crates/native/floom-native-ffi/src/lib.rs` / `crates/native/floom-native-ffi/src/lib.rs:1-64`：存在手写 `NativeViewProvider` C ABI/vtable、`NativeCapabilities` 等结构；`crates/native/floom-native` 有 participant slot pool/provider ABI/lifecycle controller（见包清单），`tests/c_layout.rs`、`tests/c_vtable.rs` 提供布局/vtable 测试。
  - `crates/ecosystem/plugins/*/README.md`、`docs/plugins.md`：22 个 plugin crate 是手写 Rust/ObjC/Java 等实现，经 `build.rs` + `cc` 静态链接；没有发现 IDL 文件、IDL parser/generator、绑定代码生成器或隔离域协议实现（全仓搜索未见插件 IDL schema/生成产物；需后续 grep 验证为 `Missing`）。
  - 独立可执行证据：22 个 plugin `Cargo.toml` 的 `build.rs` 与 `cc` build-dep 表明当前是编译期静态组合，不是运行时动态插件/隔离域；这本身符合 MVP 静态信任，但不等于 AC-4 要求的 IDL 单一源与迁移路径。
  - 现有原生插件测试：`crates/native/floom-native-ffi/tests/c_layout.rs`, `c_vtable.rs`；`crates/native/floom-native/tests/contract.rs`, `negotiation.rs`, `pool.rs`（`Test`，未执行）。
- **结论**：`Partial`（MVP ABI/静态插件已存在且可保留为迁移基础）；**IDL 单一事实源、绑定生成、隔离域协议为 `Missing`**。建议先以 C ABI 契约为边界做 IDL PoC/ADR，不要把 22 个 plugin 一次改写为隔离域（相反应保留现有资产，ledger `PLG-*` 以 `Keep`/`Refactor` 为主）。

## AC-5 — 插件信任/风险分级与隔离域，静态链接不等于 sandbox

- **契约要求**：允许不同信任/风险等级的 Provider；MVP 走可信 Provider 循环；隔离域分阶段；绝不把静态链接称为 sandbox。
- **现状证据**：
  - 22 个 plugin 全部是 opt-in Rust crate + `build.rs`/`cc` 原生胶水（`crates/ecosystem/plugins/*/Cargo.toml`、`build.rs`；`dependency-audit.md` §5），无动态加载机制；`crates/app/floom/Cargo.toml` 默认不链 ecosystem plugins（根 workspace 不包含它们）。
  - 全仓搜索 `sandbox|隔离|trust tier|permission|approval|production.disable|audit log` 未发现把静态链接称为 sandbox 的源码/文档声明；这是正面事实，但也不存在风险分级/隔离域代码。
  - 权限边界：现有 plugin 能力（camera/location/network/secure-storage 等）通过 OS API 调用；各插件有自身错误/能力检查，但没有统一权限申明、用户审批、审计日志或运行时隔离域。
  - `docs/architecture-2.0/architecture-contract-draft.md` AC-5 是规则，尚无实现审计后的 Provider 分级清单/隔离域 PoC。
- **结论**：`Partial`（MVP 可信静态 Provider 链路存在）；`Missing`（信任分级、隔离域、权限/审批/审计）。本阶段不能把静态链接当作 sandbox；ledger 保留 22 plugin 作为资产，隔离域放 `Needs ADR/PoC`。

## AC-6 — WebView/Native capability matrix，真实 Provider 认证，缺平台=Unsupported

- **契约要求**：建立 WebView/Native 能力矩阵；逐平台认证真实 Provider；缺少实现平台显式 `Unsupported`；一个平台缺口不阻塞其他平台。
- **现状证据**：
  - `crates/ecosystem/plugins/floom-plugin-webview`：有 macOS/iOS/Linux/Windows 等原生 arms（见包清单/`Cargo.toml`；本轮未读全源码），Android/TUI/Web/OHOS 为拒绝/不支持路径（先前盘点与平台表）；但关键测试 `crates/ecosystem/plugins/floom-plugin-webview/tests/native_view.rs` 在缺少主线程/未构建时打印 `SKIP: a WKWebView must be created on the main thread...` 并 **通过**（skip-as-pass），无法作为真实 Provider 验收。
  - `crates/system/floom-accuracy/tests/gallery.rs:55-61` 与 `crates/system/floom-accuracy/src/screens.rs:80,130,134-143,264-276`：WebView 参考屏是 `"External content placeholder."`，并断言 `placeholder_note` 含 `"Phase 17"`，证明是诚实占位而非真实 WebView 截图/行为。
  - `crates/platform/floom-platform/src/capabilities.rs:23`：`NATIVE_VIEW` 仅桌面 bridge 安装时加位；`:124-135` web 默认误/narrow 声明风险；`:19` 文档还写 ACCESSIBILITY none yet，与 `crates/platform/floom-platform-desktop/src/winit_backend.rs:806-807` 动态加位存在文档漂移。
  - `docs/gates/*.md` 有逐平台门槛记录（历史），但本轮未做设备/模拟器认证；没有找到统一 capability matrix（平台 × 能力 × Provider × 证据 × 状态）。
- **结论**：`Stub/Partial`。WebView 实质是占位/未认证；需建立平台能力矩阵和真实 Provider 认证流程（`Needs ADR/PoC`），并明确 WebView 在缺平台为 `Unsupported`，不能以 skip-as-pass 或参考屏存在冒充支持。

## AC-7 — 状态保留热重载：UI/资源、逻辑、原生边界清楚的开发反馈闭环

- **契约要求**：第一条边界是 UI/资源更新且保留状态；逻辑热更新只在可证明安全边界；原生重建/重启显式；现有 `--watch` 不能冒充状态保留热重载。
- **现状证据（机制层已做一部分）**：
  - `crates/devtools/floom-hot-reload/src/lib.rs`、`diff.rs:4,65`：`NodeKey`/`UiPatch`/keyed diff；`tests/hot_reload.rs:56,104,136,178,211` 覆盖状态/键保持、重命名不保留、失败补丁回滚、style/layout dirty、子树删除（`Test`，未执行）。
  - `watch.rs:20` 的 `Watch` + 测试 `watch.rs:15,25,46,62,94`（首次静默、重写、删除、忽略构建目录、touch）；`crates/app/floom-cli/src/watch.rs:1-14` 是 std-only mtime polling，`.tsx/.ts/.json`，跳过 `target/.git/node_modules/.floom`。
  - `crates/app/floom/src/lib.rs:374` `run_desktop_software_watched(build: Fn, watch)` 存在；`crates/app/floom-app/src/lib.rs:1874` `remount`、`:1889` `carry_state_from`；`Text`/`Switch`/`TextInput`/`Scroll` 的 `carry_state` 在 `docs/developer-experience.md:33` 记录（有测试 `crates/widgets/floom-widgets/tests/carry_state.rs`）。
  - `docs/developer-experience.md:30-37` 明确：`floom run --watch` 是**文件级重启、状态丢失**；CLI 侧还没切；`LiveTree` 只是 `WidgetHost` 的只读镜像，补丁未回流到 host（“两棵树”设计待决定），下一步是 host 按 key 重挂入口。`:40` 已知限制：重启窗口闪烁，watch 只覆盖 `src/。`
  - `crates/app/floom-cli/src/main.rs:57` USAGE 写 `--watch Rebuild & relaunch (hot restart)`；`crates/app/floom-cli/src/run_app.rs:220-261` 是检测/防抖/重建/重启并打印计时，非状态保留热重载。
- **结论**：`Partial`。机制组件（watch/diff/remount/carry_state）是可保留资产；CLI 端到端仍是 hot restart，UI/资源 vs 逻辑 vs 原生的边界/验收未闭环；ledger 将机制 `Keep/Refactor`，端到端交付 `Needs ADR/PoC`，不把 `--watch` 重新包装成状态保留热重载。

## AC-8 — 稳定统一协议，桌面优先，移动/Web 需设备认证；远端需认证/权限/生产禁用

- **契约要求**：统一 DevTools/Agent 协议；先桌面后设备认证的 mobile/web；远端连接始终需要认证、权限和生产禁用。
- **现状证据**：
  - 核心驱动：`crates/app/floom-app/src/drive.rs:114` `Driver`、`src/drive/server.rs:31` `enum Request`、`:161` `serve`、`:279-288` loopback TCP bind；`crates/app/floom-app` 有 `tests/drive.rs`、`drive_server.rs`（`Test`，未执行）。
  - DevTools transport：`crates/devtools/floom-devtools/src/transport.rs:2,90-110,126-146,192-219,447`，loopback-only bind、每会话 token、origin 检查；`tests/standalone.rs:212,370,426,480` 覆盖 loopback/token/origin/protocol；未发现权限/审批/审计/远端认证/生产禁用开关。
  - Agent/accuracy：`crates/system/floom-accuracy/src/agent/protocol.rs:15,20,27,52` 协议版本/命令；`agent/transport.rs:10,35-79,109-147,189` loopback + dev token（可 tokenless server 仅供测试）；`tests/agent_loopback.rs:25,39,47,75`、`agent_agent_loop.rs:233` 验证 loopback/拒绝错误或缺少 token。
  - MCP：`crates/app/floom-mcp/src/lib.rs:24-35,84-115,120-168` 将 MCP tool call 映射到 `Command::Tap`/`TypeText` 等；它是适配器，不启动 app（`docs/ai-first.md:57`）；没有写/执行权限模型或审批门。
  - 平台覆盖：`docs/developer-experience.md`/`docs/ai-first.md` 列桌面/iOS/Android/OHOS 驱动词汇；本轮未做设备验证，也没有找到统一协议跨平台一致性测试矩阵。
- **结论**：`Partial`。桌面 loopback token/origin 守卫与 MCP 适配器是已有资产；移动/Web 真实设备认证、统一传输语义、远端认证/权限/审批/审计/生产禁用均缺；列为 `Needs ADR/PoC`（协议安全）而不是直接 Replace 现有 loopback 工具。

## AC-9 — Runtime 按需组合，无隐性依赖（Feature Graph/二进制/运行时成本证据）

- **契约要求**：最小 Runtime 按需组合；用 Feature Graph、二进制和运行时成本证明无隐藏依赖；仅裁剪平台不等于证明。
- **现状证据**：
  - `crates/app/floom/tests/feature_graph.rs:13-18,36,43,51,93,111,129,146`：通过 `cargo tree` 断言 headless/默认不含平台/GPU 后端，检查 desktop/GPU/software/devtools bundle；但 `:51 default_features_are_headless_and_backend_free` 只检查既有的 headless/core/backend 名单，**没有断言 `floom-editor` 与 `floom-tsx`/`swc`**。
  - `crates/app/floom/Cargo.toml:115,123`：默认依赖同时包含 `floom-editor`、`floom-tsx`；`crates/frontend/floom-tsx/Cargo.toml:20-22` 普通依赖 `swc_ecma_parser = "=43.0.0"`、`swc_ecma_ast = "=27.0.0"`、`swc_common = "=24.0.0"`，与源码注释 `build-time only — it never ships`（此前阅读 `crates/frontend/floom-tsx/src/lib.rs:1-12`）和 AC-9 目标冲突。这是实打实的隐藏/过宽默认依赖（`dependency-audit.md` §6 / ledger `DEP-01`）。
  - `docs/performance.md:12-25`：体积基线（P1 485,904 B、P2 11.9 MiB showcase/11.1 MiB window）、大小门禁 `check-size-budgets.sh`、资源门禁 `memory.rs`/`allocation.rs`；但证据是单机/单次基线，未覆盖全平台；`scripts/check-size-budgets.sh` gate 需后续核对是否在 CI 与本地均运行。
  - `crates/app/floom/src/lib.rs:57-160` reexport 面较宽（含 `pub use floom_editor as editor;`、`pub use floom_tsx as tsx;`），即使 feature 可选，也需确认默认 feature graph/编译成本。
  - Runtime 内部：`crates/core/floom-runtime-core/src/lib.rs:12-26` 有 element arena/dirty/event router/scheduler；`crates/app/floom-app` 有 host 核心，但未找到 2.0 服务注册/按需组合的 Runtime service registry 实现证据。
- **结论**：`Partial`。已有 feature graph 测试和体积/内存门禁，可继续守；但 facade 默认依赖含 editor/TSX（swc）已构成可复现的依赖泄漏，且缺 Cargo tree 对 swc/editor 的断言与 runtime 组合成本证明。`DEP-01` 处置：`Refactor`（将 editor/tsx 改为 opt-in feature/边界外依赖，保留 crates 与能力，不删除资产）。

## AC-10 — 开发反馈测量：区分变化类型、参考环境/场景矩阵、`<2s` 目标诚实报告

- **契约要求**：区分 UI/资源、逻辑、原生改动；定义参考环境/场景矩阵；保留 `<2s` 目标并报告失败/未测，不能静默放宽。
- **现状证据**：
  - `docs/developer-experience.md:1,16,20-35,40,128`：目标“改一行两秒内看见结果”；`--watch` 当前是文件级热重启；`:128` 明确目标 `文件改动 → 窗口重绘 ≤ 2 s（--watch，中位）`；`:40` 已知重启闪烁/watch 只覆盖 src；没有按 UI/资源、逻辑、原生三类拆分的测量表。
  - `crates/app/floom-cli/src/run_app.rs:220-261`：watch/restart 循环记录 detect/debounce/rebuild/relaunch 等时间（源码计时日志存在），但没有自动化 benchmark/断言、没有固定参考机器/版本记录、没有中位数/失败报告输出格式。
  - `docs/performance.md` 的 P9/P10/P11（帧预算、首帧、点击延迟）是运行时/交互延迟测量，不等同于开发反馈 `改代码→看见结果`；`scripts/manual/probe-frame-budget.sh` 等为手工探针。
  - 未发现 `scripts/` 中针对 `floom run --watch` 的自动化耗时测量；`docs/developer-experience.md` 有 `floom doctor`/`floom verify` 等开发工具，但没有针对 dev-feedback 的验收门禁。
- **结论**：`Partial`。目标和日志计时是资产；缺按变化类型分类的场景、参考环境矩阵、自动化测量与失败报告。ledger `DEV-01` 为 `Needs ADR/PoC`（先定义测量协议，再改 CLI 状态保留）。

## AC-11 — 跨平台共享语义/状态/契约，允许原生呈现差异，测试行为/语义而非逐像素相等

- **契约要求**：跨平台共享应用语义、状态、契约；平台可原生呈现；用行为/语义测试，不要求像素完全相同。
- **现状证据**：
  - 共享抽象：`crates/core/floom-core`（Widget/Element 契约）、`floom-types`、`floom-runtime-core`、`crates/core/floom-accessibility/src/lib.rs:2-22`（语义树/adapter ABI/动作）、`crates/app/floom-app/src/lib.rs:4790-4802` 语义刷新、`:3568` `build_semantics_node`；`crates/devtools/floom-testkit` 提供 headless test harness。
  - 语义/行为测试存在但分散：`crates/app/floom-app/tests/semantics.rs`、`crates/core/floom-accessibility/tests/semantics.rs`、`crates/app/floom-app/tests/interaction.rs`、`native.rs`；多平台 adapter 有各自 tests（desktop/android/ios/harmony/web）。快照/像素测试在 `floom-snapshot` 与 renderer tests；`docs/performance.md`/`docs/developer-experience.md` 说明像素 golden 是平台 tolerant，不是跨平台像素相等。
  - 平台语义不齐：`crates/platform/floom-platform/src/capabilities.rs:19,23,124-135` 与 `crates/platform/floom-platform-desktop/src/winit_backend.rs:806-807` 显示 a11y/web capability 仍存在文档与实现漂移；移动端/Web a11y 证据（iOS `idb describe-all`、Android/OHOS 历史）不等于统一语义测试通过。
  - 未发现单一跨平台 contract/semantics 测试套件或矩阵在 CI 中逐平台运行；`docs/gates/*.md` 记录设备门槛但本轮未重跑。
- **结论**：`Partial`。共享 core/semantics/host 契约和若干语义测试是强资产；缺统一跨平台行为/语义一致性套件及 a11y 语义验证矩阵。处置方向：共享 core/testkit `Keep`，平台呈现 `Keep`，补跨平台语义测试（`Needs ADR/PoC` `ADR-11`），不要求像素一致。

## AC-12 — AI-first：机器可读项目模型/诊断/验证工具；写/执行受权限、范围、审批、审计约束

- **契约要求**：提供机器可读项目模型、诊断、验证工具；agent 写/执行必须受 permission/scope/approval/audit 约束。
- **现状证据**：
  - 已有机器接口：`crates/devtools/floom-devtools/src/transport.rs:90-146`（loopback + token + origin，inspector/开发工具传输）；`crates/system/floom-accuracy/src/agent/protocol.rs:15-52` 版本化 agent protocol/命令；`crates/app/floom-mcp/src/lib.rs:24-168` MCP stdio 适配器（tree/semantics/tap/type/screenshot 等）；`crates/app/floom-cli/src/main.rs:837-882` `floom verify` 静态验证 + `--host` 真实窗口驱动校验；`docs/ai-first.md:26,57,87` 记录 `floom-mcp` 与工具面。
  - 权限/安全：devtools/agent transport 有 loopback-only、dev token、origin 检查；`crates/app/floom-mcp` 本身不启动进程，但可对已运行 app 发 Tap/Type 等命令。全仓未找到 permission/scope/approval/audit log 枚举或执行门，也未找到生产构建强制禁用 devtools/agent/drive 的编译期或配置开关（需要后续以编译特征/环境检查确认）。
  - 写/执行工具：`floom` CLI 有 `create`/`run`/`package`/`drive` 等命令；`crates/app/floom-cli/src/run_app.rs` 直接构建/启动进程，未见审批或权限分级；`crates/app/floom-mcp/src/lib.rs:97-115` tool_call 对 Tap/TypeText 直接转 `Command`，无 scope/确认参数。
  - Agent 自验资产：`floom-accuracy` 有 benchmark/evaluation/gallery（`tests/benchmark.rs`, `evaluation.rs`, `gallery.rs`）；`docs/developer-experience.md`/`docs/ai-first.md` 有“AI 能读能改能跑能验”目标。
- **结论**：`Partial`。机器协议/MCP/verify/agent benchmark 是已有资产（`Keep`/`Refactor`）；权限、范围、审批、审计、生产禁用是系统性缺口，列为 `Needs ADR/PoC` `ADR-12`（统一安全边界），不能把 loopback token 当作完整权限模型。

## AC-13 — 源码审计与选型治理：冻结前完成检查，Keep/Refactor/Replace/Remove 账本，关键选择需 PoC/ADR/Owner

- **契约要求**：在选型冻结前审计现有实现与依赖；形成 Keep/Refactor/Replace/Remove ledger，每项有证据/理由/风险/缺口/所需批准；关键选择经 PoC/ADR/Owner。
- **现状证据与交付**：
  - 本目录交付：`workspace-inventory.md`（完整 workspace/测试/CI 清单）、`dependency-audit.md`（依赖/重复/构建耦合/供应链风险）、`implementation-evidence.md`（本文件，AC-1–AC-13 逐条）、`keep-refactor-replace-remove-ledger.md`（逐项处置与证据/风险/批准要求）。
  - 治理基础：`docs/decisions/floom-2.0-decision-ledger.md:26-45` 的 Q240–Q253 归属、`docs/architecture-2.0/architecture-contract-freeze.md`（G1–G8、冻结 hash）、`docs/decisions/README.md` 证据声明；本轮保持 Q1–Q239 `Unknown`、Q240–Q253 `E1`、实现 `Not Audited`（契约状态不因本审计改变）。
  - 账本中关键待批项（详见 ledger）：`DEP-01`（facade 默认 editor/TSX/swc 泄漏）、`WEB-01`/`WEB-02`（Web 主路径与 DOM 无障碍桥接）、`PLG-IDL`（插件 IDL/绑定/隔离协议）、`SEC-01`（统一协议权限/审批/审计/生产禁用）、`DEV-01`（反馈测量与状态保留交付）、`ADR-*` 等；均标 `Needs ADR/PoC` 或 `Owner` 批准，未在本阶段执行重构。
- **结论**：`Partial`（治理流程本阶段完成静态证据与账本；处置尚未批准/实施）。本审计没有修改产品代码、依赖锁、CI 门禁或平台能力声明；所有 Replace/Remove 仅为有证据的提案，需按 ledger 的 Required Approval 进入后续阶段。

---

## 审计限制与未验证项

1. **未运行**任何 build、test、bench、CI job、模拟器/真机脚本、性能探针；所有 `Test` 项只表示测试源码存在及断言意图，不表示通过。
2. 平台能力历史记录（`docs/gates/*.md`）只作为 `Documentation/Platform` 证据引用，未在 Phase 1 重测；设备-gated/跳过项保持未验证。
3. Q1–Q239 仍为 `Unknown`；Q240–Q253 仍为 E1 决策证据、实现状态不因本审计改为已实现。任何目标值、平台承诺、验收阈值未被本审计补写。
4. 依赖审计为静态 metadata/源码/配置口径，非许可证法律意见或完整供应链审计；`Cargo.lock` 哈希/许可证文件未逐一人工核验。
5. 外部 Phase 0 报告位于仓库外层审计目录（非本目录交付物），本文件结论以仓库内可复现的路径/行号为主；如需追溯 Phase 0 细节，应单独复核其来源，不能把外部报告当实现证据。
