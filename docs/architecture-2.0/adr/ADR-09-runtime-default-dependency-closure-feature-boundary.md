# ADR-09 — Runtime Default Dependency Closure / Feature Boundary

| 项 | 值 |
|---|---|
| ADR | ADR-09（Approved） |
| ADR Status | **APPROVED** |
| Owner Review Status | **APPROVED** |
| Owner Approval Date | 2026-12-30 |
| 日期 | 2026-12-30 |
| 授权依据 | Owner 2026-12-30 裁定 OD-10：仅授权 ADR-09 Draft 编写；其后 Owner 于 2026-12-30 对提交 `ea348a99365e0a3a229751690712dedcb74c3c84` 最终审阅并正式批准 ADR-09；PoC 与产品实现均未授权 |
| 关联合同条款 | AC-9（Runtime 按需组合与成本证据）、AC-2（实施真实性）；关联 AC-7/AC-10（开发反馈与热重载边界）、AC-13（审计与选型治理） |
| 关联 Phase 2 项 | GAP-13、GAP-15（DEP-01 偏差候选，处置 Pending）、GAP-21（可由 ADR-08 补充） |
| 关联 Phase 1 项 | `DEP-01`、`CORE-02`、`APP-02`、`FRONT-02`、`EDIT-01`、`DEP-02`、`BLD-01` |
| 关闭记录 | [`owner-closure.md`](../phase-2-reconciliation/owner-closure.md) |

> 本文件已于 2026-12-30 由 Owner 正式批准（APPROVED），审批依据为 Owner 对提交 `ea348a99365e0a3a229751690712dedcb74c3c84` 的最终审阅裁定。ADR-09 的正式批准仅代表其架构原则、约束和 PoC 证据要求获得 Owner 批准，不构成 DEP-01 的 Remove/Refactor 决定，也不构成 PoC、技术选型或产品实现授权；不得将任何选项视为已选方案。特别是 `DEP-01` 的 `Remove/Refactor` 处置继续 **Pending**，本 ADR 不替代 Phase 1 台账修订。

## Context / Problem

Floom 2.0 合同 AC-9 要求最小 Runtime 按需组合服务，以 Feature Graph、二进制大小与运行时成本证据验证无隐性依赖；按平台裁剪不能替代该验证。Phase 1/Phase 2 只读对账发现：

- `crates/app/floom/Cargo.toml:115` 默认依赖含 `floom-editor`，`:123` 默认依赖含 `floom-tsx`；
- `crates/frontend/floom-tsx/Cargo.toml:20-22` 的普通依赖声明 `swc_ecma_parser = "=43.0.0"`、`swc_ecma_ast = "=27.0.0"`、`swc_common = "=24.0.0"`，与 `crates/frontend/floom-tsx/src/lib.rs:4` 的 “build-time only — it never ships” 注释存在静态依赖配置与声明冲突（已确认的是普通依赖存在；`swc` 是否实际进入最终二进制及成本影响仍待 PoC 验证）；
- `crates/app/floom/tests/feature_graph.rs:51`（`default_features_are_headless_and_backend_free`）未对 `swc`/`editor` 的默认闭包做断言；
- Phase 2 GAP-15 将其列为 **DEP-01 偏差候选**；Phase 1 `implementation-evidence.md` 曾写 `DEP-01 Refactor`，而 ledger `DEP-01` 记为 `Remove`（GAP-20 记录），Owner 明确保留此冲突、不修改 Phase 1 历史；OD-05 仅批准原则、具体处置 Pending；
- 供应链治理另有缺口：`deny.toml` 仅覆盖根图，不覆盖 plugins/floom-ui/floom-editor 独立 workspace/lock；36 个重复包名、4 个 advisory ignore、22 插件 `build.rs`/`cc` 构建链与多平台原生 SDK 条件依赖（GAP-21；OD-08/OD-09 已给治理方向，细节属 ADR-08/后续）。

