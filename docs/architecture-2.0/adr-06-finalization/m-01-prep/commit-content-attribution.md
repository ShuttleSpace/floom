# OR-06-GIT-02 — Commit 759f1294 全量内容归属核对

**状态：COMPLETED（只读核对，未修改任何文件/提交/工作区状态）。**
**结论摘要：326 个文件中 9 个属 OR-06 原授权范围，317 个可归属到既有已批准/已交付成果，0 个无法追溯；未发现临时文件、无关修改或内容异常。建议 Owner 追认该精确 SHA，同时把该提交记录为「累积提交（mixed-scope bundle）」而非 OR-06 专属提交。**

## 1. 基线与身份

| 项 | 值 |
|---|---|
| Commit | `759f1294e2383a673f60f32ac2989a08f6d849e4` |
| Parent | `4bec0234eecf9409fd9121a37de61336c275375e` |
| Author / Committer | `humphrey <dang8080@qq.com>` |
| 时间 | `2027-01-01T22:28:52+08:00` |
| Subject | `governance: finalize ADR-06 and GAP-21 review evidence` |
| 变更规模 | 326 files：324 `A` / 2 `M`；+210,243 / −1 |
| 核对时 HEAD | `c2f4e575025ef322a6cb3bddbfdf22a931cabc87`（`759f1294` 之后新增 Stage 0 报告提交） |
| 核对时工作区 | 干净（`## main...github/main`），仅本报告新增的 2 个 raw 表未跟踪 |

> 说明：`759f1294` 已由 `c2f4e575` 覆盖，但其对象内容、parent 与全部 326 个文件仍可通过 `git diff-tree` / `git show` 完整复现。本报告所有数字均由 `git diff-tree --no-commit-id -r 759f1294` 与 `--numstat` 计算得出。

## 2. 分类结果总表

| 类别 | 文件数 | 新增行 | 删除行 | 判定 |
|---|---:|---:|---:|---|
| C1 — OR-06 授权范围内文件 | 9 | 386 | 0 | 属原授权范围 |
| C2 — 已验收 C-01/C-02 产品代码与测试 | 4 | 711 | 1 | 属既有已批准成果 |
| C3 — 已有治理审批/决策文档 | 18 | 1,950 | 0 | 属既有已批准成果 |
| C4 — GAP-21 历史证据 | 287 | 206,752 | 0 | 属既有已交付证据 |
| C5 — PoC 验证证据 | 8 | 444 | 0 | 属既有已交付证据 |
| C6 — 无法确认归属 | **0** | 0 | 0 | 无 |
| **合计** | **326** | **210,243** | **1** | — |

分类边界：

- C1：路径前缀 `docs/architecture-2.0/adr-06-finalization/or-06/`。
- C2：`crates/platform/floom-platform/src/certification.rs`、`crates/platform/floom-platform/src/lib.rs`、`crates/platform/floom-platform/tests/certification.rs`、`docs/progress.md`。
- C3：`docs/architecture-2.0/adr-06-finalization/` 下除 `or-06/` 外的文件（OR-04 提案、OR-05 决策包与 raw）。
- C4：`docs/architecture-2.0/gap-21-d03|d04|ec-01|ec-02|ec-03|ec-04|ec-05|ec-06|owner-review/`。
- C5：`docs/architecture-2.0/poc-adr06-a-02/`。

逐文件清单（326 行，含 path / status / insertions / deletions / category）：`raw/commit-759f1294.attribution.tsv`；按类别汇总：`raw/commit-759f1294.attribution-summary.tsv`。

## 3. C1 — OR-06 授权范围内（9 个，全部 `A`）

| 路径 | 行数 | 用途 |
|---|---:|---|
| `or-06/README.md` | 41 | OR-06 包说明与结论摘要 |
| `or-06/owner-decision-record.md` | 54 | D1/D2/D3/S1/C03-G1 决策转录 |
| `or-06/capability-mapping-verification.md` | 35 | 8 项 Capability 映射核对 |
| `or-06/adr-06-final-amendment.md` | 22 | 修订记录（不改原 ADR） |
| `or-06/schema-v1-freeze-record.md` | 39 | Schema v1 条件冻结记录 |
| `or-06/c03-gate-status.md` | 36 | 六项门禁 2/6 评估 |
| `or-06/unresolved-items.md` | 45 | U-05..U-17 未决项 |
| `or-06/raw/verification-results.json` | 80 | 机读核对结果 |
| `or-06/raw/evidence-manifest.sha256` | 34 | 34 项哈希清单 |

