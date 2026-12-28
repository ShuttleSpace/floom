# Remediation Phase 1–5 当前状态核对

> 阶段：Floom 2.0 Phase 0.1（证据复核部分）
> 历史核对日期：2026-12-27
> 阶段说明（2026-12-28，Phase 0.3 文档修订）：本文保留为 Phase 0.1 历史快照，不重写当时核对结论。后续 Phase 0.2 已从原始对话响应恢复 Q240–Q253（E1），Phase 0.3 已将其归属 AC-1–AC-13 并形成 [契约评审记录](./architecture-contract-review.md) 与草案；Q1–Q239 仍为 `Unknown`，架构契约裁决已记录，`G6 Freeze Authorization Pending / 未冻结`。Phase 0.4 已将 AC-1–AC-13 与 9 项派生解释记录为暂缓并决定不冻结；Phase 0.5 已记录 Owner Adjudication（2026-12-28）：AC-1–AC-13 为 9 Approved / 4 Modified，D-01–D-09 为 7 Approved / 2 Modified（D-04、D-05 移入 ADR/PoC），五项 Scope Decisions 均为 Approved；G6 FAIL（Owner Freeze Authorization Missing），仍未冻结（[审批记录](./architecture-contract-approval.md) §8）。当前状态以 [决策账本](../decisions/floom-2.0-decision-ledger.md)、[差距矩阵](./decision-gap-matrix.md)、[评审记录](./architecture-contract-review.md) 和 [审批记录](./architecture-contract-approval.md) 为准。
> 历史记录：`docs/audits/2026-12.md`（文件共 540 行）
> 当前仓库：`main` @ `a5750069`；跟踪分支 `github/main` 领先 13 个提交
> 计数规则：本文只记录**本轮能够核对的状态**；“Implemented”指关键产物和提交仍存在且源码入口可定位，不代表本轮重新执行了全部测试或设备验证。

## 1. 证据方法与边界

本轮只读核对：

1. 读取 `docs/audits/2026-12.md` 及三个 ADR（0002/0003/0004）；
2. 用 `git show -s` 确认历史提交哈希、日期和主题；
3. 检查报告列出的关键文件、测试文件、脚本、基线文件是否仍存在；
4. 用 `rg` 确认已共享算法、DevTools 传输/快照、Gallery PreviewHost 等关键符号仍在源码中；
5. 没有修改 Runtime、Renderer、Platform、Plugin 或历史性能基线，也没有把历史报告中的测试输出当成今天重新运行的结果。

当前分支相对报告基线的状态：

- 历史审计记录以 `32543598` 为 Phase 0 基线，随后记录 Phase 1–5；
- 当前 HEAD 为 `a5750069`，之后又完成了 examples/tests Stage 5–9 以及若干门禁、快照和清理提交；
- 工作区有任务开始前既有的 `docs/vision.md` 修改（仅新增 4 个空表格链接）与未跟踪的 `.memory/`；
- 因此历史报告只能证明“当时已实现并在记录中验证过”，**不能单独证明当前分支全部测试仍通过**。

## 2. 历史报告与提交对应

| 阶段 | 历史报告位置 | 对应提交（本轮核对存在） | 提交主题 |
|---|---|---|---|
| Phase 1 — Repository Governance | `docs/audits/2026-12.md` 中 Repository Governance 段 | `16443465`（2026-12-19） | `chore(governance): align repository metadata, layers, coverage and satellite lints` |
| Phase 2 — Shared Accessibility Algorithms | `docs/adr/0002-shared-accessibility-frame-algorithms.md`；审计报告对应段 | `59fa2d6f`（2026-12-19） | `refactor(accessibility): share frame diff and reading order` |
| Phase 3 — Agent Governance | `docs/agent-governance.md`；审计报告对应段 | `1902a727`（2026-12-19） | `docs(governance): add agent pre-read, rustdoc and boundary gates` |
| Phase 4 — Standalone DevTools | `docs/adr/0003-standalone-devtools-transport.md`；审计报告对应段 | `20145a7e`（2026-12-19） | `feat(devtools): add standalone host transport and web frontend` |
| Phase 5 — Component Gallery | `docs/adr/0004-component-gallery-preview-host.md`；审计报告对应段 | `c75f7523`（2026-12-19） | `feat(devtools): add standalone component gallery` |

历史报告中的命令与测试记录位于 `docs/audits/2026-12.md` 的 `执行命令与结果` / `验证与结果` 等段落；本轮确认这些章节存在，但未逐条重跑其完整命令，因此只能记为“历史记录可查”，不能把未重跑的项目标为当前新验证。

## 3. 逐阶段复核

### Phase 1 — Repository Governance