因此需要本 ADR 定义 Runtime 默认依赖闭包的边界原则、组合/feature 的约束、成本证据要求、兼容性考量与 PoC 门槛；避免把重型编辑器/编译链默认带入 Runtime/公共 facade，同时保留现有公共 API 与资产，未经证据不删除 crate、不自动合并/替换依赖、不预选具体 feature 命名或技术栈。

## Frozen Contract References

依据 `docs/architecture-2.0/architecture-contract-draft.md`（Frozen v1；冻结记录 [`architecture-contract-freeze.md`](../architecture-contract-freeze.md)，SHA-256 `a73de27b41ef2584310aa9a79c1392d2574411cf8ff6d0eb3549e373571d9bfa`）：

- **AC-9**：
  1. 最小 Runtime **按需组合服务**，不得把统一 Runtime 强制解释为加载全部服务；
  2. 以 **Feature Graph、二进制大小和运行时成本证据**验证没有隐性依赖；
  3. 按平台裁剪不能替代对无隐性依赖的验证；
  4. 具体服务清单、Feature Graph 格式或成本阈值属于后续 ADR/PoC 与实现证据。
- **AC-2**：禁止空实现/占位/虚假支持；任何 `Supported/Implemented` 声明需真实实现与验收证据；MVP 只交付真正需要能力。
- **AC-7/AC-10（关联）**：区分 UI/资源/逻辑/原生变更，保留 `<2s` 目标并如实报告未达标项；本 ADR 的成本/反馈证据不得被当作热重载状态保留已实现。
- **AC-13（关联）**：先审计后选型；Keep/Refactor/Replace/Remove 台账与关键选型需 PoC、ADR 和 Owner 批准；不得直接按现有技术栈重写或让 Agent 自主选型。

> Q1–Q239 保持 `Unknown`；Q240–Q253 保持 `E1`。本 ADR 不修改冻结合同、Phase 1 历史证据或 Phase 2 关闭基线。

## Phase 1 / Phase 2 Evidence

### Phase 1 证据

- [`implementation-evidence.md`](../phase-1-audit/implementation-evidence.md)：AC-9 对 `floom-editor`/`floom-tsx`/`swc` 默认闭包与 `feature_graph` 未断言给出证据；指出 `floom-tsx` 的 build-time 注释与普通依赖冲突；记录 Phase 1 对 DEP-01 的处置口径与 ledger 不一致。
- [`dependency-audit.md`](../phase-1-audit/dependency-audit.md)：根 workspace 51 成员；43 个直接外部依赖条目/42 个包名；36 个重复包名（跨 target union）；`deny.toml` 仅作用根图、四个 advisory ignore；22 插件 `build.rs`/`cc` 与平台原生 SDK 条件依赖；vendor fork 11 path crates；卫星 workspace 独立 lock；未运行 deny/构建审计（只读核对）。
- [`keep-refactor-replace-remove-ledger.md`](../phase-1-audit/keep-refactor-replace-remove-ledger.md)：
  - `DEP-01`：默认依赖闭包（`floom-editor`/`floom-tsx`/`swc`）处置冲突：ledger 为 **Remove**（历史记录勿改），AC-9 证据为 **Refactor**；Phase 2 GAP-15/GAP-20 记录需 Owner+ADR，Pending。
  - `EDIT-01`/`FRONT-02`：编辑器/TSX 资产 `Keep`（不删除）；`CORE-02`/`APP-02` 为 runtime/feature 组合边界；`DEP-02`/`BLD-01` 为持续治理与构建耦合项；`VND-01` vendor fork `Keep`。
- 关键路径/行号：`crates/app/floom/Cargo.toml:115,123`；`crates/frontend/floom-tsx/Cargo.toml:20-22` 与 `crates/frontend/floom-tsx/src/lib.rs:4`；`crates/app/floom/tests/feature_graph.rs:51`；`docs/architecture-2.0/phase-1-audit/dependency-audit.md` 汇总表。

### Phase 2 证据与 Owner 裁定

