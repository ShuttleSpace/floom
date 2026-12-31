# GAP-21 D-02 — Owner Decision Record

| 项 | 值 |
|---|---|
| 文档 | D-02 Owner Decision Record（Single Owner Approval Entry） |
| Status | **APPROVED** |
| Owner Decision | **APPROVED** |
| Owner Approval Date | 2026-12-31 |
| D-02 Policy Status | **APPROVED** |
| Date | 2026-12-31 |
| Baseline | `main` @ `78b9407fbcdf638da7ee88efe22b317c3e9d7dcc` |
| D-01 | `APPROVED / OPTION A` |
| ADR-08 | `APPROVED` |
| GAP-21 | `OPEN` |
| Visibility Inventory | `ACCEPTED` |
| Technical Coverage | `NOT VERIFIED` |
| Remediation | `NOT AUTHORIZED` |
| PoC-SUP-01 | `NOT AUTHORIZED` |

> **状态声明**：本文是 D-02 Owner Decision Record。Owner 已于 2026-12-31 批准第 4 节完整政策包，Owner Decision 为 `APPROVED`，本记录状态为 `APPROVED`，D-02 状态为 `APPROVED`。本次批准不授权任何扫描、技术验证、修复、依赖变更、PoC-SUP-01 或 D-03 执行。

## 1. Purpose

本记录将 D-02 需要 Owner 决定的事项集中为一个明确的批准入口，并记录 Owner 于 2026-12-31 对 D-02 的一次批准。

本记录同时明确：

- 已批准的 D-02 政策；
- 明确保留的例外与授权边界；
- 未解决但不阻塞 D-02 政策批准的事项；
- 后续 D-03 的建议范围和授权边界；
- Owner 本次批准明确不授权的事项。

## 2. Baseline

- Branch: `main`
- HEAD: `78b9407fbcdf638da7ee88efe22b317c3e9d7dcc`
- D-01: `APPROVED — D-01 CONTROLLED RUST BASELINE / OPTION A`
- ADR-08: `APPROVED`
- GAP-21: `OPEN`
- Visibility Inventory: `VISIBILITY INVENTORY ACCEPTED`
- Technical Coverage: `TECHNICAL COVERAGE NOT VERIFIED`
- Remediation: `NOT AUTHORIZED`
- PoC-SUP-01: `NOT AUTHORIZED`
- D-03–D-08、VND-01、DEP-03：尚未授权/未启动。

依据文件：

- [D-02 — Supply Chain Risk Classification and Disposition Policy (Approved)](gap-21-d02-supply-chain-risk-classification.md)
- [D-01 Final Controlled Rust Baseline Record](gap-21-d01-supply-chain-coverage-baseline.md)
- [ADR-08 — Supply Chain Visibility and Risk Acceptance Governance](adr/ADR-08-supply-chain-governance.md)
- [Phase 2 Gap Register](phase-2-reconciliation/gap-register.md)
- [BLD-01 Final Closeout Review](bld-01-final-closeout-review.md)
- [DEP-01 Final Disposition Review](dep-01-final-disposition-review.md)

## 3. Single Owner Approval Entry

Owner 已于 2026-12-31 以一次决定批准以下 D-02 政策包：

**Owner Decision**：

`APPROVED — D-02 SUPPLY-CHAIN RISK CLASSIFICATION AND DISPOSITION POLICY`

批准范围仅为本记录第 4 节列明的政策，以及第 7 节建议的 D-03 范围说明（D-03 本身仍需单独授权，不由本次批准自动启动）。

### 3.1 Approval Does Not Authorize

Owner 对 D-02 的批准**不构成**：

- D-03 技术证据采集的实际授权；
- `PoC-SUP-01` 授权；
- 任何依赖扫描/工具运行授权；
- 任何依赖升级、删除、替换、去重或 Cargo/lock 修改；
- 任何代码、`deny.toml`、CI、Gate 或脚本修改；
- 任何风险接受、例外批准或修复授权；
- D-04–D-08、VND-01 或 DEP-03 的启动授权；
- GAP-21、BLD-01、DEP-03、VND-01、DEP-01 状态变化；
- 任何技术覆盖已完成的声明。

## 4. Approved Policies

以下政策已由 Owner 于 2026-12-31 批准（均与 D-02 一致）：

### 4.1 Five-Level Severity — APPROVED

采用五级 Severity：

- **Critical**
- **High**
- **Medium**
- **Low**
- **Unknown**

`Unknown` 不等于 `Low`；缺少证据不得判定为安全；未验证风险不得写成已确认问题。

### 4.2 Aggregation Rule — APPROVED

多维风险聚合取**最高有证据支持的等级**，不允许无证据降级。

- 每个 finding 保留独立严重度；
- 对象/workspace 汇总不得隐藏最高等级风险；
- 多个 Low 不自动合并成 High；
- Unknown 不计入 Low；
- 缺少证据支持时保持 Unknown 并补证；
- 无证据不得为了汇总或结项而降低等级。

### 4.3 Unknown and Critical-Path Interim Control — APPROVED

