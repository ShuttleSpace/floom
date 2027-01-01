# EC-06 Verification Procedure

> 范围：只读核对历史证据；不包含任何新的 Cargo audit/deny、依赖解析、下载、安装、构建、测试、benchmark、PoC 或联邦网络访问。  
> 本文件与 `evidence-manifest.sha256` 一起保留，供复核 EC-06 输入未被修改及核对方法可重复。

## 1. 输入清单与完整性

输入路径（相对仓库根）：

- `docs/architecture-2.0/gap-21-d01-supply-chain-coverage-baseline.md`
- `docs/architecture-2.0/gap-21-d02-supply-chain-risk-classification.md`
- `docs/architecture-2.0/gap-21-d02-owner-decision-record.md`
- `docs/architecture-2.0/gap-21-d03/`
- `docs/architecture-2.0/gap-21-d04/`
- `docs/architecture-2.0/gap-21-ec-01/`
- `docs/architecture-2.0/gap-21-ec-02/`
- `docs/architecture-2.0/gap-21-ec-03/`
- `docs/architecture-2.0/gap-21-ec-04/`
- `docs/architecture-2.0/gap-21-ec-05/`

共 **252 个历史输入文件**；全部存在且可读（见 `baseline.json` `input_evidence.file_counts` 与 `missing_inputs`）。  
`evidence-manifest.sha256` 每行格式为 `<sha256><两个空格><relative-path>`，覆盖上述 252 个文件；文件顺序为路径排序。EC-06 自身输出不列入该输入 manifest。

### 验证历史输入未被修改

在仓库根目录执行：

```bash
shasum -a 256 -c docs/architecture-2.0/gap-21-ec-06/raw/evidence-manifest.sha256
```

或 Linux：

```bash
sha256sum -c docs/architecture-2.0/gap-21-ec-06/raw/evidence-manifest.sha256
```

期望：252 行全部 `OK`。如任一 `FAILED`，说明输入历史证据发生变化，EC-06 对账结论需重新评估；不得在不说明的情况下接受。

## 2. 只读对账步骤（实际执行范围）

1. **仓库状态与基线**：只读执行 `git status --short --branch`、`git rev-parse HEAD`，记录 branch `main`、HEAD `4bec0234eecf9409fd9121a37de61336c275375e`、未跟踪历史证据目录；未执行 git commit/push/fetch/pull/merge/rebase。
2. **输入枚举**：只读枚举上述路径，统计目录文件数，确认历史输入 252 文件可读；未寻找替代证据。
3. **Lockfile 身份**：只读哈希四个 `Cargo.lock`（Root、floom-ui、floom-editor、floom-plugins），对照各阶段 baseline/README/evidence-index 记录的 SHA-256 与 entries；不解析/更新依赖。
4. **计数核对**：
   - D-03 `workspace-inventory.md` / `analysis-summary.json` / `raw/*metadata.out`、EC-01/EC-02/EC-03/EC-04/EC-05 README、findings、coverage、raw JSON；
   - 对 metadata package、lock entry、unique source package、duplicate group、duplicate record、target-conditioned item 分别核算口径；
   - 特别核算 EC-04 `build-script-inventory.json` 的 `declared_build_dependency_edges` 顶层标量与 `declared_build_dependency_edges_by_workspace` 求和、`build-dependency-inventory.json` 总数；
   - 特别核对 `dpi@0.1.2` 在 Root/Editor metadata 的 Path/Registry 记录与 Plugins Git 记录。
5. **Finding 对账**：读取 D-03 `risk-register.md`、D-04 `finding-assessment.md`/`owner-decisions.md`/`evidence-gaps.md` 与 EC-01..EC-05 findings/compliance/coverage；建立 20 历史 Finding + 20 EC 新 Finding + 8 EC-01 advisory 观察的 Register；原状态与最新证据状态分列，保留引用。
6. **差异分类**：按 `CONFIRMED_CONTRADICTION` / `SCOPE_DIFFERENCE` / `COUNTING_DIFFERENCE` / `EVIDENCE_UPDATE` / `UNRESOLVED` / `NO_DISCREPANCY` 逐条归类，机器记录写入 `discrepancy-register.json`（30 条）。
7. **交叉核对**：核对 EC-01 advisory 受影响 4 package 与 EC-05 duplicate union（结果均不在 76 groups/40 union）；核对 EC-02 47 metadata invalid vs 39 list invalid 的过滤说明；核对 EC-03 `F-07` dirty VCS、`F-08` NOTICE mismatch、`F-05/F-09` local delta；核对 EC-04 host check 边界与 camera/webview 排除；核对 EC-05 target/feature 限制。
8. **输出生成**：由上述只读事实生成 EC-06 Markdown 与 JSON、manifest；未修改 D-01～D-04/EC-01～EC-05 历史文件，未修改源码/manifest/lockfile/配置/CI/脚本。

## 3. 分类与证据引用规则

- 每个结论必须能追溯到具体历史文件与章节/记录；`evidence-reference-index.json` 给出关键路径、章节与支持内容；`discrepancy-register.json` 每条包含 left/right 及 reconciliation；`findings-register.json` 每条包含完整 `evidence_references`。
- 同一指标才可判 `CONFIRMED_CONTRADICTION`；范围/图过滤差异归 `SCOPE_DIFFERENCE`，unique/occurrence/group/record 差异归 `COUNTING_DIFFERENCE`，后续证据补充归 `EVIDENCE_UPDATE`，不能解释的保持 `UNRESOLVED`，核对一致归 `NO_DISCREPANCY`。
- 证据更新不覆盖历史 Finding 状态；历史 `NOT VERIFIED` / `Observed（风险评估未完成）` 保留在 Register 的“原始证据状态”列。
- 不把静态依赖可达性当运行时可利用；不把非标准 SPDX 写法当许可证违规；不把非空 license 字段当合规；不把 host `cargo check` 成功当完整构建链安全通过；不把 EC-05 默认 feature 静态解析当所有 target 实际 activation；不消除 EC-03 F-07 未确认的 ohos clean VCS 事实。

## 4. 临时产物与清理

- 分析用脚本/中间结果仅在仓库外临时目录；无持久化仓库内临时文件（EC-06 正式输出除外）。
- EC-06 输出目录仅保留正式 Markdown/JSON/manifest 证据，供 Owner Review 与复核。
- 若发现历史证据错误，只在 EC-06 文档/JSON 中保留更正建议（DISC-001/002/003），不修改源文件。

## 5. 复核输出

- 机器可读基线与统计：`baseline.json`、`discrepancy-register.json`、`findings-register.json`、`evidence-reference-index.json`。
- 人读结论：`../README.md`、`../evidence-reconciliation.md`、`../baseline-reconciliation.md`、`../source-identity-reconciliation.md`、`../security-license-reconciliation.md`、`../build-duplicate-reconciliation.md`、`../findings-register.md`、`../unresolved-items.md`、`../coverage-matrix.md`。
- 输入完整性：`evidence-manifest.sha256`。