- [`gap-register.md`](../phase-2-reconciliation/gap-register.md)：GAP-13（AC-9 缺 2.0 服务组合/成本证据，feature graph 未断言 editor/tsx/swc，体积/内存基线不能替代）；GAP-15（DEP-01 偏差候选，处置冲突）；GAP-21（供应链/构建耦合治理）。
- [`adjustment-proposals.md`](../phase-2-reconciliation/adjustment-proposals.md)：P-01（Runtime 服务/feature 组合边界与成本证据）；与 P-02/P-08 的资产保留和供应链边界一致。
- [`adr-poc-and-owner-decisions.md`](../phase-2-reconciliation/adr-poc-and-owner-decisions.md)：`ADR-09` 覆盖 `DEP-01`、`CORE-02`、`APP-02`；建议未来 `PoC-DEP-01`（另授权）。
- **Owner OD-05（2026-12-30，PRINCIPLE APPROVED / DISPOSITION PENDING）**：Runtime 默认依赖闭包应尽量精简；重型编辑器能力应支持按需组合；保留 editor/tsx crate 和现有公共 API；DEP-01 的 Remove/Refactor 具体处置继续 Pending；不修改 Phase 1 ledger，不修改 Cargo/feature/API。
- **OD-08（APPROVED）**：供应链可见性覆盖根/卫星/vendor/插件构建链/独立 lock；advisory ignore 要风险记录与复核；不自动删除重复依赖，不自动升级依赖。
- **OD-09（APPROVED）**：保留 vendor fork 与 22 插件原生构建链；建立上游同步、补丁记录、兼容验证和构建失败策略；无兼容证据前不替换/合并/删除。
- **OD-10**：仅授权 ADR Draft；PoC/产品实现未授权；Replace/Remove 逐项另行批准。

### 证据边界

Phase 1/2 仅静态对账与文档证据；未运行 `cargo metadata`/feature graph/构建/大小测量/测试/PoC。Phase 1 报告中的包数、重复名与基线是历史证据而非本 ADR 新测量；DEP-01 处置未被本 ADR 决定。

## Goals / Non-goals

### Goals

1. 定义 Runtime 默认依赖闭包的边界：最小/默认 Runtime 不应隐式加载重型编辑器/编译工具链；能力按需组合且保持可验证。
2. 定义「显性依赖 vs 隐性依赖」判定方法：以 Feature Graph、二进制大小、运行时成本与依赖闭包证据验证，而非单靠平台裁剪或口头声明。
3. 在保留 editor/tsx crate 与现有公共 API（OD-05）的前提下，定义兼容性/迁移边界与证据要求，不擅自破坏用户 API。
4. 定义 Feature/服务组合的治理原则：feature 归属、默认开关、跨平台/可选依赖/构建耦合、独立 lock 与供应链可见性接口（与 ADR-08 衔接）。
5. 定义 DEP-01 候选问题的 PoC 验证框架：证据、负例、兼容性、成本与退出条件，供 Owner 后续选择 Keep/Refactor/Replace/Remove 具体处置。
6. 明确与 AC-7/AC-10 开发反馈、AC-13 治理、ADR-05/06/08 的边界，避免隐性耦合或重复决策。

### Non-goals

- 不在本 ADR 裁定 `DEP-01` 为 `Remove` 或 `Refactor`；不修改 Phase 1 ledger、Cargo.toml、feature 定义、公共 API 或任何源码。
- 不选择具体 feature 名、Cargo feature 架构、模块拆分方案、构建工具、依赖版本或替代库（如具体 parser/compiler）。
- 不承诺具体成本数值/阈值、二进制大小数字、构建时间或 `<2s` 测量结果；不在本 Draft 定义具体参考硬件。
- 不执行 PoC、不运行构建/测试/基准、不进行 Replace/Remove（均需单独批准）。
- 不处理插件隔离/IDL（ADR-04）、平台认证（ADR-06）、安全协议（ADR-05）或热重载实现细节（ADR-07）；只保留边界/接口。
- 不自动合并 workspace、不自动删除重复依赖、不自动升级依赖、不替换 vendor fork（OD-08/OD-09）。

