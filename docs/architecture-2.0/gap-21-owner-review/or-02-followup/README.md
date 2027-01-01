# GAP-21 OR-02 — Final Governance Reconciliation & F-07/F-08 Focused Verification

> **文档状态**：`COMPLETED / PENDING OWNER FINAL CODING GATE`  
> **Baseline**：branch `main`，HEAD `4bec0234eecf9409fd9121a37de61336c275375e`  
> **实际核验时间（UTC）**：`2027-01-01T11:33:32Z`  
> **治理状态**：GAP-21 `OPEN`；Technical Coverage `NOT VERIFIED`；Remediation `NOT AUTHORIZED`；PoC-SUP-01 `NOT AUTHORIZED`

## 1. 结论摘要

1. **治理对账**
   - **DISC-001**：在 GAP-21 的正式决策记录中，没有找到 D-04 / OD-01 的 Owner 批准记录。`docs/architecture-2.0/gap-21-ec-01/README.md:27` 的 `D-04: APPROVED` 没有正式依据；D-04 当前唯一有证据支持的状态仍是 **`COMPLETED / PENDING OWNER REVIEW`**，OD-01 仍为 `待决定`。不能记录任何 D-04 批准日期或批准范围。
   - `docs/architecture-2.0/phase-2-reconciliation/owner-closure.md` 中的 `OD-01 — APPROVED`（记录日期 2026-12-30，基线 `b71197aa`）属于 **Phase 2 / Floom 2.0 Vision** 的另一套 OD-01，不是 GAP-21 D-04 的 OD-01，不能作为本次批准证据。
   - **DISC-002**：EC-04 `raw/build-script-inventory.json` 顶层 `summary.declared_build_dependency_edges = 4` 是记录错误。可核对原始数据给出的 canonical 计数为 **92 条 manifest-declared build-dependency edges** 与 **87 条 resolved build edges**（Root 30/28、UI 3/3、Editor 23/21、Plugins 36/35）。`4` 仅与受控 Workspace 数量 / map key 数量相等；生成器脚本 `/tmp/ec04/analyze.py` 已不存在，**具体生成代码原因仍无法直接证明**。建议以独立 errata 保留原值、记录 92/87，不修改历史 JSON。
   - **F-07 / F-08**：官方公开上游核对完成，但两项 Finding 均不关闭。`EC03-F-07` 保持 `NOT VERIFIED`；`EC03-F-08` 保持 `MISMATCH`。未发现足以证明恶意行为的证据，也不把文档不一致等同于恶意。
2. **F-07 要点**：`tgui-winit-ohos 0.4.11` 的 crates.io 归档与索引 checksum 一致，归档 sha256 为 `5af92abcbd0be886ac0ccadcfefa3134dd2fc0d1524535b9d5e176d55426a7e7`。发布包 `.cargo_vcs_info.json` 指向 `5ade05c042e0139693d80d31c4d8fd823aa41674` 且 `dirty=true`。官方仓库无 `0.4.11` tag；`5ade05c` 的 tree 与发布包仍有 8 个文件不同。仓库 `main` HEAD `e48a2d9ef838c69e726bfaae465c7dae2c747388` 的包源文件与发布包在忽略打包产物、示例和换行差异后内容接近，但它不是发布元数据指定的 revision，不能据此宣称找到“精确、干净”的 VCS revision。
3. **F-08 要点**：两份 Vendor NOTICE 的本地差异声明均与观察到的文件差异不符。`floem-winit` 有 24 个已修改文件（14 个仅格式、10 个实质或其他）及新增文件，不符合“其余 byte-identical”；`floom-winit-ohos` 除重命名/retarget 外还有 `ffi.rs`、`event_loop.rs`、`lib.rs` 等实质行为/API 修改，不符合“Two renames, no logic change”。部分 iOS open-URL 相关修改与 NOTICE 目的相关，但多数额外修改缺少作者、日期、issue/PR 或逐文件理由记录。
4. **Coding Gate 建议**：本包不自行授予 Coding 或 Remediation 权限。建议 Owner 在最终 Coding Gate 上仅允许 **不改变供应链输入的产品代码工作**、并保留本文件列出的禁止范围与约束；任何依赖/Vendor/锁文件/安全策略改动仍需单独授权。当前 40 个 Finding 全部保持 `Unknown / PX`，8 个 RustSec Advisory 保持独立观察，没有 Finding 被关闭、合并、重编号或降级；没有任何 Risk Dimension 可从现有证据关闭。

## 2. 输入证据完整性与基线

