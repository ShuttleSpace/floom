# OR-06-GIT-03 — 已推送提交范围对账

**状态：COMPLETED（只读核查；未修改文件、未改动任何本地/远端引用、未执行任何 Git 写操作）。**

## 1. 核查基线与当前引用

| 项 | 值 |
|---|---|
| 仓库 | `/Users/humphrey/Project/Rust/floom/floom` |
| `HEAD` | `e2b9e718fffd395de7e50e3802d4b83298cc2893` |
| `refs/heads/main` | `e2b9e718` |
| `refs/remotes/github/main` | `e2b9e718` |
| `refs/remotes/origin/main` | `200187e7`（另一远端 gitee，未参与本次推送，落后且分叉，仅记录） |
| `github/main...main` | `0 0`（完全同步） |
| 工作区 | 干净（`## main...github/main`） |
| 提交链 | `4bec0234` → `759f1294` → `c2f4e575` → `e2b9e718` |

任务给定的推送范围 `c2f4e575..e2b9e718` 在本地仅含 **1 个提交**（`git rev-list --count` = 1）。

## 2. 逐提交清单

### 2.1 范围内的提交（`c2f4e575..e2b9e718`，1 个）

| 字段 | 内容 |
|---|---|
| Commit | `e2b9e718fffd395de7e50e3802d4b83298cc2893` |
| Parent | `c2f4e575025ef322a6cb3bddbfdf22a931cabc87` |
| Author / Committer | `humphrey <dang8080@qq.com>` |
| Author date | `2027-01-01T23:00:59+08:00` |
| Commit date | `2027-01-01T23:00:59+08:00` |
| Subject | `docs: attribute commit 759f1294 content scope` |
| 文件 | 3 个，全部 `A`；+518 / −0 |

文件明细：

| 状态 | 路径 | +/− |
|---|---|---|
| A | `docs/architecture-2.0/adr-06-finalization/m-01-prep/commit-content-attribution.md` | +187 |
| A | `docs/architecture-2.0/adr-06-finalization/m-01-prep/raw/commit-759f1294.attribution-summary.tsv` | +5 |
| A | `docs/architecture-2.0/adr-06-finalization/m-01-prep/raw/commit-759f1294.attribution.tsv` | +326 |

### 2.2 紧邻的前序提交（不在给定范围内，但同属本次推送历史）

| Commit | Parent | 时间 | Subject | 文件 | +/− |
|---|---|---|---|---:|---|
| `c2f4e575025ef322a6cb3bddbfdf22a931cabc87` | `759f1294` | `2027-01-01T22:44:43+08:00` | `docs: record M-01 prep commit scope reconciliation` | 3 A | +761 / −0 |
| `759f1294e2383a673f60f32ac2989a08f6d849e4` | `4bec0234` | `2027-01-01T22:28:52+08:00` | `governance: finalize ADR-06 and GAP-21 review evidence` | 324 A / 2 M | +210,243 / −1 |

`c2f4e575` 的 3 个文件（OR-06-GIT-01 Stage 0 证据）：

- `.../m-01-prep/git-commit-scope-reconciliation.md`
- `.../m-01-prep/raw/commit-759f1294.name-status.txt`
- `.../m-01-prep/raw/commit-759f1294.numstat.txt`

## 3. 推送是否已经发生

`git reflog show github/main`（本地 remote-tracking 记录）显示三次独立推送：

| 时间 | 远端 ref 到达 |
|---|---|
| `2027-01-01 22:35:44 +0800` | `759f1294`（update by push） |
| `2027-01-01 22:44:46 +0800` | `c2f4e575`（update by push） |
| `2027-01-01 23:01:03 +0800` | `e2b9e718`（update by push） |

结论：

- **`759f1294` 已经推送到 `github`。** 首次尝试（22:30 左右）报 `Failed to connect to github.com port 443`，但 22:35:44 的 reflog 记录表明随后重试成功。
- `c2f4e575`、`e2b9e718` 各自也有独立的推送回执。
- 因此「原始范围外提交」目前**已在远端历史中**，不再只是本地对象。

诚实边界：reflog 是本地记录，证明「本地认为推送成功」；本轮禁止 fetch/pull，未向远端重新取证。但 `git push` 输出 `759f1294..c2f4e575`、`c2f4e575..e2b9e718` 的 ref 更新回执属于服务端接受的响应，与 reflog 相互印证。

## 4. 范围净变化

`git diff --name-status c2f4e575 e2b9e718`：

- 净变化仅 3 个新增文件（即 `e2b9e718` 自身内容），+518 / −0。
- `git diff --name-only c2f4e575 e2b9e718 | grep -E '^(crates/|docs/progress\.md)'` → **无命中**。

