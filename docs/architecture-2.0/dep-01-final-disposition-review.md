# DEP-01 Final Disposition

> **Owner Decision Date**: 2026-12-30
> **Decision Status**: **APPROVED**
> **Overall DEP-01 Status**: `PARTIALLY COMPLETED / OPEN`
> 关联：`ADR-09`、`PoC-DEP-01` Stage A / A.1 / B1 / B2、Phase 1 `DEP-01`、GAP-13 / GAP-15 / GAP-20 / GAP-21

## 1. Owner Decision

Owner 于 2026-12-30 正式批准 DEP-01 分拆处置。整体状态：

`PARTIALLY COMPLETED / OPEN`

DEP-01 不再作为单一处置项记录；按以下三个范围互不重叠的处置项跟踪。

## 2. 正式处置

### DEP-01A — Facade Default Dependency Closure

| 项 | 值 |
|---|---|
| Disposition | **REFACTOR** |
| Status | **COMPLETED** |
| Evidence | PoC-DEP-01 Stage A / A.1 / B1 / B2；TSX Stage B1 integration；Editor Stage B2 integration；TSX + Editor post-integration read-only audit |

完成范围严格限定为 facade 默认依赖边界：

- 默认排除 `floom-editor`。
- 默认排除 `floom-tsx` / SWC。
- `editor`、`tsx` 显式 opt-in 且相互独立。
- 保留两个独立 crate 及其 API。
- 迁移说明和 Owner Clarification 已建立：
  - `docs/architecture-2.0/migrations/tsx-facade-feature.md`
  - `docs/architecture-2.0/migrations/editor-facade-feature.md`
  - `docs/architecture-2.0/adr/ADR-09-runtime-default-dependency-closure-feature-boundary.md` 的 TSX / Editor 两项 Post-Approval Owner Clarification

不得声称所有独立 crate 内部依赖和成本问题已经解决。

### DEP-01B — TSX / SWC Internal Dependency Boundary

| 项 | 值 |
|---|---|
| Disposition | **PENDING** |
| Status | **OPEN** |

> 后续 Owner Decision（2026-12-31）：DEP-01B Overall 为 `PARTIALLY RESOLVED / OPEN`；原 2026-12-30 的 `PENDING / OPEN` 记录保留为历史。见 §6。

保留待解决的问题：

- SWC 普通依赖与 build-time-only 边界。
- Runtime API 对 SWC 的真实依赖。
- 最终产物包含和大小。
- 构建成本及运行成本。
- 生成项目依赖路径。

不得自动选择 Remove、Refactor 或 Replace。

### DEP-01C — Editor Internal Dependency Boundary

| 项 | 值 |
|---|---|
| Disposition | **PENDING** |
| Status | **OPEN** |

保留待解决的问题：

- `floom-editor` 内部依赖闭包。
- 重复依赖。
- Feature Unification。
- 独立 workspace 和 Patch 漂移。
- 供应链与构建耦合。

保留 `floom-editor` crate 和全部公共 API。

不得自动选择 Remove、Refactor 或 Replace。

## 3. 供应链治理交叉关系

ADR-08 / GAP-21 继续独立管理。

DEP-01B/C 可以引用相关证据，但不得重复关闭供应链治理事项，也不得改变 ADR-08/GAP-21 当前状态。

## 4. 历史与授权边界

- 不修改 Phase 1 历史审计。
- 不修改 Phase 2 关闭记录。
- 不修改 Architecture Contract v1。
- 不改写 ADR-05、ADR-06、ADR-09 原始批准记录。
- 本文件记录新的 Owner Disposition；历史记录与本决策保持区分。

当前授权状态：

- New PoC Authorization: **NOT GRANTED**
- Product Implementation Authorization: **NOT GRANTED**
- Remote Push: **NOT AUTHORIZED**

## 5. 验证

