# ADR-06 — Platform × Capability × Provider Certification

| 项 | 值 |
|---|---|
| ADR | ADR-06（Draft） |
| 状态 | **DRAFT** |
| Owner Review Status | **DRAFT / PENDING** |
| 日期 | 2026-12-30 |
| 授权依据 | Owner 2026-12-30 裁定 OD-10：仅授权 ADR-06 Draft 编写；PoC 与产品实现均未授权 |
| 关联合同条款 | AC-2（实施真实性）、AC-6（WebView / Native Composition 能力矩阵与认证）；关联 AC-1、AC-3、AC-4、AC-5、AC-11 |
| 关联 Phase 2 项 | GAP-02、GAP-03、GAP-05、GAP-08、GAP-09、GAP-19（并关联 GAP-04、GAP-07、GAP-16） |
| 关联 Phase 1 项 | `CAP-01`、`PLAT-03`、`TEST-02`、`WEB-04`、`PLG-02` |
| 关闭记录 | [`owner-closure.md`](../phase-2-reconciliation/owner-closure.md) |

> 本文件仅为 Draft。它不构成已接受 ADR、PoC 授权、技术选型或产品实现授权；不得把任何认证等级、平台承诺或 Provider 选项视为已选。

## Context / Problem

现有 Floom 1.x 在多个平台/适配层有真实源码、测试源码和历史文档，但尚无一统一的「平台 × 能力 × Provider × 证据」认证视图：

- 平台能力位与文档存在漂移：`crates/platform/floom-platform/src/capabilities.rs:19` 仍称 `ACCESSIBILITY ... none of them yet`，而 desktop `winit_backend.rs:806-807` 会在 bridge 安装时动态加入 `ACCESSIBILITY`；`capabilities.rs:124-135` 的 `web_default` 含 `NATIVE_VIEW` 等，但说明仅是 TextInput 窄路径；`crates/platform/floom-platform-web/src/accessibility.rs:1-16,27-55` 在 DOM bridge 未接线时公开 4 类 a11y 能力位。
- WebView 测试有 skip-as-pass 风险：`crates/ecosystem/plugins/floom-plugin-webview/tests/native_view.rs:105-114`（另一处 `:115-124`）在主线程/环境不满足时打印 `SKIP` 后仍通过；参考屏为 `"External content placeholder."`（`screens.rs:80,130,134-143,264-276`，`gallery.rs:55-61` 断言含 `Phase 17` 占位说明）。这些应作为诚实占位保留，但不得作为真实 Provider 支持证据。
- 现有平台 Provider 源码与测试分散在 desktop/ios/android/ohos/web/tui/window，历史门禁记录（`docs/gates/*.md`）存在但不是当前认证；Phase 1 只读核对未运行任何设备/平台验证。
- 合同 AC-2/AC-6 明确要求：能力矩阵、真实 Provider 认证、缺失必须标 `Unsupported`、不得用空实现模拟支持、单平台缺口不得阻塞其他平台已有真实 Provider 的交付；但具体平台清单、认证方法和发布门槛待 Owner Review 与后续证据补齐。

如果没有统一的认证模型，就可能把窄实现、占位、未重测源码或历史测试记录误报为 `Supported/Implemented`，也可能让一个平台缺口被误扩为所有平台结论。因此需要本 ADR 定义认证事实模型、证据门槛、诚实声明和缺口隔离规则，不预选具体 Provider 技术或认证等级名称。

## Frozen Contract References

依据 `docs/architecture-2.0/architecture-contract-draft.md`（Frozen v1；冻结记录 [`architecture-contract-freeze.md`](../architecture-contract-freeze.md)，SHA-256 `a73de27b41ef2584310aa9a79c1392d2574411cf8ff6d0eb3549e373571d9bfa`）：