自检：`shasum -a 256 -c or-06/raw/evidence-manifest.sha256` → **34 OK / 0 NOTOK**，与 OR-06 报告一致。

## 4. C2 — 已验收 C-01/C-02 产品代码与测试（4 个）

| 路径 | 状态 | +/− | 用途 | 与已验收报告一致性 |
|---|---|---|---|---|
| `crates/platform/floom-platform/src/certification.rs` | A | +313 | C-01 事实模型 + C-02 查询 API | 与 C-01/C-02 报告描述的 `ImplementationEvidence`/`CertificationStatus`/`CertificationState`/`ReviewRecord`/`TransitionRecord`/`CertificationRecord`/`query_certification` 一致；`#[test]` 0 个（单元测试在 tests/ 下） |
| `crates/platform/floom-platform/src/lib.rs` | M | +6 | 挂载 `mod certification;` 与 9 项公开 re-export | 仅新增模块声明与导出，无其他改动 |
| `crates/platform/floom-platform/tests/certification.rs` | A | +389 | C-01/C-02 测试 | 含 **11 个 `#[test]`**，与 `docs/progress.md` 记录的测试通过声明方向一致（本轮未重跑测试，仅静态计数） |
| `docs/progress.md` | M | +3 / −1 | 进度台账 | 仅新增 C-01、C-02 两行，并把「下一步」改为「等待 Owner Review C-02」；无其他行改动 |

`docs/progress.md` 完整 diff 已逐行核对：新增内容仅两行里程碑 + 一行下一步替换，未夹带无关条目。

**未验证项（诚实边界）：** 本轮禁止 build/test，故「`cargo test -p floom-platform --offline --locked` exit 0（58/63 tests + 1 doctest）」这一声明仍为**引用既有报告**，未在本轮复现。

## 5. C3 — 已有治理审批/决策文档（18 个，全部 `A`）

| 路径 | 行数 | 归属 |
|---|---:|---|
| `adr-06-finalization/README.md` | 41 | OR-04 包说明 |
| `adr-06-finalization/owner-decision-proposal.md` | 118 | OR-04 决策提案 |
| `adr-06-finalization/c03-readiness-criteria.md` | 42 | C-03 六项门禁原始定义 |
| `adr-06-finalization/certification-matrix-schema-v1-proposal.md` | 109 | Schema v1 提案 |
| `adr-06-finalization/identity-registry-proposal.md` | 107 | 身份注册表提案 |
| `adr-06-finalization/compatibility-and-migration-policy.md` | 68 | 兼容迁移政策 |
| `adr-06-finalization/unresolved-decisions.md` | 43 | U-01..U-17 原始未决项 |
| `adr-06-finalization/raw/poc-evidence-reference.json` | 113 | 第一轮 PoC 引用 |
| `adr-06-finalization/or-05/README.md` | 37 | OR-05 包说明 |
| `or-05/final-owner-decision-proposal.md` | 122 | D1/D2/D3/S1/M-01/C03-G1 提案 |
| `or-05/capability-mapping-correction.md` | 41 | 映射更正 |
| `or-05/schema-v1-final-decision.md` | 74 | Schema v1 冻结建议 |
| `or-05/c03-entry-gate.md` | 33 | C-03 门禁 |
| `or-05/unresolved-items.md` | 44 | OR-05 未决项 |
| `or-05/raw/source-mapping.json` | 242 | 机读映射 |
| `or-05/raw/decision-matrix.json` | 242 | 机读决策矩阵 |
| `or-05/raw/evidence-reference-index.json` | 434 | 证据索引 |
| `or-05/raw/evidence-manifest.sha256` | 40 | 40 项哈希 |

## 6. C4 — GAP-21 历史证据（287 个，全部 `A`）

按阶段目录汇总：

