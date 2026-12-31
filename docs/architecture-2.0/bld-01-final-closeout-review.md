# BLD-01 Final Closeout Review

| 项 | 值 |
|---|---|
| 文档 | BLD-01 Final Closeout Package（含 Owner Final Closeout Approval） |
| Decision Date | 2026-12-31 |
| 审查基线 HEAD | `6d8e736f5690676fe8f35d00fcf933bba10eb815` |
| 分支 | `main` |
| Owner Final Closeout Decision | **APPROVED — BLD-01 FINAL CLOSEOUT** |
| BLD-01 Final Status | **CLOSED**（仅限已批准的 BLD-01 治理范围） |
| 关联记录 | [ADR-02](adr/ADR-02-build-workspace-and-lock-governance.md)、[BLD-01 Scope & Owner Decision](bld-01-scope-and-owner-decision.md)、[Stage 4 Evidence Record](bld-01-stage-4-residual-verification-and-owner-acceptance.md)、[DEP-01 Final Disposition Review](dep-01-final-disposition-review.md)、[GAP-21 C3 Evidence Intake](gap-21-c3-evidence-intake.md)、[C3 Cross-track Evidence Intake](c3-cross-track-evidence-intake.md) |

> 本文件记录 Owner 于 2026-12-31 完成的 BLD-01 Final Closeout Review 与最终批准，并保留 Stage 1–4 的历史状态和限制。本批准不修改 ADR-02 已批准政策，不修改 Phase 1 / Phase 2 历史记录，不改变其他治理轨道状态，不授权产品实现、PoC 或额外技术工作。

## 1. 目标与范围

### 1.1 治理目标

BLD-01 处理多 workspace 构建治理问题，来源于 Phase 1 的 `BLD-01` 项（历史 disposition：**Refactor**）。其目标限定为：

1. 多 workspace 边界、成员和构建拓扑；
2. 各 workspace 的 `Cargo.lock` 生命周期与跟踪政策；
3. lock 新鲜度与 `--locked` 可复现性；
4. 根 workspace、Editor、UI 的重复 `[patch]` 声明及 parity 治理；
5. 多 workspace 构建入口与 CI 覆盖矩阵；
6. workspace resolver / feature resolution 约束的记录与变更保护；
7. 与 VND-01、GAP-21、DEP-03、ADR-02、ADR-08 的职责分界。

上述范围在 [BLD-01 Scope & Owner Decision](bld-01-scope-and-owner-decision.md) §2 中冻结；具体政策由 [ADR-02](adr/ADR-02-build-workspace-and-lock-governance.md) 批准。

### 1.2 授权范围

- Stage 1：范围与 Owner 决策冻结；
- Stage 2A：必要的隔离技术验证；
- Stage 3：ADR-02 批准后的最小治理整改；
- Stage 4：Residual Verification 及 Owner Evidence Acceptance（见 [Stage 4 Evidence Record](bld-01-stage-4-residual-verification-and-owner-acceptance.md)）。

### 1.3 明确排除项

以下工作不属于 BLD-01 本次关闭范围：

- workspace 合并、拆分或成员重构；
- 依赖升级、删除、版本统一或去重；
- vendor fork 更新、上游同步和 patch 目标改动；
- 22 个 plugin 的 native build 链改动；
- `deny.toml`、advisory ignore、许可证政策等供应链政策变更（归 GAP-21 / ADR-08）；
- 产品功能、公开 API、PoC 或产品实现；
- 远程推送。

## 2. 阶段验收汇总

