# OR-02-C — Final Coding Entry Readiness

> **状态**：`CONDITIONAL / PENDING OWNER FINAL CODING GATE`  
> **Baseline**：`main` @ `4bec0234eecf9409fd9121a37de61336c275375e`  
> **说明**：本文件是 OR-02 的治理建议，不是 Owner 的 Coding 授权，也不是 Remediation Authorization 或风险接受。

## 1. 结论：建议有条件放行 Coding，但不放行供应链整改

- 现有证据不足以关闭任何 Risk Dimension，也没有任何 Finding 被关闭或降级；因此不能把“进入 Coding”表述为供应链安全已经验证通过。
- 本轮建议 Owner 在最终 Coding Gate 上允许**不改变供应链输入的产品代码工作**开始，同时把依赖、Vendor、锁文件、安全/许可证策略、证据补全和任何修复工作继续挡在单独授权之后。
- 如果 Owner 要求先补齐 `EC03-F-07`、`EC03-F-08`、License policy、native SDK build chain 或 yanked coverage，则 Coding 继续暂缓；本包不替 Owner 作出该取舍。
- 可以进入 Coding 的推荐边界不包含任何具体功能范围；具体产品工作仍需 Owner 在最终 Coding Gate 中明确。

## 2. 可以进入 Coding 的范围（建议）

在 Owner 最终 Coding Gate 明确批准后，可考虑允许：

1. 不改变现有依赖图和 lockfile 的产品源码、UI、运行时逻辑、测试与产品文档修改。
2. 仅使用当前四个受控 Workspace lockfile 已锁定依赖的开发工作；不得借此引入新依赖、新 build script、新 proc-macro 或新的 native SDK。
3. 不触碰 Vendor、Cargo.toml/Cargo.lock、`deny.toml`、CI、安全策略、脚本和供应链证据文件的改动。
4. 与已批准 Floom 2.0 产品范围一致、且不要求在本轮关闭或降级任何 Findings 的工作。

> **建议的放行表述**：`Coding Entry Approved for supply-chain-neutral product work; all GAP-21 findings, evidence gaps, and remediation authorities remain open and unchanged.`（仅作为 Owner Gate 文本建议，本包不代替批准。）

## 3. 暂时禁止触碰的范围

在 Owner 另行授权前继续保持禁止：

- **Vendor 与来源**：修改 `crates/vendor/floem-winit`、`crates/vendor/floom-winit-ohos`、Vendor NOTICE/README/patch、同步上游、重新 vendor、启动 VND-01。
- **依赖与锁文件**：修改任何 `Cargo.toml` / `Cargo.lock` / patch 声明，升级、降级、替换、去重、添加或删除依赖，重新解析依赖，启动 DEP-03。
- **供应链策略**：修改 `deny.toml`、许可证 allow/deny/例外、安全策略、CI 中供应链 gates 或脚本。
- **风险接受与 Finding 状态**：接受风险、豁免、关闭/合并/重编号/降级 Finding，或把 Owner Review Accepted 当作风险接受。
- **证据与修复动作**：补扫、修复、Vendor 修复、依赖整改、PoC-SUP-01、`cargo audit`/`deny` 新扫描（除非另有明确授权）以及修改 D-01～EC-06/OR-01/OR-02 历史证据。
- **未授权技术验证**：为关闭 F-07/F-08/其他 Finding 启动新的专项验证、下载/安装工具或运行构建/测试验证链；这些属于后续单独授权范围。

## 4. 仍然开放的 Findings 与证据缺口

### 4.1 Findings 总账

- D-03 / D-04 历史 Finding：20 条（SEC/LIC/SRC/BLD/DUP 各 4），全部 `Unknown / PX`。
- EC-03 / EC-04 / EC-05 新增 Finding：20 条（EC03 9、EC04 5、EC05 6），全部 `Unknown / PX`。
- 合计 40 条 Finding；OR-01 最终寄存器保留原 ID 与历史状态，OR-02 未关闭、合并或重编号任何一条。
- EC-01 的 8 个 RustSec Advisory 保持独立 Advisory Observation（不是 8 个新 Finding，也不因本包被关闭或重新分类）。
- 截至 OR-02，仍无任何 Risk Dimension 具备关闭条件（Security、License、Source Integrity、Build-time、Duplicate Dependency 均保持缺失/部分验证）。
- 完整清单见 `docs/architecture-2.0/gap-21-owner-review/findings-final-register.md` 与 `raw/findings-register.json`；OR-02 未修改该寄存器。

### 4.2 OR-02 重点未解决项

