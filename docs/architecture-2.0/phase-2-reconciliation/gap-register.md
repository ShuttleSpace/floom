# Phase 2 — 差距清单（Gap Register）

> 依据：`ac-reconciliation-matrix.md`、`capability-classification.md` 与 Phase 1 五份审计文档。
> 术语：**Deviation candidate（偏差候选）**= 现状与合同/声明冲突或证据可能误导；**Missing gap（缺失）**= 合同目标产物未找到；**Transitional gap（过渡差距）**= 合同允许分阶段但尚未完成；**Evidence-Gap**= 实现/声明可能有，但缺当前可复核证据；**Governance gap（治理）**= 账本/流程/供应链范围问题。
> 本清单只提出下一道门槛，不执行重构、不自动把任何 gap 变成技术决策，也不修改 Phase 1 已提交文档。

## 1. 汇总

| 类型 | GAP 编号 | 说明 |
|---|---|---|
| 偏差候选（需优先收敛/证据） | GAP-03、GAP-05、GAP-09、GAP-15 | Web a11y/能力位/stub 风险；WebView 认证与占位误用风险；facade 默认依赖泄漏 |
| 关键合同产物缺失 | GAP-01、GAP-04、GAP-06、GAP-07、GAP-08、GAP-10、GAP-11、GAP-12、GAP-13、GAP-14、GAP-16、GAP-17 | Vision、DOM/CSS、IDL/隔离、信任分级、能力矩阵、热重载端到端、统一协议安全、Runtime 组合、测量、跨平台语义、AI/DevTools 安全 |
| 过渡差距（已有资产，按合同迁移） | GAP-02、GAP-06/07 的 C ABI/静态 MVP 部分、GAP-10 的机制层、GAP-13 的预算基础 | 不把 `Partial` 资产判为立即推倒；需 ADR/PoC 决定迁移边界 |
| Evidence-Gap / 治理 | GAP-18、GAP-19、GAP-20、GAP-21 | 处置未批准/未实施、能力文档漂移、Phase 1 文档不一致、供应链范围与构建耦合 |

共 21 项：GAP-01–GAP-21。每项在本文件和第 4 节“过渡/偏差分离”中均有证据边界与最小下一步，不包含实施决定。

## 2. 差距明细

