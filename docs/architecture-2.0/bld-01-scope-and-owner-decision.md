# BLD-01 Scope and Owner Decision Record

| 项 | 值 |
|---|---|
| 记录 | BLD-01 Scope & Owner Decision |
| 日期 | 2026-12-31 |
| 基线 HEAD | `28884e1fb42cf5fc8270306d886b4302f36a4dc1` |
| 分支 | `main` |
| 轨道状态 | **ACTIVE — STAGE 1 AUTHORIZED** |
| 当前授权 | Stage 1：范围与 Owner 决策冻结；创建 ADR-02 Draft |
| 未授权 | Stage 2、Stage 3、PoC、产品实现、技术验证、配置修改 |
| 关联记录 | [ADR-02 Draft](adr/ADR-02-build-workspace-and-lock-governance.md)、[DEP-01 Final Disposition Review](dep-01-final-disposition-review.md)、[C3 Cross-track Evidence Intake](c3-cross-track-evidence-intake.md) |

> 本记录是 Owner 对 BLD-01 Stage 1 的范围冻结记录。它确认了治理范围和证据输入，不代表技术整改已经开始或完成，也不代表 ADR-02 的任何选项已经批准或实施。

## 1. 正式启动状态

- **BLD-01：ACTIVE — STAGE 1 AUTHORIZED。**
- 原 Phase 1 disposition：**Refactor**；该历史 disposition 保持不变。
- **X-01**：Editor Cargo.lock freshness 证据已正式进入 BLD-01 证据范围。
- **X-02**：Vendor patch parity 证据已正式进入 BLD-01 证据范围，并与 VND-01 共享关联。
- 本状态仅表示 BLD-01 已获准进入 Stage 1 范围与决策冻结；**不代表 BLD-01 技术整改已开始或完成**。
- Stage 2、Stage 3、PoC 或产品实现均未获授权。

## 2. 冻结的治理范围

BLD-01 的 Stage 1 范围冻结为以下七项：

1. 多 workspace 边界、成员和构建拓扑。
2. 各 workspace 的 `Cargo.lock` 生命周期和跟踪政策。
3. lock 新鲜度与 `--locked` 可复现性。
4. 根 workspace、Editor、UI 的重复 `[patch]` 声明和 parity 治理。
5. 多 workspace 构建入口与 CI 覆盖矩阵。
6. Workspace resolver / feature resolution 约束的记录与变更保护。
7. 与 VND-01、GAP-21、DEP-03、ADR-02、ADR-08 的职责分界。

上述范围是治理范围，不自动构成实施授权。所有具体选项保留在 ADR-02 Draft 中，等待 Owner Review。

## 3. 特别记录：Editor Cargo.lock 事实

必须明确以下事实与限制：

- Editor `Cargo.lock` 当前被 `crates/ecosystem/floom-editor/.gitignore:2` 的 `/Cargo.lock` 规则忽略，**不是 Git 跟踪文件**。
- 以前发现的本地 lock 过期，不能直接解释为仓库中受控 lock 过期。
- 干净 checkout 与已有本地 ignored lock 的行为可能不同：干净检出可能没有该 lock，而本地存在旧 lock 时可能表现为 lock 过期或 `--locked` 失败。
- 因此，BLD-01 必须**首先决策 Editor lock 的生命周期**，再决定是否需要生成或跟踪 lock。
- 本次不刷新 lock，不生成 lock，不改变 `.gitignore`，也不改变 Editor workspace 的任何配置。

当前仓库中受 Git 跟踪的 lock 为根 `Cargo.lock`、`crates/ecosystem/floom-ui/Cargo.lock`、`crates/ecosystem/plugins/Cargo.lock`。Editor lock、vendor `floom-winit-ohos` lock、插件示例 lock 与生成型 TSX 应用 `.floom/run/Cargo.lock` 均未受 Git 跟踪。

## 4. Lock 生命周期决策维度

以下逐一记录当前状态与待决问题。**不假设所有 workspace 必须采用同一种策略**；具体选项仍在 ADR-02 Draft 中开放，未获批准。

| Workspace | 当前状态 | 待决问题 |
|---|---|---|
| 根 workspace | 独立 workspace；`Cargo.lock` 受 Git 跟踪 | 是否继续保持受控；CI 是否必须 `--locked`；离线解析是否为正式验收要求；如何保证根与 examples 的解析可复现 |
| Editor workspace | 独立 workspace，resolver `"3"`；`Cargo.lock` 被 `.gitignore` 忽略，本地可能存在旧文件 | lock 应跟踪、由消费者/构建入口生成，还是继续忽略；若忽略如何保证生成可复现；CI 是否使用 `--locked`；干净 checkout 的验收方式 |
| UI workspace | 独立 workspace；`Cargo.lock` 受 Git 跟踪 | 是否保持受控；CI 是否必须 `--locked`；与根/Editor 的 lock 政策是否相同或允许不同；离线解析验收要求 |
| Plugins workspace | 独立 workspace；`Cargo.lock` 受 Git 跟踪；插件示例 lock 被忽略 | 插件 workspace 与示例的 lock 生命周期是否分别管理；CI 是否必须 `--locked`；生成型示例如何保证可复现 |
| Vendor workspace | `crates/vendor/floem-winit` 为独立 workspace，resolver `"2"`；当前未发现受控 `Cargo.lock`；`floom-winit-ohos` lock 被忽略 | 是否纳入 Floom 的 lock 生命周期和构建验收；还是仅作为 VND-01 管理的 vendor 资产，由调用方 workspace 锁定；如何记录边界 |

