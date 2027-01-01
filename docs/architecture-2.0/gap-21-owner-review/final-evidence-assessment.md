# OR-01 — Final Evidence Assessment

> 目的：在不开展新扫描的前提下，对 GAP-21 现有证据（D-01～EC-06）作最终完整性、可信度和覆盖评估，为 Owner Review 与决策矩阵提供依据。  
> 基线：`main` @ `4bec0234eecf9409fd9121a37de61336c275375e`；四个 lockfile 哈希在 D-01～EC-06 之间未变。  
> 结论：**证据可用于治理和决策；但 Technical Coverage 仍为 NOT VERIFIED，不能关闭任何 Risk Dimension。**

## 1. 输入完整性与可追溯性

| 输入 | 文件数 | 可读性 | 状态/用途 |
|---|---:|---|---|
| `docs/architecture-2.0/gap-21-d01-supply-chain-coverage-baseline.md` | 1 | 完整可读 | D-01 APPROVED（Option A） |
| `docs/architecture-2.0/gap-21-d02-supply-chain-risk-classification.md` | 1 | 完整可读 | D-02 APPROVED 分类规则 |
| `docs/architecture-2.0/gap-21-d02-owner-decision-record.md` | 1 | 完整可读 | D-02 Owner 批准记录 |
| `docs/architecture-2.0/gap-21-d03/` | 58 | 完整可读 | 基线、来源、许可证、构建、重复依赖证据 |
| `docs/architecture-2.0/gap-21-d04/` | 7 | 完整可读 | D-04 复核与 Owner 决策项 |
| `docs/architecture-2.0/gap-21-ec-01/` | 85 | 完整可读 | Security：initial blocked + continuation-01 |
| `docs/architecture-2.0/gap-21-ec-02/` | 52 | 完整可读 | License |
| `docs/architecture-2.0/gap-21-ec-03/` | 17 | 完整可读 | Source Integrity |
| `docs/architecture-2.0/gap-21-ec-04/` | 17 | 完整可读 | Build-time |
| `docs/architecture-2.0/gap-21-ec-05/` | 13 | 完整可读 | Duplicate Dependency |
| `docs/architecture-2.0/gap-21-ec-06/` | 15 | 完整可读 | Evidence Discrepancy Reconciliation |

- 输入缺失：**无**。D-01/D-02 为文档输入，其余历史证据目录均有可读文件。
- 完整性：EC-06 manifest 对 252 个历史输入文件的校验结果为 `OK`；EC-06 自身交付物 15 个文件已存在。OR-01 的哈希清单见 [raw/evidence-manifest.sha256](raw/evidence-manifest.sha256)。
- 基线记录：D-01 使用 `de00215663f159532108c385157f658c8869d0b0`，D-02 使用 `78b9407fbcdf638da7ee88efe22b317c3e9d7dcc`，D-03～EC-06 使用 `4bec0234eecf9409fd9121a37de61336c275375e`；这是不同阶段的历史基线，不能混用为同一快照（见 [raw/baseline.json](raw/baseline.json)）。
- Lockfile 身份在全部阶段一致：Root 498 entries，UI 133，Editor 378，Plugins 271；SHA-256 见 [raw/baseline.json](raw/baseline.json) 与 `gap-21-ec-06/raw/baseline.json`。

## 2. 已获得的可靠事实

### 2.1 治理与受控基线（D-01 / D-02）

- 4 个受控 Workspace：Root（51 members）、`crates/ecosystem/floom-ui`（9）、`crates/ecosystem/floom-editor`（4）、`crates/ecosystem/plugins`（22）；合计 **86 members** 与 **4 lockfiles**。
- 当前 Vendor package **13**：`floem-winit` 12 + `floom-winit-ohos` 1。D-01 Phase 1 的 11+1 与当前 12+1 是时间/范围差异（scope/counting difference），不是缺失。
- Plugin build chains **22**；额外 tracked `[workspace]` 声明 **25**（22 plugin examples + 1 vendor internal + 2 demo scaffolds）；含 4 个受控 Workspace 共 29 个 `[workspace]` 声明。
- D-02 已批准的五级 severity（Critical/High/Medium/Low/Unknown）、`Unknown ≠ Low`、Priority `P0–P3/PX`（`PX ≠ Low`）、证据质量与 Owner-only risk acceptance 规则。**批准分类规则不等于批准技术扫描、修复或风险接受。**

### 2.2 基线证据（D-03 / D-04）

