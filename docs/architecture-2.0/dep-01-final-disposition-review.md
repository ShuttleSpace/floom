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
