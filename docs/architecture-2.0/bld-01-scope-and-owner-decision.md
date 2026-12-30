# BLD-01 Scope and Owner Decision Record

| 项 | 值 |
|---|---|
| 记录 | BLD-01 Scope & Owner Decision |
| 日期 | 2026-12-31 |
| 基线 HEAD | `28884e1fb42cf5fc8270306d886b4302f36a4dc1` |
| 分支 | `main` |
| 轨道状态 | **ACTIVE — STAGE 3 PARTIALLY COMPLETED; BLD-01 OPEN** |
| 当前授权 | Stage 3 最小整改（ADR-02 已批准）；等待 Stage 4 Owner 验收 |
| 未授权 | 完整 build/test、workspace 重构、依赖升级、vendor fork 更新、供应链政策变更、远端推送 |
| 关联记录 | [ADR-02 — APPROVED](adr/ADR-02-build-workspace-and-lock-governance.md)、[DEP-01 Final Disposition Review](dep-01-final-disposition-review.md)、[C3 Cross-track Evidence Intake](c3-cross-track-evidence-intake.md) |

> 本记录是 Owner 对 BLD-01 Stage 1 的范围冻结记录。它确认了治理范围和证据输入，不代表技术整改已经开始或完成，也不代表 ADR-02 的任何选项已经批准或实施。上述为 Stage 1 历史状态；后续 Owner 已批准 ADR-02 并授权 Stage 3 最小整改，当前状态与实施结果见 §11。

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

## 10. Stage 2A — Owner 政策方向冻结与隔离验证结果

> 本节为 Stage 1 之后的追加记录。§8 的“Stage 2 尚未授权”是当时的真实历史状态；Owner 随后在 `fad44adb508af8fe86a1f66d30845ee23f5e1ae7` 基线上批准 ADR-02 主要政策方向并授权 Stage 2A V1–V3 隔离技术验证。本节记录该次授权及结果，不删除或改写 §8 的历史状态。

### 10.1 授权与验证基线

- 基线：`fad44adb508af8fe86a1f66d30845ee23f5e1ae7`（`main`，工作区干净）。
- 授权范围：更新本记录与 ADR-02 Draft；在临时 detached worktree 中执行 V1–V3；使用临时文件、临时 lock 与临时检查脚本；一次本地文档提交。
- 未授权：Stage 3 产品或配置整改、修改 `.gitignore`/受控 lock/manifest/patch/CI/gate/deny/源码、PoC、build、test、benchmark、远端推送。
- 环境：Cargo 1.99.1，Python 3.14.10；未使用网络或在线 registry fallback。

### 10.2 Owner 已冻结的政策方向

| 议题 | Owner 已批准方向 |
|---|---|
| Cargo.lock | Root / UI / Plugins 保持 Git 跟踪；Editor 目标为 Git 跟踪但实施前须通过 V1，实际修改 `.gitignore` 与 lock 需另获 Stage 3 授权；Vendor 交 VND-01，不纳入统一 lock 生命周期；Generated / Examples 建立独立 manifest 清单，按生成与消费者角色定义，不自动套用主要 workspace 策略 |
| 锁定解析 | Root / UI / Plugins / Editor 的正式 CI 与验收使用 `--locked`；专门离线可复现性验证使用 `--locked --offline`；不要求所有日常开发与普通 CI 作业离线；缺失或过期受控 lock 不得由正式验证任务静默更新 |
| Patch parity | 批准“多处声明 + 自动 parity 检查”，范围包括 Root、Editor、UI 及生成型 TSX 的生成后检查；必须区分声明缺失、目标路径漂移、package identity 不一致、重复/多余声明和 Owner 单独记录的例外；不得静默排除生成型 manifest |
| 构建及 CI | 保留各 workspace 独立入口，建立统一覆盖矩阵；不引入统一 wrapper 或路径触发机制 |
| Resolver / feature boundary | DEP-01C2 保持 `RESOLVED / VERIFIED`，不重做验证；ADR-09 持有 Runtime 默认依赖闭包与 TSX/Editor feature 边界；ADR-02 只记录 workspace、lock、patch 变更的影响评估，未来可能改变共享 feature 集合的变更先做影响评估，实际重新验证另行授权 |
| Vendor 与供应链 | Vendor fork、上游同步、补丁更新和替换属于 VND-01；ADR-02 只管调用方 patch 引用与 parity；ADR-08/GAP-21 负责 deny、advisory、许可证与风险接受；VND-01 上游同步与 fork 更新继续暂缓 |