- **AC-2**：禁止空实现/占位/固定返回/硬编码演示/虚假能力声明；`Supported/Implemented` 必须有真实实现与验收证据，否则标未实现、未审计或 `Unsupported`。
- **AC-6**：
  1. 建立 WebView / Native Composition 的**平台能力矩阵**；
  2. 能力仅按**真实 Provider 认证**结果开放；认证按平台、Provider 与可追溯验证证据记录，不预先定义验证等级；
  3. 缺失或未认证必须明确标注 **`Unsupported`**，不得用空实现模拟支持；
  4. 一个平台/Provider 的缺口不得冒充全平台结论，也不得阻塞其他平台已有真实 Provider 的交付；
  5. 具体平台清单、认证方法和发布门槛待 Owner Review 与后续证据补齐。
- **关联合同边界**：AC-3（DOM/CSS 主路径不变、Canvas 保留但不能等同已交付）、AC-4/AC-5（插件 IDL、信任分级与隔离边界分别由 ADR-04/PoC 处理）、AC-11（跨平台共享应用语义/状态/契约，允许原生表现差异，不要求像素一致）。

> 不改变 Q1–Q239 `Unknown` 与 Q240–Q253 `E1`；不修改冻结合同或 Phase 1 历史证据。

## Phase 1 / Phase 2 Evidence

### Phase 1 证据

- [`implementation-evidence.md`](../phase-1-audit/implementation-evidence.md)：AC-6 现有对照显示 `floom-plugin-webview` 的 macOS/iOS/Linux/Windows 原生 arms 仅为源码，Android/TUI/Web/OHOS 明确拒绝；`floom-platform-web` 有 DOM bridge stub，无障碍能力位为未接线状态；`floom-platform-desktop` 有真实动态能力位与 text/accessibility bridge 代码，但无当前统一设备证据；`crates/ecosystem/plugins/floom-plugin-webview/tests/native_view.rs` 含环境不满足 skip-as-pass。AC-2/AC-6 均缺统一认证矩阵与发布门槛。
- [`keep-refactor-replace-remove-ledger.md`](../phase-1-audit/keep-refactor-replace-remove-ledger.md)：
  - `CAP-01`（认证矩阵/能力真值）`Needs ADR/PoC`；
  - `PLAT-03`（平台能力声明/文档校准）`Refactor`；
  - `TEST-02`（测试基础设施、skip 语义）`Refactor`；
  - `PLG-01`（22 插件保留）`Keep`，`PLG-02`（WebView 占位/Provider 处置）`Refactor/Remove 候选`需 ADR；
  - `WEB-03`（Canvas renderer）`Keep`，`WEB-04`（Web a11y/平台适配）`Refactor`。
- [`dependency-audit.md`](../phase-1-audit/dependency-audit.md)：22 插件含 22 个 `build.rs`/`cc` 原生构建链、各平台原生 SDK 条件依赖；构建耦合需治理但不据此认定平台能力支持；本 ADR 不修改依赖或构建。
- Phase 1 行号引用：`crates/platform/floom-platform/src/capabilities.rs:19,23,124-135`，`crates/platform/floom-platform-desktop/src/winit_backend.rs`（动态 ACCESSIBILITY 位，如 `:806-807`），`crates/platform/floom-platform-web/src/accessibility.rs:1-16,27-55`，`crates/platform/floom-platform-web/src/lib.rs:79-88,278-283`（DomBridge stub/self-test），`crates/ecosystem/plugins/floom-plugin-webview/tests/native_view.rs:105-114`，`crates/ecosystem/plugins/floom-plugin-webview/src` 原生 arms/拒绝平台列表，`examples/floom-gallery/src/ui/screens.rs:80,130,134-143,264-276`、`gallery.rs:55-61`（占位说明）。

### Phase 2 证据与 Owner 裁定