对每个 workspace 均需评估：

- 是否应该跟踪 `Cargo.lock`；
- 是否由消费者或构建入口生成；
- CI 是否必须使用 `--locked`；
- 离线解析是否为正式验收要求；
- 是否允许有意忽略 lock，并如何保证生成可复现性。

以上均为待决问题，本记录不宣布任何 lock 政策已经批准。

## 5. Patch parity 决策范围

- 当前根 `Cargo.toml:213-216`、Editor `crates/ecosystem/floom-editor/Cargo.toml:41-44`、UI `crates/ecosystem/floom-ui/Cargo.toml:78-81` 三处均声明 `[patch."https://github.com/lapce/winit"]`。
- 三处当前物理路径一致，均指向同一组 `crates/vendor/floem-winit` 路径。
- 当前仓库未发现自动 patch parity 检查脚本或测试。
- 生成型 TSX 应用 manifest 中也会生成绝对路径形式的同类 patch，但它属于运行时生成文件且未受 Git 跟踪；其与受控 manifest 的关系属于 ADR-02 的待决边界，不在本阶段修改。

ADR-02 应比较以下候选方案：

1. **单一事实来源**：由一个受控源生成或统一 patch 声明。
2. **多处声明 + 自动 parity 检查**：保留多处声明，但用自动检查确保一致。
3. **其他具有明确适用边界的方案**：需同时说明适用 workspace、生成/校验方式、失败行为和验收证据。

本次不决定实现方式，不修改 patch 路径，不创建脚本，也不将任何方案标记为已选择。

## 6. 非目标

BLD-01 Stage 1 明确不包含：

- workspace 合并或拆分；
- 删除 22 个 plugin `build.rs` / `cc` 原生构建链；
- 替换 vendor fork；
- 自动升级、删除或统一重复依赖；
- 修改 `deny.toml` 或 advisory 风险接受政策；
- 重做 DEP-01C2 feature graph；
- VND-01 上游同步与 fork 更新；
- PoC、产品实现或任何构建/测试/依赖解析验证；
- 修改 manifest、Cargo.lock、patch、CI、gate、deny 或源码。

## 7. 职责边界

| 轨道 | 职责 |
|---|---|
| BLD-01 | 多 workspace 构建和依赖可复现性的具体治理落实：范围、lock 生命周期、patch parity、构建入口与覆盖记录 |
| ADR-02 | 构建拓扑、workspace 与 lock 生命周期、patch 集成及 CI 入口的架构与治理政策决策 |
| GAP-21 | 总体供应链治理缺口与证据可见性 |
| ADR-08 | 供应链可见性、deny/advisory/许可证与风险接受政策 |
| VND-01 | vendor fork、上游同步、补丁维护与替换政策 |
| DEP-03 | 重复依赖、版本差异与 advisory 治理 |

ADR-02 不得复制或替代 ADR-08、VND-01、DEP-03 或 GAP-21 的治理职责。BLD-01 不自行修改 `deny.toml`、vendor fork、依赖版本或 workspace 成员。

## 8. Stage 2 授权边界

**Stage 2 尚未授权。**

未来建议的验证集合为：

- **V1**：Lock 生命周期与 `--locked --offline` 可复现性；
- **V2**：Patch parity 正例 / 负例；
- **V3**：Workspace / CI / deny 覆盖矩阵。

上述验证必须另行获得 Owner 授权，不能从 BLD-01 Stage 1 或 ADR-02 Draft 授权自动推导。本次未执行任何 V1–V3 验证。

## 9. 状态保持与记录限制

- BLD-01：`ACTIVE — STAGE 1 AUTHORIZED`；等待 Owner Review。
- ADR-02：`DRAFT / PENDING OWNER REVIEW`。
- DEP-01：`PARTIALLY COMPLETED / OPEN`。
- DEP-01B3：`DEFERRED`。
- DEP-01C3 Evidence Handoff：`COMPLETED`。
- DEP-01C3 Findings / Remediation：`OPEN / NOT STARTED`。
- GAP-21、DEP-03、VND-01：本次未改变其状态。
- 本记录不构成 Stage 2、Stage 3、PoC、产品实现、lock 刷新、patch 修改、CI 修改或远端推送的授权。