以上为政策方向，不代表配置已经修改。ADR-02 仍为 Draft，最终批准待 Stage 2A 结果审阅。

### 10.3 V1 — Lock 生命周期与锁定解析

V1 在临时 detached worktree 中执行，仅生成临时 lock 与做 metadata 解析，未复制 lock 回主工作区，未刷新任何受控 lock，未运行 build/test。

| 对象 | 验证操作 | 结果 | 限制 |
|---|---|---|---|
| Root | `cargo metadata --offline --locked --manifest-path Cargo.toml` | **通过**（exit 0）；497 packages / 51 workspace members | 仅依赖解析；不证明 build/test |
| UI | `cargo metadata --offline --locked --manifest-path crates/ecosystem/floom-ui/Cargo.toml` | **阻塞**（exit 101）：`failed to download 'yeslogic-fontconfig-sys v6.0.1'`；`attempting to make an HTTP request, but --offline was specified` | 缓存缺失，未转在线模式；既不能判定通过，也不能判定受控 lock 本身失败 |
| Plugins | `cargo metadata --offline --locked --manifest-path crates/ecosystem/plugins/Cargo.toml` | **通过**（exit 0）；271 packages / 22 workspace members | 仅依赖解析；不证明 build/test |
| Editor | 干净 worktree 初始无 lock；`cargo generate-lockfile --offline --manifest-path crates/ecosystem/floom-editor/Cargo.toml`，随后 `cargo metadata --offline --locked --manifest-path crates/ecosystem/floom-editor/Cargo.toml` | 离线生成 374 packages（临时 lock 3787 行）；随后 metadata **通过**（exit 0）；378 packages / 4 workspace members | 证明在干净临时 worktree 中可生成并锁定解析；不证明跟踪修改已授权，也不证明 build/test |
| Vendor | 干净 worktree 中检查 vendor 目录 | `crates/vendor/floem-winit/Cargo.lock` 与 `crates/vendor/floom-winit-ohos/Cargo.lock` 均不存在；未执行 Floom 统一 lock 生命周期测试 | 保持 VND-01 独立边界 |

**V1 结论：PARTIALLY VERIFIED。** Root / Plugins 的受控 lock 与 Editor 的临时生成 lock 均通过离线锁定 metadata 解析；UI 因离线缓存缺失未验证；Vendor 不做统一 lock 验证。Editor `.gitignore:2` 仍忽略 `/Cargo.lock`，未提交 Editor lock。

### 10.4 V2 — Patch parity 正例 / 负例

V2 使用 `/tmp` 中的一次性 Python 检查和临时 fixture，未保存到仓库、未接线 CI/gate。正例采用当前 Root / Editor / UI manifest 与现有生成型 TSX manifest 的副本；负例在临时副本中构造。未运行真实 TSX 生成器或 build。

| 用例 | 结果 |
|---|---|
| 正例：Root / Editor / UI | **通过**；三处 `patch."https://github.com/lapce/winit"` 规范化后指向相同 vendor 目标，package identity 一致（`floem-winit`、`floem-winit-core`、`dpi`） |
| 正例：生成型 TSX manifest 副本 | **通过**；绝对路径规范化后与受控 vendor 目标一致 |
| 负例：删除 Editor 声明 | **检测到** 3 个缺失声明 |
| 负例：UI 路径改为其他 vendor 目录 | **检测到** 目标路径漂移与 package identity 不一致 |
| 负例：合成错误 package identity 的 dpi 目标 | **检测到** 路径漂移与 package identity 不一致 |
| 负例：增加多余声明 | **检测到** 多余声明 |
| 负例：重复声明 key | **检测到** TOML 解析失败并报告为重复/无效声明 |
| 负例：生成型 manifest 绝对路径漂移 | **检测到** 目标路径差异与 package identity 不一致 |
| 例外机制测试 | **通过**；显式 Owner 例外被单独报告，不混同为静默通过 |

