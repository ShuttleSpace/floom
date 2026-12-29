# Phase 2 Owner Adjudication & Closure Record

> 记录日期：2026-12-30
> 记录依据：Owner 在 2026-12-30 对话中的正式裁定与 Phase 2 关闭授权
> 起始基线：`main` @ `b71197aa`（`docs: clarify phase 2 self-check and AC-12 classification`）
> 性质：Owner 决定记录；不修改 Phase 1 历史审计证据，不修改冻结的 Architecture Contract v1

## 1. 状态

| 项目 | 状态 |
|---|---|
| Owner Review | **ACCEPTED** |
| Phase 2 | **CLOSED** |
| OD-01–OD-10 | **Adjudicated** |
| G2-1–G2-7 | **Owner Reviewed / Accepted as documentation gates** |
| Implementation Evidence | **unchanged** |
| Product Implementation | **Not Authorized** |

> Phase 2 关闭仅代表 Phase 2（Architecture Reconciliation）交付物被 Owner 接受，不代表 AC-1–AC-13 已实现。G2-1–G2-7 是文档门槛的 Owner 审阅接受，不是运行测试通过，也不能表述为测试通过。

## 2. 保持不变的基线

- Phase 1 历史证据（`docs/architecture-2.0/phase-1-audit/`）保持不变。
- Architecture Contract v1 继续冻结，本次裁定不自动修改契约内容。
- Q1–Q239 继续 `Unknown`。
- Q240–Q253 继续 `E1`（Conversation-Recovered），不改变证据等级。
- `DEP-01` 的 GAP-20 记录保留；不修改 Phase 1 ledger，不改变 `DEP-01` 的 Remove/Refactor 待定处置。
- 不修改任何产品源码、测试、Cargo、依赖、CI 或构建脚本。

## 3. OD-01–OD-10 裁定记录

### OD-01 — APPROVED

- 建立独立 Floom 2.0 Vision。
- Architecture Contract v1 是当前规范依据。
- 旧 `docs/vision.md` 保留为 1.x 历史资料，不自动删除，也不作为 2.0 规范。
- 不补写 Q1–Q239。

### OD-02 — APPROVED

- 能力优先，平台分别认证。
- 暂不承诺所有平台同时 Supported。
- `Supported` 必须具备真实 Provider、行为和平台证据。
- skip、占位和历史测试记录不能作为通过证据。

### OD-03 — APPROVED

- DOM/CSS 是 Web 语义 UI 主路径。
- Canvas/WebGPU 用于复杂绘制。
- 保留现有 Canvas renderer。
- 未经真实验证，不得宣称 DOM/CSS 主路径已完成。

### OD-04 — APPROVED

- MVP 允许可信静态 Provider。
- 保留 22 个插件和现有 C ABI。
- IDL 是长期插件契约事实源，分阶段迁移。
- 静态链接不得称为 sandbox。
- 未认证的 WebView/Provider 不得宣称 `Supported`。

### OD-05 — PRINCIPLE APPROVED / DISPOSITION PENDING

- Runtime 默认依赖闭包应尽量精简。
- 重型编辑器能力应支持按需组合。
- 保留 editor/tsx crate 和现有公共 API。
- `DEP-01` 的 Remove/Refactor 具体处置继续 Pending。
- 不修改 Phase 1 ledger，不修改 Cargo/feature/API。

### OD-06 — APPROVED

- 第一阶段热重载目标为 UI/资源状态保留。
- 逻辑代码按安全边界处理。
- 原生代码允许重建或重启。
- `<2s` 目标保留，必须定义参考环境和测量方法。
- 不得将 hot restart 描述为状态保留热重载。

### OD-07 — APPROVED

- 采用风险分级、权限控制、显式审批和审计方向。
- 远程调试需要认证与权限控制。
- 生产默认禁用远程调试。
- 高风险写入/命令执行不得仅凭 loopback token 放行。
- 桌面优先，移动/Web 分阶段。
- 不预选权限框架、认证协议或 token 格式。

### OD-08 — APPROVED

- 供应链可见性覆盖根 workspace、卫星 workspace、vendor、插件构建链和独立 lock。
- advisory ignore 必须有风险记录和复核机制。
- 不自动删除重复依赖，不自动升级依赖。

### OD-09 — APPROVED

- 保留 vendor fork 和 22 个插件原生构建链。
- 建立上游同步、补丁记录、兼容验证和构建失败策略。
- 没有兼容证据前，不替换 fork、不合并 workspace、不删除构建链。

### OD-10 — APPROVED

- Phase 2 正式关闭。
- 仅授权 ADR-05、ADR-06、ADR-09 的 Draft 文档编写。
- 不授权任何 PoC。
- 不授权产品实现。
- 每个 PoC 必须另行取得 Owner 明确授权。
- 任何 Replace/Remove 操作必须逐项另行批准。

## 4. 本次裁定后的有限授权与禁止边界

**仅允许创建以下三份 ADR Draft：**

1. `ADR-05`: Security / DevTools / Agent Permission Boundary
2. `ADR-06`: Platform × Capability × Provider Certification
3. `ADR-09`: Runtime Default Dependency Closure / Feature Boundary

**ADR Draft 必须标明 `Owner Review Status: DRAFT / PENDING`，不得标记为 Accepted。**

**本授权不包括：**

- 运行或创建任何 PoC；
- 修改产品源码、测试、Cargo、依赖、CI、构建脚本；
- 修改 Phase 1 历史审计证据；
- 修改冻结的 Architecture Contract v1；
- 修改 `DEP-01` 的 Remove/Refactor 处置；
- 实施任何技术选型；
- 宣称任何尚未验证的能力为 `Supported` 或 `Implemented`。

## 5. 追溯关系

- Phase 2 对账基线：[`README.md`](./README.md)
- Phase 2 问题与 OD 清单：[`adr-poc-and-owner-decisions.md`](./adr-poc-and-owner-decisions.md)
- 冻结契约：[`architecture-contract-draft.md`](../architecture-contract-draft.md)
- 冻结记录：[`architecture-contract-freeze.md`](../architecture-contract-freeze.md)
- 授权产出的 ADR Draft：
  - [`ADR-05`](../adr/ADR-05-security-devtools-agent-permission-boundary.md)
  - [`ADR-06`](../adr/ADR-06-platform-capability-provider-certification.md)
  - [`ADR-09`](../adr/ADR-09-runtime-default-dependency-closure-feature-boundary.md)
