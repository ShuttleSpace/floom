# GAP-21 EC-06 — Evidence Discrepancy Reconciliation

> 文档状态：**COMPLETED / READ-ONLY RECONCILIATION — PENDING OWNER REVIEW**
>
> 基线：`main` @ `4bec0234eecf9409fd9121a37de61336c275375e`（历史证据分别在 D-01 `de0021...`、D-02 `78b940...`、D-03/D-04/EC-01～EC-05 `4bec02...` 基线上形成；见 [baseline-reconciliation.md](baseline-reconciliation.md)）
>
> 本阶段不执行新扫描、不安装工具、不联网获取数据、不重新解析依赖、不构建/测试/benchmark/PoC、不修复 Finding、不修改历史证据或源码配置。

## 1. 结论摘要

1. **输入证据完整可读**：D-01、D-02 两份政策/决策文件，以及 D-03、D-04、EC-01、EC-02、EC-03、EC-04、EC-05 共 **252 个文件**均存在且可读；四个受控 lockfile 的 SHA-256 在各阶段一致。
2. **确认矛盾 3 项**：EC-01 initial README 将 D-04 记为 `APPROVED`（实际 D-04 为 `PENDING OWNER REVIEW`、OD-01 pending）；EC-04 raw `build-script-inventory.json` 顶层标量 `declared_build_dependency_edges=4` 与同一文件 workspace map 求和 92、其他 raw 和文档 92 冲突；EC-03 记录的 vendor NOTICE/README 陈述与观测到的本地 delta 不一致（`EC03-F-08`, MISMATCH）。
3. **统计口径差异 11 项**（SCOPE 7 + COUNTING 4）：D-01 的 11+1 vs 当前 12+1、不同阶段 HEAD、metadata 1,279 vs lock 1,280、metadata vs cargo-deny list 1,080/1,082、SPDX_INVALID 47 vs list 39、metadata vs unique source 799、path/build-script/proc-macro/duplicate 的 occurrence/unique/group/record 计数等均在各自口径下可解释。逐项见 [evidence-reconciliation.md](evidence-reconciliation.md) 与 `raw/discrepancy-register.json`。
4. **证据更新 4 项**：EC-01 initial blocked → continuation-01 扫描结果；D-03/D-04 的 SEC/LIC/SRC/BLD/DUP 证据状态分别被 EC-01～EC-05 补充；D-03/D-04 的 `Observed` / `NOT VERIFIED` 历史状态保留，不覆盖。
5. **未解决 7 项**：`tgui-winit-ohos 0.4.11` 精确干净 VCS revision、vendor local delta/ignored artifacts、EC-01 yanked 与非 Registry 覆盖、EC-02 未批准策略与法务/文件内容缺口、EC-04 camera/webview native SDK 及跨目标/完整链接/运行时、EC-05 target/feature 实际激活与 `dpi` 来源等价性等。
6. **Finding 统一 Register**：保留 D-03/D-04 的 **20 个历史 Finding**（全部 `Unknown / PX`）；EC-03 新增 9 个、EC-04 新增 5 个、EC-05 新增 6 个，共 **20 个新 EC Finding**（全部 `Unknown / PX`）；EC-01 的 8 条 RustSec 命中无新 Finding ID，按证据观察项单列；EC-02 未新增 Finding ID，仅增强 4 个 `LIC-*` 证据。总计 40 个 Finding + 8 个 advisory observation；详见 [findings-register.md](findings-register.md) 和 `raw/findings-register.json`。
7. **Coverage 状态**：GAP-21 仍为 **OPEN**；Technical Coverage 仍为 **NOT VERIFIED**；**没有任何 Risk Dimension 可由现有证据关闭**。EC-03 的 Registry/Git/Path 静态身份检查和 EC-04 的 host `cargo check` 均不得表述为完整构建链安全通过或运行时可用性证明。
8. **当前禁止事项**：禁止修复、关闭 Finding、风险接受/豁免、重新分类、启动 VND-01/DEP-03 或后续工作；Owner Review 前不得将证据更新当作整改授权。
9. **工作区最终状态**：除既有历史未跟踪证据目录外，仅新增本 EC-06 目录；无源码、manifest、lockfile、配置、CI 或脚本改动；临时分析产物不在仓库内，未保留无长期价值临时文件。

## 2. 范围与方法

只读核对以下输入：