**V2 结论：检查逻辑已验证，正式接线未验证。** 检查逻辑能区分五类问题及显式例外；但真实 TSX 生成流程未执行，生成后检查未接入正式仓库或 CI/gate。当前仅能静态确认生成来源 `crates/app/floom-cli/src/run_app.rs:535-580` 的 `forwarded_patches` 会写入绝对路径；不得宣称真实生成流程已通过。

### 10.5 V3 — Workspace / CI / Gate / Deny 静态覆盖矩阵

V3 仅做静态读取，未运行 CI、build、test 或平台构建，也不声称平台构建成功。仓库中静态发现 62 个 workspace manifests（含主 workspace、示例、fixture 与 vendor）。

| 范围 | Manifest / 角色 | Resolver | Cargo.lock 状态 | 现有 build/check/test/lint 入口 | CI / gate / 平台覆盖 | `--locked` / offline | deny / advisory | 未覆盖事项 |
|---|---|---|---|---|---|---|---|---|
| Root | `Cargo.toml`；51 members | `3` | tracked | 根 workspace 的 fmt/clippy/test/build/doc；`ci-core.yml`、`ci-platform.yml`、`scripts/gate.sh` | CI：`ci-core.yml` 3-OS fmt/clippy/nextest/doc/bundles/wasm/MSRV/GPU/architecture/size；`ci-platform.yml` Android/iOS/OHOS checks、桌面 smoke、ios simulator smoke；gate：fmt/clippy/test/doc/platform/gpu/架构等 | 仅 `ci-platform.yml:250` ios simulator smoke 使用 `--locked`；其余无 `--locked`；无 `--offline` | `ci-core.yml` cargo-deny 根图；gate dependencies 检查；不覆盖 satellite/vendor | 主要 Root CI 未 `--locked`/`--offline`；供应链范围缺口归 GAP-21/ADR-08 |
| Editor | `crates/ecosystem/floom-editor/Cargo.toml`；4 members（3 examples） | `3` | 被 `.gitignore:2` 忽略；本地存在但非 tracked | `ci-plugins.yml` ecosystem-check 测试/clippy；`ci-core.yml` fmt；gate fmt/ecosystem test/clippy | CI 功能测试与 clippy 仅 macOS；fmt 覆盖 3 OS；gate 覆盖 ecosystem 与 fmt | 无 `--locked`；无 `--offline` | 不在 cargo-deny 根图范围 | lock 未跟踪；无 locked/offline 验证；非 macOS CI 功能测试缺口；未纳入 deny |
| UI | `crates/ecosystem/floom-ui/Cargo.toml`；9 members | `2` | tracked | 同 Editor 的 ecosystem-check 测试（all-features）/clippy；fmt；gate ecosystem test/clippy | CI 功能测试与 clippy 仅 macOS；fmt 覆盖 3 OS；gate 覆盖 ecosystem 与 fmt | 无 `--locked`；无 `--offline` | 不在 cargo-deny 根图范围 | V1 离线解析被缓存阻塞；无 locked/offline；非 macOS 功能 CI 缺口；未纳入 deny |
| Plugins | `crates/ecosystem/plugins/Cargo.toml`；22 members | `3` | tracked；部分示例 lock 被忽略 | `ci-plugins.yml` plugins 测试/clippy/fmt；platform 交叉 check；gate plugins/template/facades 及交叉检查 | CI：macOS/Linux 原生 fmt/test/clippy；Android/iOS/OHOS cross check；gate：plugins、Android/iOS/Windows/OHOS cross；Windows 插件臂仅本地 gate 有交叉检查 | 无 `--locked`；无 `--offline` | 不在 cargo-deny 根图范围 | 无 Windows CI 插件臂；无 locked/offline；示例未构建/测试；未纳入 deny |
| Vendor `floem-winit` | `crates/vendor/floem-winit/Cargo.toml`；独立 workspace | `2` | 未发现受控 lock；clean worktree 无 lock | 无独立命令；作为 Root `[patch]` 目标被间接编译 | 无独立 CI/gate 作业；经 Root 目标间接覆盖 | 无 `--locked`；无 `--offline` | 独立 vendor workspace 不在 deny 范围 | 无独立 fmt/clippy/test/check；无 lock；归 VND-01 边界 |
| Vendor `floom-winit-ohos` | `crates/vendor/floom-winit-ohos/Cargo.toml`；独立 package manifest（非 workspace） | N/A | 本地 `Cargo.lock` 存在但被忽略；clean worktree 无 | 无独立测试/lint 入口 | `ci-platform.yml` OHOS 对 manifest 执行 `cargo check --target aarch64-unknown-linux-ohos`；gate 未调用该 manifest | 无 `--locked`；无 `--offline` | 不在 deny 范围 | 无 gate 对应独立检查；lock 未跟踪；无 deny；归 VND-01 |
| Plugin examples（22 个） | `crates/ecosystem/plugins/floom-plugin-*/example/Cargo.toml`；empty workspace，22 manifests | N/A | 多数无 lock；其中一个本地 ignored lock | `scripts/check-plugin-templates.sh` 仅检查存在性与 manifest/path | 无 CI/gate 构建、测试或 lint | 无 `--locked`；无 `--offline` | 不在 deny 范围 | 未构建/测试/lint；需独立 manifest 清单与角色定义 |
| Plugin demo | `examples/floom-plugin-demo/Cargo.toml` 及 `demo`；empty workspace | N/A | 无 lock | 根 workspace exclude；未发现 CI/gate 构建或测试调用 | 无 CI/gate | 无 `--locked`；无 `--offline` | 不在 deny 范围 | 未构建/测试；无 lock 政策；需独立清单 |
| Generated TSX app | `examples/floom-tsx-app/.floom/run/Cargo.toml`；生成型 empty workspace | N/A | 生成 lock 位于 ignored `.floom/run` | 根 exclude；未作为正式 workspace 构建/测试 | 无 CI/gate 构建/测试；V2 仅临时 fixture 验证 | 无 `--locked`；无 `--offline` | 不在 deny 范围 | 无真实生成后 parity 接线；无构建/测试；需独立生成/消费者清单 |
| Test fixtures（CLI 14 cases、DSL 4） | 被忽略的测试支持 workspace，非产品 workspace | N/A | 部分本地 ignored lock | 由对应测试运行时使用 | 不进入统一构建/CI/gate 矩阵 | 无 `--locked`；无 `--offline` | 不在 deny 范围 | 测试支持目录，不纳入产品 workspace 治理 |