## Constraints and Invariants

1. **按需组合**：最小 Runtime 不得强制加载全部服务；重型编辑器/编译能力必须可按需组合（OD-05 原则）。
2. **证据优先**：默认闭包精简与无隐性依赖须由 Feature Graph + 二进制大小 + 运行时成本证据证明；平台裁剪/单个基线不能替代（AC-9）。
3. **保留资产**：保留 `floom-editor`、`floom-tsx` crate 与现有公共 API（OD-05）；本 ADR 不删除 crate、不破坏 API；任何兼容变更须有迁移/兼容证据并另行批准。
4. **DEP-01 处置未定**：`Remove/Refactor` 冲突维持 Pending；本 ADR 不偏向任一结论；不得将 Draft 当作处置批准。
5. **诚实声明**：`floom-tsx` “build-time only” 注释与实际普通依赖 `swc_*` 的冲突未被消除前，不能宣称其不随 Runtime 分发或 AC-9 已满足；必须按审计事实记录。
6. **不预选技术/feature**：不锁定 feature 名称、默认组合、模块层次、解析器/编译器替代或版本；仅定义待 PoC 验证的约束与选项维度。
7. **供应链边界**：不自动合并/删除依赖；根/卫星/vendor/插件构建链/独立 lock 的可见性按 OD-08/OD-09 后续治理；本 ADR 不减少审计覆盖。
8. **平台裁剪不替代**：即使平台构建排除了某些 crate，仍须验证无隐性依赖与成本证据（AC-9 第 3 条）。
9. **无虚假支持**：若某些 feature/组合未实现或未验证，应标未实现/未验证，不得用空实现或占位假装提供。
10. **保持冻结/历史**：不改 Architecture Contract v1、Phase 1 历史、Phase 2 关闭记录或 OD 裁定；Q 证据等级不变。

## Options and Trade-offs

> 以下仅为结构性选项比较，均**未被选中**；不预选 Cargo feature 设计、技术方案或 DEP-01 最终处置。

### 选项维度 1：Runtime 默认依赖闭包的组织方式

- **A. 最小默认（minimal-by-default）+ 显式 feature 组合重型能力**：默认 facade/runtime 不包含 editor/tsx/编译链；需要时通过显式组合/feature/单独 crate 引入。
  - 优点：最直接满足 AC-9/OD-05 原则；减小默认二进制/依赖面；按需组合清晰。
  - 代价：需处理现有公共 API 兼容、默认用户迁移、feature 组合矩阵与测试/CI 增长；feature 设计待 PoC。
- **B. 保留当前默认，但补齐显式 feature 与文档/告警**：现有默认闭包不变，增加可选关闭/拆分路径与明确声明。
  - 优点：兼容风险最低、迁移成本小。
  - 代价：默认仍带入重型依赖，可能不满足“默认依赖闭包精简”；需证明成本/隐性依赖与用户影响，可能只是部分缓解。
- **C. 拆分独立可组合 Runtime/facade 层**：把最小 Runtime 与编辑器/工具链分离为可独立组合的产物/入口，默认 facade 指向最小闭包。
  - 优点：边界清晰、可独立测量与演进。
  - 代价：结构/API/发布/文档迁移成本较高；具体分层待 PoC，且需保留现有公共 API 兼容。

### 选项维度 2：默认依赖边（`floom-editor` / `floom-tsx` / `swc`）的评估分支，以及 DEP-01 候选

> 本维度中的“Refactor/Remove 评估分支”只是 `PoC-DEP-01` 的假设性评估标签，不是 `DEP-01` 处置决定；覆盖范围包括 `floom-editor` 与 `floom-tsx` 的默认依赖边，以及 `floom-tsx` 的 `swc_*` 普通依赖冲突。