即：本次推送范围**未触及** C-01/C-02 源码、测试、`docs/progress.md`、GAP-21 历史证据或 PoC 证据。

## 5. 文件归属分类（按给定范围与本轮全部已推送内容）

### 5.1 范围 `c2f4e575..e2b9e718`（1 提交 / 3 文件）

| 类别 | 文件数 | 文件 |
|---|---:|---|
| OR-06-GIT-02 核查证据 | 3 | `commit-content-attribution.md`、两个 attribution `.tsv` |
| 原 OR-06 授权文件 | 0 | — |
| C-01/C-02 既有成果 | 0 | — |
| GAP-21 历史证据 | 0 | — |
| 其他治理文件 | 0 | — |
| 无法确认授权来源 | **0** | — |

### 5.2 已推送完整历史（`4bec0234..e2b9e718`，3 提交）

| 类别 | 文件数 | 来源提交 |
|---|---:|---|
| OR-06 原授权范围（`or-06/`） | 9 | `759f1294` |
| C-01/C-02 已验收成果（3 代码 + `progress.md`） | 4 | `759f1294` |
| 已有治理审批/决策文档（`adr-06-finalization/` 除 `or-06/`） | 18 | `759f1294` |
| GAP-21 历史证据（D-03/D-04/EC-01–EC-06/owner-review） | 287 | `759f1294` |
| PoC 验证证据（`poc-adr06-a-02/`） | 8 | `759f1294` |
| OR-06-GIT-01 核查证据（Stage 0） | 3 | `c2f4e575` |
| OR-06-GIT-02 核查证据（归属核对） | 3 | `e2b9e718` |
| **无法确认归属** | **0** | — |

合计 332 个文件条目（326 + 3 + 3），无重复路径。

## 6. 四项结论（分开判定，不互相替代）

| 判定维度 | 结论 | 依据 |
|---|---|---|
| **内容归属是否明确** | **明确。** 332 个文件条目全部可归属到具体任务与阶段，0 个无法追溯 | 本文件 §5；`commit-content-attribution.md` 的 326 行逐文件表；各阶段 `evidence-manifest.sha256` 复算全通过 |
| **原始授权是否覆盖** | **未完全覆盖。** `759f1294` 中的 317 个文件超出 OR-06 任务授权的「仅新增 `or-06/`」范围。`c2f4e575` 与 `e2b9e718` 是后续核查任务的合规产物，各自在授权范围内 | OR-06 任务书 §4/§8；OR-06-GIT-01 Stage 0 的 `CONFIRMED OUT-OF-SCOPE COMMIT CONTENT` |
| **推送是否已经发生** | **已发生。** `759f1294`、`c2f4e575`、`e2b9e718` 三者均已到达 `github`，`main` 与 `github/main` 同为 `e2b9e718` | §3 的 reflog 三次 update by push + `git push` 的 ref 更新回执 |
| **是否需要 Owner 追认** | **需要。** 需追认的是「`759f1294` 这个精确 SHA 及其 317 个范围外文件已被推送并成为公开历史」这一事实，而非追认其内容正确性（后者已由 GIT-02 单独证明） | §5、§6 第二行 |

## 7. 未解决 / 需 Owner 决策的点

1. **追认对象已从「是否提交」变为「是否接受已推送的公开历史」**。`759f1294` 已无法通过本地操作撤回；如需更正，只能走 `revert` 或历史重写 + 强推，两者都属破坏性操作，本轮明确禁止，需 Owner 单独授权。
2. **`origin`（gitee）远端停留在 `200187e7`**，与 `github` 分叉。是否同步、以哪个远端为准，属 Owner 决策，本轮不做任何处理。
3. **C-01/C-02 的功能验收**仍为引用既有报告（`docs/progress.md` 记 58/63 tests + 1 doctest exit 0），GIT-02/03 均未重跑测试。追认提交内容 ≠ 追认功能验收。
4. **EC-04 的 `declared_build_dependency_edges` 4 vs 92** 内部不一致随 `759f1294` 一并入库，属 EC-04 阶段既有差异（EC-06 / OR-02 已记录），本次推送未改变其内容，仍需独立 errata 处置。

## 8. 本轮边界声明

- 未执行 fetch / pull / push / commit / amend / reset / revert / merge / rebase。
- 未修改任何文件、索引、本地分支或远端引用。
- 未清理或覆盖工作区；核查前后工作区均为干净状态。
- 未运行 build / test / 扫描；测试数量引用为既有报告，非本轮复现。
- 未启动 M-01 或 C-03，未创建矩阵、Provider 注册、认证记录或 Supported 结论。
- 仅新增本文件。

**等待 Owner 决策，不自动启动 M-01 或 C-03。**