- [`gap-register.md`](../phase-2-reconciliation/gap-register.md)：GAP-02（缺冻结矩阵与 Supported 门禁）、GAP-03（Web a11y/能力位可能虚假支持）、GAP-05（WebView 真实 Provider 认证/占位/skip-as-pass）、GAP-08（缺统一矩阵与认证流程）、GAP-09（WebView 占位屏须标 Stub/Unsupported）、GAP-19（平台能力文档漂移）；关联 GAP-04（Web 主路径）、GAP-07（信任/隔离）、GAP-16（跨平台行为语义）。
- [`adjustment-proposals.md`](../phase-2-reconciliation/adjustment-proposals.md)：P-02（真实 Provider 认证矩阵与显式 `Unsupported` 空缺）；P-04 关联（Web 适配/无障碍）、P-05/06 关联（安全与插件边界不混同）。
- [`adr-poc-and-owner-decisions.md`](../phase-2-reconciliation/adr-poc-and-owner-decisions.md)：`ADR-06` 对应 `CAP-01`/`PLAT-03`/`TEST-02` 等；建议未来 `PoC-CAP-01`（另授权）。
- **Owner OD-02（APPROVED，2026-12-30）**：能力优先、平台分别认证；暂不承诺所有平台同时 Supported；Supported 必须具备真实 Provider、行为和平台证据；skip、占位和历史测试记录不能作为通过证据。
- **Owner OD-04（APPROVED，2026-12-30）**：MVP 允许可信静态 Provider；保留 22 插件和现有 C ABI；IDL 长期迁移；静态链接不得称 sandbox；未认证 WebView/Provider 不得宣称 Supported。
- **Owner OD-03（APPROVED）**：DOM/CSS 为 Web 语义主路径，Canvas 保留；未真实验证不得宣称 DOM/CSS 主路径完成。
- **Owner OD-10**：仅授权 ADR Draft；不授权 PoC/产品实现。

### 证据边界

所有结论源自只读源码/测试源码/文档对账；未在 macOS/Linux/Windows/iOS/Android/OHOS/Web/TUI 运行测试或设备验证。既有测试中 `SKIP` 或占位不得计为通过；历史 `docs/gates/*.md` 不等同当前认证证据。`Unsupported` 结论仅表示当前证据范围内无已认证 Provider，不表示永远不支持。

## Goals / Non-goals

### Goals

1. 定义统一事实模型：**Platform × Capability × Provider × Evidence**，可机器读取、逐项追溯、支持 diff 与复核。
2. 定义认证流程：从证据采集、核验、记录到开放/维持/撤销 `Supported` 的门槛；认证按平台/Provider/能力分别记录。
3. 确立默认状态与诚实声明：无真实实现/未认证必须 `Unsupported`；占位、stub、窄实现、skip、历史记录不得冒充支持；暴露缺口而不阻塞其他平台已有 Provider 交付。
4. 定义证据分类/来源要求（源码、测试运行、CI、平台/设备、文档）与可重测性、环境记录、负例与失败报告要求，不预设“认证等级”名称。
5. 定义能力位/文档/矩阵的一致性原则，避免 `capabilities.rs` 与 runtime 动态能力位漂移。
6. 定义与插件/WebView/安全/跨平台语义 ADR 的边界和接口；为未来 `PoC-CAP-01` 提供待验证问题与退出条件。

### Non-goals

- 不选具体平台支持清单、MVP 平台优先级或发布路线；不承诺所有平台同时 Supported。
- 不选 WebView 实现技术、原生 Provider 框架、IDL 语法/生成器、权限/信任模型、跨平台测试框架或 CSS/DOM 适配技术。
- 不运行 PoC/设备测试，不修改源码、测试、Cargo/feature、CI、脚本或文档生成器。
- 不预定义验证等级（如 L0/L1 等）、评分或数字门槛名称；可在 PoC 中比较但不在此锁定。
- 不删除或清理现有占位/能力位/插件/测试；这些是后续批准后再动。
- 不修改 Phase 1 台账处置、Architecture Contract v1 或 Q 证据等级。

## Constraints and Invariants

