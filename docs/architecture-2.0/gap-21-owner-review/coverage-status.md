# OR-01 — Coverage Status

> **总判断**：GAP-21 `OPEN`；Technical Coverage `NOT VERIFIED`；没有任何 Risk Dimension 具备关闭条件；Remediation `NOT AUTHORIZED`。  
> 依据：D-01/D-02 基线、D-03/D-04 评估、EC-01～EC-06 完成状态与未解决缺口；详见 [final-evidence-assessment.md](final-evidence-assessment.md) 与 [remaining-evidence-gaps.md](remaining-evidence-gaps.md)。

## 1. 各 Risk Dimension 覆盖状态

| Risk Dimension | 相关 Finding / 记录 | 已获得证据（事实层） | 覆盖状态 | 当前是否可关闭 | 关键未解决事项 |
|---|---|---|---|---:|---|
| Security | 4 历史 `SEC-*` + 8 EC-01 Advisory Observations（不新增 Finding ID） | EC-01 continuation-01：4 lockfile advisory scan；8 vulnerability hits；4 affected packages；630 yanked errors；静态 reverse path；RustSec CVSS 记录 | **PARTIALLY VERIFIED / NOT CLOSABLE** | **否** | yanked 不完整；Git/Path/Vendor 不在默认 advisory coverage；target/feature/runtime exploitability 未建立；8 advisories 未 triage/未修复；无风险接受 |
| License | 4 历史 `LIC-*` | EC-02：1,279 metadata packages；47 SPDX_INVALID（仅语法结构）；1,232 valid expressions；license-file 存在/缺失统计；Root deny.toml 未批准；诊断运行结果 | **NOT VERIFIED / NOT CLOSABLE** | **否** | 无 Owner-approved policy；license-file 内容未验证；Git/Path/Vendor 法律兼容性未评估；online/offline 检查不完整；无法律判断授权 |
| Source Integrity | 4 历史 `SRC-*` + 9 `EC03-F-*` | Registry 688/688 archive+index；Git 12 pinned/clean；non-vendor Path 86；Vendor 13；F-01～F-04/F-06 VERIFIED；F-05/F-09 PARTIAL；F-07 NOT VERIFIED；F-08 MISMATCH | **PARTIALLY VERIFIED / NOT CLOSABLE** | **否** | F-07 clean VCS 未确认；Vendor delta rationale/authorship 不完整；ignored artifacts 未验证；NOTICE/README mismatch 未处置；checksum 匹配不是安全/合规结论 |
| Build-time | 4 历史 `BLD-*` + 5 `EC04-F-*` | 142 build-script / 52 proc-macro packages；92 declared / 87 resolved edges；四 host cargo check exit 0（Plugins 排除 camera/webview）；静态行为分类；OR-01 已登记 DISC-002 | **PARTIALLY VERIFIED / NOT CLOSABLE** | **否** | 仅 host check；camera/webview native SDK chain 未验证；其他 target/platform、完整 link/package、runtime syscall、完整语义 review 未验证；DISC-002 raw 4 vs 92 统计矛盾仍在；无 build 修复授权 |
| Duplicate Dependency | 4 历史 `DUP-*` + 6 `EC05-F-*` | 76 groups / 160 records / 40 names；74 multi-version；2 multi-source；40 target-conditioned items；7 feature-divergent identities；dpi 多来源身份 | **PARTIALLY VERIFIED / NOT CLOSABLE** | **否** | 静态默认 resolve 证据；target/feature 实际激活、build/runtime impact、compatibility、dpi 来源等价性、security/license impact 未验证；无依赖变更授权 |
| **总体** | 40 Finding + 8 Advisory Observations | 见上；全部 Finding 仍 `Unknown / PX` | **NOT VERIFIED** | **否** | 所有 Dimension 均存在证据缺口或治理决策未完成 |

## 2. 关闭条件的检查

关闭一个 Risk Dimension 需要同时满足（按 D-02 规则和现有治理）：

1. 相关风险事实已由可追溯证据验证，Unknown 项已按治理规则处理（补证、明确风险处置或 Owner 接受的剩余风险）；
2. 未解决的 Finding 已有明确的 Owner 处置（不是自动将 Unknown 降为 Low，不是把未验证当验证）；
3. 若是风险接受，必须有 D-02 要求的显式 Owner 风险接受记录；当前 `confirmed_risk_acceptance_records = 0`；
4. 源记录中的矛盾/错误已有处置结论（如 DISC-001/002/003）；
5. 关闭决定本身由 Owner 明确作出；OR-01 不替代该决定。

**检查结果：**

- Security：不可关闭。Advisory 命中存在，yanked/非 Registry/运行时暴露缺口未解决，8 个 Advisory 未处理。
- License：不可关闭。没有批准政策，内容/法律验证未完成。
- Source Integrity：不可关闭。F-07 NOT VERIFIED、F-08 MISMATCH、F-05/F-09 PARTIAL 仍在。
- Build-time：不可关闭。host check 范围有限，native SDK/跨平台/链接/运行链未验证；统计矛盾尚未以更正记录处置。
- Duplicate Dependency：不可关闭。只有静态上下文，实际激活/运行时/来源等价性未验证。
- GAP-21：保持 **OPEN**。

## 3. 当前完成度与仍未完成的工作

| 工作桶 | 状态 |
|---|---|
| D-01/D-02 基线、分类政策 | APPROVED（治理层）；不构成技术验证 |
| D-03 证据、D-04 评估 | D-03 COMPLETED / PARTIALLY VERIFIED；D-04 COMPLETED / PENDING OWNER REVIEW（OD-01 pending） |
| EC-01～EC-05 证据补全 | 各 README 状态：EC-01 PARTIALLY VERIFIED；EC-02 PARTIALLY VERIFIED（License NOT VERIFIED）；EC-03 PARTIALLY VERIFIED；EC-04 PARTIALLY VERIFIED；EC-05 PARTIALLY VERIFIED |
| EC-06 差异对账 | COMPLETED；三项 CONFIRMED_CONTRADICTION 均已登记，未修改历史记录 |
| OR-01 Owner Review | 本包 `COMPLETED / PENDING OWNER DECISION`；无新扫描/构建/修复；等待 Owner 对 OR-D01～OR-D12 逐项决定 |
| Remediation Authorization | **NOT AUTHORIZED** |
| PoC-SUP-01 / VND-01 / DEP-03 | **NOT AUTHORIZED / NOT STARTED** |

> 结论：已有证据足以支持决策和界定缺口，但**不足以支持任何 Risk Dimension 的关闭**，也不足以支持 Remediation 或风险接受。只有 Owner 对 [owner-decision-matrix.md](owner-decision-matrix.md) 作出明确决定后，才能进入后续阶段。