- 只读输入均存在且可读：D-01、D-02（两份文档）、D-03、D-04、EC-01、EC-02、EC-03、EC-04、EC-05、EC-06、OR-01。
- EC-06 manifest（252 个历史输入文件）校验 `OK`；OR-01 manifest（280 个文件，包含 EC-06 与 OR-01 文档）校验 `OK`。
- 四个 lockfile 哈希与前序阶段一致：
  - `Cargo.lock`：`5516705366e67feec6f71ec7e803822fa80fe3dd50d0f07a6ec182704825654d`
  - `crates/ecosystem/floom-ui/Cargo.lock`：`4f7657087a29dc38ef0d60119cbcedd966abbad2c05eb5a68502f02fe7cafe26`
  - `crates/ecosystem/floom-editor/Cargo.lock`：`edb0f50d21a6b6328b07350fc19584cf69f26fd5886edb65086af391d0ab0afd`
  - `crates/ecosystem/plugins/Cargo.lock`：`1730aa9fef1943b607e01afb78c7fe105b76cf4a5ce2cc525f8ec2a9baae57e5`
- OR-02 开始时工作区只有既有未跟踪 GAP-21 证据目录；未发现 tracked 修改。OR-02 只新增 `docs/architecture-2.0/gap-21-owner-review/or-02-followup/`，不修改 D-01～EC-06 或 OR-01 历史文件。

## 3. 工作包结果

| 工作包 | 结果 | 证据 |
|---|---|---|
| A1 DISC-001 D-04 / OD-01 状态 | 无正式 D-04 批准记录；当前权威状态 `COMPLETED / PENDING OWNER REVIEW`；建议独立更正记录 | [governance-reconciliation.md](governance-reconciliation.md) |
| A2 DISC-002 build dependency edges | canonical `92 declared / 87 resolved`；顶层 scalar `4` 为错误字段；生成器根因无法直接证明 | [governance-reconciliation.md](governance-reconciliation.md) |
| B1 F-07 clean VCS | 发布 crate checksum 与官方索引一致；发布元数据指向 `5ade05c` dirty=true；无 0.4.11 tag；**保持 `NOT VERIFIED`** | [f07-source-verification.md](f07-source-verification.md) |
| B2 F-08 Vendor provenance | 两份 NOTICE/patch README 与文件差异不一致；**保持 `MISMATCH`**；不推断恶意 | [f08-vendor-provenance.md](f08-vendor-provenance.md) |
| Coding Gate readiness | 建议条件性进入 Coding；限定范围、禁止事项与供应链约束见文档 | [coding-entry-readiness.md](coding-entry-readiness.md) |
| 未解决事项 | 治理记录、生成器根因、F-07/F-08 及既有技术缺口均保持开放 | [unresolved-items.md](unresolved-items.md) |

## 4. 边界声明与执行限制

- 未执行新的 `cargo audit`、`cargo deny`、依赖解析、工具安装、构建、测试、benchmark 或 PoC。
- 未修改任何源码、Vendor、Cargo.toml、Cargo.lock、配置、CI、脚本或历史证据。
- 未执行 Git commit / push / fetch / pull / merge / rebase。
- 为 B1/B2 定向核验，仅访问了官方公开上游来源（`api.github.com`、`codeload.github.com`、`static.crates.io`、`index.crates.io`）并下载到仓库外临时目录；未进行其他联网范围取证。
- 下载的临时文件在核验完成后删除；保留的复核信息为本文档与 `raw/verification-results.json` 中的 URL、固定 revision、checksum、字段值和哈希。
- 未启动 VND-01、DEP-03、PoC-SUP-01 或任何修复/清理操作；本包不构成风险接受、风险豁免、Finding 关闭或修复授权。

## 5. 交付物

| 文件 | 用途 |
|---|---|
| [README.md](README.md) | 总览、结论摘要与边界声明 |
| [governance-reconciliation.md](governance-reconciliation.md) | DISC-001 / DISC-002 独立对账与更正建议 |
| [f07-source-verification.md](f07-source-verification.md) | F-07 `tgui-winit-ohos 0.4.11` 来源核验 |
| [f08-vendor-provenance.md](f08-vendor-provenance.md) | F-08 Vendor 本地差异与文档声明核验 |
| [coding-entry-readiness.md](coding-entry-readiness.md) | 最终 Coding Gate 的范围、禁止项与供应链约束建议 |
| [unresolved-items.md](unresolved-items.md) | 未解决事项及后续授权需求 |
| [raw/baseline.json](raw/baseline.json) | OR-02 基线快照（机器可读） |
| [raw/verification-results.json](raw/verification-results.json) | 四项核验结果、官方来源与哈希（机器可读） |
| [raw/evidence-manifest.sha256](raw/evidence-manifest.sha256) | 输入证据与 OR-02 交付物 SHA-256 清单 |