| 项目 | 当前状态 | 是否需额外授权 |
|---|---|---|
| `DISC-001` / D-04 OD-01 状态 | 无正式批准记录；D-04 仍 `COMPLETED / PENDING OWNER REVIEW`；建议独立更正记录 | 需要 Owner 确认/补记正式决定 |
| `DISC-002` / EC-04 汇总字段 | canonical 92 declared / 87 resolved 已确认；原 scalar `4` 错误；生成器代码根因未证实 | 需要 Owner 接受独立 errata；生成器复盘另行授权 |
| `EC03-F-07` | `NOT VERIFIED`：精确干净 VCS revision 未建立 | 需要 Owner 决定是否授权后续调查 |
| `EC03-F-08` | `MISMATCH`：Vendor NOTICE/patch README 与本地 delta 不一致 | 需要 Owner 决定是否单独启动 Vendor provenance follow-up |
| `EC-02` License | License policy 未批准；`license-file` 内容、Git/Path/Vendor 与法律兼容性未验证 | 需要 Owner 明确政策与验证范围 |
| `EC-04` Build-time | 仅 host `cargo check` 证据；camera/webview native SDK、其他 target、完整链接/打包、运行时 syscall 未验证 | 需要单独技术验证授权 |
| `EC-01` Security | yanked 不完整；Registry 外来源未覆盖；advisory 实际 target/feature/runtime 可利用性未证明；8 advisories 仍开放观察 | 需要补证/处置决定 |
| `EC-05` Duplicate | 实际 target/feature activation、build/runtime impact、`dpi` source 等价性未验证 | 需要后续授权，不得自行启动 DEP-03 |
| 其他 `SRC`/`BLD`/`SEC`/`LIC`/`DUP` Findings | 维持 `Unknown / PX`；详见 OR-01 寄存器 | 需 Owner 逐项决定证据/风险/修复路径 |

## 5. 需要单独 Remediation Authorization 的工作

以下工作即使 Coding 已开始，也必须另行取得 Remediation Authorization（并遵守其范围、审批和证据要求）：

1. 任何依赖升级、降级、替换、去重、移除或新增，lockfile 变更，或 patch 声明变更。
2. 任何 Vendor 本地代码、NOTICE/README/patch、上游同步或 Vendor 替换/删除。
3. 任何 build-script / proc-macro / native SDK / 跨平台构建链整改，包括 `camera`、`webview` 或其他平台特定链接/打包修复。
4. 任何安全/许可证策略、`deny.toml`、许可证例外、CI gate 或供应链控制修改。
5. 任何关闭、降级、豁免或风险接受动作；任何基于风险接受而进行的代码/依赖变更。
6. `VND-01`、`DEP-03`、`PoC-SUP-01` 或任何 PoC/依赖整改工作。

**边界提醒**：`Owner Review Accepted` ≠ 风险接受；`建议修复` ≠ 修复授权；`进入 Coding` ≠ Remediation Authorization；`Coding` 中的普通编译/测试也不得被用来绕过未授权依赖解析、安装或扫描限制。

## 6. Coding 开始后必须保留的供应链约束

1. **锁定输入不变**：保持当前四个 lockfile 的哈希与依赖图；任何变更都需要显式审批并重新审查。
2. **不改 Vendor**：Vendor 文件、NOTICE/README、patch 与 ignored `Cargo.lock` 原样保留，不改写、不清理、不重新生成、不纳入 Coding 顺手修复。
3. **不引入新供应链输入**：不新增依赖、build script、proc-macro、native SDK、Git/Path/Vendor 来源或工具；需要时先走授权与证据流程。
4. **不覆盖历史证据**：D-01～EC-06、OR-01、OR-02 及既有 manifests 保持只读；后续发现记录错误只能以独立 errata 增补。
5. **保持 Finding 与状态真实**：所有 40 个 Finding、8 个 Advisory 和未验证维度继续在文档/审查中保持开放、`Unknown / PX`，不得在 Coding 期间宣称已验证、已接受或已修复。
6. **Coding 产物与供应链状态分离**：产品功能完成/构建成功不代表供应链覆盖完成；任何交付说明必须继续注明 Technical Coverage `NOT VERIFIED`、Remediation `NOT AUTHORIZED`（除非后续 Owner 授权改变）。

## 7. 当前禁止修复事项与尚未授权事项

- **当前禁止修复**：依赖升级/去重、Vendor 编辑或同步、VND-01、DEP-03、任何 PoC、关闭/降级 Finding、风险接受/豁免、修改历史证据、修改源码/manifest/lock/config/CI/script（本轮 OR-02 本身也不得修改任何源码）。
- **尚未授权**：任何后续专项技术验证（F-07/F-08 之外）、License 政策补全、EC-04 native SDK / 跨平台构建验证、EC-01 yanked 与非 Registry 补证、EC-05 运行时激活分析、Remediation Authorization、开始产品代码实施（需先通过本最终 Coding Gate）。

## 8. Owner 最少需要作出的决定

1. 是否接受本文件的 **Conditional Coding Entry**，并明确放行范围仅限供应链中性产品工作。
2. 是否接受独立更正记录处置 `DISC-001` 与 `DISC-002`（不修改原始证据）。
3. 是否允许后续单独授权 F-07 / F-08 的进一步来源工作，或保持现状并接受其开放状态（注意：接受开放状态不自动等于风险接受记录）。
4. 是否继续暂缓 Remediation Authorization、VND-01、DEP-03 与 PoC-SUP-01。
