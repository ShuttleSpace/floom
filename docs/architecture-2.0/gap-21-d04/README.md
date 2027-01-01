# GAP-21 D-04 Risk Assessment

## 1. 状态与范围

- 文档状态：**COMPLETED / PENDING OWNER REVIEW**
- 输入范围：`docs/architecture-2.0/gap-21-d03/` 下 8 份治理文档与 `raw/` 下 50 个原始证据文件
- 基线：`main`，HEAD `4bec0234eecf9409fd9121a37de61336c275375e`
- 相关轨道状态：GAP-21 保持 **OPEN**；Technical Coverage 保持 **NOT VERIFIED**；Remediation 保持 **NOT AUTHORIZED**；D-03 保持 **COMPLETED / PARTIALLY VERIFIED**

本文件不修改 D-03 记录，不批准任何风险控制、修复或关闭动作。

## 2. 执行摘要

D-04 逐条复核了 D-03 `risk-register.md` 中的 20 个 Finding：

- 20 条记录均有可定位的 D-03 治理文档与 `EV-*` 原始证据引用；引用文件存在，能够支持 D-03 已记录的静态事实。
- 未发现足以确认实际安全漏洞、许可证违规、来源被篡改或构建期恶意行为的证据；**已确认风险为 0**。
- 16 条 Finding 属于证据缺口（4 条 SEC、4 条 LIC、4 条 SRC、4 条 BLD），D-03 的 Unknown / PX 判定符合已批准风险规则，D-04 不做无依据降级。
- 4 条 DUP Finding 是对同名多版本并存的**观察记录**，不是漏洞或缺陷确认；其影响评估仍缺少依赖路径、feature/target 上下文，保持 Unknown / PX。
- Security 与 License 两个维度继续保留 **NOT VERIFIED**；不能从“工具未执行”推断“没有漏洞”或“许可证合规”。
- D-04 提出 6 项 **Evidence Completion** 候选、1 项 **Risk Mitigation Proposal** 候选（仅临时控制决策，不登记风险接受）和 0 项 **Dependency Remediation Proposal**。

## 3. 数量与分布

### 3.1 复核分类

| 分类 | 数量 | Finding |
|---|---:|---|
| 已确认风险（漏洞/许可证违规/来源篡改/构建期恶意行为） | 0 | — |
| 证据缺口型 Finding | 16 | `SEC-*`、`LIC-*`、`SRC-*`、`BLD-*` |
| 观察型 Finding（影响评估未完成） | 4 | `DUP-*` |
| 合计 | 20 | — |

### 3.2 D-03 等级保持情况

| Critical | High | Medium | Low | Unknown | 合计 |
|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 0 | 0 | 20 | 20 |

| P0 | P1 | P2 | P3 | PX | 合计 |
|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 0 | 0 | 20 | 20 |

D-04 未改变任何 Finding 的 Severity、Priority 或 Verification Status。

## 4. 关键结论

1. **Security / License 是最高优先级补证缺口**：`cargo audit` 与 `cargo deny` 均不可用，四个 workspace 均无扫描结果；现有 metadata/lock 解析成功不等同于安全或许可证合规。
2. **来源完整性需要独立核查**：四个 workspace 的 external path 依赖无 registry checksum；floom-plugins 的 12 个 git 包虽有固定 revision，但无 checksum 且未验证上游内容。
3. **构建期风险只停留在表面证据**：22 个插件 build-script、外部 build-script/proc-macro 与原生构建辅助包均未审查、未执行构建。
4. **重复版本不是漏洞**：35 / 5 / 26 / 8 个重复 package name 只支持“存在多版本”的观察，不支持自动去重或安全分级。
5. **跨 Finding 事项需要单独记录**：Root lock 与 metadata 的 1 个 entry 差异、UI 3 个未使用 patch 警告、非标准 SPDX 表达式等已纳入 D-04 观察清单，不擅自改写 D-03 Finding。

## 5. 最优先整改候选

按建议顺序：

1. `EC-01` — Security advisory evidence completion（四个 workspace，P0/P1 授权前置）
2. `EC-02` — License compliance evidence completion（四个 workspace，含规则范围确认）
3. `EC-03` — Dependency source integrity evidence completion（git / path / vendor）
4. `EC-04` — Build-time static review and controlled build evidence（含 22 个插件）
5. `EC-05` — Duplicate / target context assessment（与 DEP-03 边界协调）
6. `EC-06` — Cross-cutting evidence discrepancy reconciliation（Root lock 差异、UI patch 警告）

这些均为候选方案，**未授权、未执行**。详见 [remediation-candidates.md](remediation-candidates.md)。

## 6. 需要 Owner 决策

需要 Owner 明确授权或决定的事项见 [owner-decisions.md](owner-decisions.md)，包括 D-04 验收、安全/许可证工具与规则授权、关键路径 Unknown 临时控制、来源与构建期审查边界，以及后续轨道排序。

当前阶段不得自行批准风险接受、修复、PoC、ADR 或 GAP-21 关闭。

## 7. 文档清单

- [finding-assessment.md](finding-assessment.md) — 20 条 Finding 逐项评估
- [risk-analysis.md](risk-analysis.md) — 8 项跨 Finding 观察的 Confirmed Fact / Risk Hypothesis / Evidence Gap / Assessment / Recommended Next Action
- [evidence-gaps.md](evidence-gaps.md) — 补证清单与完成标准
- [remediation-candidates.md](remediation-candidates.md) — Evidence Completion / Risk Mitigation / Dependency Remediation 候选
- [owner-decisions.md](owner-decisions.md) — Owner 决策问题
- [evidence-index.md](evidence-index.md) — D-03 输入证据引用索引

## 8. 未执行事项

D-04 未运行 `cargo audit`、`cargo deny`、`cargo metadata`、`cargo tree`、`cargo fetch`、build、check、test、benchmark、CI 或 PoC；未安装或升级工具；未修改 Cargo 配置、锁文件、依赖、D-03 文档或原始证据；未 commit、push、fetch 或 pull。
