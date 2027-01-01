# OR-01 — Owner Decision Matrix

> 状态：`PENDING OWNER DECISIONS`（12 项）。本文件提供可逐项批准或拒绝的决策记录；**任何一项都不表示已获批准**。**接受本审阅包不等于风险接受、Finding 关闭或修复授权。**
> 机器可读副本：[raw/decision-matrix.json](raw/decision-matrix.json)；证据边界：[remediation-authorization-boundary.md](remediation-authorization-boundary.md)。

## 1. 使用说明

- 每项决策的状态均为 `PENDING_OWNER_DECISION`；`Recommended` 仅为建议选项，不是已批准决定。
- 若 Owner 不作决定，适用 `default_if_no_decision`。
- “需要单独执行授权”列表示即使接受建议，也不自动执行技术工作；实际扫描/构建/联网/修复/风险接受仍需各自明确的 Owner 记录。
- 当前默认总状态：GAP-21 `OPEN`；Technical Coverage `NOT VERIFIED`；40 Findings 全部 `Unknown / PX` 且开放；8 Advisory Observations 保留；Remediation `NOT AUTHORIZED`；无风险接受记录；`VND-01`/`DEP-03`/`PoC-SUP-01` 未启动。

## 2. 决策总览

| Decision ID | 主题 | 推荐选项 | 不决定的默认状态 |
|---|---|---|---|
| [OR-D01](#or-d01) | D-04 审批状态矛盾与 D-04 assessment acceptance 处置 | **A** — 确认 PENDING OWNER REVIEW，发布独立 errata（Recommended） | D-04 保持 COMPLETED / PENDING OWNER REVIEW；OD-01 待决；DISC-001 记录继续开放。 |
| [OR-D02](#or-d02) | EC-04 build-dependency edge 统计矛盾处置 | **A** — 接受独立更正记录：92 declared / 87 resolved（Recommended） | DISC-002 保持未裁决；文档使用 92/87，raw 4 作为矛盾记录保留。 |
| [OR-D03](#or-d03) | EC03-F-08 Vendor NOTICE/README mismatch 的处置方向 | **A** — 保留 MISMATCH，将 Vendor provenance follow-up 列为后续授权候选（Recommended） | 保留 MISMATCH；不启动 follow-up；不修改 Vendor；Vendor 来源缺口继续开放。 |
| [OR-D04](#or-d04) | EC03-F-07 exact clean VCS revision 的后续证据需求 | **A** — 保持 NOT VERIFIED，并纳入后续 Vendor provenance 证据需求（Recommended） | F-07 保持 NOT VERIFIED；不启动新取证。 |
| [OR-D05](#or-d05) | License policy 与 license-file/来源内容验证范围 | **A** — 批准先制定许可证政策范围与文件/来源验证计划，后续另行授权执行（Recommended） | 无批准政策；License 保持 NOT VERIFIED；LIC-* 继续开放；不修改 deny.toml。 |
| [OR-D06](#or-d06) | 是否启动下一轮 scoped 技术验证 | **A** — 仅批准 scoped 证据计划，实际执行另行授权（Recommended） | 不启动新验证；所有缺口保持开放；按现有证据维持 NOT VERIFIED。 |
| [OR-D07](#or-d07) | 是否进入 Remediation Authorization 阶段 | **A** — 不进入 Remediation Authorization；保持 NOT AUTHORIZED（Recommended） | Remediation 保持 NOT AUTHORIZED；不启动修复；不关闭 Findings。 |
| [OR-D08](#or-d08) | Vendor 本地差异剩余风险是否接受 | **A** — 现在不接受 Vendor 本地差异剩余风险；保持开放并待 provenance follow-up（Recommended） | Vendor 风险保持开放；无风险接受；F-05/F-07/F-08/F-09 继续开放。 |
| [OR-D09](#or-d09) | 依赖升级/替换/去重/来源风险例外授权 | **A** — 不批准依赖升级/替换/去重/Vendor 同步或来源风险例外；保持现状（Recommended） | 无依赖变更/例外；不启动 VND-01/DEP-03；风险保持开放。 |
| [OR-D10](#or-d10) | GAP-21 与 Risk Dimension 是否关闭 | **A** — 保持 GAP-21 OPEN，所有维度不可关闭，Findings 全部开放（Recommended） | GAP-21 保持 OPEN；无维度关闭；Findings 开放。 |
| [OR-D11](#or-d11) | EC-01 8 个 Advisory Observation 的 triage 处置 | **A** — 保留为独立 Advisory Observation；仅在后续 scoped 工作做暴露/triage（Recommended） | 保留 8 个 Independent Advisory Observations；不新增 Finding 或修复；保持开放。 |
| [OR-D12](#or-d12) | Owner Review Accepted 的治理语义 | **A** — 确认审阅接受不等于风险接受、Finding 关闭或修复授权（Recommended） | 按未接受/未授权处理；所有状态保持开放。 |

## 3. 逐项决策

<a id="or-d01"></a>
### OR-D01 — D-04 审批状态矛盾与 D-04 assessment acceptance 处置

- **Decision ID**: `OR-D01`
- **当前状态**: `PENDING_OWNER_DECISION`
- **推荐选项**: `A`（仅为建议，不是批准）
- **背景与证据**: EC-01 initial README 第 27 行写 D-04: APPROVED，但 D-04 README §1 为 COMPLETED / PENDING OWNER REVIEW，D-04 owner-decisions OD-01 为待决定；无正式批准证据（EC-06 DISC-001）。
- **证据引用**: `docs/architecture-2.0/gap-21-ec-01/README.md:27-31`；`docs/architecture-2.0/gap-21-d04/README.md §1`；`docs/architecture-2.0/gap-21-d04/owner-decisions.md §OD-01/§决策汇总`；`docs/architecture-2.0/gap-21-ec-06/raw/discrepancy-register.json`
- **是否需要单独执行授权**: 否（如需实际修改历史文档则需另行授权；推荐仅发布独立 errata）
- **不决定的默认状态**: D-04 保持 COMPLETED / PENDING OWNER REVIEW；OD-01 待决；DISC-001 记录继续开放。
- **关联对象**: D-04 assessment, OD-01, DISC-001

| 选项 | 内容 | 影响/说明 | 推荐 |
|---|---|---|---|
| A | 确认 PENDING OWNER REVIEW，发布独立 errata（Recommended） | 确认 D-04 当前状态为 COMPLETED / PENDING OWNER REVIEW；以独立 errata 记录指出 EC-01 initial README 的 D-04: APPROVED 为错误；不修改历史文件。若 Owner 之后验收 D-04 assessment，另立记录且不视为风险接受。 | 是（仅建议） |
| B | 现在另行验收 D-04 assessment | Owner 以独立决定接受 D-04 评估作为基线；仍需 errata 纠正 EC-01 initial 记录；验收不等于风险接受、Finding 关闭或修复授权。 | 否 |
| C | 维持矛盾不处理 | 不发布 errata；D-04 保持 PENDING OWNER REVIEW；引用时需人工说明冲突。 | 否 |

**推荐理由**: A 保留 D-04 的权威当前状态与审计链，同时用独立 errata 消除记录歧义；不在没有证据的情况下推定批准。

**决策影响**: D-04 保持 PENDING OWNER REVIEW、OD-01 待决；EC-01 initial 原文不改；errata 需后续批准发布。

<a id="or-d02"></a>
### OR-D02 — EC-04 build-dependency edge 统计矛盾处置

- **Decision ID**: `OR-D02`
- **当前状态**: `PENDING_OWNER_DECISION`
- **推荐选项**: `A`（仅为建议，不是批准）
- **背景与证据**: EC-04 raw/build-script-inventory.json 顶层 summary.declared_build_dependency_edges=4，与同文件 by_workspace（30+3+23+36=92）、raw/build-dependency-inventory.json 的数组计数（92 declared、87 resolved）及文档的 92/87 矛盾（EC-06 DISC-002）。现有证据不能为 4 建立合法统计维度。
- **证据引用**: `docs/architecture-2.0/gap-21-ec-04/raw/build-script-inventory.json summary`；`docs/architecture-2.0/gap-21-ec-04/raw/build-dependency-inventory.json`；`docs/architecture-2.0/gap-21-ec-04/build-dependency-analysis.md §1-§2/§4`；`docs/architecture-2.0/gap-21-ec-04/build-script-inventory.md §4`；`docs/architecture-2.0/gap-21-ec-06/raw/discrepancy-register.json`
- **是否需要单独执行授权**: 更正记录本身为文档治理决定；修改 raw JSON 或生成器需另行授权
- **不决定的默认状态**: DISC-002 保持未裁决；文档使用 92/87，raw 4 作为矛盾记录保留。
- **关联对象**: EC04-F-01, DISC-002

| 选项 | 内容 | 影响/说明 | 推荐 |
|---|---|---|---|
| A | 接受独立更正记录：92 declared / 87 resolved（Recommended） | 保留 raw 顶层 4 作为原始记录，发布独立更正记录，说明 canonical 计数来自 manifest 数组：declared 30/3/23/36=92，resolved 28/3/21/35=87；不直接修改 raw JSON。 | 是（仅建议） |
| B | 保留 4 为权威值 | 以 4 为 declared edge 总数；现有数组和文档均不支持，会造成与 92 的更大矛盾。 | 否 |
| C | 不裁决，继续 UNRESOLVED | 保留 4 与 92 同时存在且不发布更正；引用 EC-04 数字时需人工说明。 | 否 |

**推荐理由**: A 给出可独立复核的 canonical 计数，并保留原始错误值以维持审计链；符合 EC-06 的更正建议，不修改历史 raw。

**决策影响**: DISC-002 可转为已记录更正建议；EC-04 raw 4 仍保留；后续修改生成器/原始 JSON 需单独授权。

<a id="or-d03"></a>
### OR-D03 — EC03-F-08 Vendor NOTICE/README mismatch 的处置方向

- **Decision ID**: `OR-D03`
- **当前状态**: `PENDING_OWNER_DECISION`
- **推荐选项**: `A`（仅为建议，不是批准）
- **背景与证据**: crates/vendor/floem-winit/NOTICE.md 称变更限于 set_on_open_url/share 且 otherwise byte-identical，但实际有 24 modified（10 substantive/other）及 2 added；crates/vendor/floom-winit-ohos/NOTICE.md 称 two renames/no logic change，但实际有 6 modified tracked files（4 substantive）及 ignored Cargo.lock。EC03-F-08 = MISMATCH；不是恶意性结论。
- **证据引用**: `crates/vendor/floem-winit/NOTICE.md`；`crates/vendor/floom-winit-ohos/NOTICE.md`；`docs/architecture-2.0/gap-21-ec-03/vendor-provenance.md §1-§3`；`docs/architecture-2.0/gap-21-ec-03/findings.md EC03-F-05/F-07/F-08/F-09`；`docs/architecture-2.0/gap-21-ec-06/raw/discrepancy-register.json`
- **是否需要单独执行授权**: 是：follow-up 执行、Vendor/NOTICE 修改或来源调查均需单独授权
- **不决定的默认状态**: 保留 MISMATCH；不启动 follow-up；不修改 Vendor；Vendor 来源缺口继续开放。
- **关联对象**: EC03-F-05, EC03-F-07, EC03-F-08, EC03-F-09, DISC-003

| 选项 | 内容 | 影响/说明 | 推荐 |
|---|---|---|---|
| A | 保留 MISMATCH，将 Vendor provenance follow-up 列为后续授权候选（Recommended） | 保留 MISMATCH 和开放 Finding；建议后续单独编制范围受限的 Vendor provenance follow-up（来源、作者、rationale、ignored artifacts、NOTICE 更正），本轮不执行、不修改 Vendor。 | 是（仅建议） |
| B | 保留 MISMATCH，但不设 follow-up | 记录 mismatch 并保持开放；不计划进一步 Vendor 来源调查；Vendor 缺口持续存在。 | 否 |
| C | 按文档笔误处理并降低/关闭 | 把 mismatch 视为无实质问题；与观察事实和 F-05/F-07/F-09 缺口不符，现有证据不支持。 | 否 |

**推荐理由**: A 保留明确事实（MISMATCH）并避免把文档声明当成来源验证；将 follow-up 作为候选而非自动执行，符合本轮边界。

**决策影响**: F-08 保持 MISMATCH；Vendor 相关 Findings 保持开放；任何 follow-up 或 Vendor/NOTICE 修改需后续授权。

<a id="or-d04"></a>
### OR-D04 — EC03-F-07 exact clean VCS revision 的后续证据需求

- **Decision ID**: `OR-D04`
- **当前状态**: `PENDING_OWNER_DECISION`
- **推荐选项**: `A`（仅为建议，不是批准）
- **背景与证据**: tgui-winit-ohos 0.4.11 的 .cargo_vcs_info.json 指向 commit 5ade05c042e0139693d80d31c4d8fd823aa41674 但 dirty=true；GitHub commit tree c156212d4c9a2f0dbe57251bbe1c91d37d6a0432 与 published crate 存在差异，且无 clean 0.4.11 tag；F-07 = NOT VERIFIED。
- **证据引用**: `docs/architecture-2.0/gap-21-ec-03/vendor-provenance.md §2`；`docs/architecture-2.0/gap-21-ec-03/findings.md EC03-F-07`；`docs/architecture-2.0/gap-21-ec-06/raw/findings-register.json`
- **是否需要单独执行授权**: 是：后续 clean VCS 证据采集需单独授权（可能涉及访问上游/仓库元数据）
- **不决定的默认状态**: F-07 保持 NOT VERIFIED；不启动新取证。
- **关联对象**: EC03-F-07, EC03-F-06

| 选项 | 内容 | 影响/说明 | 推荐 |
|---|---|---|---|
| A | 保持 NOT VERIFIED，并纳入后续 Vendor provenance 证据需求（Recommended） | 明确记录 F-07 仍未解决；将其列入后续 scoped Vendor provenance follow-up；不以 published crate checksum 或 0.4.11 发布物替代 clean VCS 证据。 | 是（仅建议） |
| B | 以 published crate 0.4.11 checksum 作为 clean VCS 替代 | 将 F-06 checksum 匹配当作 clean VCS；证据边界不支持（checksum 仅证明发布物完整性）。 | 否 |
| C | 保持 NOT VERIFIED，不设后续证据需求 | 保留开放但不再计划补证；F-07 持续未解决。 | 否 |

**推荐理由**: A 保留 F-07 的精确未决事实和单独证据需求；不把 checksum 与 VCS 来源混同，符合 EC-03/EC-06 边界。

**决策影响**: F-07 保持 NOT VERIFIED；后续 only-scoped follow-up 需执行授权；不进行 Vendor/依赖修改。

<a id="or-d05"></a>
### OR-D05 — License policy 与 license-file/来源内容验证范围

- **Decision ID**: `OR-D05`
- **当前状态**: `PENDING_OWNER_DECISION`
- **推荐选项**: `A`（仅为建议，不是批准）
- **背景与证据**: EC-02 有 1,279 metadata packages，47 SPDX_INVALID（仅结构分类），1,232 valid expressions；无 Owner-approved license policy，Root deny.toml 仅 unapproved baseline/diagnostic；license-file 内容、Git/Path/Vendor 与法律兼容性未验证；LIC-* 全部 NOT VERIFIED。
- **证据引用**: `docs/architecture-2.0/gap-21-ec-02/README.md`；`docs/architecture-2.0/gap-21-ec-02/evidence-index.md`；`docs/architecture-2.0/gap-21-ec-02/raw/*`；`docs/architecture-2.0/gap-21-d03/license-compliance.md`；`docs/architecture-2.0/gap-21-d04/owner-decisions.md OD-03`
- **是否需要单独执行授权**: 是：后续扫描、文件内容/法务验证或 deny.toml 修改均需单独授权
- **不决定的默认状态**: 无批准政策；License 保持 NOT VERIFIED；LIC-* 继续开放；不修改 deny.toml。
- **关联对象**: LIC-ROOT-01, LIC-UI-01, LIC-EDITOR-01, LIC-PLUGINS-01

| 选项 | 内容 | 影响/说明 | 推荐 |
|---|---|---|---|
| A | 批准先制定许可证政策范围与文件/来源验证计划，后续另行授权执行（Recommended） | 明确政策范围、SPDX_INVALID/复合表达式处理、license-file 内容与 Git/Path/Vendor 法律复核计划；仅计划准备，不执行扫描/法律结论，不修改 deny.toml。 | 是（仅建议） |
| B | 暂缓 license 工作，保持 NOT VERIFIED | 不制定政策/验证计划；接受当前开放的许可证缺口（不是风险接受，只是暂缓）。 | 否 |
| C | 以现有 metadata 诊断作为合规结论 | 把 SPDX/list 诊断当作 license compliance 结论；现有证据明确不支持（无政策、无文件内容/法律验证）。 | 否 |

**推荐理由**: A 在不宣称合规的前提下建立可批准的政策与验证范围，符合 EC-02 缺口和 D-04 OD-03 的建议；避免把 SPDX_INVALID 直接当违规。

**决策影响**: License 维度保持 NOT VERIFIED；LIC-* 继续 Unknown/PX；计划/任何后续验证需单独授权。

<a id="or-d06"></a>
### OR-D06 — 是否启动下一轮 scoped 技术验证

- **Decision ID**: `OR-D06`
- **当前状态**: `PENDING_OWNER_DECISION`
- **推荐选项**: `A`（仅为建议，不是批准）
- **背景与证据**: 剩余关键缺口包括 F-07 clean VCS、License policy/file content、EC-04 camera/webview native SDK 及其他 target/link/syscall、EC-01 yanked/non-Registry/exposure、Vendor delta/ignored artifacts、EC-05 activation/runtime；当前本轮没有新扫描/构建/联网授权。
- **证据引用**: `docs/architecture-2.0/gap-21-owner-review/remaining-evidence-gaps.md`；`docs/architecture-2.0/gap-21-ec-06/coverage-matrix.md`；`docs/architecture-2.0/gap-21-ec-06/unresolved-items.md`；`docs/architecture-2.0/gap-21-d04/owner-decisions.md OD-02..OD-07`
- **是否需要单独执行授权**: 是：任何扫描、下载、构建、联网、文件内容验证、native SDK 或 syscall 执行均需单独授权
- **不决定的默认状态**: 不启动新验证；所有缺口保持开放；按现有证据维持 NOT VERIFIED。
- **关联对象**: EC03-F-07, EC03-F-08, EC04-F-05, SEC-*, LIC-*

| 选项 | 内容 | 影响/说明 | 推荐 |
|---|---|---|---|
| A | 仅批准 scoped 证据计划，实际执行另行授权（Recommended） | 为上述关键缺口制定范围、工具/数据源、权限、输出位置和失败处理计划；明确不进入 remediation、不修改源码/lockfile/Vendor、不启动 PoC；实际执行前再逐项授权。 | 是（仅建议） |
| B | 暂不启动任何新验证 | 保持所有 Finding 开放；无新证据；缺口持续存在，但无本轮执行风险。 | 否 |
| C | 一次性授权全部扫描/跨平台构建/联网取证 | 范围过宽，包含未授权的 build、安装、网络与可能的修复/副作用风险；当前证据治理下不建议。 | 否 |

**推荐理由**: A 允许在明确边界下规划优先缺口，同时保持“先授权、后执行”的治理分离；避免为完成率把所有 Unknown 自动转成扫描。

**决策影响**: 无新执行；风险保持开放；获取计划不授权扫描/构建；后续执行需逐项 Owner 授权。

<a id="or-d07"></a>
### OR-D07 — 是否进入 Remediation Authorization 阶段

- **Decision ID**: `OR-D07`
- **当前状态**: `PENDING_OWNER_DECISION`
- **推荐选项**: `A`（仅为建议，不是批准）
- **背景与证据**: 当前 Technical Coverage NOT VERIFIED，40 Findings Unknown/PX，三项矛盾未全部处置，无 approved remediation plan；D-02 要求 remediation stage separation 与独立授权。
- **证据引用**: `docs/architecture-2.0/gap-21-owner-review/remediation-authorization-boundary.md`；`docs/architecture-2.0/gap-21-d04/owner-decisions.md OD-02..OD-07`；`docs/architecture-2.0/gap-21-d02-owner-decision-record.md §4.8`
- **是否需要单独执行授权**: 是：任何未来 remediation 均需独立授权与计划
- **不决定的默认状态**: Remediation 保持 NOT AUTHORIZED；不启动修复；不关闭 Findings。
- **关联对象**: all-open-findings, GAP-21

| 选项 | 内容 | 影响/说明 | 推荐 |
|---|---|---|---|
| A | 不进入 Remediation Authorization；保持 NOT AUTHORIZED（Recommended） | 先完成 Owner 对证据缺口、记录更正和风险处置的决定；如未来进入 remediation，需独立计划、范围、测试/回滚和 Owner 明确授权。 | 是（仅建议） |
| B | 现在进入 remediation 阶段并接受候选修复 | 在当前证据缺口和未批准计划下启动修复；与 D-02 stage separation 和治理状态不符，风险高。 | 否 |
| C | 授权 blanket 修复/升级/替换/去重 | 一次性授权依赖、Vendor 或源码变更；缺少具体计划、测试、影响评估，不是可接受的当前选项。 | 否 |

**推荐理由**: A 维持风险与修复阶段的隔离，避免在 Unknown 未处置前引入新的修改风险；符合 D-02 的 stage separation。

**决策影响**: Remediation 继续保持 NOT AUTHORIZED；无源码/依赖/Vendor 修改；风险继续开放。

<a id="or-d08"></a>
### OR-D08 — Vendor 本地差异剩余风险是否接受

- **Decision ID**: `OR-D08`
- **当前状态**: `PENDING_OWNER_DECISION`
- **推荐选项**: `A`（仅为建议，不是批准）
- **背景与证据**: Vendor 本地差异（floem-winit 24 modified/2 added；floom-winit-ohos 6 modified tracked + ignored Cargo.lock/target）尚未完成 provenance/作者/rationale 验证，F-07 NOT VERIFIED、F-08 MISMATCH、F-05/F-09 PARTIAL。现有证据不证明恶意，但也不证明完整来源完整性。
- **证据引用**: `docs/architecture-2.0/gap-21-ec-03/vendor-provenance.md`；`docs/architecture-2.0/gap-21-ec-03/findings.md`；`docs/architecture-2.0/gap-21-owner-review/unresolved-risks.md`；`docs/architecture-2.0/gap-21-d02-owner-decision-record.md §4.7`
- **是否需要单独执行授权**: 是：risk acceptance 本身需独立 Owner 记录；Vendor 修改需另一独立授权
- **不决定的默认状态**: Vendor 风险保持开放；无风险接受；F-05/F-07/F-08/F-09 继续开放。
- **关联对象**: EC03-F-05, EC03-F-07, EC03-F-08, EC03-F-09

| 选项 | 内容 | 影响/说明 | 推荐 |
|---|---|---|---|
| A | 现在不接受 Vendor 本地差异剩余风险；保持开放并待 provenance follow-up（Recommended） | 不记录风险接受；F-05/F-07/F-08/F-09 保持开放；如未来要接受，必须按 D-02 记录范围、理由、控制/期限、责任人和复核条件。 | 是（仅建议） |
| B | 现在显式接受 Vendor 本地差异剩余风险 | Owner 可作明确风险接受记录（非 Finding 关闭、非修复授权）；但当前证据不足以支持推荐这一选项，且不应视为已批准。 | 否 |
| C | 暂缓接受/拒绝决定 | 保持开放但未作明确风险接受；与 A 的实际风险状态相同，但缺少本次明确处置记录。 | 否 |

**推荐理由**: A 避免在未完成来源验证时把未知 vendor delta 转为已接受风险；与 D-02 Owner-only acceptance 和目前证据缺口一致。

**决策影响**: Vendor 风险保持开放；无风险接受记录；不修改 Vendor/NOTICE；后续 follow-up 需授权。

<a id="or-d09"></a>
### OR-D09 — 依赖升级/替换/去重/来源风险例外授权

- **Decision ID**: `OR-D09`
- **当前状态**: `PENDING_OWNER_DECISION`
- **推荐选项**: `A`（仅为建议，不是批准）
- **背景与证据**: EC-01 有 8 个 advisory（4 affected packages）但运行时暴露未证明；EC-05 有 76 duplicate groups / 2 multi-source；当前无 remediation plan 或依赖变更授权，禁止自动启动 VND-01/DEP-03。
- **证据引用**: `docs/architecture-2.0/gap-21-ec-01/continuation-01-cargo-audit-0.23.0/advisory-findings.md`；`docs/architecture-2.0/gap-21-ec-05/findings.md`；`docs/architecture-2.0/gap-21-owner-review/remediation-authorization-boundary.md`；`docs/architecture-2.0/gap-21-d02-owner-decision-record.md §4.7-§4.8`
- **是否需要单独执行授权**: 是：任何依赖/Vendor 变更或风险例外需独立 Owner 授权
- **不决定的默认状态**: 无依赖变更/例外；不启动 VND-01/DEP-03；风险保持开放。
- **关联对象**: SEC-*, EC01-ADV-*, DUP-*, EC05-F-*

| 选项 | 内容 | 影响/说明 | 推荐 |
|---|---|---|---|
| A | 不批准依赖升级/替换/去重/Vendor 同步或来源风险例外；保持现状（Recommended） | 不在当前阶段执行依赖变更或风险例外；不启动 VND-01/DEP-03；EC-05 作为静态上下文证据保留，待后续治理决定。 | 是（仅建议） |
| B | 未来仅在具体计划与测试授权后考虑定向依赖升级/替换 | 针对 8 advisories 或 dpi/重复依赖的具体变更需先有范围、版本、测试、回滚、影响计划和独立授权；当前不执行。 | 否 |
| C | 现在接受依赖来源风险作为例外 | 在没有完成暴露/影响/政策评估时接受风险；当前证据不足且会跳过 D-02 要求。 | 否 |

**推荐理由**: A 保持依赖/lockfile/vendor 不变，等待证据与治理决定；advisory 命中本身不等于已证明的可利用风险，也不授权自动修复。

**决策影响**: 无依赖/lockfile/Vendor 变更；VND-01/DEP-03 不启动；相关风险保持开放。

<a id="or-d10"></a>
### OR-D10 — GAP-21 与 Risk Dimension 是否关闭

- **Decision ID**: `OR-D10`
- **当前状态**: `PENDING_OWNER_DECISION`
- **推荐选项**: `A`（仅为建议，不是批准）
- **背景与证据**: 所有五个 Risk Dimension 均有未验证项/开放 Findings；GAP-21 技术覆盖仍 NOT VERIFIED；无风险接受记录。EC-06/OR-01 只核对证据，不作关闭。
- **证据引用**: `docs/architecture-2.0/gap-21-owner-review/coverage-status.md`；`docs/architecture-2.0/gap-21-ec-06/coverage-matrix.md`；`docs/architecture-2.0/gap-21-d02-owner-decision-record.md §4.3/§4.8`
- **是否需要单独执行授权**: 否（关闭决定本身需 Owner 明确；但本阶段不建议关闭）
- **不决定的默认状态**: GAP-21 保持 OPEN；无维度关闭；Findings 开放。
- **关联对象**: all-open-findings, GAP-21

| 选项 | 内容 | 影响/说明 | 推荐 |
|---|---|---|---|
| A | 保持 GAP-21 OPEN，所有维度不可关闭，Findings 全部开放（Recommended） | 确认当前证据不足以关闭任何 Risk Dimension 或 GAP-21；保留 40 个 Findings 与 8 个 Advisories；待后续授权与证据。 | 是（仅建议） |
| B | 关闭部分维度 | 基于部分已验证事实关闭某一风险维度；但每个维度都仍有未解决 Finding/缺口，现有证据不支持。 | 否 |
| C | 关闭 GAP-21 | 在 Technical Coverage NOT VERIFIED 且无风险接受/修复的情况下关闭；与现有事实不符。 | 否 |

**推荐理由**: A 与 EC-06/OR-01 覆盖结论一致；证据不足以支持任何关闭，不应把部分事实验证误作风险关闭。

**决策影响**: GAP-21 保持 OPEN；Technical Coverage NOT VERIFIED；所有 Finding/Advisory 开放。

<a id="or-d11"></a>
### OR-D11 — EC-01 8 个 Advisory Observation 的 triage 处置

- **Decision ID**: `OR-D11`
- **当前状态**: `PENDING_OWNER_DECISION`
- **推荐选项**: `A`（仅为建议，不是批准）
- **背景与证据**: EC-01 continuation-01 记录 8 个 RustSec vulnerability hits（Root 5、Plugins 3），覆盖 quick-xml/serde_json/zbus/zvariant；EC-01 未分配新 Finding ID；静态 reverse path 与 target/feature/runtime exploitability 未证明；yanked 覆盖不完整。
- **证据引用**: `docs/architecture-2.0/gap-21-ec-01/continuation-01-cargo-audit-0.23.0/advisory-findings.md`；`docs/architecture-2.0/gap-21-ec-01/continuation-01-cargo-audit-0.23.0/workspace-results.md`；`docs/architecture-2.0/gap-21-ec-06/raw/findings-register.json`；`docs/architecture-2.0/gap-21-owner-review/findings-final-register.md`
- **是否需要单独执行授权**: 是：后续 exposure/triage、扫描或修复均需单独授权
- **不决定的默认状态**: 保留 8 个 Independent Advisory Observations；不新增 Finding 或修复；保持开放。
- **关联对象**: EC01-ADV-01, EC01-ADV-02, EC01-ADV-03, EC01-ADV-04, EC01-ADV-05, EC01-ADV-06, EC01-ADV-07, EC01-ADV-08

| 选项 | 内容 | 影响/说明 | 推荐 |
|---|---|---|---|
| A | 保留为独立 Advisory Observation；仅在后续 scoped 工作做暴露/triage（Recommended） | 不将 8 个 advisory 改写为 8 个新 Finding；保留 RustSec ID/CVSS/patched range；若未来授权，再做 target/feature/runtime 暴露与修复选项分析。 | 是（仅建议） |
| B | 现在把 8 个 advisory 转成 8 个新 Finding | 新增 Finding ID 并纳入风险登记；EC-01/EC-06 已有边界说明未这样做，需额外依据与治理决定。 | 否 |
| C | 视为已处置并关闭 | 将 advisory 观察视为已解决或无风险；运行时暴露未验证，现有证据不支持。 | 否 |

**推荐理由**: A 保持 EC-01 与 EC-06 的独立观察边界和审计连续性，同时为后续 triage 留出明确入口；不把 advisory 自动等同于新 Finding 或已证明可利用。

**决策影响**: 8 个 Advisory Observations 保持开放；无新 Finding ID；无修复/升级；后续 triage 需单独授权。

<a id="or-d12"></a>
### OR-D12 — Owner Review Accepted 的治理语义

- **Decision ID**: `OR-D12`
- **当前状态**: `PENDING_OWNER_DECISION`
- **推荐选项**: `A`（仅为建议，不是批准）
- **背景与证据**: 本审阅包可能被 Owner 记录为已接受（Owner Review Accepted），但 D-02 与任务要求明确区分审阅接受、风险接受、Finding 关闭与修复授权。
- **证据引用**: `docs/architecture-2.0/gap-21-owner-review/remediation-authorization-boundary.md §3-§4`；`docs/architecture-2.0/gap-21-d02-owner-decision-record.md §4.7-§4.8`；`docs/architecture-2.0/gap-21-d04/owner-decisions.md`
- **是否需要单独执行授权**: 否（明确语义边界即可；实际风险接受/修复仍需各自独立授权）
- **不决定的默认状态**: 按未接受/未授权处理；所有状态保持开放。
- **关联对象**: GAP-21, all-open-findings

| 选项 | 内容 | 影响/说明 | 推荐 |
|---|---|---|---|
| A | 确认审阅接受不等于风险接受、Finding 关闭或修复授权（Recommended） | OR-01 审阅包接受仅作为当前评估/决策输入记录；风险接受必须单独按 D-02 记录；remediation 需独立计划和授权。 | 是（仅建议） |
| B | 将接受审阅包视为对全部 Findings 的风险接受 | 跳过 D-02 的显式风险接受要求；与当前 40 个 Unknown/PX 和缺口不符。 | 否 |
| C | 将接受审阅包视为 remediation 授权 | 直接修改源码/依赖/Vendor；违反 stage separation 与本轮只读边界。 | 否 |

**推荐理由**: A 保持治理语义清晰，防止接受决策包被误读为风险接受或自动修复授权；符合用户明确限制。

**决策影响**: 审阅接受可记录为治理动作，但不改变 GAP-21、Findings、风险接受或 Remediation 状态。

## 4. 最低限度的现状声明

在 Owner 对上述事项作出明确决定之前：
- D-04 保持 `COMPLETED / PENDING OWNER REVIEW`；DISC-001 继续是 `UNRESOLVED_DOCUMENTATION_CONFLICT`（D-04 状态以 D-04 文档为准）；
- EC-04 原始 `4` 保留，文档使用可复核的 92 declared / 87 resolved，DISC-002 仍待更正记录；
- EC03-F-08 保持 `MISMATCH`；Vendor 相关 Findings 保持开放，不修改 Vendor；
- 所有 40 Findings / 8 Advisories 保持开放；GAP-21 保持 `OPEN`；Technical Coverage 保持 `NOT VERIFIED`；Remediation `NOT AUTHORIZED`；
- 不启动 `VND-01`、`DEP-03`、`PoC-SUP-01`；不进行新扫描、构建、联网、依赖变更或修复。
