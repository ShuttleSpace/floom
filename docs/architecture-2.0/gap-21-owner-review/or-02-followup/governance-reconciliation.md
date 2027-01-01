# OR-02-A — Governance Reconciliation

> **范围**：DISC-001（D-04 / OD-01 状态）与 DISC-002（EC-04 build dependency edges）。  
> **基线**：`main` @ `4bec0234eecf9409fd9121a37de61336c275375e`。  
> **本轮性质**：只读核对与独立更正建议；不修改任何历史记录，不接受风险，不关闭 Finding。

## 1. DISC-001 — D-04 / OD-01 审批状态

### 1.1 原始冲突记录

- `docs/architecture-2.0/gap-21-ec-01/README.md:9` 记录 `D-03 / D-04: unchanged`。
- `docs/architecture-2.0/gap-21-ec-01/README.md:22-31` 的授权基线却写：
  - `D-03: COMPLETED / PARTIALLY VERIFIED`（第 26 行）
  - `D-04: APPROVED`（第 27 行）
  - `EC-01: AUTHORIZED`（第 28 行）
- 该 `APPROVED` 没有给出批准日期、批准范围、批准人或对应 Owner Decision Record ID。
- EC-06 已将其登记为 `DISC-001`，状态 `UNRESOLVED_DOCUMENTATION_CONFLICT`；见 `docs/architecture-2.0/gap-21-ec-06/raw/discrepancy-register.json` 的 `records[id=DISC-001]`。

### 1.2 权威证据核对

| 证据 | 事实 |
|---|---|
| `docs/architecture-2.0/gap-21-d04/README.md:5` | 文档状态为 **`COMPLETED / PENDING OWNER REVIEW`** |
| `docs/architecture-2.0/gap-21-d04/README.md:8` | 基线 `main` @ `4bec0234...`；GAP-21 `OPEN`；Technical Coverage `NOT VERIFIED`；Remediation `NOT AUTHORIZED` |
| `docs/architecture-2.0/gap-21-d04/owner-decisions.md:3` | 文档状态为 **`COMPLETED / PENDING OWNER REVIEW`** |
| `docs/architecture-2.0/gap-21-d04/owner-decisions.md:5` | “以下均为建议和待决事项，不是已批准决定。” |
| `docs/architecture-2.0/gap-21-d04/owner-decisions.md:7-11` | OD-01 是“是否验收 D-04 评估结果”的待决问题；建议先验收，但验收不等于批准补证、修复或风险接受 |
| `docs/architecture-2.0/gap-21-d04/owner-decisions.md` 决策汇总 | OD-01 当前状态 `待决定`；OD-02～OD-06 `未授权`；OD-07 `待决定` |
| `docs/architecture-2.0/gap-21-owner-review/README.md` | OR-01 状态为 `COMPLETED / PENDING OWNER DECISION`，D-04 / OD-01 处置仍需 Owner 决定 |

**结论**：在 D-01～OR-01 的正式记录中，没有找到 GAP-21 D-04 / OD-01 的独立 Owner 批准记录。因此：

- 无法确认任何 D-04 批准日期或批准范围（因为该批准记录不存在）。
- EC-01 initial README 中的 `D-04: APPROVED` 不能作为有效的历史批准证据；按正式记录标准，应视为**未被证实的状态声明 / 文档记录错误**。
- 这不排除曾存在未入档的口头或会话讨论，但在没有正式决策记录的情况下，不能把它写成已批准的治理事实。

**容易混淆的记录（排除）**：`docs/architecture-2.0/phase-2-reconciliation/owner-closure.md:3-5,32-35` 记录 2026-12-30、基线 `b71197aa` 的 Phase 2 裁定，其中 `OD-01 — APPROVED` 的批准对象是“建立独立 Floom 2.0 Vision”等 Phase 2 事项。它的日期、基线、OD 编号上下文和批准对象均与 GAP-21 D-04 不同，**不是** D-04 的 OD-01 批准记录。

### 1.3 当前权威状态与独立更正建议

| 项目 | 结论 |
|---|---|
| D-04 当前权威状态 | **`COMPLETED / PENDING OWNER REVIEW`** |
| OD-01 当前状态 | **`PENDING / 待决定`** |
| EC-01 initial README 的 `APPROVED` | 无正式依据；需以独立记录更正/说明 |
| 对治理状态的影响 | GAP-21 仍 `OPEN`；Technical Coverage 仍 `NOT VERIFIED`；Remediation 仍 `NOT AUTHORIZED` |

**更正建议 `OR02-ERR-01`（不修改原文件）**：

- 保留 `docs/architecture-2.0/gap-21-ec-01/README.md` 原文不动。
- 在后续独立 errata 中记录：该行应为 `D-04: PENDING OWNER REVIEW (assessment completed; OD-01 pending)`，并注明原 `APPROVED` 无正式 Owner 批准记录支持；不得把本 errata 表述为对 D-04 评估的验收。
- 如 Owner 实际已作出 D-04 OD-01 决定，应提供/补记正式 Owner Decision Record（记录日期、范围、授权事项及“验收不等于风险接受”），再更新状态；本包不推定该记录存在。