| 阶段 | 仓库记录状态 | 证据范围与引用 |
|---|---|---|
| Stage 1 | **COMPLETED / ACCEPTED** | 范围冻结与 X-01 / X-02 证据输入：[BLD-01 Scope & Owner Decision](bld-01-scope-and-owner-decision.md) §1、§2、§10.7；提交 `fad44adb508af8fe86a1f66d30845ee23f5e1ae7`。 |
| Stage 2A | **COMPLETED / PARTIALLY VERIFIED** | V1–V3 证据与限制：[ADR-02](adr/ADR-02-build-workspace-and-lock-governance.md) §12、§13；[BLD-01 Scope & Owner Decision](bld-01-scope-and-owner-decision.md) §10；提交 `d2ea758ccecc4d3149b71752ed07dd9d804f3497`。当时 V1 UI 离线解析与 V2 真实 TSX 生成保持未验证。 |
| Stage 3 | **PARTIALLY COMPLETED**（仓库记录） | ADR-02 批准后最小整改：[ADR-02](adr/ADR-02-build-workspace-and-lock-governance.md) §14、§15；[BLD-01 Scope & Owner Decision](bld-01-scope-and-owner-decision.md) §11；提交 `6d8e736f5690676fe8f35d00fcf933bba10eb815`。已完成项见 §2.1；当时保留的未验证项见 §2.2。 |
| Stage 4 | **VERIFIED / ACCEPTED / CLOSED（限定范围）** | 见 [Stage 4 Evidence Record](bld-01-stage-4-residual-verification-and-owner-acceptance.md)：V1 UI Offline Resolution 与 V2 manifest 生成/parity 检查在限定范围内验收；Generated App Full Build、Generated App Runtime 与 Full CI 仍为 **NOT VERIFIED**。不改变 Stage 3 历史记录。 |

### 2.1 Stage 3 已实施并记录的最小整改

依据 [BLD-01 Scope & Owner Decision](bld-01-scope-and-owner-decision.md) §11 与 [ADR-02](adr/ADR-02-build-workspace-and-lock-governance.md) §15：

1. **Editor Cargo.lock 纳入 Git**：`crates/ecosystem/floom-editor/Cargo.lock` 已受跟踪；记录为 374 个 package、4 个 workspace 成员；`cargo metadata --offline --locked` 成功（378 packages / 4 members）。未修改 Root / UI / Plugins lock。
2. **Patch parity 检查器**：新增 `scripts/check-patch-parity.py` 及测试/fixtures；记录为 9 个测试通过，覆盖正例、声明缺失、路径漂移、package identity 错误、重复 TOML key、多余声明、生成型 TSX manifest 路径和显式 Owner 例外。
3. **Generated TSX 生成后检查**：`crates/app/floom-cli/src/run_app.rs` 在生成 manifest 后调用正式 parity 检查器；仓库记录明确该真实生成链在 Stage 3 时仍为 **NOT VERIFIED / OPEN**。
4. **CI / gate 接入**：更新 `scripts/gate.sh`、`scripts/gate-ci-map.txt`、`.github/workflows/ci-core.yml`、`.github/workflows/ci-plugins.yml`；在现有受控 workspace 构建/验收命令中接入 `--locked`，并将 patch parity 接入适用 gate/CI 入口。未修改 `deny.toml`、advisory ignore 或平台构建要求。
5. **ADR-02 与 BLD-01 记录**：ADR-02 状态为 **APPROVED / OWNER REVIEW APPROVED**；BLD-01 Stage 3 记录为 **PARTIALLY COMPLETED**，BLD-01 Overall 保持 **OPEN**。

### 2.2 历史阶段保留的限制

后续记录不得抹去阶段当时的未验证状态。仓库现有记录中：

- Stage 2A / Stage 3 记录保留 **UI V1 离线验证 NOT VERIFIED**（缺少 `yeslogic-fontconfig-sys v6.0.1` 缓存，未修改 UI lock）；
- Stage 2A / Stage 3 记录保留 **V2 真实 TSX 生成流程 NOT VERIFIED**（Stage 3 已完成代码接入但未执行真实生成链）；
- V3 的依赖/供应链覆盖缺口留在 GAP-21 / ADR-08，没有因 BLD-01 自动修复。

