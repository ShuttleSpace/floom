# DEP-01 Final Disposition Review（决策材料）

> 状态：**DRAFT — 待 Owner 裁定**
> 形成日期：2026-12-30
> 关联：`ADR-09`、`PoC-DEP-01` Stage A / A.1 / B1 / B2、Phase 1 `DEP-01`、GAP-13 / GAP-15 / GAP-20 / GAP-21
> 约束：本文件只形成最终处置裁定材料，不启动新 PoC、不进行产品实现、不推送远端、不自动修改 Phase 1 历史账本或 ADR 结论。

## 1. 已确认的集成事实

以下事实来自已完成的 PoC 证据与本地 `main` 只读主线审计（`main` 提交 `15d789f3`，`main` 领先 `github/main` 2 个提交，未推送）：

| 证据项 | 结果 |
|---|---|
| TSX facade 隔离提交 | `0739fa42`（ADR/迁移说明）、`102001a4`（代码与测试） |
| Editor facade 隔离提交 | `ba2d5063`（ADR/迁移说明）、`15d789f3`（代码与测试） |
| 默认 facade 依赖图 | 不含 `floom-editor`、`floom-tsx`、`swc_*` 及 Editor 唯一依赖 |
| `editor` Feature | 引入 `floom-editor` 与 Editor 依赖闭包；不引入 TSX/SWC |
| `tsx` Feature | 引入 `floom-tsx` 与 SWC 依赖闭包；不引入 Editor |
| `editor,tsx` 组合 | 两个 Feature 同时存在，互不意外启用 |
| Facade 导出 | `floom::editor`、`floom::tsx` 仅在对应 Feature 下暴露；独立 crate 与公共 API 保留 |
| 迁移说明 | `migrations/tsx-facade-feature.md`、`migrations/editor-facade-feature.md` 与实际行为一致 |
| 消费路径 | Showcase 与 Editor Examples 直接依赖 `floom-editor`；CLI 生成 TSX 项目通过 build-dependency 使用 `floom-tsx`；未发现默认 facade 依赖回漏 |
| ADR-09 补充裁定 | TSX 与 Editor 两项 Post-Approval Owner Clarification 均完整记录，原审批记录未改写 |
| 验证范围 | feature graph、short aliases、Editor 集成测试与 Examples/Showcase 构建已按 PoC 证据执行；**未测量二进制大小、SWC 最终二进制影响、运行时成本或全平台成本** |

阶段状态：Stage B2 已正式关闭；本地 `main` 集成验收通过；远端推送未授权；产品实现未授权；DEP-01 整体仍为 `PENDING`。

## 2. 三个待厘清问题

### Q1. 原始默认闭包问题是否可以认定为已完成整改？

**结论（建议）：在原始 `DEP-01` 所指向的 facade 默认依赖边范围内，可以认定为已完成整改；该结论不能外推为整个依赖/构建成本治理已完成。**

依据：

- Phase 1 `DEP-01` 的原始问题表述是 `crates/app/floom/Cargo.toml:115,123` 的默认依赖包含 `floom-editor` 与 `floom-tsx`（并传递引入 `swc_*`），以及 `feature_graph` 未对 editor/swc 做断言。
- B1/B2 已将两条默认依赖边改为 optional，并新增默认关闭的 `tsx` / `editor` Feature；默认依赖闭包、Feature 独立性、公共路径条件导出和 feature graph 断言均已通过验证和主线只读审计。
- 因此“原始默认闭包泄漏问题”的整改证据成立，但完成边界仅限 facade 默认依赖边与对应测试/迁移说明。

仍不属于已完成整改的事项见 Q2。

### Q2. `floom-editor` / `floom-tsx` 独立 crate 内部依赖是否属于本次 DEP-01 范围？

**建议：不属于本次 DEP-01 最终处置的既定范围，应作为后续独立治理项跟踪，不与本次 facade 整改合并结项。**

理由与边界：

- B1/B2 授权和实际变更只涉及 `crates/app/floom/Cargo.toml`、`crates/app/floom/src/lib.rs`、facade 测试与迁移文档；未修改 `floom-tsx` 或 `floom-editor` crate 的 `Cargo.toml` 与内部依赖。
- 原始 `DEP-01` 证据指向的是 facade 默认依赖边，而非独立 crate 的内部依赖闭包。将两者合并会扩大原处置项范围，且当前没有对应的新 PoC、构建测量或跨平台成本证据。
- 仍需独立治理的具体事项包括：
  1. `floom-tsx` 将 `swc_ecma_parser` / `swc_ecma_ast` / `swc_common` 放在普通 `[dependencies]`，与“build-time only”注释及 AC-9 边界之间仍需独立核实和治理；其最终二进制、构建时间及运行时影响未测量。
  2. `floom-editor` 内部依赖（含 `lapce-xi-rope`、`itertools`、`strum`、`ui-events` 等）的重复、feature unification、构建耦合与供应链策略尚未纳入 B2 验证。
  3. 依赖重复、advisory、vendor/satellite workspace 锁文件与供应链治理属于 ADR-08 / GAP-21 等独立治理范围。
