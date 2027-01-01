# OR-01 — Remaining Evidence Gaps

> 说明：本清单区分“必须补充的关键证据”“需要专项 Owner 授权/决定的事项”和“可以暂缓的工作”。它不授权任何扫描、构建、下载、修复或 Git 操作；每条缺口均保留原 Finding/Advisory 来源。  
> 主要依据：`gap-21-ec-06/raw/findings-register.json`、`gap-21-ec-06/raw/discrepancy-register.json`、EC-01～EC-05 各 `README.md` / `findings.md` / `coverage-matrix.md`、D-04 `owner-decisions.md`。

## A. 必须补充的关键证据（需另行授权）

### A-1 `EC03-F-07` — `tgui-winit-ohos 0.4.11` 精确干净 VCS revision

- **当前状态**：`NOT VERIFIED`；`.cargo_vcs_info.json` 指向 commit `5ade05c042e0139693d80d31c4d8fd823aa41674`，但 `dirty=true`；GitHub commit 存在（tree `c156212d4c9a2f0dbe57251bbe1c91d37d6a0432`），与 published crate tarball 有 4 个 crate-only / 8 个 modified / 0 git-only 差异；未发现 clean 0.4.11 tag。
- **证据**：`gap-21-ec-03/vendor-provenance.md` §2；`gap-21-ec-03/findings.md` F-07；`gap-21-ec-03/raw/*`。
- **不得替代**：published crate checksum 匹配（F-06）不等于 clean VCS；不能擅自将 F-07 标记为已验证或关闭。
- **建议**：保留 NOT VERIFIED；若 Owner 批准，纳入独立的 Vendor provenance follow-up（OR-D04 / OR-D06）。

### A-2 License 政策、文件内容与来源合规缺口（EC-02 / `LIC-*`）

- **当前状态**：License Compliance 四个 Workspace 均 `NOT VERIFIED`；4 个 `LIC-*` 为 `Unknown / PX`。
- **缺口**：
  1. 无 Owner-approved license policy；Root `deny.toml` 是未批准的基线/诊断配置，卫星 Workspace 无批准配置；
  2. `license-file` 字段/文件内容与法律兼容性未验证（metadata 记录 license 文件存在/缺失；47 个 `SPDX_INVALID` 仅做结构分类，不等于违规）；
  3. Git / Path / Vendor 的 license-file 内容与复合表达式法务判断未完成；
  4. Root online check timeout；offline check 不完整；卫星检查未执行。
- **证据**：`gap-21-ec-02/README.md`；`gap-21-ec-02/evidence-index.md`；`raw/` 中 metadata/list/deny 证据。
- **建议**：先形成政策范围和文件内容验证计划，再由 Owner 明确批准授权（OR-D05 / OR-D06）；在政策与内容验证前不得声称合规。

### A-3 Build-time 原生 SDK 与完整构建链缺口（EC-04 / `BLD-*`、`EC04-F-05`）

- **当前状态**：host `cargo check` 只在四 Workspace（Plugins 排除 camera/webview）exit 0；`EC04-F-05` 为 `NOT VERIFIED`；`EC04-F-03/F-04` PARTIALLY VERIFIED。
- **缺口**：
  1. `floom-plugin-camera` 与 `floom-plugin-webview` 的 native SDK/toolchain 构建链（ObjC/C++/C、GStreamer、GTK/WebKit/JSC/framework）未验证；
  2. 其他目标平台/三元组、完整链接与打包、运行时 syscall 跟踪未验证；
  3. build.rs/proc-macro 的静态 heuristic 不能证明没有动态网络/文件行为，完整语义审阅未完成。
- **证据**：`gap-21-ec-04/README.md`；`build-behavior-review.md`；`raw/build-script-inventory.json`；`raw/build-dependency-inventory.json`；`raw/host-check*.json`。
- **相关记录**：DISC-002 统计记录错误仍在 `raw/build-script-inventory.json` 顶层；应通过 OR-D02 保留原始值并更正记录。
- **建议**：优先做受控的 scoped 计划，不把 host check 当成完整 build security pass（OR-D06 / OR-D07）。

### A-4 Security yanked、非 Registry 覆盖与 advisory 暴露证据（EC-01 / `SEC-*`、8 Advisories）

- **当前状态**：`SEC-*` 为 PARTIALLY VERIFIED / Unknown / PX；8 个 advisory 独立记录，未转为 Finding。
- **缺口**：
  1. yanked 检查的 630 个 not found errors 未解决；
  2. Git / Path / Vendor 来源不在默认 advisory coverage 内；
  3. 8 个 advisory 的 target/feature 激活、运行时暴露、实际可利用性未建立；静态 reverse path 仅 partial；
  4. 没有 Owner 决定是否进行 triage 或修复。
- **证据**：`gap-21-ec-01/continuation-01-cargo-audit-0.23.0/README.md`；`workspace-results.md`；`advisory-findings.md`；`raw/*`。
- **建议**：保留 8 个 Advisory Observation；不将其改为 8 个 Finding。是否需要补证/triage 由 OR-D11 / OR-D06 决定；不得声称已证明实际可利用性。

### A-5 Vendor 本地 delta、ignored artifacts 与文档 mismatch（EC-03 / `EC03-F-05/F-08/F-09`）