补充事实：

- `deny.toml` 明确其 scope 为根 `Cargo.toml` graph，不覆盖 `crates/vendor/*` 与 `crates/ecosystem/*`；当前 advisory ignore 与许可证/bans 设置未修改。
- 当前 CI/gate 已有多 workspace 的部分覆盖，因此不能宣称“没有任何多 workspace CI”；但不存在单一命令或记录证明所有 workspace、平台、lock 与供应链检查均已覆盖。
- `ci-platform.yml` 对插件子集（19 packages）的 cross check 不等同于全 plugins workspace 构建或运行时验证。
- V3 中的覆盖缺口是 Stage 3 或 ADR-08/GAP-21 的输入，未在 Stage 2A 修复。

### 10.6 未完成项与验证限制

- **UI 离线解析未验证**：离线缓存缺少 `yeslogic-fontconfig-sys v6.0.1`；未改为在线模式，因此不能声称 UI 受控 lock 已通过或失败。
- **Editor lock 跟踪未实施**：仅在临时 worktree 生成并验证；`.gitignore` 与实际 lock 跟踪变更需 Stage 3 授权。
- **V2 正式 parity 检查未实施**：一次性脚本未保存到仓库；真实生成型 TSX 的生成后检查与 CI/gate 接线未验证。
- **V3 仅静态覆盖**：未运行 CI、build、test、平台构建或运行时验证；不能据此声称任何平台构建成功。
- **未执行 Stage 3**：未修改任何技术配置、源码、lock、patch、CI、gate 或 deny。
- **未启动 VND-01、GAP-21、DEP-03 整改**：相关状态保持原有记录。
- **未执行 Stage 2 之外的新验证授权**：未做 build/test/benchmark/PoC。
- 临时 worktree、临时 lock 与临时检查脚本在验证完成后删除；V2 曾临时创建后删除的 `crates/vendor/fake-dpi` 未进入仓库。