- Metadata packages：Root 497 / UI 133 / Editor 378 / Plugins 271，合计 **1,279**；lock entries：498/133/378/271，合计 **1,280**。Root 的 497 vs 498 差 1，唯一原因是 lock-only path package `floom-winit-ohos 0.4.11`（`crates/vendor/floom-winit-ohos/Cargo.toml`），不是 workspace member。
- Sources（metadata）：Registry 1,096 / Path 171 / Git 12（Root 425 Registry + 72 Path；UI 104+29；Editor 337+41；Plugins 230+12 Git+29）；按来源类别去重后为 Registry 688、Git 12、non-vendor Path 86、Vendor 13（合计 799 个 unique source packages，1,280 lock occurrences）。
- D-03 识别 20 条 Finding：Security/License/Source/Build/Duplicate 各 4 条，全部 `Unknown / PX`；D-04 复核后确认 **0 个 confirmed risk**，16 条 gap + 4 条 DUP observation；D-04 当前仍为 `COMPLETED / PENDING OWNER REVIEW`（OD-01 待决）。
- D-04 候选：6 个 Evidence Completion（EC-01～EC-06）+ 1 个 RM-01（临时控制）+ 0 个 DR；均非执行授权。

### 2.3 Security（EC-01）

- EC-01 initial：由于 `cargo-audit` 不可用而 `BLOCKED / NOT VERIFIED`；后续 continuation-01 使用固定的 `cargo-audit 0.23.0`，对四 lockfile 做 advisory scan；EC-01 最终为 `PARTIALLY VERIFIED`，D-03/D-04 状态和文件未变。
- 扫描结果：8 个 vulnerability hits（Root 5、Plugins 3、UI 0、Editor 0），涉及 4 个 unique affected packages：
  - Root：`quick-xml 0.38.4`（2 advisories），`serde_json 1.0.149`（3 advisories）
  - Plugins：`zbus 5.19.0`（2 advisories），`zvariant 5.15.1`（1 advisory）
- 全部 8 个 advisory 在 EC-01 中被记录为独立 Advisory Observation，**没有新增 Finding ID**；其中 RustSec CVSS：quick-xml 两条 7.5 high，zbus 两条 5.5 medium，zvariant 一条 5.5 medium，serde_json 三条 Unknown/no CVSS。精确 ID 与 patched ranges 见 [findings-final-register.md](findings-final-register.md) §5 与 `gap-21-ec-01/continuation-01-cargo-audit-0.23.0/advisory-findings.md`。
- 限制：yanked 检查出现 **630 个 not found errors**（Root 255、UI 52、Editor 202、Plugins 121），不能表述为完整 yanked coverage；advisory 覆盖仅 Registry；Git/Path/Vendor 默认不在 advisory coverage 内；lockfile presence 已证明，静态 reverse dependency 路径只提供 partial reachability，**不能等同于实际运行时可利用性**（未验证 target/feature/runtime exposure）。
- 影响：4 个历史 `SEC-*` 仍为 `Unknown / PX`，最新证据状态为 PARTIALLY VERIFIED；没有关闭任何 Security 维度，也没有修复/升级。

### 2.4 License（EC-02）

- EC-02 使用外部临时环境中的 `cargo-deny 0.22.3`；metadata 总 **1,279** packages，来源 Registry 1,096 / Path 171 / Git 12。完成 8 组 list 运行（default / all-features × 4 workspaces），exit 0。
- 表达式结构分类：有效 SPDX 表达式 1,232（472/132/364/264）；**SPDX_INVALID 47**（Root 25、UI 1、Editor 14、Plugins 7），全部为 slash-form 非标准字符串；无 `LicenseRef` 或未知 SPDX ID（`LICENSE_EXPRESSION_UNKNOWN = 0`）；`LICENSE_FILE_UNRECOGNIZED` 未验证。
- Invalid 分类仅表示 SPDX 语法/标准表达式结构无法直接解析，**不等于许可证违规**；非空 license 字段也**不等于合规证明**。
- 存在 `license-file` 声明缺口：metadata 记录的 license 文件存在/缺失为 Root 378/119、UI 98/35、Editor 304/74、Plugins 223/48；没有 `license-file` 声明；Plugins 12 个 Git packages 有 package LICENSE，但未完成逐文件内容验证。Git/Path/Vendor 的 license-file 内容未验证。
- 政策缺口：Root `deny.toml` 是 tracked 文件但处于 **UNAPPROVED BASELINE / DIAGNOSTIC ONLY**，仅用于 Root graph；vendor `deny.toml` 不适用；卫星 Workspace 无批准配置。无 Owner-approved license policy；未修改任何 deny.toml。在线检查超时 600s，离线检查虽 exit 0 但 stderr 有 `failed to fetch crates` / `no matching package named web-sys found`，只可作不完整诊断，不能证明合规。
- 结果：所有 4 个 `LIC-*` 仍为 `Unknown / PX`；License Compliance 各 workspace `NOT VERIFIED`。