| ID | AC | GAP 描述与 Phase 1 证据 | 分类 | 影响 | 迁移成本 | 与 Ledger/ADR 的关系 | 下一步门槛 |
|---|---|---|---|---|---|---|---|
| GAP-01 | AC-1 | 独立 Floom 2.0 Vision 尚未成稿；`docs/vision.md:1-60` 仍是 1.x 目标并含与 AC-3/4/5 冲突的非目标（WebView/CSS/绑定等）；仅冻结合同/决策账本存在 | `Missing` + `Governance gap` | 下游平台承诺、MVP 范围和验收阈值缺统一目标来源 | Low | `DOC-01`（Replace 规范角色候选）、`VND-01` 保留历史；需 Owner | **OD-01**；Owner 批准独立 Vision（内容不由审计代写）；不改变 Q1–Q239 Unknown |
| GAP-02 | AC-2 | 缺冻结的 platform × capability × Provider × evidence 验收矩阵与“无实现不得 Supported”门禁；占位虽被 gallery 检查，但格式/流程未冻结 | `Missing` | 能力位/占位/窄实现可能被误报为已支持 | Medium | `CAP-01`、`ADR-06`；与 `DOC-02` 文档口径联动 | **OD-02**/OD-04 先定范围；`ADR-06` 定义矩阵与证据格式后由 Owner 批准 |
| GAP-03 | AC-2/3/6 | `floom-platform-web/src/accessibility.rs:1-16,27-55` 在 DOM bridge 未接线时公开 4 类 a11y 能力位；`capabilities.rs:124-135` 的 `web_default` 含 `NATIVE_VIEW` 等并解释仅 TextInput 窄路径 | `Deviation candidate` | 可能构成“空实现/窄实现冒充支持”，误导平台能力判断 | Medium | `WEB-04`（Replace 适配器需评估）、`PLAT-03`（Refactor）、`CAP-01`；需 Owner+ADR | **OD-02/03 + ADR-03/06**；先收敛声明口径与证据，不自行删除公共能力位 |
| GAP-04 | AC-3 | Web 语义 UI 主路径 DOM/CSS 未实现；`floom-platform-web/src/lib.rs:79-88` `DomBridge` 是 stub，`:278-283` 仅自测；缺 DOM/CSS 映射、契约测试与无障碍 DOM 验收；`floom-renderer-web` Canvas 为现役需保留资产 | `Missing`（主路径）+ `Transitional gap`（Canvas 迁移） | Web 2.0 主路径与 AC-3 冲突；影响 Web 平台/语义/无障碍交付 | High | `WEB-01`（新主路径替换候选）、`WEB-02` stub 清理、`WEB-04` a11y；`WEB-03` Canvas Keep；需 **ADR-03 + PoC + Owner** | **OD-03** 定 Web MVP 承诺/优先级；`ADR-03` + PoC 后批准分阶段迁移；本阶段不选框架/CSS 方案 |
| GAP-05 | AC-6 | WebView 真实 Provider 认证缺失：`floom-plugin-webview/tests/native_view.rs:115-124` 缺主线程等场景打印 SKIP 后通过（skip-as-pass）；gallery 参考屏是占位（`screens.rs:80,130,134-143,264-276`、`gallery.rs:55-61`）；平台 arms 仅源码 | `Deviation candidate` + `Evidence-Gap` | 可能把未认证 Provider 当支持；误导跨平台能力结论 | High | `TEST-02`（测试语义）、`PLG-02`（WebView 处置）、`CAP-01`；需 Owner+ADR/PoC | **OD-04** 明确 MVP 平台/Provider 边界；[ADR-06/CAP-01] 真实 Provider 认证与缺口显式 `Unsupported`；不得以 skip/占位当支持 |
| GAP-06 | AC-4 | 插件 IDL 单一事实源、绑定生成器、隔离域协议缺失；现有手写 C ABI/vtable（`floom-native-ffi/src/lib.rs:1-64`）与 22 插件 `build.rs`/`cc` 静态组合只覆盖 MVP 基础 | `Missing`（IDL/生成/易协议）+ `Transitional gap`（C ABI/静态插件允许） | IDL/绑定/跨语言生成无法作为 2.0 单一事实源；隔离域协议无基础 | High | `NAT-01` Keep（C ABI 迁移基础）、`PLG-03`（IDL/隔离协议 Needs ADR/PoC）、`PLG-01` 保留插件；需 Owner+ADR/PoC | **OD-04** 定首批兼容/认证插件范围；`ADR-04` + PoC 定 IDL/生成/迁移边界；不决定语法/工具 |
| GAP-07 | AC-5 | 无插件信任/风险分级、权限申明、用户审批、审计日志或隔离执行域实现；22 插件为静态可信链路；全仓未发现“静态链接=sandbox”的虚假声明（正面事实） | `Missing`（分级/隔离）+ `Transitional gap`（可信 MVP） | 无法满足 AC-5 的隔离与审计目标；若未来误称沙箱则成偏差 | High | `PLG-03`、`SEC-01`、`PLG-01`（保留静态插件）；需 Owner+ADR/PoC | **OD-04/OD-07** 明确信任边界与风险政策；`ADR-04` 隔离协议 PoC 后再分阶段；不得把静态链接叫 sandbox |
| GAP-08 | AC-6 | 缺统一平台能力矩阵及真实 Provider 认证流程；各平台适配源码/历史测试存在但未当前重测；`docs/gates/*.md` 有历史记录无法替代认证 | `Missing` + `Evidence-Gap` | 平台支持结论无统一可追溯来源；平台缺口可能被隐瞒或误扩展 | High | `CAP-01`、`ADR-06`；`PLAT-03` 文档校准；需 Owner+ADR/PoC | **OD-02/04**；`ADR-06` 定义矩阵/认证流程与证据门槛；本阶段不声称任何 Provider 已认证 |
| GAP-09 | AC-2/6 | WebView 参考屏为 `"External content placeholder."`（`screens.rs:80,130,134-143,264-276`），`gallery.rs:55-61` 明确断言 `placeholder_note` 含 `"Phase 17"`；作为诚实占位是正面资产，但若进入支持/参考屏证据链会误导 | `Stub`（诚实占位）+ `Deviation candidate`（若当支持） | 测试/演示可能被误读为 WebView 真实现；影响 AC-2/6 证据可信度 | Medium | `PLG-01` 保留 WebView 插件源码；`PLG-02`（Refactor/清理占位语义）、`CAP-01`；需 Owner+ADR | 与 GAP-05 同批由 **OD-04 + ADR-06** 明确“占位屏只能标 Stub/Unsupported”；`TEST-02` 不得把占位当通过 |
| GAP-10 | AC-7 | `floom run --watch` 仍是文件级重建/重启、状态丢失（`main.rs:57` USAGE；`run_app.rs:220-261`；`docs/developer-experience.md:30-37`）；`LiveTree` 只读镜像未回流 host；keyed diff/remount/carry_state 机制存在但无端到端 UI/资源状态保留验收 | `Missing`（端到端）+ `Transitional gap`（机制层现有资产） | 状态保留热重载首个交付边界未达成；文档已经诚实标记 hot restart，不构成假称 | Medium–High | `HOT-01` Keep（机制）、`DEV-01` Needs ADR/PoC、`ADR-07`；需 Owner+ADR/PoC | **OD-06** 定首个交付边界与必须保留的状态；`ADR-07` + PoC 后受控实施；不得把 `--watch` 重新包装成状态保留 |
| GAP-11 | AC-7/10 | 逻辑热更新与原生代码重建/重启的安全边界分类缺失；无 UI/资源 vs 逻辑 vs 原生变化分类器或安全证据 | `Missing` | 不能按 AC-7 给出可证明的安全边界；反馈测量也无法按变化类型拆分 | Medium–High | `ADR-07`、`DEV-01`、`HOT-01`；需 Owner+ADR/PoC | **OD-06**；`ADR-07` PoC 定义逻辑安全边界；原生变更保留重建/重启退路 |
| GAP-12 | AC-8 | 统一 DevTools/Agent/Drive/MCP 协议未收敛；移动/Web 设备认证缺失；远端认证、权限边界、生产禁用无实现；现有 loopback token/origin 与 MCP 适配资产 | `Missing` + `Transitional gap`（桌面先行合法） | 跨平台/远端调试不可安全开放；多入口语义可能不一致 | Medium–High | `DEV-02`、`ADR-05`、`SEC-01`、`APP-01`；需 Owner+ADR/PoC | **OD-07** 定 MVP 远程/权限范围；`ADR-05` + 安全 PoC 定义协议与设备认证边界；本阶段不设计 token/端口/权限列表 |
| GAP-13 | AC-9 | 2.0 Runtime 服务注册/按需组合边界无实现证据；只有 `floom-runtime-core` 基础、feature graph 测试（未断言 editor/tsx/swc）、体积/内存基线；缺全平台/运行时成本证明 | `Missing`（服务组合/成本证据）+ `Partial`（预算基础） | 无法证明“按需组合/无隐性依赖”的 Runtime 目标 | High | `ADR-09`、`CORE-02`/`APP-02`（Runtime/feature 组合边界）、`DEP-01`；需 Owner+ADR/PoC | **OD-05** 明确公共兼容/成本策略；`ADR-09` + feature/cost PoC；本阶段不改 Cargo 或服务架构 |
| GAP-14 | AC-10 | 缺自动化 `<2s` 测量、参考环境/版本记录、按 UI/资源/逻辑/原生变化类型分类的场景矩阵与失败报告；现有目标与日志计时不能作验收 | `Missing` | 无法诚实报告开发反馈达标情况；容易把热点日志/单机数字当门禁 | Medium | `DEV-01`、`ADR-07`；与 AC-7 共享参考环境与状态保留测量 | **OD-06** 批准参考环境/场景/失败报告口径；`ADR-07` 测量协议；本阶段不定义具体硬件型号 |
| GAP-15 | AC-9 | **DEP-01 偏差候选**：`crates/app/floom/Cargo.toml:115,123` 默认依赖含 `floom-editor`/`floom-tsx`；`floom-tsx/Cargo.toml:20-22` 普通依赖 `swc_ecma_parser = "=43.0.0"`/`swc_ecma_ast = "=27.0.0"`/`swc_common = "=24.0.0"`，与 `floom-tsx/src/lib.rs:1-12` build-time-only 注释/AC-9 冲突；`feature_graph.rs:51` 未断言 swc/editor | `Deviation candidate` | 默认 binary/公共 facade 带入不必要编辑器+编译器依赖，隐藏依赖与成本；可能误称 headless | Medium | `DEP-01` 处置冲突需统一（ledger 写 **Remove**，AC-9 证据写 **Refactor**）；`FRONT-02`/`EDIT-01` 保留；`ADR-09`；需 **Owner+ADR** | 先由 **OD-05 + ADR-09** 裁定兼容/公共 API 边界；本阶段不改 Cargo.toml；保留 assets 不删 crates |
| GAP-16 | AC-11 | 缺单一跨平台行为/语义契约测试套件与 a11y 语义测试矩阵；已有 core/accessibility semantics 与分散平台 tests/像素 golden（平台容差），但 `capabilities.rs`/desktop 文档漂移且无统一 CI 逐平台语义运行证据 | `Missing` + `Evidence-Gap` | 不能证明共享语义/状态跨平台一致；像素 golden 不能替代 | Medium–High | `A11Y-01`/`TEST-01` Keep；`ADR-11`、`SEM-01`；需 Owner+ADR/PoC | **OD-02/04** 定 MVP 平台矩阵；`ADR-11` + PoC 定义行为/语义套件与容差；不要求像素相等 |
| GAP-17 | AC-12 | AI-first 机器接口（MCP/agent protocol/verify/benchmark）存在，但写/执行缺权限、范围、审批、审计与生产构建禁用；loopback token/origin 不是完整权限模型 | `Missing`（安全边界）+ `Partial`（工具资产） | 外部/生产暴露风险；AC-12 无法满足；与 AC-8 共享威胁面 | High | `SEC-01`、`ADR-05`（与 AC-8 共用安全 PoC）、`DEV-02`/`APP-01`；需 Owner+ADR/PoC | **OD-07** 定 Owner 风险接受/审批政策与生产禁用要求；安全 PoC 后再批准实现；本阶段不选权限模型/协议 |
| GAP-18 | AC-13 | Phase 1 ledger 的处置仍是未批准提案、未实施；无后续阶段批准/实施门槛与复核机制 | `Missing`（执行授权/治理） | 不能把 Phase 1 审计误当作重构授权；处置可能被越权执行或长期悬置 | Low–Medium | Phase 1 ledger 46 项均需按 Required Approval；周期治理 | 本次 Phase 2 Owner 审阅后确定后续阶段范围/门槛；所有 Replace/Remove 保持待批准；不自动实施 |
| GAP-19 | AC-6/11 | 能力文档/平台声明漂移：`crates/platform/floom-platform/src/capabilities.rs:19` 称 ACCESSIBILITY none yet，但 `crates/platform/floom-platform-desktop/src/winit_backend.rs:806-807` 在 bridge 安装时动态加位；`capabilities.rs:23` 的 `NATIVE_VIEW` 条件与 Web 默认位口径风险 | `Governance gap` | 静态文档/能力位可能误导支持结论；跨平台语义验收口径不一致 | Low–Medium | `DOC-02`（Refactor）、`PLAT-03`、`CAP-01`；需 Owner/ADR 口径批准 | 与 GAP-03/08 同批：`ADR-06` 矩阵门禁统一生成/校验文档；本阶段只指出，不修改源码/注释 |
| GAP-20 | AC-13 | Phase 1 文档局部不一致：`implementation-evidence.md` AC-9 写 `DEP-01 Refactor`，ledger `DEP-01` 为 `Remove`；AC-13 引用 `PLG-IDL` 而 ledger 行 ID 为 `PLG-03`；`VND-01` Keep 但 vendor 同步策略待 ADR | `Governance gap` | 后续引用会歧义，影响处置批准/追踪 | Low | 仅文档修订（单独受控）；不改 ledger 处置实质，待 Owner/ADR 决定 | 在 Phase 2 之后安排一次受控 Phase 1 文档一致性修订；本阶段不修改已提交 Phase 1 文件；不改变 dispositions |
| GAP-21 | AC-13 / 供应链 | `deny.toml` 只覆盖根图，不覆盖 plugins/floom-ui/floom-editor 独立 workspace/lock；36 个跨 target 重复包名、4 个 RUSTSEC ignore、22 插件 `build.rs`/`cc` 与多平台原生 SDK 构建耦合缺统一治理；许可证/安全工具未逐包运行 | `Governance gap`（供应链/构建） | 隐藏跨平台/重复依赖、构建耦合与风险接受范围不可见；合并/替代依赖易引入回归 | Medium | `DEP-02`（持续治理）、`BLD-01`（构建耦合/多锁文件）、`VND-01`；后续 **ADR-08** 与 Owner | 先由 **OD-08/OD-09** 明确供应链风险接受与覆盖范围；`ADR-08` 定义多锁文件/deny/构建治理；本阶段不合并/替换依赖 |