### 10.7 状态更新（记录时点）

- BLD-01 Stage 1：`COMPLETED / ACCEPTED`。
- BLD-01 Stage 2A：`COMPLETED / PARTIALLY VERIFIED`（V1 部分通过并受阻、V2 逻辑验证完成、V3 静态矩阵完成）。
- ADR-02：`DRAFT / OWNER DIRECTIONS ACCEPTED / PENDING STAGE 2A EVIDENCE AND FINAL OWNER APPROVAL`。
- Stage 3：`NOT AUTHORIZED`。
- VND-01：继续暂缓。
- GAP-21 / DEP-03：保持原有状态。
- DEP-01：`PARTIALLY COMPLETED / OPEN`。


## 11. Stage 3 Owner Authorization and Implementation Record (2026-12-31)

### 11.1 Owner 授权与 ADR-02 批准

- Owner 已批准 ADR-02 为 **APPROVED / OWNER REVIEW APPROVED**，并接受 Stage 2A 证据。
- Owner 保留以下限制：V1 UI 离线验证因缓存缺失为 **NOT VERIFIED**；V2 真实 TSX 生成流程未验证；不得把 Stage 2A feature resolution 或静态覆盖矩阵扩大为 build/test 结论。
- Owner 授权 Stage 3 最小整改，范围仅包括：Editor `Cargo.lock` 纳入 Git；多处 patch 声明自动 parity 检查；受控 workspace 正式 CI/gate 使用 `--locked`；Generated TSX manifest 生成后 parity 检查接入。
- 本次授权不包含 workspace 重构、依赖升级、vendor fork 更新、供应链政策变更、完整 build/test 或远端推送；Phase 1 / Phase 2 原始记录未修改。

### 11.2 实施结果

| 子项 | 结果 | 验证 |
|---|---|---|
| ADR-02 状态 | APPROVED / OWNER REVIEW APPROVED | 文档记录 |
| Editor `Cargo.lock` | 移除 `.gitignore` 中 `/Cargo.lock`；离线生成并纳入 Git | Cargo 1.99.1；`cargo generate-lockfile --offline`；`cargo metadata --offline --locked` 通过（374 locked packages；metadata 378 packages / 4 members；3787 行） |
| Patch parity 检查器 | 新增 `scripts/check-patch-parity.py` 及 `scripts/tests/test_check_patch_parity.py` + fixtures | 9 项正负例通过；当前仓库 `ok: patch parity matches root across root, editor, ui` |
| Generated TSX 生成后检查 | `crates/app/floom-cli/src/run_app.rs` 在生成 manifest 后调用正式检查器 | **NOT VERIFIED / OPEN**：本次未授权完整 build，无现成 CLI 可执行文件，未执行真实生成链 |
| CI / gate | `scripts/gate.sh` 增加 `patch-parity` 并增加 `--locked`；`scripts/gate-ci-map.txt` 映射；`ci-core.yml` 增加 parity step 与 `--locked`；`ci-plugins.yml` 增加 `--locked` | `gate --list` / `gate patch-parity` / `check-gate-parity.sh` 通过；workflow 静态解析通过；未运行完整 CI |
| UI V1 离线验证 | 仍为 NOT VERIFIED（缺少 `yeslogic-fontconfig-sys v6.0.1` 缓存） | 未修改 UI `Cargo.lock` |
| 未修改边界 | 未修改 Root/UI/Plugins `Cargo.lock`、manifest、vendor、plugin build.rs、deny.toml、advisory/许可证配置；未修改 ADR-08、GAP-21、VND-01、DEP-03 | `git diff --name-only` 检查 |

### 11.3 状态

- **ADR-02：APPROVED / OWNER REVIEW APPROVED。**
- **BLD-01 Stage 3：PARTIALLY COMPLETED**（真实 TSX 生成后检查未执行验证；其余授权子项已完成并通过允许的检查）。
- **BLD-01 Overall：OPEN**，等待 Stage 4 Owner 验收。
- **VND-01：暂缓。**
- **GAP-21 / DEP-03：保持原有状态。**
- **DEP-01：PARTIALLY COMPLETED / OPEN。**