- Unknown 表示证据不足、过期、冲突、未覆盖或未运行授权工具，不是 Low，也不是默认 High；
- **关键路径 Unknown 必须登记临时控制**（interim control）；
- 关键路径指默认产品路径、默认构建路径或 D-01 受控 lock/build chain；
- 临时控制记录必须包含范围、理由、限制/补偿动作、责任人、到期日或复核日；
- 临时控制不得自动修改代码、依赖或配置；
- 无可行临时控制时，升级 Owner 决定是否暂停推进；
- 非关键路径 Unknown 保留 PX（证据不足、暂不可排序）和补证计划，不因此自动降级。

### 4.4 Initial Governance SLA — APPROVED

保留 D-02 草案建议的响应时限，作为**初始治理 SLA**（Owner 可在批准时调整；未批准前仍为建议）：

| 等级 | 初始 triage/登记 SLA | 初始提案/补证 SLA | 建议复核周期（如暂缓/接受） |
|---|---|---|---|
| Critical | 立即通知 Owner；1 个工作日内形成缓解/containment 提案 | 立即 | 按 Owner 记录，事件驱动优先 |
| High | ≤2 个工作日 | 处置提案 ≤5 个工作日 | ≤30 天或事件驱动 |
| Medium | ≤5 个工作日 | 处置提案 ≤10 个工作日 | ≤90 天 |
| Low | ≤10 个工作日 | 纳入计划或监控 | ≤180 天或事件驱动 |
| Unknown | ≤1 个工作日登记证据缺口 | ≤3 个工作日给出补证计划 | 按补证计划与 Owner 决定 |

> 工作日/日历日口径、逾期处理和事件触发规则仍可由 Owner 在批准时明确；未明确前不得将 SLA 解释为自动阻断或自动修复授权。

### 4.5 Priority Model — APPROVED

- 采用 **P0–P3** 优先级：P0 Immediate / P1 Near-term / P2 Scheduled / P3 Monitor；
- **PX** 表示证据不足、暂不可排序，不是普通优先级，也不等于 Low；
- Priority 与 Severity 分开，只表示处理顺序；
- Priority 不改变 Severity，不授权修复；
- Priority 排序必须记录依据；
- Owner 可以调整 Priority，但必须记录理由。

### 4.6 C-01 Evidence Quality — APPROVED

将 **C-01（证据覆盖与知识质量）** 作为横切证据质量属性：

- 记录未检查对象/锁/平台、工具缺失、证据过期、冲突和优先补证事项；
- 覆盖缺口必须显式记录；
- 未检查不得写成 Low 或已通过；
- 覆盖缺口和 Unknown 不得被汇总隐藏。

### 4.7 Risk Acceptance Requirements — APPROVED

风险接受（risk acceptance）必须有：

- Owner 明确决策记录；
- 范围、对象、Severity 或 Unknown；
- 接受理由；
- 补偿控制/限制条件（如有）；
- 生效日期与到期日，或复核触发条件；
- 复核责任人；
- 撤销条件和复核周期；
- 未解决事实/不确定性说明。

风险接受不等于风险消失；`Unknown` 不能按 `Low` 接受；工具输出不构成 Owner 风险接受。

### 4.8 Remediation Stage Separation — APPROVED

以下阶段分别管理，不得合并或自动衔接：

1. Discovery；
2. Assessment；
3. Remediation Proposal；
4. Remediation Authorization；
5. Remediation Execution；
6. Verification；
7. Acceptance。

前一阶段完成不自动触发下一阶段；Remediation Authorization、Execution、Verification、Acceptance 必须分别记录；任何实际修复必须经 Owner 授权；Owner 承担最终验收与关闭。

## 5. Explicit Reservations and Exceptions

以下为本次批准中明确保留的边界/例外，不得解释为已批准事项：

1. **不设 Unknown 例外**：Unknown 不得降级为 Low，也不得作为已安全关闭。
2. **非关键路径 Unknown 的边界**：非关键路径 Unknown 保留 PX 和补证计划；只有关键路径 Unknown 强制登记临时控制。
3. **风险接受仍仅由 Owner 批准**：在 D-03 明确建立任何授权角色前，不设默认代行角色；例外、暂缓、关闭仍由 Owner 决定。
4. **不授权技术执行**：D-02 政策批准不授权扫描、Cargo 运行、PoC 或技术验证；D-03 需另行授权。
5. **D-01 排除项继续排除**：plugin examples、plugin demo scaffold、generated fixtures、`.floom` 生成目录、`examples/floom-tsx-app/package-lock.json` 等不在本阶段强制 Rust 受控基线内。
6. **Vendor 与插件构建链边界保留**：VND-01 和 22 个插件构建链保持独立治理边界；D-02 只定义风险分类政策，不启动或替代 VND-01/DEP-03。
7. **License 法务/合规意见保留**：License 风险接受规则和是否需要法务/合规角色归 D-05；本记录不作法律结论。
8. **Advisory Ignore 具体记录规则保留**：字段、审批权限、复核周期和现有 ignore 迁移归 D-04；本记录不自动接受任何现有 advisory ignore。
9. **工具输出边界**：自动化工具输出只作为 Evidence，不自动形成风险接受、修复授权、关闭或例外。
10. **既有历史不改写**：不修改 ADR-08、D-01、Phase 1/2、BLD-01、DEP-01 或既有状态记录。