- **A. 边界保持 / Refactor 评估分支（候选，不是已选处置）**：保留 `floom-editor`、`floom-tsx` crate 与公共 API，评估通过依赖边界/按需组合使声明与实际依赖一致；不删除 crate/API。
  - 优点：与 OD-05 保留资产/API 方向一致，可能同时解决「build-time only」与实际普通依赖冲突。
  - 代价：需 PoC 证明可构建、兼容、成本与跨平台可行；具体方案未定（如是否移动依赖位置/边界，不在此预选）。
- **B. 默认边移除 / Remove 评估分支（候选，不是已选处置）**：仅评估移除默认闭包中不必要的依赖边/耦合（包括 `floom-editor` 与 `floom-tsx` 的默认边；注意：Phase 1 ledger `DEP-01` 原记 Remove；不预设移除 crate 或公共 API）。
  - 优点：若证据显示某依赖闭包是纯隐性/不必要，可能最大幅降低默认成本。
  - 代价：兼容/能力风险最高；必须逐项 Owner 批准；与保留 crate/API 原则可能冲突，需明确边界。
- **C. 暂不改变依赖/结构，仅补证据与门禁**：先补 Feature Graph/成本测量/一致性校验，再决定后续处置。
  - 优点：最低风险、符合“证据先于决策”，不预选；可作为 PoC 前提。
  - 代价：短期不解决默认闭包问题；需明确临时公开声明/风险接受与后续门槛。

> 注意：选项维度 2 的 A/B 标签仅是假设性评估分支，不代表 Owner 已选择 `DEP-01` 的 Refactor/Remove 处置；其中“Remove”仅指依赖边/耦合评估，不意味着本 ADR 批准删除 `floom-editor`/`floom-tsx` crate 或公共 API。OD-05 已明确保留 crate 与公共 API；DEP-01 的 Remove/Refactor 分歧仍由 Owner 在 PoC 证据后裁定。

### 选项维度 3：Feature Graph / 成本证据的组织

- **A. 自动生成并强制校验依赖/feature 图**：CI/脚本从元数据和 feature 组合生成图，断言默认闭包/禁止隐性依赖，配合大小/运行成本基线趋势。
  - 优点：可重复、可防止回归、可机器读取（与 AC-12 工具方向一致）。
  - 代价：需维护校验/基线/CI 集成；具体工具与阈值待定，不能自动替换 Owner 决策。
- **B. 定期人工审计 + 基线对比**：以文档/人工评审和版本基线审查为主，必要时抽样构建测量。
  - 优点：轻、过渡快。
  - 代价：易漂移，难防回归；需要明确周期与责任人。
- **C. 以发布产物二进制大小为主，依赖图作辅助**：重点测产物大小变化，依赖来源通过审计解释。
  - 优点：接近用户成本。
  - 代价：大小不揭示所有隐性依赖/运行时成本/来源；AC-9 要求 Feature Graph+大小+运行时成本证据，不足单独充分。

## Risks

1. **默认闭包仍过重/隐性依赖**：不拆分或无门禁会让 editor/tsx/swc 继续被默认带入，无法满足 AC-9/OD-05。
2. **为精简破坏兼容/API**：未经充分评估改动 feature/默认依赖可能破坏现有公共 API 或用户构建；需兼容证据与 Owner 逐项批准。
3. **DEP-01 处置被误当已决**：Phase 1 `Remove` 与 AC-9 `Refactor` 冲突若不在 PoC 中澄清，可能造成文档/实施分歧；必须保持 Pending 标记。
4. **成本测量失真**：只测大小/单平台/单基线或忽略运行时成本、跨 target/独立 lock，可能得出错误结论；需完整证据与范围记录。
5. **feature 矩阵爆炸/维护成本**：过多 feature 组合扩大 CI/兼容负担；需 PoC 评估组合边界与默认。
6. **平台裁剪误导**：以平台裁剪掩盖隐性依赖或运行时成本，违反 AC-9 第 3 条；需非裁剪验证。
7. **构建/供应链耦合遗漏**：22 插件 `build.rs`/`cc`、多平台原生 SDK、独立 lock 与 vendor fork 未纳入可见性会造成回归；与 ADR-08 治理衔接，不自动改依赖。
8. **不实声明**：`floom-tsx` 注释与实际依赖不一致未澄清前，若文档宣称 build-time-only 或最小 Runtime 已完成，将违反诚实原则。
9. **PoC 范围过大或不可重复**：若未固定参考环境/提交/命令，成本数字不可比较；需记录环境与原始输出。
10. **与热重载/反馈指标混淆**：将成本基线/构建大小当作 AC-7/AC-10 `<2s` 热重载达标或反之；两者证据分开报告。

