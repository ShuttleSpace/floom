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

> 后续 Owner Decision（2026-12-31）：DEP-01C 只读审查完成，整体继续保持 `OPEN`；原 2026-12-30 的 `PENDING / OPEN` 记录保留为历史。见 §7。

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


## 7. DEP-01C Owner Decision Record (2026-12-31)

> **Owner Decision Date**: 2026-12-31
> 本节为新的 Owner Decision 记录；§2 中 2026-12-30 的 DEP-01C `PENDING / OPEN` 记录保留为历史，当前状态以本节为准。

### 7.1 DEP-01C 裁定

| 项 | 状态 |
|---|---|
| DEP-01C Read-only Review | **COMPLETED** |
| DEP-01C Overall | **OPEN** |
| DEP-01C1 — Editor Internal Dependency Boundary | **KEEP / ACCEPTED WITH RECORD** |
| DEP-01C2 — Feature Unification | **OPEN**（证据缺口） |
| DEP-01C3 — Independent Workspace / Patch Drift | **OPEN**（治理发现） |

### 7.2 正式决策

1. 保留 `floom-editor` crate 及其全部公共 API；不进行 Editor 内部重构、拆分或删除。
2. 记录内部依赖边界事实：`core` 模型层未发现 `floom_*` import，但通过 `pub use lapce_xi_rope as xi_rope` 及公共签名暴露 rope 公共依赖；视图层依赖 `floom-core` / `floom-text` / `floom-types` / `floom-widgets`。因此不得声称 core 已脱离 rope 公共依赖或 editor 依赖闭包已最小化。
3. Feature Unification 未确认功能性缺陷或 feature 冲突，但存在证据缺口：editor workspace 的示例同时启用 facade `desktop` 与 `renderer-gpu`，根 facade 的 feature graph 测试未覆盖 editor workspace 组合；且 editor lock 已过期，无法用当前 lock 验证解析。此项保持 **OPEN**，不启动构建或成本测量。
4. 独立 workspace / Patch 漂移是真实治理发现：根 workspace 排除 `crates/ecosystem`，editor 使用独立 `Cargo.lock` 并重复声明同一组 `[patch]`；当前 patch 物理路径一致但缺少 parity 检查，editor lock 已过期，根/editor 两套 lock 存在跨 lock 版本差异和 deny 覆盖缺口。仅记录并交由 ADR-08 / GAP-21 及 ADR-02 / BLD-01 / VND-01 / DEP-03 治理，不在 DEP-01C 中修复。
5. 不合并 workspace、不同步或刷新 lock、不修改 `[patch]`、不删除或升级依赖、不替换 vendor fork、不新增 deny 配置。
6. DEP-01 整体继续保持 `OPEN`；DEP-01C 不启动后续 PoC、产品或内部实现工作。

### 7.3 必须明确的限制

- 不得声称 Editor 内部依赖闭包已经解决、最小化或完成重构。
- 不得声称 Feature Unification 已经验证通过，或构建成本已测量。
- 不得声称 editor `Cargo.lock` 已同步或当前解析可按 `--locked` 复现。
- 不得声称 ADR-08 / GAP-21 已关闭，或供应链治理问题已在本裁定中完成。
- 本次为静态只读审查；未执行 build / test / benchmark / PoC，未修改代码、Cargo 文件、CI 或其他架构文件。
- `ui-events` 仅记录为“未发现源码直接引用”，因未做构建验证，不判定其可删除。

### 7.4 证据交叉引用

- 基线：`HEAD = 1de22064c17aa28eef762d2137dda875015bc78a`；只读审查期间工作区保持干净。
- Editor workspace 与 patch 声明：`crates/ecosystem/floom-editor/Cargo.toml:1-3`、`:15`、`:32-44`。
- Editor 依赖与默认 feature：`crates/ecosystem/floom-editor/floom-editor/Cargo.toml:12-36`。
- Editor 公共 API 与 rope 边界：`crates/ecosystem/floom-editor/floom-editor/src/lib.rs:51-62`、`src/core.rs:19`、`src/document.rs:23-38,73`、`src/text_editor.rs:59,103`、`src/editor.rs:39-49`。
- 根 workspace 排除与 patch：`Cargo.toml:8-10`、`:213-216`。
- Facade feature graph 测试：`crates/app/floom/tests/feature_graph.rs`（当前只断言 facade feature 组合，不含 editor workspace 组合）。
- 只读解析检查：`crates/ecosystem/floom-editor` 下执行 `cargo tree --locked --offline -p floom-editor -e features` 与 `-p editor -e features`，两者均因 editor `Cargo.lock` 过期而失败；未产生文件变更。
- 供应链交叉治理边界：ADR-08 / GAP-21 继续独立管理；本裁定不重复关闭供应链治理事项，也不改变 ADR-08 / GAP-21 当前状态。