- **当前状态**：F-05/F-09 为 `PARTIALLY VERIFIED`；F-08 为 `MISMATCH`；本地/上游文件 delta 已枚举，但 rationale/authorship、ignored `Cargo.lock`/target 未验证。
- **缺口**：
  1. `floem-winit` 24 modified（14 formatting-only、10 substantive/other）+ 2 added 的作者、来源、理由及上游对照未完整记录；
  2. `floom-winit-ohos` 6 modified tracked files 的来源与变更理由、ignored `Cargo.lock`/generated artifacts 内容未验证；
  3. NOTICE/README 声明与观察不符，需要独立文档更正/来源 follow-up。
- **证据**：`gap-21-ec-03/vendor-provenance.md` §1–§3；`gap-21-ec-03/findings.md` F-05/F-08/F-09；`crates/vendor/floem-winit/NOTICE.md`；`crates/vendor/floom-winit-ohos/NOTICE.md`。
- **建议**：保留 MISMATCH；仅在 Owner 批准后启动单独 Vendor provenance follow-up（OR-D03 / OR-D04 / OR-D06）；不得修改 Vendor/NOTICE/README 或启动 VND-01。

### A-6 Duplicate dependency 的实际激活、运行时与 dpi 等价性（EC-05 / `DUP-*`）

- **当前状态**：6 条 `EC05-F-*` 为 PARTIALLY VERIFIED / Unknown / PX；当前为静态默认 resolve 证据。
- **缺口**：
  1. 所有 target/feature 下的实际激活与 build/runtime execution 未验证；
  2. `dpi@0.1.2` 的 Path / Registry / Git 来源内容或 API 等价性未证明；
  3. duplicate 的 compatibility、security、license impact 未评估。
- **证据**：`gap-21-ec-05/README.md`；`findings.md` F-01～F-06；`raw/*`（D-03 metadata 默认解析）。
- **建议**：作为后续 scoped 证据工作，不启动依赖升级/去重（OR-D06 / OR-D09）。

## B. 需要专项 Owner 决策的事项

| 事项 | 关联决策 | 当前默认 | 需 Owner 决定什么 |
|---|---|---|---|
| D-04 状态矛盾及 D-04 验收 | OR-D01 | D-04 `COMPLETED / PENDING OWNER REVIEW`；OD-01 pending | 是否确认当前状态、发布 errata、另行验收 D-04 assessment（不等于风险接受） |
| EC-04 统计矛盾 | OR-D02 | raw `4` 保留，文档使用 92/87 | 是否接受独立更正记录；是否要求修正生成器（未来单独授权） |
| Vendor F-08 处理方法 | OR-D03 | F-08 `MISMATCH`；不修改 Vendor | 是否批准单独的 Vendor provenance follow-up |
| Vendor F-07 clean VCS 证据 | OR-D04 | F-07 `NOT VERIFIED` | 是否将 clean VCS 证据纳入后续 scoped 工作 |
| License 政策与证据补全 | OR-D05 | 无批准政策；LIC-* Unknown/PX | 是否批准政策范围、license-file/法务验证计划 |
| 是否启动下一轮技术验证 | OR-D06 | 无新扫描/构建/网络/安装 | 是否批准 scoped evidence plan 及范围 |
| 是否进入 Remediation Authorization | OR-D07 | `NOT AUTHORIZED` | 是否继续保持不进入；若进入需独立计划和授权 |
| Vendor 剩余风险是否接受 | OR-D08 | 未接受；Vendor 缺口开放 | 是否接受（当前证据不支持立即接受）；任何接受需记录范围/控制/期限 |
| 依赖来源/升级/替换/Vendor 修改授权 | OR-D09 | 未授权；不启动 VND-01/DEP-03 | 是否批准具体依赖变更/例外（需证据和计划） |
| GAP-21 / Risk Dimension 关闭 | OR-D10 | GAP-21 OPEN；无维度可关闭 | 是否仍保持全开放；是否有任何关闭决定（现有证据不支持） |
| EC-01 8 个 Advisory Observation triage | OR-D11 | 独立 Advisories，不新增 Finding | 是否批准后续 exposure/triage 工作或维持观察 |
| Review accepted 的语义边界 | OR-D12 | 审阅接受不等于风险接受/修复授权 | 确认该治理边界 |

## C. 可以暂缓的工作（须说明理由和重新审查条件）

- **所有 target/feature 的完整构建矩阵**：在 owner 批准 scoped plan、目标平台/工具链与授权边界明确前暂缓；理由是本轮无 build/网络授权且风险集中需要优先处理高危来源和 native SDK 缺口。
- **依赖升级、去重、替换或 Vendor sync**：在 evidence completion、风险分级和 remediation authorization 前暂缓；不得由 advisory 命中自动触发修改。
- **Vendor NOTICE/README 改写**：在来源核验和 Owner 批准前暂缓；否则会掩盖原始 mismatch 证据。
- **许可证 allow/deny 规则调整**：在政策范围、法务判断和 Owner 批准前暂缓；不得以当前非标准 SPDX 字符串直接做 allow/deny 结论。
- **全面运行时 syscall tracing / PoC / 自动修复**：属于后续独立授权范围；本轮不启动 `PoC-SUP-01`、`VND-01`、`DEP-03`。
- 暂缓不是关闭：所有相关 Finding 继续保持开放；触发重新审查的条件是 Owner 对相应决策作出明确决定、或出现新的经授权证据。