1. 三个处置项范围清楚且不重叠。
2. DEP-01A 证据可追溯。
3. DEP-01B/C 均没有被标记完成。
4. 历史记录与新决策区分明确。
5. ADR-08/GAP-21 交叉引用准确。
6. `git diff --check` 通过。
7. `git diff --name-only` 仅包含上述处置材料。

本记录不修改源码、Cargo、Feature、测试、CI 或其他架构文件。


## 6. DEP-01B Owner Decision Record (2026-12-31)

> **Owner Decision Date**: 2026-12-31
> 本节为新的 Owner Decision 记录；§2 中 2026-12-30 的 DEP-01B `PENDING / OPEN` 记录保留为历史，当前状态以本节为准。

### 6.1 DEP-01B 裁定

| 项 | 状态 |
|---|---|
| DEP-01B Overall | **PARTIALLY RESOLVED / OPEN** |
| DEP-01B1 — Default Runtime Boundary | **COMPLETED** |
| DEP-01B2 — Official Build-time Workflow | **ACCEPTED** |
| DEP-01B3 — Internal SWC / Pure API Separation | **DEFERRED** |

### 6.2 正式决策

1. 默认 Floom Runtime 不引入 TSX/SWC，已经通过 Stage B1 完成。
2. 官方 CLI 生成式应用通过 `[build-dependencies]` 使用 `floom-tsx`，生成应用的 normal graph 不包含 TSX/SWC；接受这一工作流作为当前构建期边界。
3. `floom-tsx` crate 保留 SWC 普通依赖声明。
4. 原有 `compile` / `parse` / `lower` API、`Parsed`、`RootJsx`、`Entry` 及 SWC 类型路径保留。
5. 不要求运行时调用旧 `compile` / `parse` API 时不携带 SWC。
6. 纯声明/生成 API 的轻量化拆分 **DEFERRED**。
7. 保留现有 `floom::tsx` 显式 Feature 语义。
8. 不启动 Stage B3。

### 6.3 必须明确的限制

- 不得声称 `floom-tsx` crate 已成为结构性 build-time-only crate。
- 不得声称启用 `tsx` Feature 后不引入 SWC。
- 不得声称 SWC 的二进制及运行成本已测量或已经解决。
- 外部消费者保持 **External Unknown**。

### 6.4 证据交叉引用

- Stage B1 默认 Runtime 边界与生成项目依赖路径：PoC-DEP-01 Stage B1 外部证据目录 `/Users/humphrey/Project/Rust/floom/poc-dep01-stage-b1-evidence/`（`generated-tree-normal.txt`、`generated-tree-build.txt`）及 §2 的 DEP-01A 记录。
- TSX facade Feature 与迁移语义：`docs/architecture-2.0/migrations/tsx-facade-feature.md`；`docs/architecture-2.0/adr/ADR-09-runtime-default-dependency-closure-feature-boundary.md` 的 “Post-Approval Owner Clarification — TSX Runtime Dependency Boundary”。
- facade 当前定义：`crates/app/floom/Cargo.toml:56-58`、`:130-131`；`crates/app/floom/src/lib.rs:95-99`。
- CLI 生成模板的 build-dependencies 边界：`crates/app/floom-cli/src/run_app.rs:678-693`、`:705-718`。
- `floom-tsx` 当前普通依赖声明：`crates/frontend/floom-tsx/Cargo.toml:9-22`。
- 供应链交叉治理边界：ADR-08 / GAP-21 继续独立管理；本裁定不重复关闭供应链治理事项，也不改变 ADR-08/GAP-21 当前状态。

### 6.5 历史与授权边界

不修改：

- Phase 1 历史证据。
- Phase 2 关闭记录。
- Architecture Contract v1。
- ADR-05、ADR-06、ADR-09 原始审批记录。
- TSX Stage B1 已批准的 Owner Clarification。

授权状态保持：

- New PoC: **NOT GRANTED**
- Product Implementation: **NOT GRANTED**
- Remote Push: **NOT AUTHORIZED**
