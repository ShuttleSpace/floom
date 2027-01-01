# OR-01 — Unresolved Risks

> 结论：**GAP-21 仍 OPEN，Technical Coverage 仍 NOT VERIFIED，Remediation 仍 NOT AUTHORIZED。** 下列风险/不确定性均继续开放；本轮未执行风险接受、风险豁免、修复、依赖升级或关闭 Finding。  
> 证据依据：`docs/architecture-2.0/gap-21-ec-06/raw/findings-register.json`、`gap-21-ec-06/README.md`、`gap-21-ec-06/coverage-matrix.md`、D-04 及 EC-01～EC-05 文档。

## 1. 风险状态总览

| 维度 | 开放 Finding/记录 | 当前级别与优先级 | 已获得的证据 | 尚未解决的风险问题 |
|---|---|---|---|---|
| Security | 4 条历史 `SEC-*` + 8 条 EC-01 Advisory Observation | 历史 SEC：`Unknown / PX`；Advisories：未分配 GAP severity，记录 RustSec CVSS，登记为 PX | cargo-audit 0.23.0 四 lockfile 扫描；8 vulnerability hits；630 yanked not-found errors；静态 reverse paths | yanked 覆盖不完整；Git/Path/Vendor 未覆盖；目标/feature/运行时暴露未证明；8 advisories 未完成 triage/是否修复未决定 |
| License | 4 条历史 `LIC-*` | `Unknown / PX` | 1,279 metadata packages；47 SPDX_INVALID 结构分类；valid expressions 1,232；deny.toml 诊断 | 无 Owner-approved policy；license-file 内容未验证；Git/Path/Vendor 法律兼容性未验证；在线/卫星检查不完整 |
| Source Integrity | 4 条历史 `SRC-*` + 9 条 `EC03-F-*` | `Unknown / PX` | Registry 688/688、Git 12、Path 86、Vendor 13；F-01～F-04/F-06 VERIFIED | F-07 clean VCS 未确认；F-05/F-09 本地 delta/authorship/ignored artifacts；F-08 MISMATCH |
| Build-time | 4 条历史 `BLD-*` + 5 条 `EC04-F-*` | `Unknown / PX` | 142 build-script / 52 proc-macro packages；92 declared / 87 resolved edges；四 host cargo check exit 0（camera/webview excluded） | 仅 host check；其他 target/platform、完整 link/package、runtime syscall、native SDK chains、完整语义 review 未验证；DISC-002 统计记录错误待更正 |
| Duplicate Dependency | 4 条历史 `DUP-*` + 6 条 `EC05-F-*` | `Unknown / PX` | 76 groups / 160 records / 40 unique names；74 multi-version；2 multi-source；40 target items；静态 feature/identity 对比 | 实际 target/feature activation、build/runtime execution、compatibility、dpi 来源等价性、安全/许可证影响未验证 |

计数：40 条 Finding（20 历史 + 20 EC 新）全部 `Unknown / PX`；8 条 EC-01 Advisory Observation 独立保留。完整 48 条见 [findings-final-register.md](findings-final-register.md) 与 [raw/findings-register.json](raw/findings-register.json)。

## 2. 按风险主题展开

### R-01 Security advisory 暴露与 yanked 检查不完整

- **已确认事实**：EC-01 continuation-01 在 Root 与 Plugins 的 lockfile 中记录 8 个 vulnerability hits，涉及 `quick-xml 0.38.4`、`serde_json 1.0.149`、`zbus 5.19.0`、`zvariant 5.15.1`；所有条目来自 Registry；3 条 CVSS Unknown、5 条有 RustSec CVSS（2×7.5 high、3×5.5 medium）。
- **限制**：yanked 检查有 630 个 `not found` errors；默认 advisory 检查不涵盖 Git/Path/Vendor；静态 reverse dependency 可达路径不证明实际运行时可利用性；未做 target/feature 评估或 runtime 测试。
- **为何仍开放**：尚未有 Owner 决定是否把这些 advisory 条目转为后续 triage/修复计划，且未授权任何依赖升级、替换或风险接受。8 条 advisory 不得擅自改写为 8 个新 Finding。
- **关联决策**：OR-D06、OR-D07、OR-D09、OR-D11。

### R-02 许可证合规与政策缺失

- **已确认事实**：1,279 metadata packages 中有 47 个 `SPDX_INVALID`（slash-form 非标准字符串），1,232 个可解析表达式；`LICENSE_FILE_UNRECOGNIZED` 未验证；license 文件存在/缺失元数据已统计；无 owner-approved policy。
- **限制**：SPDX_INVALID 不等于许可证违规；非空 license 字段不等于合规；Root deny.toml 仅 baseline/diagnostic；Git/Path/Vendor 与 license-file 内容未验证；无法律判断授权。
- **为何仍开放**：没有政策，也没有逐来源/逐文件的法律证据；不能把诊断结果视作合规结论。
- **关联决策**：OR-D05、OR-D06、OR-D07。