### 7.5 历史与授权边界

不修改：

- ADR-08、GAP-21 或任何供应链治理状态记录。
- Cargo 文件、lock 文件、源码、Feature、测试或 CI。
- Phase 1 历史证据、Phase 2 关闭记录、Architecture Contract v1、ADR-05 / ADR-06 / ADR-09 原始审批记录。

授权状态保持：

- New PoC: **NOT GRANTED**
- Product Implementation: **NOT GRANTED**
- Remote Push: **NOT AUTHORIZED**

## 8. DEP-01C3 Owner Governance Assignment Record (2026-12-31)

本节记录 Owner 对 DEP-01C3 发现的治理轨道分配裁定，不改变任何治理事项的原有状态。

### 8.1 Owner 治理分配矩阵

| C3 发现 | 主责轨道 | 关联轨道 |
|---|---|---|
| 独立 workspace / lock 边界 | GAP-21 | BLD-01、未来 ADR-08 / ADR-02 |
| Editor lock 过期、不可按 --locked 复现 | BLD-01 | GAP-21 |
| 重复 patch 声明及 parity 缺口 | BLD-01 | VND-01 |
| 根 / Editor 跨 lock 版本差异 | GAP-21 | DEP-03 |
| deny / 供应链检查覆盖缺口 | GAP-21 | DEP-03、BLD-01 |
| C3 证据来源与交接状态 | DEP-01C3 | 上述治理轨道 |

### 8.2 归属裁定说明

1. 主责与关联轨道分配是治理归属裁定，不代表治理事项已经完成或关闭。
2. lock 过期、重复包名和跨 lock 版本差异不能单独证明依赖缺陷。
3. 当前 patch 路径一致，但缺少 parity 检查，不等于已建立一致性治理。
4. GAP-21 仍为 OPEN。
5. ADR-08 和 ADR-02 当前不存在，创建它们需要单独的 Owner 授权。
6. OD-08 / OD-09 的批准不等于 ADR-08 已建立。
7. PoC-SUP-01 尚未获授权。
8. C3 证据需要后续由目标治理轨道正式接收；本次只确定归属，不声称已完成交接。

## 9. DEP-01C3 Cross-track Evidence Handoff Status (2026-12-31)

- **DEP-01C3 Evidence Handoff: COMPLETED** — 依据为 `docs/architecture-2.0/c3-cross-track-evidence-intake.md` 及此前 `docs/architecture-2.0/gap-21-c3-evidence-intake.md` 的 GAP-21 接收记录。
- **E-01 / E-02 / E-03**：已由 GAP-21 接收。
- **X-01**：已登记为 BLD-01 证据输入。
- **X-02**：已登记为 BLD-01 / VND-01 证据输入。
- **X-03**：已登记为 DEP-03 关联证据。
- 所有接收仅代表证据进入相应治理范围，不代表技术问题已解决、验证已通过、修复已开始或目标轨道已关闭。
- 后续目标治理轨道可以引用本交接记录，不需要重复复制 C3 审计内容。
- **DEP-01C3 Findings / Remediation: OPEN / NOT STARTED**。
- **C2 Feature Unification: OPEN**。
- **DEP-01: PARTIALLY COMPLETED / OPEN**。

本节仅追加交接状态，不修改第 7、8 节原有归属裁定、技术限制和授权边界，也不将 DEP-01 整体标记为 COMPLETED。第 8 节记录的是当次归属裁定的时点状态；其中第 8.2 条第 8 项所述后续正式接收由本次 Owner 授权完成的跨轨道交接承接。

## 10. DEP-01C2 Feature Unification Verification and Owner Acceptance (2026-12-31)

### 10.1 验证环境

