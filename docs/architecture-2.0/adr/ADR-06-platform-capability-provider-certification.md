# ADR-06 — Platform × Capability × Provider Certification

| 项 | 值 |
|---|---|
| ADR | ADR-06（Approved） |
| 状态 | **APPROVED** |
| Owner Review Status | **APPROVED** |
| 日期 | 2026-12-30 |
| 正式批准日期 | 2026-12-30 |
| 授权依据 | Owner 2026-12-30 OD-10；Owner 2026-12-30 审阅跟进及最终审批前限定修订：仅授权修订 ADR-06，PoC 与产品实现均未授权 |
| 关联合同条款 | AC-2（实施真实性）、AC-6（WebView / Native Composition 能力矩阵与认证）；关联 AC-1、AC-3、AC-4、AC-5、AC-11 |
| 关联 Phase 2 项 | GAP-02、GAP-03、GAP-05、GAP-08、GAP-09、GAP-19（并关联 GAP-04、GAP-07、GAP-16） |
| 关联 Phase 1 项 | `CAP-01`、`PLAT-03`、`TEST-02`、`WEB-04`、`PLG-02`、`PLG-01`、`WEB-03` |
| 关闭记录 | [`owner-closure.md`](../phase-2-reconciliation/owner-closure.md) |

> 本文件已于 2026-12-30 由 Owner 正式批准（APPROVED）。审批范围：本 ADR 的双维度认证状态模型、内部认证流程状态与对外能力声明规则、认证矩阵权威来源待 PoC/Owner 决定，以及对应的约束、风险、PoC 证据要求与退出门槛。本批准不构成 PoC 授权、技术选型或产品实现授权；PoC Authorization: **NOT GRANTED**；Product Implementation Authorization: **NOT GRANTED**。不得把任何选项、状态默认值、平台承诺或 Provider 结论视为已选或已认证。

## Context / Problem

现有 Floom 1.x 在多个平台/适配层有真实源码、测试源码和历史文档，但尚无一统一的「平台 × 能力 × Provider × 证据」认证视图：

- 平台能力位与文档存在漂移：`crates/platform/floom-platform/src/capabilities.rs:19` 仍称 `ACCESSIBILITY ... none of them yet`，而 desktop `winit_backend.rs:806-807` 会在 bridge 安装时动态加入 `ACCESSIBILITY`；`capabilities.rs:124-135` 的 `web_default` 含 `NATIVE_VIEW` 等，但说明仅是 TextInput 窄路径；`crates/platform/floom-platform-web/src/accessibility.rs:1-16,27-55` 在 DOM bridge 未接线时公开 4 类 a11y 能力位。
- WebView 测试有 skip-as-pass 风险：`crates/ecosystem/plugins/floom-plugin-webview/tests/native_view.rs:105-114`（另一处 `:115-124`）在主线程/环境不满足时打印 `SKIP` 后仍通过；参考屏为 `"External content placeholder."`（`screens.rs:80,130,134-143,264-276`，`gallery.rs:55-61` 断言含 `Phase 17` 占位说明）。这些应作为诚实占位保留，但不得作为真实 Provider 支持证据。
- 现有平台 Provider 源码与测试分散在 desktop/ios/android/ohos/web/tui/window，历史门禁记录（`docs/gates/*.md`）存在但不是当前认证；Phase 1 只读核对未运行任何设备/平台验证。
- 合同 AC-2/AC-6 要求能力矩阵、真实 Provider 认证与缺失显式标注，不得用空实现模拟支持；但初版 ADR-06 把实现事实与认证结论混在单一“状态”语义中，容易从“源码存在/未检查”推断“实现不存在/支持或不支持”。

Owner 审阅决定（2026-12-30）：ADR-06 需要修订，明确把 **Implementation Evidence（实现证据）** 与 **Certification Status（认证状态）** 拆为两个独立维度。两个维度分别记录事实与结论，任一维度不能替代另一维度，也不能互相推断。每个状态转换必须保留证据来源与审阅记录。

## 状态语义（双维度）

每个 Platform × Capability × Provider 条目必须同时记录独立的 `Implementation Evidence` 与 `Certification Status`；不得用单一字段混合表达两者。源码存在、测试源码存在、跳过测试、占位屏或历史记录只影响实现证据或触发复核，不自动产生认证结论。

### Implementation Evidence

