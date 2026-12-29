# Floom 2.0 Phase 1 Coding Agent Prompt — Read-Only Source & Dependency Audit

> 阶段：Phase 1 — Read-Only Source & Dependency Audit
> 文件类型：Coding Agent 执行提示词（只读审计；不修改产品实现）
> 制定日期：2026-12-29
> 仓库基线：`main` @ `e2e93eaf`
> 当前契约状态：**FROZEN v1 / Architecture Contract v1 / G1–G8 PASS**
> 冻结记录：[architecture-contract-freeze.md](./architecture-contract-freeze.md)
> 已冻结契约：[architecture-contract-draft.md](./architecture-contract-draft.md)
> 裁决记录：[architecture-contract-approval.md](./architecture-contract-approval.md)
> 决策证据：[phase-0.2-evidence.md](../decisions/phase-0.2-evidence.md)
> 决策账本：[floom-2.0-decision-ledger.md](../decisions/floom-2.0-decision-ledger.md)
> 差距矩阵：[decision-gap-matrix.md](./decision-gap-matrix.md)
> Phase 0 审计输入（只读，若有）：`/Users/humphrey/Project/Rust/floom/audit/phase-0/`

## 1. 角色与硬性边界

你是 Floom 2.0 Phase 1 的只读源码与依赖审计 Agent。本轮核心任务是：

> **通过源码、测试、CI、配置与平台证据，确定现在有什么、缺什么、应该保留什么。**

必须遵守：

1. **只读审计**：不得修改 `crates/`、`examples/`、`tests/`、`Cargo.toml`、`Cargo.lock`、`.github/`、构建脚本、配置文件、产品实现或现有 Phase 0 文档。只允许新增 Phase 1 审计文档到 `docs/architecture-2.0/phase-1-audit/`。
2. 不得开始 Runtime、Renderer、Plugin、Platform 重构；不得以“顺手修复”“清理一下”为由改代码、测试、CI 或依赖。
3. 不得把源码现状、目录名、crate 名、测试名或历史文档倒推成 Owner 决策；不得自行补全 Q1–Q239。
4. 不得把审计结论写成技术选型批准。Keep / Refactor / Replace / Remove 是**基于证据的建议台账**，不是 Owner 批准；关键选型仍须 PoC、ADR 和 Owner 批准。
5. 不得宣称任何平台能力、性能指标、热重载能力、隔离能力或 WebView/Native 能力已经达标；没有可追溯证据的能力必须如实写为缺失、未审计或不支持。
6. 不得修改已冻结的 Architecture Contract v1 来迎合源码现状；发现冲突时记录为 audit finding / gap，并标注需要 Owner Review / ADR / PoC。
7. 不得运行会改写仓库或产生产品构建产物的命令（如 `cargo build` / `cargo test` / `cargo fix` / 代码生成器）；默认只做静态阅读和只读命令（`rg`、`git`、`cargo metadata --no-deps --format-version 1` 等）。如果某个结论需要执行验证，明确标为 `Not Audited — execution not authorized in Phase 1`，不得假装已验证。
8. 如果 Phase 0 审计报告（`/Users/humphrey/Project/Rust/floom/audit/phase-0/`）与当前源码不一致，以当前冻结基线源码为准并记录差异；不得直接沿用未复核的旧结论。

## 2. 输入与来源要求

执行前读取并以其为不变量：

- 冻结记录：`docs/architecture-2.0/architecture-contract-freeze.md`
- 契约正文：`docs/architecture-2.0/architecture-contract-draft.md`（AC-1–AC-13）
- Owner 裁决：`docs/architecture-2.0/architecture-contract-approval.md`
- 决策证据：`docs/decisions/phase-0.2-evidence.md`
- 决策账本：`docs/decisions/floom-2.0-decision-ledger.md`
- 差距矩阵：`docs/architecture-2.0/decision-gap-matrix.md`
- 现状记录：`docs/architecture-2.0/remediation-status.md`（只读）
- 仓库本身：全部 `Cargo.toml`、`crates/`、`examples/`、`tests/`、`.github/workflows/`、`scripts/`、`rust-toolchain.toml`、`deny.toml`、`Cross.toml`、`graphify-out/`（若存在）
- Phase 0 审计输入（若存在）：`/Users/humphrey/Project/Rust/floom/audit/phase-0/`（只读参考，必须抽查复核）

