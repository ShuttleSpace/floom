# Floom 2.0 Phase 1 — 只读源码与依赖审计

> 基线：`HEAD = 7b848af1`（`docs: add phase 1 read-only source and dependency audit prompt`）
> 执行方式：只读源码、配置、文档与元数据 **（未运行任何 build / test / bench / 设备验证 / 性能测量）**
> 契约依据：`docs/architecture-2.0/architecture-contract-draft.md`、`docs/architecture-2.0/architecture-contract-freeze.md`、`docs/decisions/floom-2.0-decision-ledger.md`
> 决策状态：Q1–Q239 保持 `Unknown`；Q240–Q253 保持 `E1`（Conversation-Recovered）；实现审计状态以本目录证据为准

## 1. 交付物

| 文件 | 内容 |
|---|---|
| `README.md` | 本总览、方法、统计与主要发现 |
| `workspace-inventory.md` | 4 个 Cargo workspace、86 个第一方 package、测试/bench/CI/scripts 完整盘点与限制 |
| `dependency-audit.md` | 直接外部依赖、target 条件依赖、重复版本、构建耦合、供应链检查范围 |
| `implementation-evidence.md` | AC-1–AC-13 逐条现状判定、源码/测试/文档路径证据、缺口与证据类型 |
| `keep-refactor-replace-remove-ledger.md` | 46 项组件/依赖/治理处置账本，含理由、风险/缺口、所需批准与 ADR/PoC 清单 |

## 2. 范围与规模（静态口径）

- 根 Cargo workspace：**51 members = 43 个 `crates/**` + 8 个 `examples/floom-*`**。
- Satellite workspaces：**35 members = 22 个 plugin + 9 个 floom-ui + 4 个 floom-editor**；另有 11 个 vendor fork path packages（`crates/vendor/floem-winit`）。
- **第一方 workspace packages 合计：86**（4 个顶层 Cargo workspace，各自有锁文件）；不含 vendor fork 上游 package、被 exclude 的示例与 ignored 运行期 fixture。
- 根 `cargo metadata --locked --offline`：**497 packages = 51 workspace + 425 registry + 21 path**。
- 已跟踪测试文件：根 workspace **172** 个 `tests/**/*.rs`；satellite **355** 个（含三套设计系统约 100+/套）。另有 11 个根 bench 与 2 个 example target 列于 `workspace-inventory.md` §6。
- CI：4 个 workflows（`ci-core.yml`, `ci-platform.yml`, `ci-plugins.yml`, `docs.yml`）；`scripts/` 34 个文件（含 3 个预算/门禁脚本与 manual 探针）。
- 依赖：根 workspace **42 个直接外部 registry 依赖名 / 46 组唯一 kind+target 约束**（另有 40 个内部 crate 名、7 个 satellite/vendor path 包与 `floem-winit` patch）；metadata 中 **36 个重复包名**、74 个实例；`deny.toml` 仅覆盖根 resolution，忽略 4 个 advisory；无 first-party proc-macro。
- 被 `.gitignore` 排除的运行期 fixture（CLI `crates/app/floom-cli/fixtures/`、DSL `crates/frontend/floom-dsl/tests/fixtures/`）**不计入**源码 workspace；本机残留的 ignored 目录不应被当作仓库资产/成员。

## 3. 方法与证据口径

- 只读检查：`git ls-files`、`cargo metadata --locked --offline`、`Cargo.toml`/`Cargo.lock`/`deny.toml`/`Cross.toml`、workflow/scripts、`docs/`、源码测试引用；未执行任何项目代码（`cargo metadata` 只读元数据）。
- 证据类型：`Source`、`Test`（测试源码存在/断言意图，**不表示通过**）、`CI`、`Platform`（平台适配/门槛历史）、`Device`（历史记录，本轮未重测）、`Documentation`、`Missing`。
- `Partial` = 已有真实资产且有明确缺口；`Stub` = 占位实现；`Missing` = 未找到实现/文件；**不把历史 gate/设备记录当作本轮实测**。
- 处置定义：`Keep` / `Refactor` / `Replace` / `Remove`（仅移除无生产用途的 stub/依赖边/误导测试，不删除 1.x 功能 crate）/ `Needs ADR/PoC`。所有处置均为提案，批准前不实施。

## 4. AC-1–AC-13 结论摘要