### R-03 Vendor 本地差异与来源完整性

- **已确认事实**：`floem-winit` 12 packages 与 upstream base 已核验，但本地有 24 modified（14 formatting-only、10 substantive/other）+ 2 added files；`floom-winit-ohos` local 6 modified tracked files，且 ignored `Cargo.lock`/target；`.cargo_vcs_info.json` commit `5ade05...` 为 dirty，GitHub tarball 与 published crate 存在差异。
- **限制/未解决**：F-05/F-09 rationale/authorship 不完整；F-07 clean VCS 未确认；F-08 NOTICE/README 与观察事实 MISMATCH。现有证据不证明恶意，但也不构成安全/来源完整性通过。
- **为何仍开放**：未决定是否并如何开展 Vendor provenance follow-up；未授权修改 Vendor 或 NOTICE/README；不应将 MISMATCH 降为无风险。
- **关联决策**：OR-D03、OR-D04、OR-D06、OR-D08。

### R-04 Build-time 原生 SDK、目标平台与链接/运行链

- **已确认事实**：静态清单与 host `cargo check` 成功；92 declared/87 resolved edges；camera/webview native SDK chains 明确排除在 host 检查之外；静态 network API 命中 0 但基于 heuristic scan。
- **限制**：其他 target/platform、完整 link/package、runtime syscall、native SDK 编译/依赖、完整语义审阅均未做；host check 成功不能代表完整构建链安全通过。
- **为何仍开放**：未授权原生构建、跨平台验证或 syscall 追踪；当前只有静态事实与 host 部分验证。
- **关联决策**：OR-D02（统计更正）、OR-D06、OR-D07。

### R-05 Duplicate / 多来源依赖的实际影响

- **已确认事实**：76 duplicate groups、160 records、40 names；74 multi-version、2 multi-source、40 target-conditioned；`dpi@0.1.2` 在 Root/Editor 为 Path+Registry，在 Plugins 有 Git source；7 shared name/version/source identities 存在不同 resolved feature set。
- **限制**：当前是 D-03 metadata + 默认 resolve 的静态观察；不等于所有 target 上 feature 激活；Path/Registry/Git 的 `dpi` 内容/API 等价性未证明；兼容性、运行时影响和安全/许可证影响未验证。
- **为何仍开放**：未授权依赖变更、去重、升级或替换；无 DR 候选审批。
- **关联决策**：OR-D03（仅 vendor provenance 关联）、OR-D06、OR-D07、OR-D09。

## 3. 如果不采取行动，保持开放的风险

| 不行动情形 | 持续状态 |
|---|---|
| 不确认/更正 D-04 状态矛盾（OR-D01） | EC-01 initial README 与 D-04 权威状态继续不一致；D-04 保持 PENDING OWNER REVIEW；审计记录存在歧义 |
| 不接受 EC-04 统计更正（OR-D02） | `4` 与 `92` 矛盾保留在证据中；引用 EC-04 数字需人工说明 |
| 不启动 Vendor provenance follow-up（OR-D03/OR-D04） | EC03-F-07 继续 NOT VERIFIED；F-08 继续 MISMATCH；F-05/F-09 继续 PARTIALLY VERIFIED；Vendor 来源完整性不可宣称通过 |
| 不制定/批准 license policy（OR-D05） | License Compliance 继续 NOT VERIFIED；4 个 LIC-* 继续 Unknown/PX；法律兼容性未评估 |
| 不授权下一轮 scoped verification（OR-D06） | Security yanked/non-Registry、License 文件内容、native SDK build chain、Vendor VCS 等缺口继续存在 |
| 不批准 remediation / dependency change（OR-D07/OR-D09） | 无修复、无依赖升级/替换/Vendor sync；相关风险继续开放；不会产生副作用修复 |
| 不接受 Vendor 风险（OR-D08）或关闭维度（OR-D10） | 所有 40 Findings 与 8 Advisories 继续开放；无风险接受记录 |
| 不进行 Advisory triage（OR-D11） | 8 个 RustSec advisory 保持独立观察；没有修复/缓解结论；不能视为零风险 |

## 4. 明确未被接受的风险与禁止推断

- 当前 **没有** 已记录的 risk acceptance（`confirmed_risk_acceptance_records = 0`）。
- `Owner Review Accepted`（若 Owner 接受本审阅包）**不** 等于风险接受、Finding 关闭或修复授权。
- 对未知项不得推断为 Low；对静态证据不得推断为运行时可利用或不可利用；对 checksum match 不得推断为安全/合规；对 NOTICE 不得替代实际文件核验。
- 本轮未启动 `VND-01`、`DEP-03`、`PoC-SUP-01`，也未授权任何后续工作；所有这些均保持未授权/未启动。