### 2.5 Source Integrity（EC-03）

- 来源清单：Registry 688 unique / 1,096 lock occurrences（442 crate names，688/688 cache archive SHA-256 与 lockfile 匹配，688/688 official sparse index 匹配）；Git 12 packages / 12 occurrences（全部 `lapce/winit` rev `133268de675a4fda70816d78a7a1435eb972fea1`，GitHub commit/tree 存在，本地 checkout tree 匹配且仅 `.cargo-ok` untracked）；non-vendor Path 86 / 147 occurrences（existing/tracked/clean at HEAD）；Vendor 13 / 25 occurrences。
- 9 条 EC-03 Finding：5 VERIFIED（F-01 Registry、F-02 Git、F-03 non-vendor Path、F-04 floem-winit upstream base、F-06 published crate `tgui-winit-ohos 0.4.11` checksum）、2 PARTIALLY VERIFIED（F-05 local delta completeness、F-09 ohos local delta/ignored Cargo.lock）、1 NOT VERIFIED（F-07 clean VCS revision）、1 MISMATCH（F-08 NOTICE/README）。
- 关键未决事实：
  - `EC03-F-07`：`floom-winit-ohos` published crate 0.4.11 的 `.cargo_vcs_info.json` 为 commit `5ade05c042e0139693d80d31c4d8fd823aa41674` 且 `dirty=true`；GitHub commit/tree 存在但 tree 与 published crate 有差异（4 crate-only、8 modified、0 git-only），无 clean 0.4.11 tag。**精确干净 VCS revision 未确认，必须保留 NOT VERIFIED。**
  - `EC03-F-05`/`F-09`：本地 delta rationale/authorship 不完整；ignored/generated artifacts（5 个 path 目录，18 entries，含 ohos `Cargo.lock`/target）未内容验证。
  - `EC03-F-08`：Vendor NOTICE/README 与本地 delta 不符，保留 MISMATCH；这是文档/来源声明错误，不是恶意性结论。
- Checksum/commit match 只证明来源物完整性/对应关系，**不证明安全性、许可证合规或 clean VCS**。

### 2.6 Build-time（EC-04）

- Inventory：142 unique build-script packages / 94 names（workspace occurrences 77+20+58+62；Plugins 62 包括 22 个 workspace members）；52 unique proc-macro packages / 35 names；5 overlap packages；external build-script packages 120（118 Registry、1 Git、1 Vendor）。D-03 记录 workspace member build scripts 只在 Plugins 有 22，其他 0；workspace member proc macros 全部 0。
- Build-dependency：**92 declared edges**（Root 30 / UI 3 / Editor 23 / Plugins 36）与 **87 resolved edges**（28/3/21/35）；差异 5 条可由 static definition/filtering 解释（Root 2：`objc-sys -> cc`、`smithay-client-toolkit -> pkg-config`；Plugins 1；Editor 2；UI 0）。workspace-member manifest build edges 仅 Plugins 22；resolver unique targets 13/3/11/8；closure packages 61/3/67/20，其中 build-script 16/0/16/3，proc-macro 4/0/5/1。
- **DISC-002 已确认**：`raw/build-script-inventory.json` 顶层 `summary.declared_build_dependency_edges = 4` 与上述 92 冲突；数组和同目录另一 raw JSON 明确支持 92/87。4 保留为未解释记录错误，不据此改变统计结论。
- 四个 host `cargo check --workspace --locked --offline` 在 sandbox + 外部 CARGO_HOME/target 下 exit 0；Root 70 / UI 14 / Editor 42 / Plugins 25 compiled packages；Plugins 检查明确排除 `floom-plugin-camera` 与 `floom-plugin-webview`。Locks 未变。
- 行为静态扫描（heuristic）：build scripts 分类 51 cfg/link/env-only、34 rustc probes、29 native cc、8 pkg-config probes、6 OUT_DIR codegen、2 native+pkg-config、2 external git/fs、10 no action；proc-macro 命中 process 3、fs 10、network 0、env 10；未证明网络行为不存在（regex/static only），也不能代替 runtime syscall tracing。
- 重大未验证：camera/webview native SDK chains（camera 复制 header/编译 ObjC/C++/C + Linux GStreamer；webview header + GTK3/WebKit2GTK/JSC 或平台 frameworks）未纳入 host check；其他平台/target、完整链接/打包、运行时 syscall、完整语义审查均未验证。
- `EC04-F-01`、`F-02` 为 VERIFIED 事实性 inventory；`F-03`/`F-04` PARTIALLY VERIFIED；`F-05`（native SDK）NOT VERIFIED；全部 Finding 仍 `Unknown / PX`。**host cargo check 成功不能表述为完整 build chain 安全通过。**