## 3. Residual Verification 结论

### 3.1 记录落档状态

Stage 4 执行报告与 Owner Evidence Acceptance 已落档于 [Stage 4 Evidence Record](bld-01-stage-4-residual-verification-and-owner-acceptance.md)。该记录明确区分本次会话执行报告、Owner 验收决定与新建立的仓库记录，不将对话内容伪装为既有历史文件或提交。ADR-02 §15 与 BLD-01 §11 仍保留 Stage 3 的未验证历史记录，本文件不修改这些历史文档。

### 3.2 Stage 4 验收状态

| 验证项 | 状态 | 范围 |
|---|---|---|
| V1 UI Offline Resolution | **VERIFIED / ACCEPTED / CLOSED** | 仅限 UI workspace 的离线依赖解析与 `--locked` 一致性。 |
| V2 Real TSX Manifest Generation and Patch Parity | **VERIFIED / ACCEPTED / CLOSED** | 仅限实际 manifest 生成、checker 调用、成功路径和失败阻断路径。 |
| Generated App Full Build | **NOT VERIFIED** | 未执行生成应用的完整编译，不得推断为通过。 |
| Generated App Runtime | **NOT VERIFIED** | 未执行生成应用运行，不得推断为通过。 |
| Full CI | **NOT VERIFIED** | 未执行 Full CI，不得推断为通过。 |

**边界声明**：V2 的 `VERIFIED / ACCEPTED / CLOSED` 仅覆盖受限的 manifest 生成与 parity 检查路径，不覆盖生成应用的完整编译、运行、打包或 UI 行为，也不覆盖 Full CI。

## 4. 责任边界

| 治理对象 | 当前记录状态 | 与 BLD-01 的分界 |
|---|---|---|
| ADR-02 | **APPROVED / OWNER REVIEW APPROVED** | 只批准 BLD-01 的构建/workspace/lock/patch-parity 政策；批准不等于所有技术实现或全量验证完成。 |
| VND-01 | Phase 1 disposition **Keep**；当前仍暂缓 | 负责 vendor fork 保留、上游同步、fork 更新与兼容/失败记录策略；BLD-01 只处理 patch 声明 parity，不更新 vendor。见 [Phase 1 ledger](phase-1-audit/keep-refactor-replace-remove-ledger.md)。 |
| GAP-21 / ADR-08 | GAP-21 **OPEN**；ADR-08 仍为提案，尚未创建 | 负责供应链可见性、deny/advisory/license 覆盖、风险接受与供应链总体治理。见 [GAP Register](phase-2-reconciliation/gap-register.md)、[ADR/PoC and Owner Decisions](phase-2-reconciliation/adr-poc-and-owner-decisions.md)、[Owner Closure](phase-2-reconciliation/owner-closure.md)。 |
| DEP-01 | **PARTIALLY COMPLETED / OPEN** | 不因 BLD-01 验收而关闭或改变状态；`DEP-01B3` 保持 `DEFERRED`，C3 Evidence Handoff 保持 `COMPLETED`。见 [DEP-01 Final Disposition Review](dep-01-final-disposition-review.md)。 |
| DEP-03 | Phase 1：**Needs ADR/PoC** | 负责重复依赖、版本差异、advisory 与许可证治理；不因 BLD-01 验收而自动进入实施或关闭。 |
| BLD-01 | **CLOSED**（2026-12-31 Owner Final Closeout Approval） | 仅关闭已批准的 BLD-01 治理范围；不改变其他轨道状态，不授权产品实现、PoC 或额外技术工作。 |

## 5. Owner Final Closeout Approval

### 5.1 Owner Decision

- **Owner Final Closeout Decision: APPROVED — BLD-01 FINAL CLOSEOUT**
- **Decision Date: 2026-12-31**
- **BLD-01 Final Status: CLOSED**（仅限已批准的 BLD-01 治理范围）