| 目录 | 文件数 | 新增行 | 主要构成 |
|---|---:|---:|---|
| `gap-21-d03/` | 58 | 12,415 | 8 份分析 md + 50 个 raw（`cargo metadata`/`tree` 输出、`analysis-summary.json`、`tool-versions.txt`） |
| `gap-21-d04/` | 7 | 589 | 7 份评估 md（无 raw） |
| `gap-21-ec-01/` | 85 | 8,471 | 初始 BLOCKED 包 + `continuation-01-cargo-audit-0.23.0/`（含 74 个 raw 日志/exit/json） |
| `gap-21-ec-02/` | 52 | 31,984 | 9 份 md + 43 raw（`analysis/`、`list/`、`check-root/`、`config/`、`install/`、`tool/`） |
| `gap-21-ec-03/` | 17 | 7,436 | 6 份 md + 10 raw（registry/git/path/vendor 校验） |
| `gap-21-ec-04/` | 17 | 24,635 | 7 份 md + 10 raw（含 4 份 `logs/*.log`，合计约 20,010 行） |
| `gap-21-ec-05/` | 13 | 94,358 | 7 份 md + 6 raw（`duplicate-package-inventory.json` 64,285 行、`target-feature-context.json` 28,842 行等） |
| `gap-21-ec-06/` | 15 | 2,587 | 9 份 md + 6 raw（含 252 项哈希清单） |
| `gap-21-owner-review/` | 23 | 3,798 | OR-01 包 + `or-02-followup/` |

内容自检（哈希清单复算）：

| 清单 | 基准目录 | 结果 |
|---|---|---|
| `gap-21-ec-03/raw/evidence-manifest.sha256` | 仓库根 | 16 OK / 0 NOTOK |
| `gap-21-ec-04/raw/evidence-manifest.sha256` | 仓库根 | 16 OK / 0 NOTOK |
| `gap-21-ec-05/raw/evidence-manifest.sha256` | `gap-21-ec-05/` | 12 OK / 0 NOTOK |
| `gap-21-ec-06/raw/evidence-manifest.sha256` | 仓库根 | 252 OK / 0 NOTOK |
| `gap-21-owner-review/raw/evidence-manifest.sha256` | 仓库根 | 280 OK / 0 NOTOK |
| `gap-21-owner-review/or-02-followup/raw/evidence-manifest.sha256` | 仓库根 | 289 OK / 0 NOTOK |
| `gap-21-ec-02/raw/MANIFEST.sha256` | `gap-21-ec-02/` | 42 OK / 0 NOTOK |

> 说明：`gap-21-ec-05` 与 `gap-21-ec-02` 的清单路径基准分别是各自阶段目录，不是仓库根；首次在仓库根校验会报 `No such file or directory`，那是**清单基准目录差异**，不是内容被篡改。已按正确基准复算，全部通过。

## 7. C5 — PoC 验证证据（8 个，全部 `A`）

| 路径 | 行数 |
|---|---:|
| `poc-adr06-a-02/README.md` | 78 |
| `poc-adr06-a-02/schema-v1-validation.md` | 52 |
| `poc-adr06-a-02/revision-event-validation.md` | 51 |
| `poc-adr06-a-02/evidence-integrity-validation.md` | 65 |
| `poc-adr06-a-02/deprecation-validation.md` | 25 |
| `poc-adr06-a-02/platform-identity-validation.md` | 54 |
| `poc-adr06-a-02/c01-c02-compatibility-validation.md` | 58 |
| `poc-adr06-a-02/final-recommendation.md` | 61 |

原始结论保留性核对：`README.md:30`、`:44`、`:52` 仍为 **130 项新增检查 / 129 pass / 1 fail**，与 OR-05/OR-06 引用一致，未被改写为全通过。

## 8. 特别核对项

### 8.1 临时文件 / 无关修改扫描

对 326 个路径做模式扫描（`.DS_Store`、`/target/`、`node_modules`、`.tmp`、`.orig`、`.rej`、`.bak`、`~/`、隐藏目录临时物）：**0 命中**。