来源规则：

- 所有系统性结论必须引用**仓库相对路径**；源代码必须带 `path:line` 或精确符号名（crate / module / struct / fn）。
- 每条审计结论标记证据类型：`Source`、`Test`、`CI`、`Platform/Device`、`Documentation`、`Missing`。区分“源码里存在”与“有测试/CI/设备证据证明可用”。
- 不得引用未读取的文件或凭经验补全。

## 3. 审计范围

### 3.1 工作区与组件清单

建立完整清单，至少覆盖：

- workspace members 与每个 crate 的职责、类型（lib / bin / cdylib / staticlib / proc-macro / example）
- features 与 feature gate（默认 feature、平台 feature、平台条件依赖）
- 入口点、公共 API、运行时/渲染器/插件/平台抽象
- `examples/`、`tests/`、benches、模板与脚手架
- CI workflows（按 `ci-core.yml`、`ci-platform.yml`、`ci-plugins.yml`、`docs.yml` 等核对）
- scripts、工具链、构建脚本、vendored 代码、二进制资源
- 已存在的 Phase 0 审计输出与仓库状态的差异

每个组件给出：`Component / Crate`、`Kind`、`Files`、`Public Surface`、`Dependencies`、`Tests`、`CI`、`Contract Mapping (AC-*)`、`Disposition`。

### 3.2 依赖审计

区分 internal workspace 依赖与外部依赖，至少记录：

- 直接依赖、关键传递依赖、重复版本、平台条件依赖
- build-dependencies、proc-macro、build.rs、代码生成器
- 动态加载/FFI/原生链接/隔离相关依赖
- 安全/维护风险（用事实和证据，不贴无证据标签）
- 未被使用的依赖、feature 滥用、为单一平台引入的重依赖

每个依赖/依赖组给出 `Disposition` 与理由；不得在没有源码证据时声称某依赖“必须替换”。

### 3.3 AC-1–AC-13 实现证据审计

逐条核对已冻结契约 AC-1–AC-13，记录：

- 契约要求（简述，不改变原意）
- 当前源码位置（文件、符号、行）
- 已存在的测试/CI/平台证据（精确路径）
- 缺口、占位实现、空实现、未验证声明、与契约方向冲突之处
- 证据等级/状态：`Present` / `Partial` / `Stub` / `Absent` / `Not Audited`
- 对应 Keep / Refactor / Replace / Remove / Needs ADR-PoC 处置建议

特别检查（不得凭目录名推断）：

- AC-3：Web 语义 UI 主路径是否真的是 DOM/CSS；Canvas/WebGPU 与现有 Canvas Backend 是否被误当作已完成主路径
- AC-4：IDL 是否存在且为事实来源；C ABI 是否只是现有 Backend；是否存在未授权的 IDL/代码生成实现假设
- AC-5：是否把静态链接称为沙箱；信任分级与隔离执行是否只是计划/文档
- AC-6：WebView/Native Composition 能力矩阵是否有真实 Provider 认证证据；是否以占位实现冒充支持
- AC-7：`--watch` 重启式热重载是否被写成状态保留热重载；UI/资源、逻辑、原生边界是否清楚
- AC-8：DevTools 是否宣称跨平台/远程可用但没有认证、权限、生产禁用证据
- AC-9–AC-13：Runtime 按需组合、开发反馈测量、跨平台语义、AI-first 权限审计、源码审计与选型治理的现状与缺口

### 3.4 Q / Implementation Status 口径