| AC | 主题 | 结论 | 主要现状/缺口 |
|---|---|---|---|
| AC-1 | 独立 2.0 Vision | `Partial` | `docs/vision.md` 仍是 1.x 规范基线且含冲突非目标；无独立 2.0 Vision 成稿 |
| AC-2 | 契约优先、MVP 真实能力、禁止空实现冒充 | `Partial` | 契约/审批存在；缺冻结能力矩阵；Web a11y 位/DOM stub 存在过度声明风险 |
| AC-3 | Web DOM/CSS 主路径 + Canvas/WebGPU 复杂绘制 | `Partial`（Replace 候选） | `DomBridge` stub，a11y DOM 未接线；Canvas 渲染器是保留资产 |
| AC-4 | Plugin IDL 单一事实源/绑定/隔离域 | `Partial`（MVP ABI）/`Missing`（IDL） | 手写 C ABI/22 plugins 存在；无 IDL、生成器、隔离域 |
| AC-5 | 插件信任分级与隔离域；静态链接≠sandbox | `Partial`/`Missing` | 静态可信插件链路存在；无信任分级/隔离域；未发现把静态链接称 sandbox 的声明 |
| AC-6 | WebView/Native 能力矩阵与真实 Provider 认证 | `Stub/Partial` | WebView 参考屏是占位；测试 skip-as-pass；缺平台矩阵与设备认证 |
| AC-7 | UI/资源状态保留热重载，logic/native 边界 | `Partial` | keyed diff/remount/carry_state 机制存在；CLI `--watch` 仍是重启，LiveTree 两棵树未接线 |
| AC-8 | 统一协议、桌面优先、远端安全 | `Partial` | loopback token/origin/MCP 存在；无远端认证/权限/审批/审计/生产禁用 |
| AC-9 | Runtime 按需组合、无隐性依赖 | `Partial` | feature graph/体积/资源门禁存在；facade 默认依赖含 editor/tsx→swc，feature graph 未断言 |
| AC-10 | 开发反馈测量分类 `<2s` 目标 | `Partial` | 目标/计时日志存在；无参考环境矩阵与自动化测量 |
| AC-11 | 跨平台共享语义/状态/契约，非像素相等 | `Partial` | core/semantics/testkit 存在；无统一跨平台语义/行为套件，平台能力/文档有漂移 |
| AC-12 | AI-first 工具 + 写/执行权限审计 | `Partial` | MCP/agent/verify/devtools 存在；无权限/范围/审批/审计/生产禁用 |
| AC-13 | 源码与选型治理、ledger 与 ADR/PoC | `Partial` | 本审计五文件交付；处置仍待审批，未实施重构 |

汇总：**无 AC 达到 `Implemented`**（本轮未运行验证，大多数目标能力在文档/机制/部分实现层）；12 条 `Partial`，AC-6 为 `Stub/Partial`；AC-4/5/6 的 `Missing`/`Stub` 子项已在 `implementation-evidence.md` 单列。

## 5. 主要发现（按影响排序）

