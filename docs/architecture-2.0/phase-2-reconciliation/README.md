# Floom 2.0 Phase 2 — Architecture Reconciliation（架构对账）

> 基线：`HEAD = 98532497`（提交 `docs: add phase 1 read-only source and dependency audit`）
> Phase 1 源码证据基线：`7b848af1`（`98532497` 仅新增 Phase 1 审计文档，未改变 `7b848af1` 的任何源码/依赖/CI 文件）
> 契约依据：`docs/architecture-2.0/architecture-contract-draft.md`（Frozen v1，含 `architecture-contract-freeze.md`）
> 输入：`docs/architecture-2.0/phase-1-audit/` 五份文档
> 阶段性质：**只读架构对账与方案形成**；不实现产品能力、不做技术选型、不修改源码/Cargo/CI/测试、不执行 build/test/bench/设备验证。
> 决策状态：Q1–Q239 仍 `Unknown`；Q240–Q253 仍 `E1`（Conversation-Recovered）；本阶段所有分类、建议、差距和 ADR/PoC 问题均不构成 Owner 决定或实施授权。
> Owner Review（2026-12-30）：**ACCEPTED**；Phase 2：**CLOSED**；OD-01–OD-10：**Adjudicated**；G2-1–G2-7：**Owner Reviewed / Accepted as documentation gates**。详见 [`owner-closure.md`](./owner-closure.md)。Implementation Evidence：**unchanged**；Product Implementation：**Not Authorized**。

## 1. 本阶段边界（来自 Owner 指令）

1. 只把 Phase 1 的源码/依赖证据逐项映射到 AC-1–AC-13。
2. 区分现有能力、部分能力、空壳、缺失能力和证据不足。
3. 对照冻结合同识别架构偏差、依赖约束和迁移成本。
4. 形成差距清单、架构调整建议、待 ADR/PoC 的问题。
5. 明确哪些结论仍需 Owner 裁定；不把审计建议自动转成技术决策。

**不在本阶段做**：不改变架构方向，不选定 IDL 语法/生成器、Web 框架/CSS 方案、隔离技术、认证协议、权限模型、平台支持顺序、库替换或重构排期；不把 Phase 1 ledger 的 `Replace`/`Remove` 提案当作已批准；不把 `Test` 源码存在当作测试已通过；不恢复 Q1–Q239。

## 2. 交付物

| 文件 | 内容 |
|---|---|
| `README.md` | 范围、方法、结论摘要、阶段门槛与限制 |
| `ac-reconciliation-matrix.md` | AC-1–AC-13 逐条：Phase 1 证据映射、能力分类、合同匹配/偏差、依赖约束、迁移成本、下一道门槛 |
| `capability-classification.md` | 按能力域的现有/部分/空壳/缺失/证据不足分类与证据边界 |
| `gap-register.md` | 差距清单（GAP-01–GAP-21）、偏差 vs 可接受过渡、迁移成本与下一步 |
| `adjustment-proposals.md` | 架构调整建议（P-01–P-12），只给边界/不变量/证据要求，不选技术 |
| `adr-poc-and-owner-decisions.md` | 待 ADR/PoC 的问题清单 + 待 Owner 裁定事项（OD-01–OD-10）；二者与已批准事项分离 |

## 3. 方法与分类口径

- **证据来源**：Phase 1 五份文档所引用的源码、测试源码、CI/脚本、平台历史记录与文档；本轮不重新运行任何代码，只做对账、归并和差距分析。
- **分类（与 Phase 1 口径一致，但用于能力级归并）**：
  - `Existing`：找到可保留的真实实现资产及源码/测试证据；只表示静态存在，不表示已通过验收。
  - `Partial`：有真实实现或机制，但合同要求的范围/平台/闭环/验收尚未完整。
  - `Stub`：占位/空实现/仅能力位或假通过语义，不能当作真实能力证据。
  - `Missing`：未找到实现、契约产物或门禁。
  - `Evidence-Gap`：实现或声明可能存在，但缺少当前可复核的测试/CI/设备/平台证明。
