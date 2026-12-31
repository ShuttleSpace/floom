# GAP-21 D-01 — Final Controlled Rust Baseline Record

> Owner Decision: **APPROVED — D-01 CONTROLLED RUST BASELINE / OPTION A**
>
> Approval Date: 2026-12-31
>
> Evidence Status: **VISIBILITY INVENTORY ACCEPTED**
>
> Technical Coverage: **TECHNICAL COVERAGE NOT VERIFIED**
>
> GAP-21: `OPEN` · Remediation: `NOT STARTED` · Technical Validation: `NOT PERFORMED` · PoC-SUP-01: `NOT AUTHORIZED`

## 1. Owner Decision

Owner 正式批准：

**`APPROVED — D-01 CONTROLLED RUST BASELINE / OPTION A`**

批准日期：**2026-12-31**。

依据：

- [ADR-08 — Supply Chain Visibility and Risk Acceptance Governance](adr/ADR-08-supply-chain-governance.md)：`APPROVED`。
- `OD-08` / `OD-09` / `OD-10` 已批准的供应链治理原则与授权边界。
- D-01 Static Reconciliation Report。

本次批准将 Option A 确认为 GAP-21 后续政策决策使用的受控 Rust 覆盖基线。

本次批准**不代表** GAP-21 关闭，也不授权技术验证、供应链修复或 PoC。

## 2. Baseline

本记录基于以下基线完成：

- Branch: `main`
- HEAD: `de00215663f159532108c385157f658c8869d0b0`
- 工作区：干净，无未提交/未跟踪变更。
- `github/main`：`git ls-remote github refs/heads/main` 返回 `de00215663f159532108c385157f658c8869d0b0`，已包含该提交。

## 3. Allowed Changes

本记录仅新增：

- `docs/architecture-2.0/gap-21-d01-supply-chain-coverage-baseline.md`

未修改其他文件。

## 4. Approved Controlled Baseline

以下四个 workspace 构成强制受控基线：

| Workspace | Manifest | Members | Lock |
|---|---|---:|---|
| Root | `Cargo.toml` | 51 | `Cargo.lock` |
| floom-ui | `crates/ecosystem/floom-ui/Cargo.toml` | 9 | `crates/ecosystem/floom-ui/Cargo.lock` |
| floom-editor | `crates/ecosystem/floom-editor/Cargo.toml` | 4 | `crates/ecosystem/floom-editor/Cargo.lock` |
| floom-plugins | `crates/ecosystem/plugins/Cargo.toml` | 22 | `crates/ecosystem/plugins/Cargo.lock` |

静态成员合计：**86**。

四个 `Cargo.lock` 必须分别列账，不得将根 workspace 的检查结果表述为覆盖全部 satellite workspace。

成员数量属于本次**静态解析结果**，不得写成 `cargo metadata` 或运行验证结果。

### 4.1 Workspace Member Declarations

- **Root**：`Cargo.toml` 显式列出 43 个 crate 成员并使用 `examples/floom-*` glob；经根 `exclude = ["crates/vendor", "crates/ecosystem", "examples/floom-tsx-app", "examples/floom-plugin-demo"]` 排除后，静态解析为 51 个成员（43 个 `crates/**` package + 8 个 `examples/floom-*` package）。
- **floom-ui**：`members` 显式列出 9 个成员，`exclude = []`。
- **floom-editor**：`members = ["floom-editor", "examples/editor", "examples/ide", "examples/syntax-editor"]`，共 4 个成员，未声明 exclude。
- **floom-plugins**：`members = ["floom-plugin-*"]`，静态解析为 22 个成员，未声明 exclude。

### 4.2 Controlled Cargo.lock Tracking

四个 `Cargo.lock` 当前均存在且均被 Git 跟踪：

1. `Cargo.lock`
2. `crates/ecosystem/floom-ui/Cargo.lock`
3. `crates/ecosystem/floom-editor/Cargo.lock`
4. `crates/ecosystem/plugins/Cargo.lock`

未发现其他被 Git 跟踪的 `Cargo.lock`。

## 5. Approved Visibility Objects

### 5.1 Vendor

将以下内容作为供应链可见性对象纳入：

- `crates/vendor/floem-winit`;
- `crates/vendor/floom-winit-ohos`;
- Vendor 内部 package manifests；
- 已有 Vendor 本地治理配置，包括 `crates/vendor/floem-winit/deny.toml` 与 `crates/vendor/floom-winit-ohos/.gitignore`。

当前静态 package 清单：

- `crates/vendor/floem-winit` workspace：**12 个 package manifests**（`dpi`、`floem-winit`、`floem-winit-android`、`floem-winit-appkit`、`floem-winit-common`、`floem-winit-core`、`floem-winit-orbital`、`floem-winit-uikit`、`floem-winit-wayland`、`floem-winit-web`、`floem-winit-win32`、`floem-winit-x11`）；
- `crates/vendor/floom-winit-ohos`：**1 个独立 package**；
- 合计：**13 个**。