1. **AC-2 真实性**：任何 `Supported/Implemented` 必须有真实实现与验收证据；无证据默认 `Unsupported`/未审计，不得以空实现或占位模拟。
2. **AC-6 逐平台认证**：能力只按真实 Provider 认证结果开放；按 Platform/Provider/能力记录；不预定义等级；`Unsupported` 显式标注。
3. **OD-02 证据四排除**：skip、占位、历史测试记录、未重测源码不能作为通过证据；环境不满足必须报告未验证，不能通过。
4. **缺口隔离**：一个平台/Provider 缺口不得冒充全平台结论，不得阻塞其他平台已有真实 Provider 的交付；同时不隐瞒缺口。
5. **矩阵唯一事实源**：能力矩阵/文档/能力位必须有一致性校验；静态声明与运行时动态能力位冲突按未认证/Unsupported 处理并记录，不按乐观声明放行。
6. **WebView 占位诚实**：gallery 占位屏只能标 `Stub`/`Unsupported`，不得进入支持或参考屏证据链；可保留为诚实占位但不可作为 Provider 认证。
7. **插件边界**：MVP 允许可信静态 Provider（OD-04），但静态链接不是沙箱，也不能自动获得各平台 `Supported`；插件 IDL/隔离由 ADR-04 处理。
8. **Web 主路径边界**：DOM/CSS 主路径与 Canvas 保留并行；Canvas 真实能力不证明 DOM/CSS 主路径完成（AC-3/OD-03）。
9. **语义与表现分离**：认证以行为和语义为主，允许平台原生表现差异，不要求像素一致（AC-11）；像素/截图可作辅助非充分证据。
10. **可追溯与版本性**：每条认证记录需要平台/Provider/能力/证据来源/版本/环境/日期/结果/缺口；历史记录失效或需复核，不自动延续。
11. **不预选技术/等级**：本 ADR 不指定技术栈、平台清单、验证等级名或数值阈值；具体认证方法/门槛需 Owner Review 与后续证据。
12. **Owner 边界**：当前仅 Draft；PoC 与实现均单独授权。

## Options and Trade-offs

> 以下为结构性选项，旨在供 Owner/PoC 讨论；均**未被选中**，不构成默认或技术选型。

### 选项维度 1：认证矩阵的事实来源与维护方式

- **A. 声明式矩阵为单一事实源，自动校验能力位/文档/测试引用**：Platform × Capability × Provider × Evidence 记录为可机读清单，CI/脚本检查文档与运行时声明漂移。
  - 优点：可审计、可 diff、强制 `Unsupported` 显式；减少漂移。
  - 代价：需维护元数据和校验链；初期迁移成本；格式不在此预选。
- **B. 以运行时能力位为主，矩阵/文档由生成或同步**：从平台 Provider 注册与测试结果导出矩阵。
  - 优点：贴近实现，减少手写漂移。
  - 代价：动态行为/环境差异可能让可移植证书难复现；需防止把未接线能力位导出为支持。
- **C. 人工/流程评审矩阵 + 周期性复核**：以文档化门禁评审为主要手段，工具只做辅助。
  - 优点：轻、灵活，适合过渡期。
  - 代价：易漂移、遗漏；证据可追溯性和一致性较弱。

### 选项维度 2：认证证据强度与层级组织

- **A. 单层门槛（认证/未认证）**：只有满足真实实现+行为+平台证据才可 `Supported`，否则 `Unsupported`；不设内部层级。
  - 优点：简单、诚实、符合不预定义等级。
  - 代价：难以表达“源码存在但未运行/部分平台”等中间状态；过渡沟通成本高。
- **B. 多状态事实模型（非等级）**：区分 `Implemented/Partial/Stub/Unsupported/Unknown/Needs Recheck` 等事实状态，但只有满足门槛才映射 `Supported`。
  - 优点：可保留过渡/未审计信息，不掩盖缺口；支持分阶段。
  - 代价：状态语义和转换规则需严格定义，避免新“伪等级”混淆。