1. **最大隐藏依赖泄漏：`DEP-01`** — `crates/app/floom/Cargo.toml:115` 的 `floom-editor` 与 `:123` 的 `floom-tsx` 是非 optional 默认依赖；`crates/frontend/floom-tsx/Cargo.toml:20-22` 将 `swc_ecma_parser/ast/common` 放在普通 `[dependencies]`，与 `crates/frontend/floom-tsx/src/lib.rs:1-12` 源码“build-time only”注释及 AC-9 冲突；`crates/app/floom/tests/feature_graph.rs:51` 没有断言 editor/swc。处置：`Remove` 默认依赖边并加 feature graph 断言，**不删除 editor/tsx crate**；需 Owner/ADR（`ADR-09`）。
2. **Web 主路径和 a11y 是明确空实现/占位风险** — `crates/platform/floom-platform-web/src/lib.rs:79-88` 的 `DomBridge` 是 stub（仅测试引用 `:278-283`）；`crates/platform/floom-platform-web/src/accessibility.rs:1-16,27-55` 声称四个 a11y 能力位但 DOM bridge 未接线、`perform_action` 不可用；`crates/platform/floom-platform/src/capabilities.rs:124-135` web 默认能力包含 `NATIVE_VIEW` 等且需证明边界。建议 `Replace` `WEB-01`/`WEB-04`，`Remove` `WEB-02` stub；**保留 `floom-renderer-web` Canvas 资产**（`REND-03`）。
3. **WebView 认证不可信、缺能力矩阵** — `floom-plugin-webview` 参考屏明确是 `"External content placeholder."`（`crates/system/floom-accuracy/src/screens.rs:80,130,134-143`，测试 `crates/system/floom-accuracy/tests/gallery.rs:55-61` 断言占位）；`crates/ecosystem/plugins/floom-plugin-webview/tests/native_view.rs` 在缺主线程/平台时打印 SKIP 并通过（skip-as-pass）。处置：`PLG-02` Refactor + `TEST-02` 移除假通过语义 + `CAP-01` Needs ADR/PoC；未验证平台必须 `Unsupported`。
4. **已存在的强资产必须保留** — 保留模式 `floom-runtime-core`+`floom-app` host、软件/Vello/TUI 渲染、`floom-text` 字体/shaping、三套设计系统 + composites（300+ 测试）、`floom-editor`、`floom-dsl`/`floom-tsx`、原生 C ABI + 22 个插件、桌面/移动原生适配、keyed hot-reload 机制、devtools/accuracy/testkit/snapshot、性能/资源基线。**不要因 2.0 目标整体推倒**；总处置为 30 Keep / 4 Refactor / 3 Replace / 3 Remove / 6 Needs ADR/PoC（共 46 项，见 ledger）。
5. **状态保留热重载只完成机制层，未闭环到 CLI** — `floom-hot-reload` 的 keyed diff/watch/remount/carry_state 有测试源码（`tests/hot_reload.rs:56-211`, `watch.rs:15-94`, `crates/app/floom-app/src/lib.rs:1874,1889`）；但 `docs/developer-experience.md:30-37` 与实际 `crates/app/floom-cli/src/main.rs:57`/`crates/app/floom-cli/src/run_app.rs:220-261` 显示 `floom run --watch` 仍是重建重启；LiveTree 只是只读镜像，两棵树未接线。`DEV-01` 需先定 UI/资源/logic/native 边界、参考环境/场景与 `≤2s` 测量协议；不得把 `--watch` 改名冒充状态保留。
6. **安全/权限是系统性缺口而非单点 bug** — devtools/agent/drive/MCP 有 loopback + token/origin 基线（`floom-devtools/src/transport.rs:90-146,447` 等），但没有 permission/scope/approval/audit 或生产禁用；移动/Web/远端统一认证尚未实现。处置：保留现有 loopback 工具（Keep），`SEC-01` Needs ADR/PoC（`ADR-05`），不能把 loopback token 当完整授权。
7. **平台/文档/能力声明存在漂移** — `crates/platform/floom-platform/src/capabilities.rs:19` 文档说 a11y none yet，但 `floom-platform-desktop/src/winit_backend.rs:806-807` 动态加 `ACCESSIBILITY`；`docs/vision.md` 仍把 WebView/CSS 等列为非目标，与 AC-3 等冲突；`PLAT-03`/`DOC-02` 为 Refactor，`DOC-01` 旧 Vision 规范角色为 Replace（旧文档留作历史基线）。
8. **依赖底盘宽且需治理而非盲删** — 42 个直接外部依赖承担 real rendering/text/window/platform 工作；36 个重复包名/74 实例、4 个 ignored advisory、`deny.toml` 仅根 workspace、22 个插件 `build.rs`+`cc`、卫星 workspace 独立锁文件/重复 patch 是既有耦合风险。处置：`DEP-02` Keep、`DEP-03`/`BLD-01`/`VND-01` 相关 `ADR-02`/`ADR-08` 治理，不把重复依赖当作可删资产。

## 6. 待 Owner/ADR/PoC 的关键决定

详见 ledger §4；与 Phase 1 后续直接相关的主题：`ADR-02`（构建/依赖/vendor 治理）、`ADR-03`（Web DOM/CSS + Canvas 合成与 a11y）、`ADR-04`（插件 IDL/绑定/隔离域）、`ADR-05`（统一协议安全/权限/审批/审计/生产禁用）、`ADR-06`（平台 × capability × provider 认证矩阵）、`ADR-07`（状态保留热重载与开发反馈测量）、`ADR-08`（供应链/重复/advisory 策略）、`ADR-09`（Runtime 按需组合，优先处理 `DEP-01`）、`ADR-11`（跨平台共享语义测试）。

## 7. 验证与限制

- **执行过的验证**：仅本目录文档写入后做静态检查（链接/路径、git diff --check、账本行统计）；**未执行**任何 build/test/bench/平台设备验证。
- 测试数量为源码文件静态计数，依据 `workspace-inventory.md` §2/§5；测试是否通过未知。`docs/gates/*.md` 与历史设备/模拟器证据仅作历史 `Platform/Documentation` 引用，本轮未重跑。
- 依赖审计为静态 metadata/manifest/锁文件口径，不是法律意见或完整供应链审计；许可证/advisory/外部依赖许可证文本未逐一人工核验。
- Q1–Q239 仍 `Unknown`；Q240–Q253 仍 `E1`，实现状态不因本审计被改写为 `Implemented`。任何后续 PoC/测试结果应更新对应 AC/ledger 行并保留证据。

## 8. 下一步建议（非本阶段授权）

1. 先审这三份输出：`implementation-evidence.md`（AC 逐条证据）、`dependency-audit.md`（隐藏耦合/重复/供应链）、`keep-refactor-replace-remove-ledger.md`（Keep/Refactor/Replace/Remove 及批准要求）。
2. 对最高证据确定性的决策先走 ADR：`DEP-01`（feature 默认边界）、`WEB-01/02/04`（DOM/CSS + a11y + stub 清理）、`TEST-02`（skip-as-pass）、`PLG-03`（IDL/隔离域）、`SEC-01`（协议安全）。
3. 新一轮执行前更新基线并重新运行静态检查；PoC/构建验证属于后续授权阶段，本阶段不作实现承诺。