| 状态 | 语义 | 说明 |
|---|---|---|
| `Unknown` | 尚无足够信息确定该项是否存在或其范围 | 没有检查证据时不得推断实现不存在，也不得推断存在 |
| `Not Audited` | 条目已被识别/纳入矩阵，但尚未完成检查或没有有效审计结论 | 不能因未审计而标 `Absent`，也不能当已实现 |
| `Present` | 检查证据显示能力主体已有源码/实现 | 源码存在不代表测试通过或认证通过 |
| `Partial` | 只覆盖部分能力、路径、Provider 或平台，且已明确未覆盖部分 | 窄路径（如仅 TextInput）不得被当作完整能力 |
| `Stub` | 占位、空实现、固定返回或演示骨架，不是真实 Provider 能力 | 占位保留不得作为支持证据 |
| `Absent` | 检查证据明确显示当前实现/Provider 不存在 | 仅在已检查的证据范围内成立；不能由“未检查”推断 |

### Certification Status

| 状态 | 语义 | 说明 |
|---|---|---|
| `Pending` | 内部认证流程状态：认证尚未完成或证据不足，尚无最终认证结论 | 不得对外声明为 `Supported`；按 AC-6 对外必须标为 `Unsupported`，不得把内部 `Pending` 当作对外状态；完成认证后按结果标 `Supported` 或 `Unsupported` |
| `Supported` | 认证通过：具备真实 Provider、实际行为与对应平台验收证据，并满足门槛 | 仅此状态可在已认证能力范围内对外声明支持；不得由源码/测试源码/占位/跳过/历史记录直接推出 |
| `Unsupported` | 当前认证结论不支持该能力 | 对外声明为 `Unsupported`；表示当前结论不支持，不等同于永远不支持；后续新证据可重新认证 |
| `Needs Recheck` | 曾有认证/历史证据，但因环境、版本、平台或证据变化需要重新验证 | 不视为 `Supported`；重新认证完成前对外必须标为 `Unsupported`；复核后转换到相应认证状态 |

### 内部认证流程状态与对外能力声明（双层语义）

`Certification Status` 是内部认证流程状态，不等同于对外能力声明。对外能力声明必须遵循以下规则：

1. `Pending` 不得对外声明为 `Supported`。
2. `Needs Recheck` 在重新认证完成前不得对外声明为 `Supported`。
3. 只有 `Certification Status` 为 `Supported`，且处于已认证能力范围内，才能对外声明对应能力受支持。
4. 根据冻结的 AC-6，尚未认证、未通过认证或缺少必要平台验收证据的能力，对外必须明确标注 `Unsupported`；不得将内部 `Pending` 当作对外支持状态，也不得用 `Pending` 替代对外 `Unsupported` 声明。
5. 对外 `Unsupported` 是当前认证结论，不代表永久不支持；后续满足认证门槛后可以重新认证。
6. 不得通过隐藏状态、默认启用、回退路径、实验性开关或模糊措辞绕过上述规则；未认证能力不得以任何方式对外表示为 `Supported`。

内部 `Pending` 仅表示认证流程尚未结束；对外声明按 AC-6 执行。`Certification Status` 与 `Implementation Evidence` 继续作为两个独立维度，不得合并枚举，也不得把 `Pending` 改成 `Absent`。

### 组合与转换规则

1. 没有检查证据时，不得推断实现不存在：只能记录 `Unknown` 或 `Not Audited`，不得仅据此写 `Absent`；认证状态不得据此推断为 `Supported`；若内部认证状态为 `Pending`，对外按 AC-6 标为 `Unsupported`。
2. 源码存在不等于认证通过：`Implementation Evidence: Present` 可同时是 `Certification Status: Pending`、`Unsupported` 或 `Needs Recheck`，不能自动成为 `Supported`；内部 `Pending`/`Needs Recheck` 对外标为 `Unsupported`。
3. 测试源码存在不等于测试通过：测试源码只属证据引用；未经实际运行与验收不能证明行为，不能产生 `Supported`；未完成认证时内部 `Pending` 对外按 AC-6 标为 `Unsupported`。
4. `SKIP`、占位、历史记录不能作为 `Supported` 证据：`Stub` 或 skip 场景的认证状态不得为 `Supported`；历史记录需按 `Needs Recheck`/重新验证处理，不能直接沿用。
5. 只有真实 Provider、实际行为和对应平台验收证据满足门槛，才能标记 `Supported`。
6. `Unsupported` 表示当前认证结论不支持该能力，不等同于永远不支持；不得把一次 `Unsupported` 写成永久结论或删除复核路径。
7. 每个状态转换必须保留证据来源和审阅记录：至少记录变更前后状态、日期、审阅者/来源、理由、证据引用（提交/命令/环境/结果）、适用平台/版本；初始记录同样需要证据来源。无记录不得转换状态。

### 典型组合与对外声明示例（非认证结论）

