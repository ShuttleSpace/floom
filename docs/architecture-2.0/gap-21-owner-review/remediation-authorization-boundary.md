# OR-01 — Remediation Authorization Boundary

> 本文件明确四件事的边界：**技术验证/证据采集**、**风险处理建议**、**风险接受**、**修复授权**。OR-01 只进行只读复核和文档产出；任何后续动作均须 Owner 在独立决策中明确授权。

## 1. 四个概念不得混同

| 概念 | 含义 | 当前状态 | 必要形式 |
|---|---|---|---|
| 技术验证 / 证据采集 | 只读扫描、源码/依赖检查、受控 build/test（若另行授权）以补足事实 | EC-01～EC-06 的历史工作已按其原有范围完成；OR-01 不启动新工作；后续缺口见 [remaining-evidence-gaps.md](remaining-evidence-gaps.md) | 明确范围、工具/数据源、权限、输出位置、失败处理和 Owner 授权 |
| 风险处理建议 | 提出 RM/控制/补救候选（如 RM-01）或修复建议 | 仅为建议/候选；未批准；未执行 | 不能自动执行；需 Owner 决定是否采纳、是否转 remediation |
| 风险接受（Risk Acceptance） | Owner 明确接受某范围的剩余风险 | **没有已记录的风险接受**（`confirmed_risk_acceptance_records = 0`）；Vendor 本地差异等未接受 | D-02 §4.7 / Owner-only；需显式范围、理由、残余风险、控制/期限、责任人、复核条件与批准记录 |
| 修复授权（Remediation Authorization） | 授权修改源码、配置、依赖、Vendor、lockfile、流程或执行修复 | **NOT AUTHORIZED**；本轮禁止 | 独立 remediation plan + Owner 单独授权 + 执行/验证/回滚边界 |

## 2. 当前允许与未授权事项

### 2.1 OR-01 本轮允许的只是

- 读取现有证据与必要的只读源码；
- 在 `docs/architecture-2.0/gap-21-owner-review/` 下新增本决策包文档；
- 在文档中登记发现、差异更正建议、证据缺口和 Owner 决策项；
- 记录当前 baseline、哈希、工作区状态与验证结果。

### 2.2 当前明确未授权（除非 Owner 另行决定）

- 任何新的 `cargo audit`、`cargo deny`、依赖解析、扫描、下载或联网取证；
- 安装/升级工具，访问新的上游数据源；
- 任何 build、test、benchmark、PoC、runtime syscall tracing；
- 修改源码、manifest、`Cargo.toml`、lockfile、配置、CI、脚本；
- 修改 D-01～EC-06 历史证据或任何历史权限/状态文件；
- 关闭、合并、重编号或重新定级 Finding；接受/豁免风险；修改风险分类；
- 修改 Vendor 文件、NOTICE、README、patch，或同步 Vendor；
- 依赖升级、替换、去重或启动 `VND-01`、`DEP-03`、`PoC-SUP-01`；
- Git commit、push、fetch、pull、merge、rebase。

> 以上限制继承用户要求的只读边界；Owner 可对**后续**阶段另行作出明确授权，但该授权不会回溯修改本轮历史状态。

## 3. Owner Review Accepted 不等于风险接受

- `OR-01` 若被 Owner 标记为 `OWNER REVIEW ACCEPTED` / 接受本审阅包，仅表示 Owner 接受该评估包作为当前决策记录；它**不自动**：
  - 改变 D-04 的 `PENDING OWNER REVIEW`；
  - 接受任何 Finding 的风险；
  - 关闭任何 Risk Dimension 或 GAP-21；
  - 授权 remediation、依赖升级、Vendor 修改、扫描、build 或 PoC；
  - 使 8 个 Advisory Observation 变成已处置事项。
- 若 Owner 要验收 D-04 评估（OD-01），需另外的明确 decision record；该验收也不等于风险接受或修复授权。
- 详见 [owner-decision-matrix.md](owner-decision-matrix.md) 的 OR-D01、OR-D07、OR-D12。

## 4. 建议修复未获授权

- 对 EC-01 的 8 个 Advisory、EC-02 的许可证问题、EC-03 的 Vendor delta、EC-04 的 native SDK/build chain、EC-05 的重复依赖，本包只记录事实、缺口和可能的后续方向。
- 不提出或执行任何具体的依赖升级/替换/删除、Vendor 同步、patch 修改、lockfile 变更、allow/deny 调整或源码修复。
- 任何“建议修复”文字都只是候选/待评估，**不得视为修复授权**；修复前需先满足 §5 的门槛。

## 5. 进入 Remediation Authorization 前所需门槛（供后续阶段）

1. **证据门槛**：相关 Finding 的证据状态已明确（已验证/部分验证/未验证分开），未验证项已有 Owner 接受的处置（补证、控制或明确风险接受）；不得以 Unknown → Low 的方式跳过。
2. **差异处置**：DISC-001/002 的记录更正或保留决定已记录；DISC-003/F-08 的来源与文档处置已决定。
3. **Owner 处置决定**：Owner 对相关 Findings 作出风险分类/接受/补证/暂缓等明确决定；风险接受按 D-02 要求留档。
4. **修复计划**：具体到范围、依赖/文件、替代方案、影响评估、测试/验证方法、回滚方案、执行权限与责任人。
5. **独立授权**：Owner 明确写出 remediation authorization；不得由本决策包自动生成或推定。
6. **验证与关闭分开**：修复实施后必须有独立验证记录；验证结果不等于风险接受/关闭，关闭仍需按治理规则决定。

## 6. 本轮不建议启动的事项

| 事项 | 当前建议 | 理由 |
|---|---|---|
| 进入 Remediation Authorization | **不建议现在进入；保持 NOT AUTHORIZED** | 证据缺口、记录矛盾、Owner 决策未完成；无 approved remediation plan |
| Vendor 本地差异风险接受 | **不建议现在接受** | F-07/F-05/F-09/F-08 仍需来源 follow-up；无充分证据支持接受 |
| 依赖升级/去重/Vendor 修改 | **不建议/未授权** | Advisory 与 duplicate 证据尚未完成 triage/影响评估；需独立授权 |
| 新扫描或 build | **未授权** | OR-01 只读；先由 Owner 决定 OR-D06 的范围与执行边界 |
| 新 `VND-01`/`DEP-03`/`PoC-SUP-01` | **未启动、未授权** | 不在本轮范围；不得自动触发 |

> 结论：OR-01 的建议是**保留风险、保留 Finding 开放、保留 GAP-21 OPEN**，同时把需要 Owner 决策的事项、证据和边界固定下来；不在本包中执行任何修复或风险接受。