## 6. Unresolved Issues

以下事项尚未解决，但**不阻塞 D-02 政策批准**；在对应轨道启动或实施前仍需 Owner 单独决定：

| 事项 | 归属 | 当前状态 |
|---|---|---|
| D-03 技术证据采集的具体授权、工具/范围/输出要求 | D-03 | 尚未授权；本记录仅给出建议范围 |
| D-03 是否以及如何建立代行风险接受角色 | D-03 / D-02 边界 | 尚未决定；当前仅 Owner 可接受风险 |
| Advisory Ignore 字段、审批权限、复核周期、现有 ignore 迁移 | D-04 | 尚未决定 |
| License 风险接受、分类及法务/合规角色 | D-05 | 尚未决定 |
| 工具集合、证据格式、保存位置、保留期限及 PoC-SUP-01 授权 | D-06 | 尚未决定；PoC-SUP-01 `NOT AUTHORIZED` |
| 检查失败阻断/合并/发布策略 | D-07 | 尚未决定 |
| 跨轨道记录归属和升级机制 | D-08 | 尚未决定 |
| Vendor 上游同步、补丁、兼容和构建失败执行规则 | VND-01 | 未启动/未授权 |
| 重复依赖、版本差异、advisory、许可证后续处置 | DEP-03 | 未启动/未授权 |

**D-02 已于 2026-12-31 批准**（`APPROVED`）。D-03 的启动仍需 Owner 单独授权；上述其他未事项由各自轨道决定，不改变 D-02 的批准状态。

## 7. Recommended D-03 Scope and Authorization Boundary

> 本节仅为后续 D-03 的建议范围，**不构成本次 D-02 批准的授权，也不启动 D-03**。D-03 的启动需要 Owner 另行明确授权。

### 7.1 Recommended Scope

建议 D-03 限定为 D-01 四个受控 Rust workspace 及其四个锁定文件：

- Root workspace：`Cargo.toml` / `Cargo.lock`
- `floom-ui`：`crates/ecosystem/floom-ui/Cargo.toml` / `crates/ecosystem/floom-ui/Cargo.lock`
- `floom-editor`：`crates/ecosystem/floom-editor/Cargo.toml` / `crates/ecosystem/floom-editor/Cargo.lock`
- `floom-plugins`：`crates/ecosystem/plugins/Cargo.toml` / `crates/ecosystem/plugins/Cargo.lock`

建议任务：

- 收集技术证据，包括工具输出、advisory、license、依赖来源和构建期风险；
- 对证据按照 D-02 维度记录；
- 区分 Evidence / Assessment / Severity / Priority 和 Unknown；
- 只报告发现，不执行修复。

### 7.2 Recommended Boundaries

- 不升级、不删除、不替换、不去重任何依赖；
- 不修改 Cargo.toml、Cargo.lock、`deny.toml`、CI、脚本或产品代码；
- 不将扫描结果自动转成修复授权；
- Vendor forks 和 22 个插件构建链保留独立边界，D-03 不扩展到它们的实施治理；
- 不启动 D-04–D-08；
- 不自动接受 advisory ignore、License 风险或任何风险；
- 工具选择、实际命令和 PoC-SUP-01 授权需在 D-03 授权时另行明确；
- 如 D-03 获授权，输出仍仅为证据/发现报告，Remediation Proposal 与 Authorization 另行管理。

## 8. Owner Approval Block

| 项 | 状态 |
|---|---|
| Owner Decision | **APPROVED** |
| 批准文本 | `APPROVED — D-02 SUPPLY-CHAIN RISK CLASSIFICATION AND DISPOSITION POLICY` |
| Approval Date | **2026-12-31** |
| 批准范围 | 本记录第 4 节政策；第 7 节仅为 D-03 建议范围，不自动授权 D-03 |

本记录状态：

**`APPROVED`**

D-02 状态：

**`APPROVED`**

## 9. References

- [D-02 — Supply Chain Risk Classification and Disposition Policy (Approved)](gap-21-d02-supply-chain-risk-classification.md)
- [D-01 Final Controlled Rust Baseline Record](gap-21-d01-supply-chain-coverage-baseline.md)
- [ADR-08 — Supply Chain Visibility and Risk Acceptance Governance](adr/ADR-08-supply-chain-governance.md)
- [Phase 2 Gap Register](phase-2-reconciliation/gap-register.md)
- [Phase 2 ADR/PoC and Owner Decisions](phase-2-reconciliation/adr-poc-and-owner-decisions.md)
- [Phase 2 Owner Closure](phase-2-reconciliation/owner-closure.md)
- [GAP-21 C3 Evidence Intake](gap-21-c3-evidence-intake.md)
- [C3 Cross-track Evidence Intake](c3-cross-track-evidence-intake.md)
- [BLD-01 Final Closeout Review](bld-01-final-closeout-review.md)
- [DEP-01 Final Disposition Review](dep-01-final-disposition-review.md)