扩展名分布：`md` 114、`json` 42、`exit` 35、`log` 31、`err` 26、`out` 18、`stdout` 16、`stderr` 16、`sha256` 9、`txt` 3、`toml` 3、`rs` 3、`tsv` 1、`py` 1，另 8 个无扩展名文件为 `gap-21-ec-02/raw/list/list-{root,ui,editor,plugins}-{default,all-features}`（cargo-deny `list` 的原始输出，属证据本体，非临时物）。

### 8.2 已知历史差异未被本次提交改变

`docs/architecture-2.0/gap-21-ec-04/raw/build-script-inventory.json` 顶层 `summary.declared_build_dependency_edges = 4`，而同一 summary 的 `by_workspace` 为 `{root:30, floom-ui:3, floom-editor:23, floom-plugins:36}`（合计 92），`build-dependency-inventory.json` 的 `total_manifest_declared_build_dependency_edges = 92`，EC-04 文档也写 92。

这是 EC-04 阶段就存在并已在 EC-06/OR-02 记录的**原始内部不一致**；`759f1294` 只是把该文件原样纳入版本库，**没有修改其内容**，因此不构成本次提交的新异常。

### 8.3 GAP-21 证据与各阶段报告一致性

- 各阶段目录的文件数量与 EC-06/OR-02 记录一致（D-03 58、D-04 7、EC-01 85、EC-02 52、EC-03 17、EC-04 17、EC-05 13、EC-06 15、owner-review 23、PoC 8）。
- 各阶段 `evidence-manifest.sha256` 全部复算通过（见 §6 表），说明入库内容与生成时的证据一致，无入库后改写。
- EC-01 的「初始 BLOCKED」与「continuation PARTIALLY VERIFIED」两套证据同时保留，未被合并覆盖，符合 EC-06 对历史状态不可覆盖的要求。

## 9. 最终结论

| 问题 | 答案 |
|---|---|
| 可确认属于既有已批准成果的文件数 | **317**（C2 4 + C3 18 + C4 287 + C5 8） |
| OR-06 原授权范围文件数 | **9**（C1） |
| 无法确认归属的文件数 | **0**（C6） |
| 是否发现实质性内容异常 | **未发现**。无临时文件、无无关修改、无无法追溯内容；证据哈希全部自洽；PoC 129/130 原始结论保留；EC-04 的 4 vs 92 属提交前既有历史差异，非本次引入 |
| 是否建议 Owner 追认该精确 SHA | **建议追认 `759f1294e2383a673f60f32ac2989a08f6d849e4`，并附条件**：追认时须明确该提交是「既有已验收成果 + OR-06 的累积提交」，不是 OR-06 专属提交；后续仍应遵守 OR-06 规定的「单任务单范围提交」纪律 |

### 追认前 Owner 需确认的两点

1. **范围授权**：`759f1294` 由 `git 提交推送` 指令触发，该指令是否覆盖当时全部 317 个既有工作区文件，属 Owner 判断，本报告只证明内容可归属、不证明已获范围授权。
2. **C-01/C-02 验收状态**：`docs/progress.md` 记录 C-01/C-02「已完成」，但 `or-06` 与 `m-01-prep` 均未重跑测试。追认提交内容与追认 C-01/C-02 功能验收是两个不同判断。

## 10. 本轮边界声明

- 未修改任何被核对文件、未修改提交、未 reset/revert/amend、未 commit/push/fetch/pull/merge/rebase。
- 未执行 clean/checkout/restore；C-01/C-02 工作区状态未触碰（当前 HEAD 为 `c2f4e575`，工作区干净）。
- 未运行 build/test/扫描；测试数量为静态 `#[test]` 计数，非运行结果。
- 仅新增本文件与 2 个 raw 归属表（未跟踪）。

## 11. 产出文件

- `docs/architecture-2.0/adr-06-finalization/m-01-prep/commit-content-attribution.md`（本文件）
- `.../m-01-prep/raw/commit-759f1294.attribution.tsv`（326 行逐文件归属）
- `.../m-01-prep/raw/commit-759f1294.attribution-summary.tsv`（按类别汇总）
- 既有 Stage 0 证据：`.../m-01-prep/git-commit-scope-reconciliation.md`、`raw/commit-759f1294.name-status.txt`、`raw/commit-759f1294.numstat.txt`