- **合同匹配**：
  - `Aligned asset`：现有资产与合同方向一致，可作为基础保留；
  - `Transitional gap`：合同允许分阶段迁移/先 MVP 的差距（例如手写 C ABI → IDL 的迁移期、可信 Provider 先行的隔离缺口）；不是“已合规”，但不应误判为必须立刻推翻；
  - `Deviation candidate`：与合同明确要求冲突或存在“空实现/窄实现冒充能力”的风险，需 Owner/ADR/证据收敛；
  - `Governance gap`：流程、证据账本、供应链范围或决策归属缺口；
  - `Unverifiable in Phase 2`：只能由后续 PoC/设备/运行验证回答。
- **迁移成本**是定性相对量（`Low` / `Medium` / `High`），不是工期承诺：
  - `Low`：局部文档/配置/测试语义或单一边界整理；
  - `Medium`：跨若干 crate/接口或公共 feature 边界，需兼容性分析与回归证据；
  - `High`：跨平台/跨协议/跨 workspace 或需要真实设备认证与新契约测试，且存在多阶段迁移/回滚风险。
- **偏差与差距分离**：差距是“目标尚未达成”；偏差是“现状与合同/声明冲突，或证据可能误导”。Phase 2 不把差距等同于 Replace，也不把静态存在等同于 Implemented。

## 4. 结论摘要

1. **1.x 资产底盘真实且值得保留**：Runtime/Host、核心控件与布局、三套设计系统与 composites、编辑器、DSL/TSX 编译器、软件/Vello/TUI/embedded 渲染、文本 shaping/字体栈、桌面/移动/OHOS 适配、原生 C ABI 与 22 个插件、keyed 热重载机制、测试/准确度/性能基线均有多文件与测试源码证据；Phase 2 不支持“推倒重写”。（详见 `capability-classification.md`）
2. **没有任何 AC 达到 Implemented**：13 条 AC 均存在缺口或证据范围限制；其中明确 `Missing` 的关键合同产物是：独立 2.0 Vision、插件 IDL/绑定生成/隔离协议、信任分级/隔离执行、能力/Provider 认证矩阵、统一跨平台语义测试矩阵、完整 AI/DevTools 权限审批审计与生产禁用、端到端状态保留热重载闭环。
3. **明确偏差候选集中在 4 处**：
   - facade 默认依赖闭包包含 `floom-editor` 与 `floom-tsx` → 普通依赖 `swc_*`，与 AC-9 按需组合/无隐性依赖冲突（`DEP-01`/GAP-15）；
   - Web 无障碍适配器公布能力位但 DOM bridge 未接线，`DomBridge` 为 stub，且 Web 默认能力位可能过度声明；与 AC-2/3/6 的诚实能力声明冲突风险（GAP-03/04/09）；
   - WebView 参考屏是占位且测试存在 skip-as-pass，不能构成真实 Provider 认证证据；与 AC-2/6 冲突风险（GAP-05/08）；
   - Phase 1 账本与证据文档有少量处置/ID 不一致（如 `DEP-01` 在 ledger 为 Remove、在 AC-9 结论写 Refactor；AC-13 提到 `PLG-IDL` 而 ledger 为 `PLG-03`），属于治理一致性缺口，需在对账后统一（GAP-20）。
4. **可接受的过渡差距不应被误判成偏差**：手写 C ABI + 22 个静态可信插件是 AC-4/5 明确允许的 MVP 迁移基础；`--watch` 是重启式热更新且文档已如实说明，因此它是 AC-7/10 的差距而非“冒充”；`floom-renderer-web` Canvas 后端按 AC-3 必须保留为复杂绘制/迁移资产，不随 Web 主路径 Replace 删除。
5. **迁移成本集中在四条高风险主线**：Web DOM/CSS+Canvas 合成与真实 a11y；插件 IDL/绑定/隔离域与 22 插件构建链；统一协议的安全/权限/审批/审计与生产禁用；平台×能力×Provider 认证与跨平台语义测试。核心 Runtime/Widgets/设计系统/渲染/文本资产的迁移成本相对局部，主要是边界治理与回归证据，不是推倒重写。
6. **Owner 裁定不可省略**：MVP 能力/平台范围、Web/热重载/安全交付优先级、公共 feature 兼容策略、供应链风险接受、WebView/插件支持边界、独立 Vision 与 `<2s` 参考场景等，必须由 Owner 在 ADR/PoC 前或并行裁定；Phase 2 只提出问题，不替 Owner 作答。