- `docs/architecture-2.0/gap-21-d01-supply-chain-coverage-baseline.md`
- `docs/architecture-2.0/gap-21-d02-supply-chain-risk-classification.md`
- `docs/architecture-2.0/gap-21-d02-owner-decision-record.md`
- `docs/architecture-2.0/gap-21-d03/`、`gap-21-d04/`、`gap-21-ec-01/`～`gap-21-ec-05/`

方法：

- 读取历史治理文档、Finding 表、coverage matrix、compliance/evidence index、baseline JSON、raw summary/TSV/JSON 和 lockfile 哈希记录；
- 对计数按 workspace 求和、按跨 workspace 去重、按 lock entry/metadata package/group/record 分别复核；
- 对每个阶段记录其 HEAD、branch、状态、证据时间与 lock 哈希；
- 对 Finding 只做登记和证据状态对账，不重算等级、不关闭、不修复。

验证程序与 manifest 说明见 `raw/verification-procedure.md` 与 `raw/evidence-manifest.sha256`。历史输入证据的 252 个文件哈希已写入 manifest。

## 3. 交付物

| 文件 | 内容 |
|---|---|
| [evidence-reconciliation.md](evidence-reconciliation.md) | 差异总表、分类统计、阶段基线与证据更新关系 |
| [baseline-reconciliation.md](baseline-reconciliation.md) | 4 个 Workspace、4 个 lock、86 members、13 vendor、22 build chain、25 extra 声明、各阶段 HEAD/时间 |
| [source-identity-reconciliation.md](source-identity-reconciliation.md) | metadata/lock、EC-03 来源统计、EC-05 重复/多来源、`dpi@0.1.2` 三来源身份 |
| [security-license-reconciliation.md](security-license-reconciliation.md) | EC-01 8 个 advisory/4 Workspace 状态/yanked 限制；EC-02 1,279、47 SPDX_INVALID、策略/文件/法务缺口 |
| [build-duplicate-reconciliation.md](build-duplicate-reconciliation.md) | EC-03 source integrity 9 findings、EC-04 build-time 5 findings、EC-05 duplicate 6 findings 及边界 |
| [findings-register.md](findings-register.md) | 20 历史 Finding + 20 EC Finding + 8 EC-01 advisory 观察项 |
| [unresolved-items.md](unresolved-items.md) | 未解决事项、Owner 决策项、禁止/未授权事项 |
| [coverage-matrix.md](coverage-matrix.md) | A–H 核对要求覆盖矩阵与剩余 Technical Coverage 缺口 |
| `raw/baseline.json` | 基线、lock 哈希、阶段 HEAD、输入完整性与治理状态 |
| `raw/discrepancy-register.json` | 30 条差异记录与六分类统计 |
| `raw/findings-register.json` | 48 条 Register 记录（40 Finding + 8 advisory observation） |
| `raw/evidence-reference-index.json` | 关键证据路径、章节与支持结论索引 |
| `raw/verification-procedure.md` | 只读核对流程与 manifest 验证命令 |
| `raw/evidence-manifest.sha256` | 252 个历史输入文件的 SHA-256 |

## 4. 完成标准对照

| 完成标准 | 结论 |
|---|---|
| 输入证据是否完整可读 | 是；252/252 文件存在可读，无缺失目录/文件 |
| 确认的数字差异及计数口径 | 见 discrepancy register：30 条，其中确认矛盾 3、scope 7、counting 4、evidence update 4、unresolved 7、no discrepancy 5 |
| 来源身份差异 | EC-03 四来源统计与 EC-05 `dpi` 三来源身份已对账；内容/API 等价性未证明 |
| Finding 当前状态及历史变化 | 40 Finding 全 `Unknown / PX`；历史状态保留；证据状态更新均注明出处；8 advisory 单列 |
| 已解决/未解决/Owner 决策 | 已解释差异 16（scope+counting+no discrepancy）；证据更新 4；未解决 7；Owner 决策见 [unresolved-items.md](unresolved-items.md) |
| GAP-21 是否仍有 Technical Coverage 缺口 | 是；GAP-21 OPEN，Technical Coverage NOT VERIFIED |
| 是否存在可关闭的 Risk Dimension | 否；SEC/LIC/SRC/BLD/DUP 均有未验证边界，不能关闭 |
| 当前禁止修复及未授权事项 | 全部整改、Finding 关闭、风险接受/豁免、VND-01、DEP-03 等均未授权 |
| 工作区状态与临时产物 | 仅新增 EC-06 证据目录；无源码/配置改动；仓库外临时分析材料已清理 |

EC-06 到此停止，等待 Owner Review。