| Implementation Evidence | Certification Status | 对外声明 |
|---|---|---|
| `Not Audited` | `Pending` | `Unsupported` |
| `Unknown` | `Pending` | `Unsupported` |
| `Present` | `Pending` | `Unsupported` |
| `Partial` | `Pending` | `Unsupported` |
| `Stub` | `Pending` | `Unsupported` |
| `Absent` | `Pending` 或 `Unsupported`（依实际认证结论） | `Unsupported` |
| `Present` / `Partial` | `Supported`（仅满足完整认证门槛时） | 依已认证能力范围声明 |
| 任意证据状态 | `Needs Recheck` | `Unsupported` |

> 说明：上表是一般规则示例，不是对任何现有平台/Provider 的判定，也不表示每种 `Implementation Evidence` 状态自动决定 `Certification Status`；两个维度仍须独立记录。初版把 `Implemented/Partial/Stub/Unsupported/Unknown/Needs Recheck` 混作单列“事实状态”，本修订版统一替换为双维度的上述枚举；后续文档、PoC 记录和矩阵不得再混用单一状态字段。

## Frozen Contract References

依据 `docs/architecture-2.0/architecture-contract-draft.md`（Frozen v1；冻结记录 [`architecture-contract-freeze.md`](../architecture-contract-freeze.md)，SHA-256 `a73de27b41ef2584310aa9a79c1392d2574411cf8ff6d0eb3549e373571d9bfa`）：

- **AC-2**：禁止空实现/占位/固定返回/硬编码演示/虚假能力声明；`Supported/Implemented` 必须有真实实现与验收证据，否则标未实现、未审计或不支持（`Unsupported`）。
- **AC-6**：
  1. 建立 WebView / Native Composition 的**平台能力矩阵**；
  2. 能力仅按**真实 Provider 认证**结果开放；认证按平台、Provider 与可追溯验证证据记录，不预先定义验证等级；
  3. 缺失或未认证必须明确标注 **`Unsupported`**，不得用空实现模拟支持；
  4. 一个平台/Provider 的缺口不得冒充全平台结论，也不得阻塞其他平台已有真实 Provider 的交付；
  5. 具体平台清单、认证方法和发布门槛待 Owner Review 与后续证据补齐。
- **关联合同边界**：AC-3（DOM/CSS 主路径不变、Canvas 保留但不能等同已交付）、AC-4/AC-5（插件 IDL、信任分级与隔离边界分别由 ADR-04/PoC 处理）、AC-11（跨平台共享应用语义/状态/契约，允许原生表现差异，不要求像素一致）。

> AC-6 的冻结文字保持不变；本 ADR 的双维度模型中，内部 `Certification Status: Pending` 只表示认证未完成，对外能力声明仍必须按 AC-6 标为 `Unsupported`；`Needs Recheck` 对外同样为 `Unsupported`；已完成认证结论且不支持/缺失的能力对外标 `Unsupported`；仅 `Supported` 可在已认证能力范围内对外声明支持。`Pending` 不得被引用为支持，也不得改写为 `Absent`。Q1–Q239 保持 `Unknown`，Q240–Q253 保持 `E1`。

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

> 上述 Phase 1 结论应按双维度理解：例如“源码 arms 存在”属于 `Implementation Evidence: Present/Pending 审阅` 的候选事实而非 `Certification Status: Supported`；“DOM bridge stub / 占位屏”属于 `Stub` 实现证据；`docs/gates/*.md` 属历史记录，不能直接作为当前 `Supported` 证据。当前未执行新审计/测试，不得把 Phase 1 静态对账当作认证结论。

### Phase 2 证据与 Owner 裁定

- [`gap-register.md`](../phase-2-reconciliation/gap-register.md)：GAP-02（缺冻结矩阵与 Supported 门禁）、GAP-03（Web a11y/能力位可能虚假支持）、GAP-05（WebView 真实 Provider 认证/占位/skip-as-pass）、GAP-08（缺统一矩阵与认证流程）、GAP-09（WebView 占位屏须标 Stub/Unsupported）、GAP-19（平台能力文档漂移）；关联 GAP-04（Web 主路径）、GAP-07（信任/隔离）、GAP-16（跨平台行为语义）。
- [`adjustment-proposals.md`](../phase-2-reconciliation/adjustment-proposals.md)：P-02（真实 Provider 认证矩阵与显式 `Unsupported` 空缺）；P-04 关联（Web 适配/无障碍）、P-05/06 关联（安全与插件边界不混同）。
- [`adr-poc-and-owner-decisions.md`](../phase-2-reconciliation/adr-poc-and-owner-decisions.md)：`ADR-06` 对应 `CAP-01`/`PLAT-03`/`TEST-02` 等；建议未来 `PoC-CAP-01`（另授权）。
- **Owner OD-02（APPROVED，2026-12-30）**：能力优先、平台分别认证；暂不承诺所有平台同时 Supported；Supported 必须具备真实 Provider、行为和平台证据；skip、占位和历史测试记录不能作为通过证据。
- **Owner OD-04（APPROVED，2026-12-30）**：MVP 允许可信静态 Provider；保留 22 插件和现有 C ABI；IDL 长期迁移；静态链接不得称 sandbox；未认证 WebView/Provider 不得宣称 Supported。
- **Owner OD-03（APPROVED）**：DOM/CSS 为 Web 语义主路径，Canvas 保留；未真实验证不得宣称 DOM/CSS 主路径完成。
- **Owner OD-10**：仅授权 ADR Draft；不授权 PoC/产品实现。Owner 2026-12-30 审阅决定：ADR-06 Requires Revision，仅修订状态语义；PoC Authorization: NOT GRANTED；Product Implementation Authorization: NOT GRANTED。（该授权阶段记录之后，Owner 于 2026-12-30 正式批准 ADR-06；PoC/产品实现授权仍为 NOT GRANTED。）