- **C. 分级认证（未来定义）**：引入多级验证等级（名称/门槛后定）。
  - 优点：可渐进提升证据要求。
  - 代价：AC-6 明确“不预先定义验证等级”，且易被误读支持层级；需谨慎，不作为本 ADR 选定方案。

### 选项维度 3：未认证能力与占位/窄路径的处理

- **A. 默认为 `Unsupported` + 显式缺口清单；占位单独标 `Stub`**：能力位/文档早期校准，未认证不能进 Supported；保留占位但明确非证据。
  - 优点：最符合 AC-2/AC-6/OD-02/OD-04，减少虚假支持。
  - 代价：部分历史声明需降级/补证，过渡期用户预期受影响；需 Owner 接受。
- **B. 保留现有能力位并加注“实验性/部分”**：以注释/标签缓解，不立即改默认。
  - 优点：改动小、兼容现有行为。
  - 代价：容易被工具/用户当成支持；与“空实现不得模拟支持”冲突风险高。
- **C. 未认证能力从平台 API 移除，待认证再加回**：以删除防误导。
  - 优点：最强真实性保障。
  - 代价：兼容/迁移风险大，超出本阶段授权；可能违反保留资产/OD 方向，必须逐项批准。

**决策延迟**：上述选项与组合由 Owner 在 PoC/ADR Review 后决定；本 Draft 不写“选择 A”等结论。

## Risks

1. **虚假支持**：未认证 Provider、窄实现或占位被标 `Supported`，违背 AC-2/AC-6；需门禁与负例。
2. **skip-as-pass**：环境不满足/缺主线程等被当成通过；需测试语义硬约束与未测报告。
3. **能力位漂移**：`capabilities.rs` 静态声明与动态能力位/文档不一致；需一致性校验或生成策略。
4. **平台缺口被误扩/阻塞**：单平台缺口被当成全平台不支持，或反过来阻塞其他真有 Provider 的平台；需逐平台记录与隔离规则。
5. **认证过重拖慢交付**：若门槛/流程过重，可能影响 MVP 与其他平台交付；需渐进证据与清晰门槛。
6. **历史证据误沿用**：旧 `docs/gates` 或过去测试被当当前认证；需版本/环境/时间戳与复核状态。
7. **占位误入证据链**：WebView/gallery 占位被当参考屏/支持证据；需明确 `Stub` 边界。
8. **插件/安全边界混淆**：可信静态插件或 loopback 行为被当成平台能力认证或信任隔离；需跨 ADR 边界。
9. **测试不可重复**：缺少环境/平台/版本记录导致 PoC/认证不可重复；需参考环境与原始输出。
10. **误选技术/等级**：本 ADR 若在无 PoC 前锁定平台清单/框架/等级，将违反 Owner 授权；必须保持待定。

## Required PoC Evidence

> 未来 `PoC-CAP-01`（需 Owner 单独授权；当前未授权、未执行）至少应提供：

1. **完整事实矩阵草案**：覆盖 Phase 1 审计有证据的平台/能力/Provider（至少 WebView/Native Composition 相关平台、Web Canvas/DOM/a11y 相关能力、desktop text/accessibility、iOS/Android/OHOS 现有原生 Provider、TUI 等），每行含 Platform、Capability、Provider、当前证据引用、状态（真实实现/部分/占位/缺失/未重测）、`Unsupported` 与否；不得把未审计项静默省略。
2. **证据分类与可重复性**：逐项标注证据类型（源码、测试源码、实际运行测试、CI、平台/设备、文档）、版本/提交、环境、命令、原始结果、日期、是否重测；历史记录单列，不计当前认证。
3. **正例认证证据**：至少一个真实 Provider 闭环在声明平台上通过行为/语义测试；证明其不是空实现/占位；记录可重复运行。
4. **负例/拒绝证据**：
   - 未认证/缺失/占位能力输出 `Unsupported`，不冒充支持；
   - skip/环境不满足不会被记为通过；
   - 窄实现（如仅 TextInput 的 WebView/a11y 能力位）不被计为完整能力支持；
   - 一个平台缺口不会阻塞另一个平台真有 Provider 的交付，也不会被误扩为全平台结论。