- **历史声明**：统一仓库元数据、层级/覆盖规则、卫星 workspace 和 lint 约束，并加入 workspace governance 检查。
- **当前文件**：`AGENTS.md`、`docs/architecture.md`、`docs/workspace-conventions.md`、`scripts/check-workspace-governance.py`、`scripts/gate.sh`、`scripts/gate-ci-map.txt` 以及 `.github/workflows/ci-core.yml`、`ci-plugins.yml` 均存在。
- **源码/元数据证据**：根 `Cargo.toml`、`Cargo.lock`、三套 satellite workspace（`crates/ecosystem/floom-ui`、`floom-editor`、`plugins`）仍在工作区；`scripts/check-architecture-deps.sh` 仍存在。
- **当前状态**：`Implemented (historical count; current gate not re-run)`。历史审计称当时 85 packages / 4 workspaces / 3 satellites；当前工作区实际包数应按当前 manifest 自行统计，不把历史数字当今天的数字。
- **已知限制是否仍成立**：当时剩余的治理边界由后续 Phase 3 和 examples/tests 工作继续扩展；本轮不能仅凭旧报告声称所有门禁在当前 HEAD 全部通过。

### Phase 2 — Shared Accessibility Algorithms

- **历史声明**：将 Android、iOS、desktop 等 adapter 中重复的 `SemanticsDiff` 应用和 reading-order 排序/过滤收敛到共享 seam。
- **当前文件**：
  - `crates/core/floom-accessibility/src/adapter.rs`
  - `crates/core/floom-accessibility/src/semantics.rs`
  - `docs/adr/0002-shared-accessibility-frame-algorithms.md`
- **实际符号**：`AccessibilityFrame::apply_diff` 位于 `adapter.rs:53`，`AccessibilityFrame::reading_order` 位于 `adapter.rs:70`；两者及 `SemanticsNode::is_enabled` 仍在源码中。
- **当前状态**：`Implemented`（共享算法入口存在；本轮未重新运行各平台 adapter 测试或设备行为验证）。
- **已知限制是否仍成立**：平台层仍只是在已有 adapter 中使用共享 seam；这不等于所有平台设备验证已经具备，仍以 `docs/gates/*.md` 的 platform evidence 为准。

### Phase 3 — Agent Governance

- **历史声明**：加入 Agent 预算/预读治理、文档边界和 rustdoc 示例等门禁。
- **当前文件**：
  - `docs/agent-governance.md`
  - `scripts/check-dependency-policy.py`
  - `scripts/check-platform-evidence.py`
  - `scripts/check-rustdoc-examples.sh`
  - `scripts/check-workspace-governance.py`
  - `scripts/gate.sh`、`scripts/gate-ci-map.txt`
- **当前状态**：`Implemented`（文档与脚本入口仍在；当前 HEAD 上未重新执行所有 governance gate）。
- **已知限制是否仍成立**：常规编译/模拟器/设备证据不能互相替代的规则仍写在仓库治理文档中；Phase 0.1 未改变这项规则。

### Phase 4 — Standalone DevTools

- **历史声明**：通过 HostAdapter / HostSnapshots / 本地 HTTP 传输和浏览器前端提供独立 DevTools 入口，支持树、布局、场景、性能、console、截图等只读探针，并保留安全边界。
- **当前文件**：
  - `crates/devtools/floom-inspector/src/{console.rs,screenshot.rs,error.rs,lib.rs}`、`tests/protocol.rs`
  - `crates/devtools/floom-devtools/src/{host.rs,transport.rs,web.rs,lib.rs}`、`web/app.html`、`tests/standalone.rs`
  - `docs/adr/0003-standalone-devtools-transport.md`、`docs/api/standalone-devtools.md`
- **实际符号**：`HostSnapshots`（`floom-devtools/src/host.rs:22`）、`TcpTransport`（`transport.rs:74`）、`HttpServer` 导出仍在；前端 `web/app.html` 仍存在。
- **当前状态**：`Implemented`（代码与测试入口存在）；**验证为 Partial**：历史记录中的自动化测试和 macOS 手工 smoke 可查，但浏览器 Dock/Undock/截图/时间线/断连等交互仍没有自动化覆盖，且当前跨平台 CI 证据未在本轮重跑。
- **已知限制是否仍成立**：是。独立通道仅桌面主机显式 opt-in，采用本机回环 HTTP；它不是产品 Runtime 的默认依赖，也没有获得新的跨平台手动验证结论。

### Phase 5 — Component Gallery