## Required PoC Evidence

> 以下为未来 `PoC-DEP-01`（另需 Owner 授权；当前未授权、未执行）的最低证据要求：

1. **依赖与 Feature Graph 证据**：在指定提交/环境上，用可重复命令输出根 workspace及涉及的卫星/独立 lock 的依赖图、feature 组合与默认闭包；至少展示 `floom-editor`、`floom-tsx`、`swc_ecma_parser`/`swc_ecma_ast`/`swc_common` 是否进入默认 facade/runtime 组合及其路径/feature 条件。
2. **现状验证与冲突复现**：验证 Phase 1 关于 `crates/app/floom/Cargo.toml:115,123` 默认依赖、`crates/frontend/floom-tsx/Cargo.toml:20-22` 普通依赖与 `crates/frontend/floom-tsx/src/lib.rs:4` 注释冲突、`crates/app/floom/tests/feature_graph.rs:51` 未断言 swc/editor 的发现；记录实际命令与原始结果（不修改源码）。
3. **成本测量**：二进制大小（按平台/target/组合，记录工具/版本/构建方式/编译选项）与运行时成本（如相关负载的启动/内存/帧/资源使用，明确测量方法与边界）；区分默认组合与按需组合。
4. **无隐性依赖判定**：给出 Feature Graph + 大小 + 运行时成本三类证据，说明是否存在隐性依赖/不必要闭包；不得仅用平台裁剪或单个数字下结论。
5. **正例/候选对比（不预设选择）**：至少比较现状与一个或多个候选组合/依赖边界的可行性、兼容影响、成本差异与未测项；候选仅为 PoC 评估，不代表技术选型或 DEP-01 处置批准。
6. **兼容性/API 证据**：若候选涉及 feature/默认/依赖调整，需验证保留 `floom-editor`/`floom-tsx` crate 与现有公共 API 的兼容边界（编译/测试矩阵、迁移影响）；不得删除 crate/API。
7. **负例与回归门禁**：演示 Feature Graph/成本检查能发现至少一种隐性依赖或默认闭包回归（例如默认带入 swc/editor 或未断言路径），并给出失败信号；不得把未测/跳过/占位当通过。
8. **供应链/构建耦合盘点**：记录独立 lock、22 插件 `build.rs`/`cc`、原生 SDK 条件依赖、vendor fork、重复包名与 advisory ignore 的相关影响/未覆盖项；引用或衔接 ADR-08，不自动修改依赖。
9. **Observations 与未决项**：诚实列出失败、环境差异、成本波动、未覆盖平台/组合、无法判定的 DEP-01 处置问题；不得把 PoC 结果宣称 AC-9 全量达标或产品已实现。

## Acceptance / Exit Criteria

