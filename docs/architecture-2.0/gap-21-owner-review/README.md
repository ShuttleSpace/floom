# GAP-21 OR-01 — Final Owner Review & Disposition Package

> **文档状态**：`COMPLETED / PENDING OWNER DECISION`  
> **任务类型**：只读证据复核与 Owner 决策材料，不执行新扫描、构建、测试、PoC、联网取证或修复。  
> **Baseline**：branch `main`，HEAD `4bec0234eecf9409fd9121a37de61336c275375e`  
> **当前治理状态**：GAP-21 `OPEN`；Technical Coverage `NOT VERIFIED`；Remediation `NOT AUTHORIZED`；PoC-SUP-01 `NOT AUTHORIZED`

## 1. 结论摘要

1. GAP-21 已获得可复核的基线、来源、安全公告、许可证元数据、来源完整性、构建期静态证据和重复依赖上下文证据；但没有任何技术维度已具备关闭条件。详见 [coverage-status.md](coverage-status.md) 与 [final-evidence-assessment.md](final-evidence-assessment.md)。
2. EC-06 确认的三项矛盾均为**现有证据记录中的真实矛盾**，其中两项是文档/状态记录矛盾，一项是 Vendor NOTICE/README 与观察到的本地文件差异不符：
   - **DISC-001**：EC-01 initial README 的 `D-04: APPROVED` 与 D-04 的 `PENDING OWNER REVIEW` / OD-01 pending 冲突。缺少正式批准证据，唯一有证据支持的当前状态是 **PENDING OWNER REVIEW**。见 [discrepancy-disposition.md](discrepancy-disposition.md#disc-001)。
   - **DISC-002**：EC-04 `raw/build-script-inventory.json` 顶层 `summary.declared_build_dependency_edges = 4` 与同一文件的各 Workspace 合计、`raw/build-dependency-inventory.json` 的数组计数及文档的 `92` 冲突。数组直接计数支持 **92 declared / 87 resolved**；`4` 无可用统计口径依据，建议作为记录错误保留原始值并以更正记录处理。见 [discrepancy-disposition.md](discrepancy-disposition.md#disc-002)。
   - **DISC-003**：`crates/vendor/floem-winit/NOTICE.md` 与 `crates/vendor/floom-winit-ohos/NOTICE.md` 的本地差异声明与观察到的文件差异不符。保留 `EC03-F-08 = MISMATCH`；该差异是文档/来源记录不准确，不足以证明恶意，也不构成已完成的来源完整性验证。见 [discrepancy-disposition.md](discrepancy-disposition.md#disc-003)。
3. 最终 Findings 索引保留 EC-06 的 **48 条记录**：20 条 D-03/D-04 历史 Finding、20 条 EC-03/EC-04/EC-05 新 Finding、8 条 EC-01 Advisory Observation。40 条 Finding 全部保持 `Unknown / PX`；8 条 Advisory Observation 不被改写成 8 个新 Finding。见 [findings-final-register.md](findings-final-register.md) 与 [raw/findings-register.json](raw/findings-register.json)。
4. 当前不允许将“建议修复”视为修复授权，不允许将“Owner Review Accepted”视为风险接受。所有需要 Owner 单独决定的事项见 [owner-decision-matrix.md](owner-decision-matrix.md)。

## 2. 证据基线与完整性

- 输入证据目录：`docs/architecture-2.0/gap-21-{d03,d04,ec-01,ec-02,ec-03,ec-04,ec-05,ec-06}` 及 D-01/D-02 文档。
- 历史证据共 252 个文件；EC-06 共 15 个文件；OR-01 开始时全部可读，无缺失输入。EC-06 manifest 已验证 `OK`（252 个历史文件），OR-01 自身 manifest 见 [raw/evidence-manifest.sha256](raw/evidence-manifest.sha256)。
- 四个受控 Workspace 与四个 lockfile 的身份、哈希与前序阶段一致：
  - `Cargo.lock`：`5516705366e67feec6f71ec7e803822fa80fe3dd50d0f07a6ec182704825654d`（498 entries）
  - `crates/ecosystem/floom-ui/Cargo.lock`：`4f7657087a29dc38ef0d60119cbcedd966abbad2c05eb5a68502f02fe7cafe26`（133 entries）
  - `crates/ecosystem/floom-editor/Cargo.lock`：`edb0f50d21a6b6328b07350fc19584cf69f26fd5886edb65086af391d0ab0afd`（378 entries）
  - `crates/ecosystem/plugins/Cargo.lock`：`1730aa9fef1943b607e01afb78c7fe105b76cf4a5ce2cc525f8ec2a9baae57e5`（271 entries）
- D-01 基线为 `de00215663f159532108c385157f658c8869d0b0`，D-02 为 `78b9407fbcdf638da7ee88efe22b317c3e9d7dcc`，D-03～EC-06 均为 `4bec0234eecf9409fd9121a37de61336c275375e`。不同阶段 HEAD 的记录属于历史基线，不能混为同一快照。详见 [raw/baseline.json](raw/baseline.json)。
- OR-01 开始时 `git status --short --branch` 仅显示既有未跟踪证据目录；未发现 tracked 修改。OR-01 只新增 `docs/architecture-2.0/gap-21-owner-review/`，不修改历史文件，不执行 Git commit/push/fetch/merge/rebase。

## 3. 三项矛盾处置摘要

| ID | 原始矛盾 | 权威证据 | 建议当前状态 | 是否需要后续文档更正 | 关联决策 |
|---|---|---|---|---|---|
| DISC-001 | EC-01 initial README 写 `D-04: APPROVED` | D-04 README 与 `owner-decisions.md`：D-04 `COMPLETED / PENDING OWNER REVIEW`；OD-01 pending；未发现批准记录 | **PENDING OWNER REVIEW**；不得推定批准 | 需要独立 errata/更正记录；不修改原始 README | OR-D01 |
| DISC-002 | EC-04 raw 顶层 scalar `4` vs Workspace map/文档 `92` | 同文件 `by_workspace` 为 30+3+23+36=92；`build-dependency-inventory.json` 数组计数为 92 declared、87 resolved；各文档采用 92/87 | **以 92 declared / 87 resolved 为可复核计数**；`4` 保留为原始记录错误 | 需要独立更正记录保留原始值与正确值；不直接修改 raw JSON | OR-D02 |
| DISC-003 | Vendor NOTICE/README 声称与观察到的本地 delta 不符 | `crates/vendor/floem-winit/NOTICE.md`、`crates/vendor/floom-winit-ohos/NOTICE.md`；`gap-21-ec-03/vendor-provenance.md`；`findings.md` F-08 | **EC03-F-08 = MISMATCH**；保留开放，不等于已恶意或已修复 | 需要 Owner 决定是否启动单独的 Vendor provenance follow-up；本轮不改 Vendor 文件 | OR-D03 |

> DISC-002 说明：可追溯的 declared 计数是 **92**（30 + 3 + 23 + 36），resolved 计数是 **87**（28 + 3 + 21 + 35）。`4` 无证据支持为另一个合法维度，故不得把 `4` 当作正确统计值。详细证据和更正建议见 [discrepancy-disposition.md](discrepancy-disposition.md)。

## 4. 证据概况与仍不完整的部分

| 阶段/维度 | 已有可靠证据（摘要） | 仍不完整的关键部分 | 当前状态 |
|---|---|---|---|
| D-01 / D-02 | 4 Workspace、86 members、4 locks、13 current vendor packages、22 plugin build chains、25 extra workspace declarations；Approved policy 与 severity/priority 规则 | 基线/治理政策不构成技术验证 | APPROVED（治理） |
| D-03 / D-04 | 元数据 497/133/378/271；lock entries 498/133/378/271；20 条 Finding、0 confirmed risk；20 条 Unknown/PX | 所有维度的实际验证仍需 EC 轨道；OD-01 未完成 | D-04 COMPLETED / PENDING OWNER REVIEW |
| EC-01 Security | `cargo-audit 0.23.0` 对四 lockfile 的检查；8 个 vulnerability hits（4 个受影响 package）；630 个 yanked 检查 not-found errors；Registry-only advisory coverage | yanked 不完整；Git/Path/Vendor 未覆盖；目标/feature/运行时可利用性未证明；8 advisories 未成为新 Finding | PARTIALLY VERIFIED；SEC-* 保持 Unknown/PX |
| EC-02 License | 1,279 metadata packages；47 SPDX_INVALID（仅结构分类）；1,232 valid metadata expressions；deny.toml 未批准 | 无 Owner 批准的许可证政策；license-file 内容、Git/Path/Vendor 来源与法律兼容性未验证 | NOT VERIFIED；LIC-* 保持 Unknown/PX |
| EC-03 Source Integrity | Registry 688/688 archive+index match；Git 12 pinned clean；non-vendor Path 86；Vendor 13（12+1）；799 unique source packages | EC03-F-07 clean VCS 未确认；F-05/F-09 本地 delta、ignored artifacts；F-08 MISMATCH | PARTIALLY VERIFIED |
| EC-04 Build-time | 142 build-script、52 proc-macro packages；92 declared / 87 resolved build-dependency edges；4 host `cargo check` exit 0；camera/webview excluded | 只有 host check；其他 target/platform、完整链接/打包、运行时 syscall、native SDK 链与语义 review 未验证 | PARTIALLY VERIFIED |
| EC-05 Duplicate | 76 groups / 160 records / 40 unique names；74 multi-version；2 multi-source；40 target-conditioned items；6 findings | 实际 target/feature activation、build/runtime impact、dpi source equivalence、security/license impact 未验证 | PARTIALLY VERIFIED |

**结论**：GAP-21 仍存在 Technical Coverage 缺口；现有证据不足以关闭任何 Risk Dimension。没有任何 Finding 被 OR-01 关闭、合并、重编号或降级。完整逐项记录见 [final-evidence-assessment.md](final-evidence-assessment.md)、[remaining-evidence-gaps.md](remaining-evidence-gaps.md) 和 [findings-final-register.md](findings-final-register.md)。

## 5. Findings 与风险状态汇总

| 类别 | 数量 | 当前状态 | OR-01 处置 |
|---|---:|---|---|
| D-03/D-04 历史 Finding | 20 | 全部 Unknown / PX；Security/License/Source/Build/Duplicate 各 4 | 保留原 ID 与历史状态；只登记最新证据状态及未解决缺口 |
| EC-03/EC-04/EC-05 新 Finding | 20 | 全部 Unknown / PX；EC03 9、EC04 5、EC05 6 | 保留原 ID；不关闭、不改级、不合并 |
| EC-01 Advisory Observation | 8 | 未分配新 Finding ID；记录 RustSec CVSS；登记为 PX 仅表示未分配 GAP 风险级别 | 作为独立 Advisory Observation 保留；不改成 8 个 Finding，不关闭 |
| **合计** | **48** | 40 Findings 全部 Unknown/PX + 8 Advisories | 全部仍需 Owner 决定后续处置或证据需求 |

已获得部分事实验证的条目（例如 EC03-F-01～04、F-06 和 EC04-F-01/F-02）仍不被 OR-01 关闭：已验证的是其**事实性证据**，不是风险接受或风险关闭。详见 [findings-final-register.md](findings-final-register.md)。

## 6. 后续优先级

### A. 必须补充的关键证据（需 Owner 授权后另行执行）

- `EC03-F-07`：`tgui-winit-ohos 0.4.11` 的精确、干净 VCS revision 仍未确认；不得用 `checksum match` 替代。
- `EC-02`：许可证政策、`license-file` 内容、Git/Path/Vendor 来源及法律兼容性验证。
- `EC-04`：`camera`/`webview` native SDK build chain、其他 target/platform、完整 link/package、运行时 syscall 跟踪。
- `EC-01`：yanked 检查补全与非 Registry 覆盖；advisory 的实际暴露/ runtime/ target/ feature 评估。
- `EC-03`：Vendor 本地 delta、忽略的 `Cargo.lock`/generated artifacts、F-08 文档差异的来源与说明。

### B. 需要专项 Owner 决策

- 是否确认 D-04 当前 `PENDING OWNER REVIEW`，以及是否另行记录 D-04 assessment acceptance（不等于风险接受）。
- EC-04 统计矛盾是否按独立更正记录处理（保留原始 `4`，记录 canonical 92/87）。
- 是否保留 EC03-F-08 `MISMATCH` 并启动单独 Vendor provenance follow-up；是否接受 Vendor 本地差异的剩余风险（当前不建议接受）。
- 许可证政策范围、后续证据补全、是否进入下一轮 scoped technical verification。
- 是否进入 Remediation Authorization（当前不建议且未授权）；是否批准依赖升级/替换/Vendor 修复（当前未授权）。

### C. 可暂缓的工作

- EC-05 的实际 target/feature activation 与 runtime 影响分析，可在依赖/构建证据和治理边界明确后再做。
- 许可证策略中的 allow/deny/例外调整应在本轮政策范围确认之后再讨论。
- Vendor 文件编辑、依赖升级/去重、`VND-01`、`DEP-03`、`PoC-SUP-01` 均不得由本包自动启动。

## 7. 完成标准对照

1. **已获得哪些可靠证据？** 见 §2、§4 与 [final-evidence-assessment.md](final-evidence-assessment.md)：4 lockfiles 哈希未变；Registry 688/688、Git 12、Path 86、Vendor 13 的来源证据；1,279 metadata packages 与 47 SPDX_INVALID 结构分类；142 build-script/52 proc-macro 静态清单；92 declared/87 resolved edges；76 duplicate groups 等。
2. **哪些证据仍不完整？** 见 [remaining-evidence-gaps.md](remaining-evidence-gaps.md)：F-07 clean VCS、License policy/file-content、native SDK build chain、yanked/non-Registry、Vendor delta/ignored artifacts、duplicate activation/runtime 等。
3. **哪些 Findings 仍为 Unknown / PX？** 全部 40 个 Finding（20 历史 + 20 EC 新）均保持 `Unknown / PX`；8 个 Advisory 保留为独立观察，不分配新 Finding ID。见 §5 和 [raw/findings-register.json](raw/findings-register.json)。
4. **哪些差异属于记录错误，哪些属于真实技术缺口？** DISC-001 与 DISC-002 属于可定位的证据记录/统计矛盾（记录错误，需更正记录）；DISC-003 是 Vendor 文档与观察事实的真实 mismatch，并伴随 F-05/F-07/F-09 的技术来源完整性缺口。见 [discrepancy-disposition.md](discrepancy-disposition.md)。
5. **是否有足够证据关闭任一 Risk Dimension？** 没有。Security、License、Source Integrity、Build-time、Duplicate Dependency 均不具备关闭条件；详见 [coverage-status.md](coverage-status.md)。
6. **哪些事项需要 Owner 单独授权？** 见 [owner-decision-matrix.md](owner-decision-matrix.md)：OR-D01～OR-D12，包括 D-04 状态、EC-04 更正、F-08 follow-up、F-07 证据、license policy、下一轮 scoped verification、remediation、Vendor risk、dependency change/exception、GAP-21 closure、advisory triage 及 review-acceptance 边界。
7. **不采取行动时哪些风险继续保持开放？** GAP-21、Technical Coverage、40 个 Findings、8 个 Advisory Observation、Vendor 本地 delta、License 法律兼容性、native SDK build chain、duplicate runtime/activation 与依赖来源风险均继续开放；不存在已记录的风险接受。见 [unresolved-risks.md](unresolved-risks.md) 与 [remediation-authorization-boundary.md](remediation-authorization-boundary.md)。

## 8. 交付物

| 文件 | 用途 |
|---|---|
| [README.md](README.md) | 本总览与最终建议 |
| [final-evidence-assessment.md](final-evidence-assessment.md) | 全部现有证据的最终评估 |
| [discrepancy-disposition.md](discrepancy-disposition.md) | EC-06 三项已确认矛盾逐项处置建议 |
| [findings-final-register.md](findings-final-register.md) | 48 条 Finding/Advisory 最终决策索引 |
| [unresolved-risks.md](unresolved-risks.md) | 仍开放风险的汇总与不行动后果 |
| [remaining-evidence-gaps.md](remaining-evidence-gaps.md) | 按优先级的证据缺口清单 |
| [remediation-authorization-boundary.md](remediation-authorization-boundary.md) | 风险处理、风险接受、修复授权、技术验证的边界 |
| [owner-decision-matrix.md](owner-decision-matrix.md) | 可逐项批准/拒绝的 Owner 决策矩阵 |
| [coverage-status.md](coverage-status.md) | 各 Risk Dimension 覆盖状态与可否关闭结论 |
| [raw/baseline.json](raw/baseline.json) | OR-01 基线快照（机器可读） |
| [raw/evidence-reference-index.json](raw/evidence-reference-index.json) | 关键结论的证据引用索引 |
| [raw/findings-register.json](raw/findings-register.json) | 最终 Findings register（机器可读） |
| [raw/decision-matrix.json](raw/decision-matrix.json) | Owner 决策矩阵（机器可读） |
| [raw/evidence-manifest.sha256](raw/evidence-manifest.sha256) | 全部输入证据与 OR-01 文档的 SHA-256 清单 |

## 9. 边界声明

本轮没有执行新的 `cargo audit`、`cargo deny`、依赖解析、下载、build、test、benchmark、PoC、联网取证或源码/manifest/lockfile/config/CI/script 修改；没有修改 D-01～EC-06 历史证据；没有执行 Git 写操作。建议的更正、验证和修复均需 Owner 按 [owner-decision-matrix.md](owner-decision-matrix.md) 另行决定；任何建议都不构成本轮的授权或风险接受。