- Cargo 版本：1.99.1。
- Editor workspace：`crates/ecosystem/floom-editor/Cargo.toml`，resolver = `"3"`。
- 验证在基于基线 HEAD `2049e5741ca812e64685544c9f064a53aea57580` 的临时 detached worktree 中执行。
- 使用 `cargo generate-lockfile --offline` 生成临时 `Cargo.lock`；输出报告 374 packages locked，metadata 统计 378 个 package entries（包括 4 个 Editor workspace 成员 package）。
- 临时 worktree 已清理；主工作区 HEAD 与 `Cargo.lock` 未变化。

### 10.2 A–E 验证结果

- **A — `floom-editor` 单独默认依赖图**：`floom-editor` 的 features 为 `default,serde`；不引入 `floom` facade 的 desktop / GPU 栈。A 的默认 `cargo tree` 会显示 `floom-editor` 的 dev-dependencies；这些属于开发依赖，不是正常运行时依赖，且排除 dev-dependencies 后关键共享依赖的 feature 集合不变。
- **B — `examples/editor`**：`floom` 启用 `desktop,renderer-gpu`，`floom-editor` 启用 `default,serde`。
- **C — `examples/syntax-editor`**：关键 feature 集合与 B 一致；额外根 package 为 `syntax-editor`。
- **D — `examples/ide`**：关键 feature 集合与 B 一致；`floom-renderer-software` 来自 IDE 示例的依赖。
- **E — Editor workspace 全成员**：共享依赖 feature 集合与 B/C/D 一致，没有额外的 workspace-wide 合并差异。

关键 feature 集合：

- `floom`（B/C/D/E）：`desktop,renderer-gpu`。
- `floom-editor`（A–E）：`default,serde`。
- `floom-platform-desktop`（B/C/D/E）：`default,winit`。
- `floom-renderer-vello`（B/C/D/E）：`default,gpu`。
- `floom-core`、`floom-text`、`floom-types`、`floom-widgets`：依赖请求 `default`，没有额外显式 feature。
- `ui-events`：`default,kurbo,std`。
- `bitflags 2.13.2`：`std`；`bitflags 1.3.2`：B/C/D/E 中为 `default`。
- `serde`：`alloc,default,derive,serde_derive,std`。
- `serde_core`：`alloc,result,std`。
- `itertools`：`default,use_alloc,use_std`。
- `strum`：`default,derive,std,strum_macros`。
- `lapce-xi-rope`：`default`。
- `memchr`：`alloc,default,std`。

### 10.3 Owner 验收决定

**DEP-01C2 Feature Unification Evidence Gap: RESOLVED / VERIFIED**

理由：五种解析上下文均已完成离线 Cargo feature graph 验证，没有发现未解释的 feature 冲突或意外合并。该验证范围仅限 Cargo dependency feature resolution，不代表 build、test 或运行时能力通过。

### 10.4 非阻塞观察

- 26 个 package name 存在多版本。
- `bitflags` 存在 `1.3.2` / `2.13.2`。
- `syn` 存在 `2` / `3`。
- `dpi 0.1.2` 存在 path 和 registry 两种 package identity，feature 独立解析。

这些观察不构成 DEP-01C2 失败，也不授权依赖升级、删除、统一或 patch 修改；相关治理工作按现有 BLD-01 / VND-01 / DEP-03 等轨道分别处理。

### 10.5 验证限制

- 未执行 build、check、test 或 benchmark。
- 未验证平台实际编译、运行时行为或构建成本。
- 离线解析结果不代表在线最新解析结果。
- 本次没有修改任何源码或依赖配置。

### 10.6 DEP-01 状态更新

| 项目 | 状态 |
|---|---|
| DEP-01A | COMPLETED |
| DEP-01B1 | COMPLETED |
| DEP-01B2 | ACCEPTED |
| DEP-01B3 | DEFERRED |
| DEP-01C1 | KEEP / ACCEPTED WITH RECORD |
| DEP-01C2 | RESOLVED / VERIFIED |
| DEP-01C3 Evidence Handoff | COMPLETED |
| DEP-01C3 Findings / Remediation | OPEN / NOT STARTED |

DEP-01 整体状态仍为：`PARTIALLY COMPLETED / OPEN`。不得将 DEP-01 标记为 COMPLETED。