1. **Owner 批准（已完成）**：Owner 于 2026-12-30 正式批准本 ADR，接受其架构原则、约束、DEP-01 问题框架与 PoC 证据要求；`DEP-01` 的 `Refactor/Remove` 最终处置仍为 PENDING，正式审批记录见文末 `Owner Review Status: APPROVED`。
2. **PoC 通过**（另行授权后）：`PoC-DEP-01` 提供 Feature Graph、大小、运行时成本、兼容与负例证据，能够支持 Owner 对 DEP-01 与默认闭包边界作出知情决定；未测/失败项显式保留。
3. **不违反保留原则**：在不删除 `floom-editor`/`floom-tsx` crate 与现有公共 API 的前提下提出可执行边界/migration 建议；如需破坏性变更，必须单列并另行批准。
4. **不预选技术**：不锁定 feature 名、依赖替代品、构建工具、阈值或架构实现；若给出建议，标为待 Owner 选择并说明证据。
5. **供应链边界一致**：与 ADR-08/OD-08/OD-09 的治理要求兼容，保留 vendor fork/插件构建链；不自动合并/升级/删除依赖。
6. **诚实声明/合同一致**：修正冲突前不得宣称 AC-9 已满足、`floom-tsx` build-time-only 已验证或最小 Runtime 已交付；与 AC-2/AC-7/AC-10/AC-13 边界无冲突。
7. **无越权修改**：不修改冻结合同、Phase 1 历史/ledger 处置、Phase 2 关闭记录、Q 证据等级；任何 Cargo/feature/API/源码/CI 变更需单独授权。

## Explicitly Deferred Decisions

- `DEP-01` 的最终处置（Remove vs Refactor 或其它）与具体默认依赖闭包/feature 方案；Owner 后续裁定。
- 具体 feature 名称/默认组合、Cargo 结构调整、模块/服务拆分、依赖替换/版本锁定或构建工具选择。
- 具体成本阈值、二进制大小目标、运行时成本指标、参考硬件/环境与测量命令（不得从本 Draft 自行补全）。
- 是否及何时执行 `PoC-DEP-01`、PoC 范围/资源（当前 Not Granted）；是否需先读 ADR-08 供应链治理。
- 与 ADR-04/05/06/07/08 及未来 Web/Renderer ADR 的接口细节；本 ADR 只定义依赖闭包/feature 边界和衔接要求。
- 任何源码、测试、Cargo/feature、公共 API、CI/脚本修改（当前 Not Authorized）；任何 Replace/Remove 操作均需逐项批准。
- 供应链治理细节（`deny.toml` 覆盖范围、advisory ignore 记录/复核、重复依赖、vendor 同步、插件构建失败策略）由 ADR-08/OD-08/OD-09 后续处理，本 ADR 只引用边界。
- 产品实现的 `Supported/Implemented` 声明更新；在证据前不得宣称 AC-9 或最小 Runtime 已实现。

## Owner Review Status: APPROVED

Owner 于 2026-12-30 正式批准 ADR-09 — Runtime Default Dependency Closure / Feature Boundary。审批依据：Owner 对提交 `ea348a99365e0a3a229751690712dedcb74c3c84` 的最终审阅裁定；该版本已完成源码路径和行号归一化，最终审阅结论为 APPROVED。

- ADR Status: APPROVED
- Owner Review Status: APPROVED
- Owner Approval Date: 2026-12-30
- 审批范围：
  1. Runtime 默认依赖闭包精简、能力按需组合原则。
  2. Feature Graph、二进制大小和运行时成本的证据要求。
  3. 保留 floom-editor、floom-tsx crate 和现有公共 API。
  4. 静态依赖事实与最终二进制实测的区分。
  5. Options 各维度作为待评估方案，不构成技术选型。
  6. DEP-01 的问题框架和未来 PoC 证据要求。
- 必须保留的未决事项：
  - DEP-01 Remove / Refactor 最终处置：PENDING。
  - Cargo Feature 架构：NOT SELECTED。
  - 依赖替代方案：NOT SELECTED。
  - Runtime 模块拆分方案：NOT SELECTED。
  - SWC 最终二进制影响：NOT MEASURED。
  - PoC Authorization: NOT GRANTED。
  - Product Implementation Authorization: NOT GRANTED。

ADR-09 的正式批准仅代表其架构原则、约束和 PoC 证据要求获得 Owner 批准，不构成 DEP-01 的 Remove/Refactor 决定，也不构成 PoC、技术选型或产品实现授权。未运行任何 PoC、构建、测试、性能测量或依赖操作，未修改任何产品源码/测试/Cargo/feature/API/CI，未删除或重构 crate，未变更公共 API，未宣称任何能力已实现或 `Supported`。