- 上述事项应保留为 Open/Pending，不因 B1/B2 通过而宣称已解决；后续是否立项、是否授权 PoC，由 Owner 另行裁定。

### Q3. DEP-01 最终应记录为 Refactor、Keep，还是拆分为多个有明确完成标准的处置项？

**建议：拆分处置，父项按“范围限定的 Refactor — 已完成”记录，并分别保留两个后续 Open 项；不建议仅记录为 Keep。**

| 方案 | 适用性 | 评价 |
|---|---|---|
| **Keep** | 仅适合表示“crate 与公共 API 保留” | 不能准确描述默认依赖边已实际变更（改为 optional + opt-in feature）及 Default-access breaking change，建议不作为 DEP-01 的唯一最终处置 |
| **Refactor（单一处置）** | 适合描述“保留 crate 与 API，调整 facade 依赖边界与 Feature” | 与 B1/B2 实际动作一致；但若同时把 SWC/Editor 内部依赖和成本问题纳入同一 Refactor，会掩盖尚未完成的后续治理 |
| **拆分处置（推荐）** | 把已完成范围与未完成范围显式分开，并为每项设定完成标准 | 最能避免“因 PoC 通过而误判全部依赖/成本问题已解决”，也便于后续审计追踪 |

建议的拆分结构与完成标准（均为提案，待 Owner 最终裁定）：

| ID（提案） | 处置 | 范围 | 完成标准 | 当前状态 |
|---|---|---|---|---|
| `DEP-01A` | **Refactor — Completed**（范围限定） | facade 默认依赖边、`editor`/`tsx` opt-in Feature、公共路径条件导出、迁移说明与 feature graph 断言 | 默认依赖树排除 editor/tsx/SWC；两个 Feature 独立；`floom::editor`/`floom::tsx` 按 Feature 可用；相关测试与主线审计通过；迁移文档与实际一致 | 证据已具备，待 Owner 确认结项 |
| `DEP-01B` | **Open / Pending** | `floom-tsx` 内部 SWC 依赖、build-time-only 边界、生成项目构建依赖、SWC 最终二进制/构建/运行成本 | 有独立范围说明、依赖边界决定、成本证据（含未测项）与迁移/兼容标准；不预填技术选型 | 未执行、未授权新 PoC |
| `DEP-01C` | **Open / Pending** | `floom-editor` 内部依赖闭包、重复与 feature unification、供应链/构建耦合 | 有独立范围说明与依赖/供应链处置标准；更新 feature graph 或相应治理证据；保留 Editor 资产与 API | 未执行、未授权新 PoC |
| 横切 | **治理项** | ADR-08 / GAP-21 的重复依赖、advisory、vendor/satellite 锁文件与供应链策略 | 按 ADR-08/供应链治理流程另行批准；不并入本次 facade 结项 | Pending |

## 3. 需要 Owner 最终裁定的问题

1. 是否确认 `DEP-01` 原始 facade 默认闭包整改在 Q1 所述范围内完成，并将 `DEP-01A` 结项？
2. 是否同意将 `floom-tsx` 内部 SWC 依赖/成本与 `floom-editor` 内部依赖作为独立后续项（`DEP-01B` / `DEP-01C`）保留为 Pending，而不是并入本次 DEP-01 结项？
3. 是否采用拆分处置结构；若采用，父项最终记录是否写为 `Refactor（范围限定，已完成）` 并同步后续治理项？
4. 是否保持 Phase 1 历史账本不修改，仅通过本审阅材料和 ADR-09 补充记录最终裁定？任何 Phase 1 文档修订需另行授权并遵守 GAP-20 的受控修订边界。

## 4. 明确不做

- 不将本文件中的建议视为 Owner 已批准的决定；
- 不启动新的 PoC、依赖重构、产品实现或远端推送；
- 不修改 `floom-editor` / `floom-tsx` 内部依赖；
- 不宣称 SWC、Editor 内部依赖或全部构建/二进制/运行时成本已解决；
- 不修改 Architecture Contract v1、Phase 1 历史证据或现有 ADR 的审批记录。