### 证据边界

所有结论源自只读源码/测试源码/文档对账；未在 macOS/Linux/Windows/iOS/Android/OHOS/Web/TUI 运行测试或设备验证。既有测试中 `SKIP` 或占位不得计为通过；历史 `docs/gates/*.md` 不等同当前认证证据。未检查不等于 `Absent`；`Unsupported` 仅表示当前认证结论不支持，不表示永远不支持；内部 `Pending`/`Needs Recheck` 对外均按 AC-6 标为 `Unsupported`。

## Goals / Non-goals

### Goals

1. 定义统一事实模型：**Platform × Capability × Provider × Evidence**，并把 **Implementation Evidence** 与 **Certification Status** 作为两个独立维度，可机器读取、逐项追溯、支持 diff 与复核。
2. 定义认证流程：从证据采集、核验、记录到 `Supported`/`Unsupported`/`Needs Recheck`/`Pending` 的转换门槛；认证按平台/Provider/能力分别记录，且每次转换保留证据来源与审阅记录。
3. 确立诚实声明：源码存在、测试源码存在、skip、占位和历史记录不得产生 `Supported`；内部 `Pending`/`Needs Recheck` 对外必须按 AC-6 标为 `Unsupported`；`Unknown`/`Not Audited` 不得被推断为 `Absent`；暴露缺口而不阻塞其他平台已有真实 Provider 交付。
4. 定义证据分类/来源要求（源码、测试源码、实际运行测试、CI、平台/设备、文档）与可重复性、环境记录、负例与失败报告要求，不预设“认证等级”名称。
5. 定义能力位/文档/矩阵的一致性要求，并评估权威来源与维护方式；在 PoC/Owner 决定前不把任何单一来源预设为已批准事实源，避免 `capabilities.rs` 与 runtime 动态能力位漂移。
6. 定义与插件/WebView/安全/跨平台语义 ADR 的边界和接口；为未来 `PoC-CAP-01` 提供待验证问题、双维度状态表和退出条件。

### Non-goals

- 不选具体平台支持清单、MVP 平台优先级或发布路线；不承诺所有平台同时 `Supported`。
- 不选 WebView 实现技术、原生 Provider 框架、IDL 语法/生成器、权限/信任模型、跨平台测试框架或 CSS/DOM 适配技术。
- 不预选认证矩阵的权威来源或具体实现方案（包括但不限于数据库、IDL、代码生成、运行时注册表）；权威来源与维护方式由 PoC 评估后交 Owner 决定。
- 不运行 PoC/设备测试，不修改源码、测试、Cargo/feature、CI、脚本或文档生成器。
- 不预定义验证等级（如 L0/L1 等）、评分或数字门槛名称；可在 PoC 中比较但不在此锁定。
- 不删除或清理现有占位/能力位/插件/测试；这些是后续批准后再动。
- 不修改 Phase 1 台账处置、Architecture Contract v1、ADR-05/ADR-09 或其他文档或 Q 证据等级。

## Constraints and Invariants