## 3. 过渡差距与偏差的分离（避免误判 Replace/Remove）

| 项 | 为什么**不是**已确认偏差/需立即推翻 | 仍缺什么 | 合同依据/边界 |
|---|---|---|---|
| 手写 C ABI + `floom-native` + 22 个静态可信插件 | AC-4 明确现有 C ABI 可作为 Backend 逐步迁移；AC-5 允许 MVP 可信 Provider 闭环；源码未把静态链接称 sandbox | IDL 单一事实源、绑定生成、隔离域协议、信任分级/审批/审计 | `PLG-03`/`NAT-01`/`PLG-01` 是迁移资产，不是直接 Remove 对象 |
| `--watch` 重启式路径 | `docs/developer-experience.md:30-37` 与 CLI USAGE 已明确是 hot restart；未发现把状态保留作为已完成宣称 | 端到端状态保留、逻辑分类、测量与失败报告 | AC-7/10 的 `Transitional gap`；不得重新包装成状态保留，但也不应删掉现有工具 |
| `floom-renderer-web` Canvas 后端 | AC-3 明确保留现有 Canvas 后端作迁移/复杂绘制；现有 rasterizer/canvas blit 是真实路径 | DOM/CSS 主路径与合成边界、a11y/契约测试 | `WEB-03` Keep；主路径替换不连带删除 Canvas |
| Runtime 预算/feature graph 现有资产 | 已有 feature graph 测试与体积/内存/分配基线，可作为守门基础 | 默认依赖泄漏修复、Runtime 按需组合、全平台成本证据 | `DEP-01`（偏差候选）+ `ADR-09`；先边界修复，不等同重写 Runtime |
| 各平台适配源码/历史设备记录 | 平台适配/测试源码真实存在；历史记录仅作 Documentation/Platform，不冒称当前通过 | 统一能力矩阵、真实 Provider 认证与当前设备证据 | `Evidence-Gap`，不是 `Missing` 全部；需 `CAP-01` 认证，不阻塞其他平台 |