- **历史声明**：新增独立 Component Gallery 预览宿主，通过共享 `PreviewHost` 连接 headless software renderer 与 web renderer，提供受控组件夹具、语义/场景/像素快照和本地浏览器页面。
- **当前文件**：
  - `crates/devtools/floom-gallery/src/{lib.rs,catalog.rs,fixtures.rs,host.rs,render.rs,server.rs,gallery.html}`、`src/bin/floom-gallery.rs`
  - `crates/devtools/floom-gallery/tests/gallery.rs`
  - `crates/devtools/floom-gallery/snapshots/gallery-{button,text,text-input,checkbox,card,list}.png`
  - `docs/adr/0004-component-gallery-preview-host.md`、`docs/api/component-gallery.md`
- **后续演进**：Phase 5 后 examples/tests Stage 5–9 又加入了 `floom-gallery/src/stories.rs`、`floom-snapshot/src/tolerance.rs` 及平台基线；这些是当前分支的新增证据，不能倒写成 2026-12-19 Phase 5 的原始声明。
- **实际符号**：`PreviewHost`（`floom-gallery/src/host.rs:13`）、`PreviewRenderer`（`catalog.rs:84`）、`stories.rs`、`floom-snapshot/src/tolerance.rs` 均存在。
- **当前状态**：`Implemented`（当前夹具、宿主、渲染、测试与快照入口存在）；**浏览器手工交互与 `--system-fonts` 未提交基线等限制仍待验证**。
- **已知限制是否仍成立**：是。Gallery 仍是无后端认证/仅回环的开发预览宿主；默认确定性字体、浏览器交互、下载和 WebGL 预览均不得用 headless Chrome smoke 替代。

## 4. 与 Decision Gap Matrix 的关系

本文件的 Phase 1–5 证据属于**历史 remediation 工作**，不是 Q1–Q253 的 Owner 决策正文。Phase 0.1 当时因 Round 归档缺失把 Q1–Q253 全部标为 `Unknown`；Phase 0.2 已恢复 Q240–Q253（E1），Phase 0.3 已将其归属 AC-1–AC-13（见 [评审记录](./architecture-contract-review.md)），Q1–Q239 仍保持 `Unknown`。不把 Phase 1–5 的文件名、提交号或实现状态强行映射到任何 Q 编号。

- 已完成且仍有文件/提交证据的 remediation 工作：不回退、不重复实施。
- 尚未获得 Owner 决策原文的事项：等待补证，不从代码反推 Owner 选择。
- 本轮未修改产品 Runtime、Renderer、Platform、Plugin 或性能基线。

## 5. 本轮检查结果与剩余风险

已做检查：

- 历史报告结构存在：`docs/audits/2026-12.md` 共 540 行，包含 Phase 1–5 及验证/未验证/风险章节。
- 五阶段对应提交均可由 `git show -s` 解析，提交日期和主题与上表一致。
- 上表列出的关键治理脚本、ADR、平台共享文件、DevTools 文件、Gallery 文件与测试文件均存在。
- 关键符号可由源码 `rg` 定位到具体文件与行号。

未做检查/剩余风险：

- 未在当前 HEAD 重新运行 `scripts/gate.sh` 的 34 项门禁，也未重跑历史测试命令；当前 `docs/progress.md` 记录的是此前阶段的 34 passed，不能冒充本轮输出。
- 未做真实设备/browser 交互验证；Phase 4/5 的旧手工验证结论仍按历史证据理解。
- 工作区起始即有 `docs/vision.md` 修改和 `.memory/` 未跟踪目录，不属于本状态核对产物。
- 最大的 Phase 0.1 阻塞是缺少 Owner 决策原文：在补齐前无法完成 Q1–Q253 的目标契约和实施状态审计。（后续修正：Phase 0.2 已恢复 Q240–Q253 的 E1 决策证据；Q1–Q239 仍缺；Phase 0.3 契约已评审，Phase 0.5 已记录 Owner Adjudication，但 G6 FAIL，契约仍未冻结。）

## 6. 本轮新增文档校验结果（2026-12-27）

- Q1–Q253 在 `docs/decisions/floom-2.0-decision-ledger.md` 中每个编号恰好出现一次，共 253 条记录。
- Q1–Q253 在 `docs/architecture-2.0/decision-gap-matrix.md` 中每个编号恰好出现一次，共 253 条记录。
- 四份新增文档（本文件、决策索引、决策账本、差异矩阵）的所有相对 Markdown 链接和目标锚点均解析成功；主题索引的 14 个必需主题行齐全。
- 本轮未修改产品源码、Renderer、Platform、Plugin、性能基线或历史报告；`git status` 仅新增 `docs/decisions/` 与 `docs/architecture-2.0/`，以及任务开始前既有的 `docs/vision.md` 修改和未跟踪 `.memory/`。