`crates/vendor/floem-winit/Cargo.toml` 的 workspace 声明为：

```toml
[workspace]
default-members = ["winit"]
members = ["dpi", "winit*"]
resolver = "2"
```

**OD-09 边界**：OD-09 已批准建立上游同步、补丁记录、兼容验证和构建失败策略的方向。但具体实施规则、责任分工、同步频率、兼容证据标准、失败处理和验收方式仍需后续 Owner 决定。本次 D-01 不启动 VND-01，不授权任何 Vendor 更新或修改。

### 5.2 Plugin Native Build Visibility

将 **22 个插件原生构建链**纳入供应链可见性范围。

静态证据记录：

- 22/22 存在 `build.rs`；
- 22/22 声明 `[build-dependencies] cc`；
- 22/22 存在 `native/` 目录。

明确这些仅为文件与声明层面的静态证据，不代表 SDK、工具链、系统库、许可证或实际构建输入已完成审计。

22 个插件的 example workspace 单独归类，不作为额外强制受控 workspace。

## 6. Explicitly Excluded Auxiliary Workspaces and Artifacts

必须明确列出以下对象，不得将其隐藏在笼统的排除声明中。

### A. Plugin Examples — `AUXILIARY / NON-CONTROLLED EXAMPLE WORKSPACES`

22 个插件 example workspace 均为独立 `[workspace]`，不纳入四个强制受控 workspace 和四个受控 lock：

1. `crates/ecosystem/plugins/floom-plugin-background-work/example/Cargo.toml`
2. `crates/ecosystem/plugins/floom-plugin-battery/example/Cargo.toml`
3. `crates/ecosystem/plugins/floom-plugin-camera/example/Cargo.toml`
4. `crates/ecosystem/plugins/floom-plugin-connectivity/example/Cargo.toml`
5. `crates/ecosystem/plugins/floom-plugin-device-info/example/Cargo.toml`
6. `crates/ecosystem/plugins/floom-plugin-file-dialog/example/Cargo.toml`
7. `crates/ecosystem/plugins/floom-plugin-local-auth/example/Cargo.toml`
8. `crates/ecosystem/plugins/floom-plugin-location/example/Cargo.toml`
9. `crates/ecosystem/plugins/floom-plugin-mdns/example/Cargo.toml`
10. `crates/ecosystem/plugins/floom-plugin-network-info/example/Cargo.toml`
11. `crates/ecosystem/plugins/floom-plugin-notifications/example/Cargo.toml`
12. `crates/ecosystem/plugins/floom-plugin-open-url/example/Cargo.toml`
13. `crates/ecosystem/plugins/floom-plugin-package-info/example/Cargo.toml`
14. `crates/ecosystem/plugins/floom-plugin-paths/example/Cargo.toml`
15. `crates/ecosystem/plugins/floom-plugin-prefs/example/Cargo.toml`
16. `crates/ecosystem/plugins/floom-plugin-secure-storage/example/Cargo.toml`
17. `crates/ecosystem/plugins/floom-plugin-sensors/example/Cargo.toml`
18. `crates/ecosystem/plugins/floom-plugin-share/example/Cargo.toml`
19. `crates/ecosystem/plugins/floom-plugin-tray/example/Cargo.toml`
20. `crates/ecosystem/plugins/floom-plugin-vibration/example/Cargo.toml`
21. `crates/ecosystem/plugins/floom-plugin-wakelock/example/Cargo.toml`
22. `crates/ecosystem/plugins/floom-plugin-webview/example/Cargo.toml`

### B. Vendor Internal Workspace — `VENDOR INTERNAL WORKSPACE / VISIBILITY OBJECT`

- `crates/vendor/floem-winit/Cargo.toml`

该 workspace 不作为第五个强制受控 workspace，但其 Vendor 可见性继续保留。

### C. Plugin Demo Scaffold — `EXCLUDED EXAMPLE / SCAFFOLD WORKSPACES`

- `examples/floom-plugin-demo/Cargo.toml`
- `examples/floom-plugin-demo/demo/Cargo.toml`

### D. Generated Fixtures — `GENERATED / UNTRACKED / NON-CONTROLLED`

明确列出已观察到的 CLI 与 DSL fixture 目录：

- `crates/app/floom-cli/fixtures/`
- `crates/frontend/floom-dsl/tests/fixtures/`

不得把本地生成目录作为仓库受控 workspace。

### E. Generated App Artifacts

记录：

- `examples/floom-tsx-app/.floom/`
- `examples/floom-tsx-app/.floom/run/Cargo.lock`

明确其为生成型运行目录，不属于四个受控 Cargo.lock。

### F. Non-Cargo Lock — `EXCLUDED FROM CURRENT RUST CONTROLLED BASELINE`

记录：

- `examples/floom-tsx-app/package-lock.json`

不得推断其安全、许可证或供应链风险已经完成审查。

### G. 额外 Workspace 分类汇总

除四个受控 workspace 外，当前已跟踪的 `[workspace]` 共 25 个：