## Post-Approval Owner Clarification — TSX Runtime Dependency Boundary

| 项 | 值 |
|---|---|
| Owner Decision Date | 2026-12-30 |
| Decision Status | **APPROVED** |
| Evidence | PoC-DEP-01 Stage A / A.1 / B1 |
| B1 实验分支 | `poc/dep-01-stage-b1-tsx-facade-isolation` |

Owner 于 2026-12-30 正式决定接受 Stage B1 验证的 TSX Runtime Dependency Isolation 方案，作为当前 Floom 2.0 主线规则：

1. 默认 Floom Runtime 不包含 TSX 编译工具和 SWC 默认依赖闭包。
2. 保留 `floom-tsx` 独立 crate、现有 API 和 SWC 依赖。
3. 保留现有 TSX build-time generator 工作流。
4. 保留 `floom::tsx` 模块路径、函数签名及类型路径。
5. `floom::tsx` 通过显式启用的 `tsx` Feature 暴露，默认关闭。
6. 明确接受 Default-access breaking change。
7. 保留 `floom-editor` 默认依赖和现有公共 API，本次不修改。

ADR-09 原批准中的公共 API 保留要求，包含 API 定义、模块路径、函数签名、类型路径及显式兼容入口保留，但不要求这些 API 在默认 Feature 关闭时无条件暴露。

本次明确接受：

- 默认 `floom::tsx` 不再暴露。
- 启用 `floom` 的 `tsx` Feature 后恢复原有 facade 入口。
- 旧消费者若不启用 Feature，将遭遇 Default-access breaking change。
- 此变化必须在迁移说明中明确披露。

本补充说明不删除或重写 ADR-09 原有审批记录，不修改 Architecture Contract v1、AC、Phase 1 历史记录或其他 ADR。ADR-09 继续保持 **APPROVED**。迁移说明见 [`migrations/tsx-facade-feature.md`](../migrations/tsx-facade-feature.md)。

## Post-Approval Owner Clarification — Editor Runtime Dependency Boundary

| 项 | 值 |
|---|---|
| Owner Decision Date | 2026-12-30 |
| Decision Status | **APPROVED** |
| Evidence | PoC-DEP-01 Stage A / A.1 / B2 |
| B2 实验分支 | `poc/dep-01-stage-b2-editor-facade-isolation` |
| Selected Option | **B — Facade opt-in feature** |

Owner 于 2026-12-30 正式批准 `DEP-01 — floom-editor Default Dependency Boundary: Option B`，作为当前 Floom 2.0 主线规则：

1. 保留 `floom-editor` crate。
2. 保留全部 Editor 公共 API 和类型定义。
3. 将 `floom-editor` 改为 facade optional dependency。
4. 新增显式 `editor` Feature，默认关闭。
5. 原有 `floom::editor` 路径在启用 Feature 后保持。
6. 正式接受 Default-access breaking change。
7. Editor 与 TSX Feature 独立组合。
8. Editor Examples / Showcase 保持现有直接 crate 依赖方式。

ADR-09 原批准中的公共 API 保留要求，包含 API 定义、模块路径、函数签名、类型路径及显式兼容入口保留，但不要求这些 API 在默认 Feature 关闭时无条件暴露。

本次明确接受：

- 默认 `floom::editor` 不再暴露。
- 启用 `floom` 的 `editor` Feature 后恢复原有 facade 入口。
- 旧消费者若不启用 Feature，将遭遇 Default-access breaking change。
- 此变化必须在迁移说明中明确披露。

本补充说明不删除或重写 ADR-09 原有审批记录，不修改 Architecture Contract v1、AC、Phase 1 历史记录或其他 ADR。ADR-09 继续保持 **APPROVED**。迁移说明见 [`migrations/editor-facade-feature.md`](../migrations/editor-facade-feature.md)。