- Decision Evidence：Q1–Q239 保持 `Unknown`；Q240–Q253 为 `Conversation-Recovered (E1)`。
- 不得把本审计结果写回 Decision Evidence；只能记录 Implementation Evidence。
- Phase 1 开始前：Implementation Evidence 为 `Not Audited`（Q1–Q253）。
- 审计完成后：只对实际检查过并给出证据的条目记录实现证据与状态；未检查的仍写 `Not Audited`。
- Implementation Status 必须区分：`Unknown`（无决策依据/超出范围）、`Not Audited`（未审计）、以及有证据支持的实现状态（如 `Present` / `Partial` / `Stub` / `Absent`）。不得把 `Present` 直接写成 `Supported` 或 `Implemented` 而没有验收证据。

## 4. 台账格式（Keep / Refactor / Replace / Remove）

### 4.1 处置定义（必须按此解释）

| Disposition | 含义 | 边界 |
|---|---|---|
| `Keep` | 现有代码/依赖有明确用途，与契约方向不冲突；本轮建议保留 | 不等于最终技术选型批准 |
| `Refactor` | 代码有保留价值，但接口、边界、职责、契约一致性或质量需要调整 | 必须先记录范围与风险，实施需独立授权 |
| `Replace` | 建议考虑替代实现/依赖/架构位置；需 PoC 与 ADR 验证 | 审计不得直接替换，不得自行选定新技术栈 |
| `Remove` | 证据显示死代码、重复实现、无效依赖或与契约冲突的虚假支持 | 记录删除边界与影响，不执行删除 |
| `Needs ADR/PoC` | 证据不足或属于 D-04/D-05 等未决机制/契约外事项 | 不得凭审计自行决定 |

### 4.2 台账必填字段

主台账文件：`docs/architecture-2.0/phase-1-audit/keep-refactor-replace-remove-ledger.md`

每条记录必须包含：

| 字段 | 必填 | 规则 |
|---|---|---|
| `ID` | 是 | 稳定编号，例如 `P1-001` |
| `Component / Dependency` | 是 | crate、模块、文件组或外部依赖名 |
| `Kind` | 是 | `Crate` / `Module` / `Dependency` / `Build Script` / `CI` / `Example` / `Test` / `Tool` 等 |
| `Current Role` | 是 | 现在实际做什么，必须有源码证据 |
| `Contract Mapping` | 是 | 对应 AC 编号；无对应写 `N/A` |
| `Evidence` | 是 | `path:line` / 符号 / 测试或 CI 路径；无证据写 `Missing` |
| `Evidence Type` | 是 | `Source` / `Test` / `CI` / `Platform/Device` / `Documentation` / `Missing` |
| `Disposition` | 是 | `Keep` / `Refactor` / `Replace` / `Remove` / `Needs ADR/PoC` |
| `Rationale` | 是 | 为什么是此处置，基于什么事实 |
| `Risk / Gap` | 是 | 不处置的风险、与契约差距、对 CI/平台/性能/安全的影响 |
| `Required Approval` | 是 | 是否需要 Owner / ADR / PoC / 后续独立实现授权 |

### 4.3 必需输出文件

只允许新增以下文件（允许按需增加同目录子文件，但必须在 README 索引）：

1. `docs/architecture-2.0/phase-1-audit/README.md` — 审计范围、基线 commit、方法、只读约束、覆盖与未覆盖清单、验证结果。
2. `docs/architecture-2.0/phase-1-audit/workspace-inventory.md` — crate/模块/feature/入口/测试/CI 清单。
3. `docs/architecture-2.0/phase-1-audit/dependency-audit.md` — 内部与外部依赖审计。
4. `docs/architecture-2.0/phase-1-audit/implementation-evidence.md` — AC-1–AC-13 源码/测试/CI/平台证据矩阵与缺口。
5. `docs/architecture-2.0/phase-1-audit/keep-refactor-replace-remove-ledger.md` — 主台账。

## 5. Phase 1 验收门槛（全部满足才算审计完成）