## 4. 依赖约束与迁移成本（对账结论）

1. **依赖边界**：`DEP-01` 是当前最明确的可复现偏差候选；公共 facade/reexports、三套 satellite workspace 独立锁文件、`[patch]` vendor fork 和插件构建链是主要兼容约束；不能通过直接删 crates/合并 workspace 来“优化”。
2. **跨平台/构建耦合**：22 插件 `build.rs`/`cc` + 平台 SDK（`floom-plugin-webview` 等）使插件 IDL/隔离和平台认证迁移成本为 High；平台缺口必须逐平台记录，不能一个平台失败阻断其他平台，也不能一个平台通过替代其他平台。
3. **低迁移成本项**：Vision/文档/能力矩阵/账本一致性（Low–Medium）；这些是治理前置，不能替代实现验证。
4. **高迁移成本项**：Web DOM/CSS 主路径 + a11y（High）、插件 IDL/隔离与 22 插件构建链（High）、统一协议安全/权限/审批/审计/生产禁用（High）、Provider 真实认证矩阵（High）、Runtime 按需组合/成本证明（High）。
5. **中成本过渡项**：DEP-01 边界治理（Medium）、keyed hot-reload 机制接到端到端交付（Medium–High，可分首个 UI/资源边界）、开发反馈测量（Medium）、共享语义测试套件（Medium–High）。