1. **双维度独立且不可互推**：每条记录必须分别填写 `Implementation Evidence` 与 `Certification Status`，不得用单一字段替代；实现证据不自动生成认证结论，认证结论也不能反推未检查的实现事实。
2. **无证据不推断不存在**：没有检查证据时不得推断实现不存在；只能使用 `Unknown`/`Not Audited`（以及认证 `Pending`/尚无结论），不得仅据此标 `Absent` 或宣称永久 `Unsupported`。
3. **源码存在不等于认证通过**：`Present`、`Partial`、`Stub` 均不是 `Supported`；源码存在仅属实现证据。
4. **测试源码存在不等于测试通过**：测试源码只作为证据引用；未实际运行和验收不得作为通过或认证证据。
5. **禁止证据替代**：`SKIP`、占位、历史记录不能作为 `Supported` 证据；历史记录触发 `Needs Recheck`，占位对应 `Stub` 实现证据且认证不得为 `Supported`。
6. **Supported 门槛**：只有真实 Provider、实际行为和对应平台验收证据满足门槛，才能标记 `Supported`；任何未达到门槛的条目对外必须明确标为 `Unsupported`，不得宣称支持。
7. **Unsupported 非永久结论**：`Unsupported` 表示当前认证结论不支持该能力，不等同于永远不支持；保留后续新证据与重新认证路径。
8. **状态转换留痕**：每个状态转换必须保留证据来源和审阅记录（前后状态、日期、审阅者/来源、理由、证据引用、平台/版本）；无记录不得转换。
9. **AC-2/AC-6 真实性**：`Supported/Implemented` 必须有真实实现与验收证据；禁止空实现/占位/固定返回/虚假声明；`Supported` 声明需符合 AC-6 逐平台认证与显式 Unsupport 要求。
10. **缺口隔离**：一个平台/Provider 缺口不得冒充全平台结论，不得阻塞其他平台已有真实 Provider 的交付；`Not Audited`/`Pending` 项也不能被静默省略。
11. **一致性要求与权威来源未定**：能力矩阵、运行时能力位和文档必须保持一致；当前尚未批准能力矩阵的权威数据来源及维护方式。后续 PoC 与 Owner 决定前，不得将能力矩阵、运行时能力位或任何其他单一来源描述为已批准的唯一事实源。静态声明与运行时动态能力位冲突时按未认证/不满足门槛处理并记录，不按乐观声明放行；差异需可追溯到证据与复核记录。
12. **WebView 占位诚实**：gallery 占位屏只能记录为 `Stub`，认证状态不得为 `Supported`（按审阅为 `Pending` 或 `Unsupported`）；不得进入支持或参考屏证据链。
13. **插件边界**：MVP 允许可信静态 Provider（OD-04），但静态链接不是沙箱，也不能自动获得各平台 `Supported`；插件 IDL/隔离由 ADR-04 处理。
14. **Web 主路径边界**：DOM/CSS 主路径与 Canvas 保留并行；Canvas 真实能力不证明 DOM/CSS 主路径完成（AC-3/OD-03）。
15. **语义与表现分离**：认证以行为和语义为主，允许平台原生表现差异，不要求像素一致（AC-11）；像素/截图可作辅助非充分证据。
16. **可追溯与版本性**：每条记录需要平台/Provider/能力/证据来源/版本/环境/日期/结果/缺口与审阅记录；历史结论按 `Needs Recheck` 处理，不自动延续。
17. **不预选技术/等级**：本 ADR 不指定技术栈、平台清单、验证等级名或数值阈值；具体认证方法/门槛需 Owner Review 与后续证据。
18. **Owner 边界**：本 ADR 已于 2026-12-30 正式批准（`APPROVED`）；PoC 与产品实现均需单独授权，当前均为 `NOT GRANTED`。

## Options and Trade-offs

> 以下为结构性选项，旨在供 Owner/PoC 讨论；均**未被选中**，不构成默认或技术选型，也不得被视为已批准的权威事实源。所有选项都必须遵守上面的双维度模型与转换记录规则，不得重新合并为单一状态字段；在 PoC 与 Owner 决定前，任何单一来源都不是已批准的唯一事实源。

### 选项维度 1：认证矩阵的权威来源与维护方式（候选方案）

- **A. 声明式矩阵作为权威来源（候选）**：将 Platform × Capability × Provider × Evidence 记录为可机读清单，保留两个状态列，由 CI/脚本检查文档与运行时声明漂移；是否采用、格式与校验方式待 PoC 评估和 Owner 决定。
  - 优点：可审计、可 diff、强制双维度字段与 `Unsupported`/`Pending` 显式；减少漂移。
  - 代价：需维护元数据和校验链；初期迁移成本；格式不在此预选。
- **B. 运行时能力位作为权威来源（候选）**：从平台 Provider 注册与证据结果导出矩阵，再由审阅补齐认证状态；是否采用、生成/同步方式与拒绝规则待 PoC 评估和 Owner 决定。
  - 优点：贴近实现证据，减少手写实现证据漂移。
  - 代价：动态行为/环境差异可能让证据难复现；未接线能力位可能被误导出为 `Present`/`Supported`，需要人工审阅与拒绝规则。