Owner 已确认 [Stage 4 Evidence Record](bld-01-stage-4-residual-verification-and-owner-acceptance.md) 及其验收范围，并确认 C-01 已通过该记录解决。

### 5.2 Stage 1–4 最终状态

| 阶段 | Final Status（2026-12-31） | 范围说明 |
|---|---|---|
| Stage 1 | **COMPLETED / ACCEPTED** | 范围冻结与证据输入已验收。 |
| Stage 2A | **COMPLETED / ACCEPTED** | 历史 `PARTIALLY VERIFIED` 记录保留；V1/V2 限制后续由 Stage 4 限定验收补足。 |
| Stage 3 | **COMPLETED / ACCEPTED FOR CLOSEOUT** | 经 Stage 4 Residual Verification 限定范围验收；历史 `PARTIALLY COMPLETED` 记录保留。 |
| Stage 4 | **VERIFIED / ACCEPTED / CLOSED** | 仅限 V1 UI Offline Resolution 与 V2 manifest 生成/parity 检查的授权范围。 |

### 5.3 批准边界与不授权事项

- 本批准确认 V1 与 V2 的限定验收范围，同时保留所有 **NOT VERIFIED** 项；
- Generated App Full Build、Generated App Runtime、Full CI 仍为 **NOT VERIFIED**，不因最终关闭转为通过；
- 本批准不授权产品实现、PoC 或额外技术工作；
- 本批准不改变 VND-01、GAP-21 / ADR-08、DEP-01、DEP-03 的状态或责任边界；
- 本批准不修改 ADR-02 原始批准记录或 Stage 1–3 的历史验收状态。

## 6. 未完成事项与禁止推断

### 6.1 未完成 / 未验证事项

BLD-01 已由 Owner 于 2026-12-31 最终关闭，但以下未验证与非授权事项保持不变：

- V2 生成应用的完整编译和运行：**NOT VERIFIED**；
- Full CI：**NOT VERIFIED**；
- VND-01、GAP-21 / ADR-08、DEP-03 的未完成事项仍由各自轨道负责；
- 本文件不声明全量 build、test、benchmark 或 CI 已执行。

### 6.2 记录冲突

**C-01（已解决）：Stage 4 验收原本仅在 Owner 指示中确认，仓库无历史记录。**

- 原冲突来源：
  - 本次 Owner 指示称 Stage 1–4 证据已接受；
  - [ADR-02](adr/ADR-02-build-workspace-and-lock-governance.md) §15 与 [BLD-01 Scope & Owner Decision](bld-01-scope-and-owner-decision.md) §11 仍记录 Stage 3 **PARTIALLY COMPLETED**、BLD-01 **OPEN**、等待 Stage 4 Owner 验收；
  - 审查基线 `main`（`6d8e736f5690676fe8f35d00fcf933bba10eb815`）不包含 Stage 4 历史报告或验收提交。
- 处理方式：新增 [Stage 4 Evidence Record](bld-01-stage-4-residual-verification-and-owner-acceptance.md) 作为正式仓库记录，明确标注其来源为本次会话执行报告与 Owner 验收决定，不伪造历史提交；§3 已引用该记录。ADR-02 与 BLD-01 历史记录保持不变，所有 NOT VERIFIED 项保留。因此 C-01 在记录层面已解决；Owner 已于 2026-12-31 作出 Final Closeout Approval（见 §5）。

### 6.3 明确禁止的推断

- 不得将 BLD-01 Final Closeout Approval（`CLOSED`）扩大为已批准治理范围之外的产品实现、PoC、额外技术工作或其他治理轨道状态变化；
- 不得将 V2 的受限验证扩大为生成应用完整编译、运行、打包或 Full CI 通过；
- 不得将 ADR-02 批准等同于所有技术实现或全量验证完成；
- 不得根据本文件修改任何产品代码、Cargo 配置、锁文件、脚本或 CI。