## 5. 需 Owner 裁定而非审计自动决定的结论

下列问题直接影响 gap 关闭方式，Phase 2 不给出技术答案；详见 `adr-poc-and-owner-decisions.md`：

- **OD-01**：独立 2.0 Vision 范围/批准流程/旧文档规范角色替换（GAP-01）。
- **OD-02**：MVP 能力/平台范围与“Supported”证据门槛（GAP-02/03/08/16）。
- **OD-03**：Web 在 MVP 的承诺/优先级与 Canvas→DOM/CSS 迁移边界（GAP-03/04）。
- **OD-04**：首批插件/Provider/WebView 兼容、认证与支持平台边界（GAP-05/06/07/08/09）。
- **OD-05**：`DEP-01` 兼容策略与公共 feature/API/成本目标（GAP-13/15）。
- **OD-06**：热重载首个交付边界、必须保留状态、参考环境与 `<2s` 验收口径（GAP-10/11/14）。
- **OD-07**：AI/DevTools/远端写执行的风险接受、审批/审计/生产禁用政策（GAP-07/12/17）。
- **OD-08/09**：供应链/多锁文件/重复依赖/构建耦合治理范围与风险接受（GAP-21）。
- 以及 **OD-10**：后续 ADR/PoC 的授权范围、批准人与阶段门槛（所有 GAP）。

> 边界提醒：GAP 关闭需要 Owner 授权 +（按需）ADR/PoC + 证据复核；本文件不授权任何 Replace/Remove/实施，也不将静态审计结果转化为技术选型。

## 6. Post-Phase-2 Evidence References

- **GAP-21 / DEP-01C3**：后续证据交接记录见 [`gap-21-c3-evidence-intake.md`](../gap-21-c3-evidence-intake.md)。此链接仅用于追溯后续证据，不改变 GAP-21 的原始问题定义、分类、下一步门槛或状态，也不代表 GAP-21 已解决或关闭。