- 22 个插件 example workspace（见 A）；
- 1 个 Vendor internal workspace（见 B）；
- 2 个 plugin demo scaffold workspace（见 C）。

因此，当前仓库共识别到 29 个 tracked `[workspace]` 声明：4 个受控 workspace + 25 个已明确分类的非受控/辅助对象。该差异不改变 D-01 的四个受控 workspace 和四个受控 lock。

## 7. Ignored Local Cargo.lock Inventory

记录此次发现的代表性对象：

- `crates/ecosystem/plugins/floom-plugin-file-dialog/example/Cargo.lock`
- `crates/vendor/floom-winit-ohos/Cargo.lock`
- `examples/floom-tsx-app/.floom/run/Cargo.lock`
- DSL fixture 中观察到的 `Cargo.lock`（位于 `crates/frontend/floom-dsl/tests/fixtures/` 下）

这些对象不计入四个受控、被 Git 跟踪的 `Cargo.lock`。

**非穷尽声明**：当前发现列表不是对所有本地生成目录的穷尽性清点，不得声称已确认全仓库所有 ignored lock 的总数。

## 8. Historical Evidence Reconciliation

记录 Phase 1 的 Vendor 统计与当前静态清单差异：

- Phase 1（[Workspace Inventory](phase-1-audit/workspace-inventory.md)、[Dependency Audit](phase-1-audit/dependency-audit.md)）：`floem-winit` 记载 11 个 Vendor path packages，并将 `floom-winit-ohos` 另列为独立 path package。
- 当前静态清单：`floem-winit` 为 **12 个 package manifests**，另有 `floom-winit-ohos` **1 个**。
- 当前合计：**13 个**。

保留历史原始证据，不修改 Phase 1 文件。

当前 Git 历史检查（`7b848af1..HEAD -- crates/vendor`）未发现 Phase 1 后新增 Vendor 文件的证据；`crates/vendor/floem-winit/dpi/Cargo.toml` 在 Phase 1 基线已存在。因此本次记录将其处理为**统计口径差异**，不认定为后续新增变更。

## 9. Evidence and Limitations

本次为文件系统、Git 跟踪状态、`Cargo.toml` 和目录静态检查。具体限制：

- 未运行 `cargo metadata`、`cargo tree`、`cargo fetch`。
- 未运行 `cargo deny` 或任何供应链扫描工具。
- 未运行 build / check / test / benchmark / CI。
- 未分析插件 SDK、工具链、系统库和许可证完整清单。
- 未验证四个 lock 的解析状态、新鲜度和风险状态。
- 未全量扫描所有未跟踪生成目录。
- 静态 workspace member 计数不代表 Cargo 实际解析验证。

证据状态必须区分：

- **`VISIBILITY INVENTORY ACCEPTED`**：本记录列明的对象、路径、静态成员数、锁跟踪状态和边界已被接收为 D-01 可见性基线。
- **`TECHNICAL COVERAGE NOT VERIFIED`**：未证明供应链工具覆盖、依赖解析可复现、advisory/license/security 结果或所有构建输入已审计。

## 10. Governance Boundaries

继续保持：

- **ADR-08**: `APPROVED`。
- **D-01**: `APPROVED — OPTION A`。
- **GAP-21**: `OPEN`。
- **Remediation**: `NOT STARTED`。
- **Technical Validation**: `NOT PERFORMED`。
- **PoC-SUP-01**: `NOT AUTHORIZED`。
- **VND-01**: `Not Started / No Implementation Authorization`。
- **DEP-03**: `Not Started / No Implementation Authorization`。
- **BLD-01**: `CLOSED`。

D-01 不授权 D-02–D-08，不自动启动其他轨道。

## 11. Validation and Deliverables

本记录执行了以下文档级检查：

- Markdown 链接检查；
- 路径存在性检查；
- 受控 workspace 数量和 lock 路径交叉检查；
- 25 个额外 workspace 的明确分类检查；
- Vendor 历史数字差异检查；
- `NOT VERIFIED` 和 `NOT AUTHORIZED` 状态检查；
- `git diff --check`；
- `git diff --name-only`。

未执行：

- 修改 ADR-08 或 Phase 1 历史证据；
- 修改 Cargo、Cargo.lock、`deny.toml`、CI 或脚本；
- 运行 Cargo 或供应链工具；
- 启动 PoC-SUP-01、VND-01 或 DEP-03；
- commit 或 push。

### References

- [ADR-08 — Supply Chain Visibility and Risk Acceptance Governance](adr/ADR-08-supply-chain-governance.md)
- [Phase 1 Workspace Inventory](phase-1-audit/workspace-inventory.md)
- [Phase 1 Dependency Audit](phase-1-audit/dependency-audit.md)
- [Phase 2 Gap Register](phase-2-reconciliation/gap-register.md)
- [GAP-21 C3 Evidence Intake](gap-21-c3-evidence-intake.md)
- [C3 Cross-track Evidence Intake](c3-cross-track-evidence-intake.md)
- [BLD-01 Final Closeout Review](bld-01-final-closeout-review.md)