5. **一致性校验证据**：演示矩阵与能力位/文档的一致性检查能发现至少一种漂移（如 `capabilities.rs:19` 与 desktop 动态位冲突、Web a11y 未接线位）并给出处理建议/失败信号；不要求在当前阶段修改源码。
6. **WebView 占位与 skip 边界证据**：明确 gallery 占位只能标 `Stub/Unsupported`；演示 skip-as-pass 场景在认证语义下保持未认证/不通过，不得借此宣称 WebView Supported。
7. **与插件/语义/安全 ADR 的接口检查**：说明 IDL/隔离/信任分级、DOM/CSS 主路径与跨平台行为语义认证如何引用到本矩阵，避免重复定义或互相矛盾。
8. **诚实报告**：列出未测平台、失败项、证据缺口与风险接受项；不得把静态对账或 PoC 描述为产品支持或已完成实现。

## Acceptance / Exit Criteria

1. **Owner 批准**：Owner 审阅并接受本 ADR 的矩阵模型、认证门槛、`Unsupported`/占位/exclusions 规则与 PoC 证据要求；当前 `DRAFT / PENDING`，不得自行 Accepted。
2. **PoC 通过**（另行授权后）：`PoC-CAP-01` 覆盖正例、负例、漂移检测、skip/占位边界与跨平台缺口隔离，结果可重复且诚实报告失败/未测项。
3. **认证事实模型可执行**：接受后的 ADR 可产生逐项可追溯的 Platform × Capability × Provider × Evidence 记录；每条 `Supported` 都有真实实现+行为+平台证据，未满足为 `Unsupported`/未认证。
4. **不预选技术/等级**：未引入未经 Owner 批准的认证等级名称、平台清单承诺、Provider 技术或实现阈值；若有建议需标注待 Owner 选择。
5. **跨 ADR 边界清晰**：与 ADR-04（插件/隔离）、ADR-05（安全/权限）、未来 Web/平台 ADR 的边界与引用无冲突；不把静态链接当 sandbox，不把 Canvas 当 DOM/CSS 主路径完成。
6. **无越权修改**：不修改冻结合同、Phase 1 历史、OD-01–OD-10 决定、Q 证据等级或未经批准的源码/依赖/CI。
7. **诚实文档**：文档与矩阵口径一致；历史 `docs/gates/*.md` 仅作为历史依据并明确复核状态；无 skip/占位冒充通过。

## Explicitly Deferred Decisions

- 具体平台清单、首批认证目标平台与发布路线（Owner 后续决定）。
- WebView/Native Composition Provider 技术、Web DOM/CSS 实现栈、跨平台测试框架、设备/模拟器测试基础设施。
- 验证等级名称/数量（AC-6 明确不预先定义）；认证有效期、复核周期、撤销流程与责任人。
- 矩阵文件格式、生成/校验工具、CI 集成方式与失败策略；能力位/文档修正时机。
- 具体平台/Provider 的 `Supported/Unsupported` 判定结果（需真实证据与 Owner 批准，不能在 ADR Draft 阶段写死）。
- 是否/何时执行 `PoC-CAP-01` 与资源范围（当前 Not Granted）；首批实际认证目标。
- 产品源码/测试/CI/Cargo/脚本变更（当前 Not Authorized）；Phase 1 台账处置变更（保持未批准提案）。
- 与 ADR-04/05、ADR-03/07/08/09 等未完成 ADR 的细节接口；仅保留一致性约束。

## Owner Review Status: DRAFT / PENDING

本 ADR 仅按 Owner 2026-12-30 OD-10 授权形成 Draft，等待 Owner 审阅。未运行任何 PoC 或平台测试，未修改任何产品实现、测试、依赖或 CI，未宣称任何平台/Provider 已认证或 `Supported`。PoC Authorization: **NOT GRANTED**；Product Implementation Authorization: **NOT GRANTED**。