- **C. 人工/流程评审矩阵作为权威来源（候选）**：以文档化门禁评审为主要手段，工具只做辅助；维护方式与复核周期待 PoC 评估和 Owner 决定。
  - 优点：轻、灵活，适合过渡期。
  - 代价：易漂移、遗漏；双维度状态转换记录与证据可追溯性较弱。

### 选项维度 2：状态流转与证据审阅的组织方式

- **A. 显式状态转换记录（审阅驱动）**：每次 `Implementation Evidence`/`Certification Status` 变更都附证据来源与审阅记录，由审阅者确认。
  - 优点：符合双维度与转换留痕规则，易审计。
  - 代价：人工流程成本较高，需规范记录格式与责任人。
- **B. 自动派生 + 人工批准**：工具从矩阵/测试/平台证据派生候选两个状态与转换建议，审阅者批准后写入转换记录。
  - 优点：减少手工漂移，便于重复验证。
  - 代价：工具质量/证据解析风险；自动派生不能越过 `Supported` 门槛或替代审阅。
- **C. 混合（自动校验候选 + 审阅确认）**：自动检查双维度字段和证据一致性/漂移，状态转换由审阅确认并留痕。
  - 优点：兼顾可重复性与责任归属。
  - 代价：设计与维护成本；工具与流程细节待 PoC，不在此选型。

### 选项维度 3：未认证/占位/窄路径的呈现与处理

- **A. 双维度明确展示 + 未认证不得 Supported**：实现证据列记录 `Unknown`/`Not Audited`/`Present`/`Partial`/`Stub`/`Absent`；认证列按审阅记录 `Pending`/`Unsupported`/`Needs Recheck`；保留占位/窄路径但明确非支持。
  - 优点：符合 AC-2/AC-6/OD-02/OD-04 与双维度语义，减少虚假支持。
  - 代价：部分历史声明需补证/标 `Needs Recheck`，过渡期用户预期受影响；需 Owner 接受。
- **B. 保留现有能力位并加注“实验性/未认证”**：暂不改能力位，仅注释/标签说明未认证。
  - 优点：改动小、兼容现有行为。
  - 代价：容易被工具/用户当成支持；内部认证状态可按审阅记录为 `Pending`/`Unsupported`，但对外必须标为 `Unsupported`，否则违反 AC-6 与双维度规则。
- **C. 未认证能力从平台 API 移除，待认证再加回**：以删除防误导。
  - 优点：最强真实性保障。
  - 代价：兼容/迁移风险大，超出本阶段授权；可能违反保留资产/OD 方向，必须逐项批准。

**决策延迟**：上述选项与组合由 Owner 在 PoC/ADR Review 后决定；本 ADR 不写“选择 A”等结论。

## Risks

1. **双维度混淆**：把 `Implementation Evidence` 与 `Certification Status` 合并或互相推断（如源码存在→`Supported`、未检查→`Absent`、`Unsupported`→永久不支持），违背 Owner 审阅要求；需双列字段、转换规则与负例。
2. **虚假支持**：未认证 Provider、`Pending`/`Needs Recheck`、窄实现（`Partial`）或占位（`Stub`）被标 `Supported` 或对外表述为受支持，违背 AC-2/AC-6；需门槛、双层声明规则与门禁。
3. **无证据推断不存在**：未检查/未审计被写成 `Absent` 或永久 `Unsupported`；需区分 `Unknown`/`Not Audited` 与经检查的 `Absent`。
4. **skip-as-pass**：环境不满足/缺主线程等被当成通过或认证证据；需测试语义硬约束与未测报告。
5. **测试源码当通过**：测试文件存在但未实际运行/未通过；需实际运行结果与验收证据。
6. **能力位/矩阵/文档漂移与过期数据**：`capabilities.rs` 静态声明与动态能力位/文档不一致，或过期数据未处理；在权威来源未定前不得预选生成/校验实现，需 PoC 评估更新机制、一致性检查、过期数据处理与证据追溯。
7. **平台缺口被误扩/阻塞**：单平台缺口被当成全平台不支持，或反过来阻塞其他真有 Provider 的平台；需逐平台记录与隔离规则。
8. **认证过重拖慢交付**：若门槛/流程过重，可能影响 MVP 与其他平台交付；需渐进证据与清晰门槛。
9. **历史证据误沿用**：旧 `docs/gates` 或过去测试被当当前认证；需版本/环境/时间戳与 `Needs Recheck` 复核状态。
10. **占位误入证据链**：WebView/gallery 占位被当参考屏/支持证据；需明确 `Stub` 实现证据且认证不得 `Supported`。
11. **转换留痕缺失**：状态变更无证据来源/审阅记录，无法追溯；需强制转换记录与拒绝机制。
12. **插件/安全边界混淆**：可信静态插件或 loopback 行为被当成平台能力认证或信任隔离；需跨 ADR 边界。
13. **测试不可重复**：缺少环境/平台/版本记录导致 PoC/认证不可重复；需参考环境与原始输出。
14. **误选技术/等级**：本 ADR 若在无 PoC 前锁定平台清单/框架/等级，将违反 Owner 授权；必须保持待定。
15. **内部 `Pending` 对外泄漏**：将内部 `Pending` 当作对外状态，或因默认启用、回退路径、隐藏状态、模糊措辞被理解为 `Supported`；必须执行对外 `Unsupported` 声明规则并由证据门禁检查。
16. **权威来源被提前固化**：在 PoC/Owner 决定前把能力矩阵、运行时能力位或其他单一来源当作已批准唯一事实源，导致未验证的更新机制、过期数据与不可追溯；需保留所有候选方案并要求 PoC 验证。