### 2.7 Duplicate Dependency（EC-05）

- 静态统计（基于 D-03 metadata 的默认 resolve；未做新的 dependency resolution / all-features / target）：
  - 每组按 Workspace：Root 36 groups / 74 records；UI 5/10；Editor 27/60；Plugins 8/16。
  - 合计 **76 groups / 160 records / 40 unique duplicate names**；**74 multi-version groups**；**2 multi-source groups**（Root 和 Editor 的 `dpi@0.1.2` Path + Registry）；**40 target-conditioned items**。
  - 跨 Workspace：39 names 出现在多个 workspace，38 组跨 workspace version difference，64 shared `(name,version,source)` identities，7 shared identities 的不同 resolved features（`getrandom@0.3.4`、`objc2-app-kit@0.3.2`、`objc2-foundation@0.3.2`、`syn@2.0.119`、`syn@3.0.9`、`windows@0.58.0`、`windows-sys@0.61.2`）。
- `dpi@0.1.2`：Root 与 Editor 同时存在 Path `crates/vendor/floem-winit/dpi` 与 Registry `crates.io` 的两个来源身份；Plugins 存在 Git（`lapce/winit` rev `133268...`）中的 `dpi`。**证据不足以声称 Path/Registry/Git 内容或 API 等价**；多来源组计数按 Workspace 分别计入 Root/Editor（共 2），不跨 Workspace 去重合并为 1。F-06 保持 PARTIALLY VERIFIED，未做等价性/安全/许可证影响验证。
- 静态默认 feature resolve 不能表述为所有 target 上实际 feature activation；实际构建/运行、compatibility、source equivalence 及安全/许可证影响均未验证。
- 6 条 EC05-Finding 全部 PARTIALLY VERIFIED / Unknown / PX；无依赖去重或升级。

## 3. 证据不一致与更正需求

| 类型 | 数量/对象 | 处置 |
|---|---|---|
| 已确认记录/统计矛盾 | DISC-001、DISC-002 | 建议 errata/独立更正记录；不修改历史文件；待 Owner 决定 |
| 已确认 Vendor 文档/事实 mismatch | DISC-003 / EC03-F-08 | 保留 MISMATCH；建议单独 Vendor provenance follow-up；不修改 Vendor |
| 口径差异（非矛盾） | D-01 Phase1 11+1 vs 12+1；D-03 metadata 497 vs lock 498；EC-02 metadata 1279 vs list 1080/1082；EC-05 Root 36 vs D-03 35；EC-01 initial blocked vs continuation | 保留历史基线说明，不合并成同一统计；见 EC-06 `evidence-reconciliation.md` 与 `discrepancy-register.json` |
| 未解决技术缺口 | EC03-F-07/F-05/F-09/F-08 关联差异、License、Build native SDK、Security yanked/non-Registry 等 | 保持 Findings 开放，按 [remaining-evidence-gaps.md](remaining-evidence-gaps.md) 和 [owner-decision-matrix.md](owner-decision-matrix.md) 处理 |

## 4. Finding 与风险状态结论

- **D-03/D-04 历史 20 条**：未删除、未改 ID、未重新定级；最新证据状态按 EC-01～EC-05 更新，但全部仍为 `Unknown / PX`。
- **EC-03/EC-04/EC-05 新 20 条**：全部保留；其中事实已验证的条目（EC03-F-01～04/F-06、EC04-F-01/F-02）也不因此被关闭。
- **EC-01 8 Advisories**：作为独立 Advisory Observation 保留；不新增 Finding；是否补证/如何处理由 Owner 决定（OR-D11），没有风险接受或修复授权。
- **Confirmed risk**：现有证据不足以确认 D-04 意义下的 confirmed risk；但未验证不等于低风险，按 D-02 `Unknown ≠ Low` 和 `PX ≠ Low` 保持开放。
- **Closable Risk Dimensions**：0。Security、License、Source Integrity、Build-time、Duplicate Dependency 均不能从现有证据关闭。

## 5. 本轮未执行与不可推断事项

- 未执行新的 Cargo audit/deny、依赖解析、下载、安装、联网取证、build/test/benchmark/PoC。
- 未修改源码、manifest、lockfile、配置、CI、脚本；未修改 D-01～EC-06 历史证据；未执行 Git 写操作。
- 不能从静态 check/checksum 推断：运行时安全性、完整目标平台构建安全、许可证法律合规、Vendor 作者意图/恶意性、dpi 来源等价性、所有 target 的 feature activation。
- 所有 Owner 决策见 [owner-decision-matrix.md](owner-decision-matrix.md)；未作决定时保持默认开放状态。