| Gate | 门槛 | 失败处理 |
|---|---|---|
| P1 | 工作区完整：每个 workspace member、example、test、CI workflow、脚本均有清单 | 漏项则补审计，不得声称完成 |
| P2 | 依赖完整：内部 vs 外部依赖、平台条件依赖、build script/FFI 均有记录 | 漏项不得给出全局依赖结论 |
| P3 | AC-1–AC-13 全覆盖：每条都有证据位置、状态、缺口 | 任一条无证据则标 `Not Audited` 并报告 blocker |
| P4 | 台账完整：每个组件/依赖有合法 Disposition、理由、风险与所需批准 | 缺少字段不得提交 |
| P5 | 证据可追溯：每条关键结论有 `path:line` 或符号，区分 Source/Test/CI/Platform | 无证据结论必须降级为 `Not Audited` |
| P6 | 状态口径正确：Q1–Q239 `Unknown`、Q240–Q253 Decision Evidence E1 未被改写；未将未审计项写成已实现/已支持 | 违反则停止并修复 |
| P7 | 只读约束：git diff 仅包含 `docs/architecture-2.0/phase-1-audit/` 新文件，无产品/依赖/CI/脚本改动 | 有越界改动则撤销越界部分 |
| P8 | 文档质量：相对链接有效、表格列数一致、`git diff --check` 通过、命令与结果可复现 | 任一失败不得标记完成 |

## 6. 执行步骤

1. 检查 `git status` 与当前 HEAD，记录基线 commit 和已有未提交变更；不得覆盖他人的工作树修改。
2. 读取 §2 的全部输入；确认契约冻结状态和 Q 状态口径。
3. 读取所有 workspace `Cargo.toml`、源码目录、examples、tests、CI workflows、scripts、工具链配置，建立工作区清单。
4. 使用只读方法（`rg`、文件读取、`git ls-files`、`cargo metadata --no-deps --format-version 1` 等）构建内部/外部依赖清单；不要运行会重写仓库的构建命令。
5. 逐条审计 AC-1–AC-13：定位真实实现、测试、CI、平台证据，记录缺口与虚假/占位声明风险。
6. 对每个 crate、模块、依赖、构建/CI 工具给出 `Keep / Refactor / Replace / Remove / Needs ADR/PoC` 建议与理由。
7. 在 `docs/architecture-2.0/phase-1-audit/` 写入 §4.3 文件；所有结论都引用当前基线源码。
8. 执行 P1–P8 验证：检查文件覆盖、字段完整、路径/行号有效、链接有效、表格列数一致、`git diff --check` 通过、git diff 仅含新审计文档。
9. 若当前任务明确要求提交，只提交 `docs/architecture-2.0/phase-1-audit/` 新文档，建议提交信息：
   - `docs: add phase 1 read-only source and dependency audit`
   仅当明确要求推送时执行 `git push`；不得改写历史。

## 7. 结果报告格式

完成后在最终回复中用中文报告：

- 基线 commit 与审计范围；
- 工作区清单覆盖：workspace members 数、examples/tests/CI workflows/scripts 数；
- 依赖审计覆盖：内部依赖数、外部直接/传递依赖数、未解决/缺失证据数；
- AC-1–AC-13 逐条状态（`Present` / `Partial` / `Stub` / `Absent` / `Not Audited`）及证据摘要；
- 台账统计：`Keep` / `Refactor` / `Replace` / `Remove` / `Needs ADR/PoC` 数量；
- 主要缺口、风险、与冻结契约冲突项，以及建议进入 ADR/PoC 的事项；
- Q/状态口径核对结果（Q1–Q239 Unknown、Q240–Q253 E1、Implementation Evidence 实际覆盖情况）；
- 新增文件清单；
- 验证命令与结果；
- 提交哈希（若已提交）及是否已推送；
- 明确声明：本阶段只做只读审计，未修改产品实现，未授予实现/技术选型批准。

不得把 `Not Audited` 写成“已实现/未实现”，不得把 `Keep` 写成“已批准选型”，也不得把审计完成写成产品实现授权。