## Required PoC Evidence

> 未来 `PoC-CAP-01`（需 Owner 单独授权；当前未授权、未执行）至少应提供：

1. **完整双维度矩阵草案**：覆盖 Phase 1 审计有证据的平台/能力/Provider（至少 WebView/Native Composition 相关平台、Web Canvas/DOM/a11y 相关能力、desktop text/accessibility、iOS/Android/OHOS 现有原生 Provider、TUI 等）。每行必须分别包含 `Implementation Evidence`（仅用 `Unknown`/`Not Audited`/`Present`/`Partial`/`Stub`/`Absent`）与 `Certification Status`（仅用 `Pending`/`Supported`/`Unsupported`/`Needs Recheck`），并含 Platform、Capability、Provider、证据引用、缺口；不得把未审计项静默省略，也不得因未检查推 `Absent`。
2. **证据分类与可重复性**：逐项标注证据类型（源码、测试源码、实际运行测试、CI、平台/设备、文档）、版本/提交、环境、命令、原始结果、日期、是否重测；历史记录单列，不得直接作为当前 `Supported` 证据；测试源码存在不得写成测试通过。
3. **正例认证证据**：至少一个真实 Provider 闭环在声明平台上通过行为/语义测试；证明不是空实现/占位（并记录实现证据为何为 `Present` 而非 `Partial`/`Stub`）；记录可重复运行与对应平台验收证据，才可在 PoC 中证明 `Supported` 门槛可执行。
4. **负例/拒绝证据**：
   - 没有检查证据的条目只能为 `Unknown`/`Not Audited` + `Pending`，不得推断实现不存在或写 `Supported`；
   - `Present`/`Partial`/`Stub` 不得自动成为 `Supported`；
   - 测试源码存在但未运行/失败时不得算通过或支持；
   - `SKIP`、占位、历史记录不会被记为 `Supported`；
   - 未达到门槛或缺失能力，内部按实际认证结论记为 `Unsupported` 或尚未完成认证记为 `Pending`；按 AC-6 对外一律标为 `Unsupported`，不得仅以“未宣称支持”替代显式标注；
   - `Unsupported` 不被写成永久不支持；新证据可重新进入认证流程；
   - 窄实现（如仅 TextInput 的 WebView/a11y 能力位）不被计为完整能力支持；
   - 一个平台缺口不会阻塞另一个平台真有 Provider 的交付，也不会被误扩为全平台结论。
5. **状态转换记录证据**：演示每次状态转换都保存证据来源与审阅记录（前后状态、日期、审阅者/来源、理由、证据引用、版本/环境/结果）；演示缺少记录/证据时转换被拒绝或保持原状态。
6. **权威来源方案与一致性校验证据**：对 Options 维度 1 的候选权威来源方案逐一评估数据来源、更新机制、一致性检查、过期数据处理及证据追溯；演示矩阵与能力位/文档的一致性检查能发现至少一种漂移（如 `capabilities.rs:19` 与 desktop 动态位冲突、Web a11y 未接线位）并给出处理建议/失败信号；不得在 PoC 中预设或选定具体实现技术，结论提交 Owner 决定，不要求当前阶段修改源码。
7. **WebView 占位与 skip 边界证据**：明确 gallery 占位只能记录为 `Stub`，认证不得为 `Supported`（按审阅为 `Pending` 或 `Unsupported`）；演示 skip-as-pass 场景不得被计为通过或 `Supported`，不得借此宣称 WebView Supported。
8. **与插件/语义/安全 ADR 的接口检查**：说明 IDL/隔离/信任分级、DOM/CSS 主路径与跨平台行为语义认证如何引用到本双维度矩阵，避免重复定义或互相矛盾。
9. **诚实报告**：列出未测平台、失败项、证据缺口与风险接受项；不得把静态对账或 PoC 描述为产品支持或已完成实现。