## 5. Phase 2 交付门槛（作者自检结果；Owner 于 2026-12-30 审阅接受为文档门槛）

| 门槛 | 作者自检 | 说明 |
|---|---|---|
| G2-1 所有 AC-1–AC-13 有 Phase 1 证据映射 | 自检满足 | `ac-reconciliation-matrix.md` 逐条映射 |
| G2-2 能力分类区分 Existing/Partial/Stub/Missing/Evidence-Gap | 自检满足 | `capability-classification.md` |
| G2-3 偏差、差距、过渡差距分离，标明依赖约束与迁移成本 | 自检满足 | `gap-register.md` + matrix |
| G2-4 差距均有建议/ADR/PoC 或 Owner 归属 | 自检满足 | `gap-register.md` / `adjustment-proposals.md` |
| G2-5 Owner 决定与 ADR/PoC 问题分开，不自动决策 | 自检满足 | `adr-poc-and-owner-decisions.md` |
| G2-6 不修改源码/Cargo/CI/测试，不进行技术选型 | 自检满足 | 仅新增本目录 Markdown 文档；未运行 build/test |
| G2-7 不把静态证据当运行通过，不补写 Q1–Q239 | 自检满足 | 全篇沿用证据限制声明 |

> 注：G2-1–G2-7 是文档作者自检结果，不是运行测试通过。Owner 已于 2026-12-30 将 G2-1–G2-7 审阅接受为文档门槛并关闭 Phase 2；该接受不表示 AC-1–AC-13 已实现，也不表示任何测试已运行通过。详见 [`owner-closure.md`](./owner-closure.md)。

## 6. 验证与限制

- 本阶段只写文档；未执行任何 build/test/bench/设备/性能验证。所有 `Test` 仍只代表“测试源码存在及断言意图”，不代表通过。
- `docs/gates/*` 等历史记录只作历史平台证据引用，未在本阶段重测；设备-gated/skip 项仍为未验证。
- 迁移成本为定性分析，不含工期承诺；来源是 Phase 1 的静态盘点（crate 数、测试文件数、依赖/目标覆盖、跨 workspace 耦合与公共边界）。
- Phase 1 报告在 `DEP-01` 等少量表述上的不一致已在 `gap-register.md` GAP-20 记录，本阶段不修改 Phase 1 已提交文档；后续应通过单独受控修订/ADR 统一。
- Q1–Q239 保持 `Unknown`，Q240–Q253 保持 `E1`；本阶段不修改决策证据等级或实现状态为 Implemented。
- ID 维护约定：AC/GAP/ADR/P/OD/ledger 均使用稳定 ID；GAP 与 AC/ADR/OD/ledger 的多对多关联保持双向交叉引用，后续变更时需同步更新，且不自行裁定 `DEP-01` 等未决处置。
- 本阶段输出是**分析基线**，不是技术选型或 ADR 结论。Owner 已于 2026-12-30 接受 Phase 2 交付物并关闭 Phase 2（见 [`owner-closure.md`](./owner-closure.md)）；关闭不等于 AC-1–AC-13 已实现，后续 PoC 与产品实现仍未授权。

## 7. Owner Closure Record

- 2026-12-30 Owner Review：`ACCEPTED`
- Phase 2：`CLOSED`
- OD-01–OD-10：`Adjudicated`
- G2-1–G2-7：`Owner Reviewed / Accepted as documentation gates`（不是运行测试通过）
- Implementation Evidence：`unchanged`
- Product Implementation：`Not Authorized`
- 完整记录与有限授权边界：[`owner-closure.md`](./owner-closure.md)