## 2. DISC-002 — EC-04 build dependency edge 计数

### 2.1 原始证据对照

| 文件 / 字段 | 值 |
|---|---|
| `docs/architecture-2.0/gap-21-ec-04/raw/build-script-inventory.json` → `summary.declared_build_dependency_edges` | **4** |
| 同文件 → `summary.declared_build_dependency_edges_by_workspace` | `root: 30`, `floom-ui: 3`, `floom-editor: 23`, `floom-plugins: 36`；合计 **92** |
| 同文件 → `summary.declared_build_dependency_workspace_member_edges` | `root: 0`, `floom-ui: 0`, `floom-editor: 0`, `floom-plugins: 22`（这是 92 个 manifest edge 中的 workspace-member 子集口径） |
| `docs/architecture-2.0/gap-21-ec-04/raw/build-dependency-inventory.json` → `total_manifest_declared_build_dependency_edges` | **92** |
| 同文件 → `total_resolved_build_edges` | **87** |
| 同文件 → 各 Workspace `manifest_declared_build_dependency_edge_count` | Root 30、UI 3、Editor 23、Plugins 36；合计 **92** |
| 同文件 → 各 Workspace `manifest_declared_build_dependency_edges` 数组长度 | Root 30、UI 3、Editor 23、Plugins 36；合计 **92** |
| 同文件 → 各 Workspace `resolved_build_edges_count` / 数组长度 | Root 28、UI 3、Editor 21、Plugins 35；合计 **87** |
| `docs/architecture-2.0/gap-21-ec-04/README.md:40` | 文档写 `92 manifest-declared ... and 87 resolved ...` |
| `docs/architecture-2.0/gap-21-ec-04/build-dependency-analysis.md:23` | 表格总计 `92` declared / `87` resolved |

此外，检查 `build-dependency-inventory.json` 的 `workspaces.root.manifest_declared_build_dependency_edges[0]` 等记录可见，每个 manifest 条目包含 `from`/`from_version`/`from_source`/`dependency`/`req`/`target` 字段，属于真实 edge 记录，而非仅 Workspace 计数。因此 92 与 87 均有数组和计数字段相互印证。

### 2.2 数值 4 的含义与错误原因

- `4` **不等于**任何 declared / resolved edge 计数，也不等于 22 个 workspace-member build-dependency edge。
- 现有证据中，唯一与 `4` 直接相等的结构属性是：
  - 四个受控 Workspace 的数量为 4；
  - `summary.declared_build_dependency_edges_by_workspace` 的 key 数量为 4；
  - `build-script-inventory.json` 的生成上下文同样覆盖 4 个 Workspace。
- 因此，**最可能的生成错误**是将 Workspace 数量（或 Workspace map 的 key 数）写入了本应存放 edge 总数的标量字段，或使用了一个未聚合的标量覆盖了总数；但生成器 `/tmp/ec04/analyze.py` 已不存在，且 `build-script-inventory.json` 未保存该生成器源码，**无法直接证明具体是哪一行代码产生的 `4`**。
- 结论区分：
  - **已确认**：`summary.declared_build_dependency_edges = 4` 与同文件 map 合计 92、另一份 raw JSON 的 92/87 及文档冲突，属于可定位的原始记录错误。
  - **已确定 canonical 值**：**92 declared / 87 resolved**。
  - **仍未解决**：生成器代码级根因（workspace count 误赋值，或覆盖、聚合遗漏等具体实现原因）不可直接复核；不得把推测写成已证实事实。

### 2.3 更正建议

**更正建议 `OR02-ERR-02`（不修改原 JSON）**：

- 保留 `docs/architecture-2.0/gap-21-ec-04/raw/build-script-inventory.json` 原始文件及 `summary.declared_build_dependency_edges = 4` 原文。
- 以独立 errata 记录：该字段为错误标量；canonical 计数以同文件 `by_workspace` 合计、`build-dependency-inventory.json` 数组/计数字段为准：**92 declared manifest build-dependency edges，87 resolved build edges**。
- 建议后续（仅在 Owner 授权工具/脚本范围后）复盘 `/tmp/ec04/analyze.py` 对应的生成流程，修复生成器并保留 raw 原值与 errata 追溯；本轮不重跑生成器、不覆盖文件。

## 3. 治理对账结论

- DISC-001 的当前权威状态无歧义：D-04 `COMPLETED / PENDING OWNER REVIEW`，OD-01 `待决定`；缺正式批准记录的问题仍需 Owner 接受独立更正说明。
- DISC-002 的 canonical 统计已可由两份 raw JSON 的多个字段交叉确认（92/87）；但生成器代码级错误原因仍 `UNRESOLVED`，且原始记录冲突不能通过修改历史文件来消除，只能以 errata 保留追溯。
- 上述两项均不改变 D-03/D-04/EC-01～EC-06 的任何 Finding 状态，也不构成新 Finding、风险接受或修复授权。