## Acceptance / Exit Criteria

1. **Owner 批准（已完成）**：Owner 于 2026-12-30 正式批准本 ADR，接受其双维度状态模型（两个枚举及定义）、组合/转换规则、认证门槛、`Pending`/`Unsupported`/`Stub` 处理、内部状态与对外能力声明双层规则及 PoC 证据要求；审批范围见文末 `Owner Review Status: APPROVED`。
2. **PoC 通过**（另行授权后）：`PoC-CAP-01` 覆盖双维度正例、负例、状态转换留痕、skip/占位边界、漂移检测与跨平台缺口隔离，结果可重复且诚实报告失败/未测项。
3. **双维度事实模型可执行**：接受后的 ADR 可产生逐项可追溯的 Platform × Capability × Provider × Evidence 记录；每条记录同时具备合法 `Implementation Evidence` 与 `Certification Status`、证据来源及审阅记录；每条 `Supported` 都有真实 Provider + 实际行为 + 平台验收证据。
4. **无证据不推断**：矩阵不把 `Unknown`/`Not Audited` 写成 `Absent` 或永久 `Unsupported`；不把源码存在/测试源码存在直接写为通过或 `Supported`；`SKIP`/占位/历史记录不产生 `Supported`。
5. **状态转换留痕**：每次状态转换（含初始记录）保留证据来源与审阅记录；`Unsupported` 可因新证据重新认证，不被固化。
6. **不预选技术/等级**：未引入未经 Owner 批准的认证等级名称、平台清单承诺、Provider 技术或实现阈值；若有建议需标注待 Owner 选择。
7. **跨 ADR 边界清晰**：与 ADR-04（插件/隔离）、ADR-05（安全/权限）、ADR-09（依赖闭包）及未来 Web/平台 ADR 的边界无冲突；不把静态链接当 sandbox，不把 Canvas 当 DOM/CSS 主路径完成。
8. **无越权修改**：不修改冻结合同、Phase 1 历史、OD-01–OD-10 决定、Q 证据等级、ADR-05/09 或其他未经批准文档/源码/依赖/CI。
9. **诚实文档**：文档与矩阵口径一致；历史 `docs/gates/*.md` 仅作为历史依据并明确复核状态；无 skip/占位冒充通过。
10. **权威来源冻结门槛**：能力矩阵/运行时能力位/文档的权威来源、更新机制、一致性检查、过期数据处理与证据追溯方案必须经过 PoC 验证及 Owner 决定后才能冻结；在此之前任何单一来源都不得被称为已批准的唯一事实源。

## Explicitly Deferred Decisions

- 具体平台清单、首批认证目标平台、发布路线以及各条目实际 `Implementation Evidence`/`Certification Status` 判定结果（Owner 后续决定，需证据与审阅记录）。
- WebView/Native Composition Provider 技术、Web DOM/CSS 实现栈、跨平台测试框架、设备/模拟器测试基础设施。
- 验证等级名称/数量（AC-6 明确不预先定义）；认证有效期、复核周期、撤销流程与责任人。
- 能力矩阵/运行时能力位/文档的权威来源、维护与更新机制、一致性检查方式、过期数据处理与证据追溯；矩阵文件格式、生成/校验工具、CI 集成方式与失败策略；能力位/文档修正时机。权威来源方案须经 PoC 验证及 Owner 决定，当前不得预设。
- 状态转换记录的具体存储格式/系统/审批角色；是否/何时执行 `PoC-CAP-01` 与资源范围（当前 Not Granted）。
- 产品源码/测试/CI/Cargo/脚本变更（当前 Not Authorized）；Phase 1 台账处置变更（保持未批准提案）。
- 与 ADR-04/05、ADR-03/07/08/09 等未完成 ADR 的细节接口；仅保留一致性约束。

## Owner Review Status: APPROVED

Owner 于 2026-12-30 正式批准 ADR-06（`APPROVED`）。

- 审批日期：2026-12-30
- 审批范围：本 ADR 的双维度认证状态模型（Implementation Evidence 与 Certification Status 分离）、内部认证流程状态与对外能力声明双层规则，以及 Constraints、Options、Risks、Required PoC Evidence、Acceptance / Exit Criteria 中关于认证矩阵权威来源待 PoC/Owner 决定、当前不预选权威来源或具体技术方案的约束。
- 边界：本次批准不修改冻结 Architecture Contract v1、OD-01–OD-10、Phase 1 历史证据或 Phase 2 关闭记录；不授权任何 PoC 或产品实现；不宣称任何平台或 Provider 能力已获 `Supported` 或 `Implemented`。
- PoC Authorization: **NOT GRANTED**
- Product Implementation Authorization: **NOT GRANTED**
