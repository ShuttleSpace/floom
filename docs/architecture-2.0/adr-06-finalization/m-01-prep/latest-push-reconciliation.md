# OR-06-GIT-04 — 最新推送范围对账

**状态：COMPLETED（只读核查；未修改文件、未改动任何本地/远端引用、未执行任何 Git 写操作、未联网）。**

## 1. 核查基线与当前引用

| 项 | 值 |
|---|---|
| 仓库 | `/Users/humphrey/Project/Rust/floom/floom` |
| 给定范围 | `e2b9e718..b72d5758` |
| `refs/heads/main` | `b72d575859b292a52fa25e03a8c7a2f6f9fd7f28`（2027-01-01 23:20:24 +0800） |
| `refs/remotes/github/main` | `b72d575859b292a52fa25e03a8c7a2f6f9fd7f28`（2027-01-01 23:20:24 +0800） |
| `refs/remotes/origin/main` | `200187e76c949791aef9d841b8cd5c4f7bc967d9`（2026-11-15 21:06:42 +0800） |
| `github/main...main` | `0 0`（完全同步） |
| `origin/main...main` | `0 375`（`main` 领先 `origin/main` 375 个提交，`origin/main` 无独有提交） |
| 工作区 | 干净（`## main...github/main`） |
| 提交链 | `759f1294` → `c2f4e575` → `e2b9e718` → `b72d5758` |

## 2. 逐提交清单

### 2.1 范围内的提交（`e2b9e718..b72d5758`，1 个）

| 字段 | 内容 |
|---|---|
| Commit | `b72d575859b292a52fa25e03a8c7a2f6f9fd7f28` |
| Parent | `e2b9e718fffd395de7e50e3802d4b83298cc2893` |
| Author / Committer | `humphrey <dang8080@qq.com>` |
| Author date | `2027-01-01T23:20:24+08:00` |
| Commit date | `2027-01-01T23:20:24+08:00` |
| Subject | `docs: reconcile pushed commit range c2f4e575..e2b9e718` |
| 文件 | 1 个，全部 `A`；+135 / −0 |

文件明细：

| 状态 | 路径 | +/− |
|---|---|---|
| A | `docs/architecture-2.0/adr-06-finalization/m-01-prep/pushed-range-reconciliation.md` | +135 / −0 |

**本次推送实际提交数量：1。**

## 3. 范围净变化

`git diff --stat e2b9e718 b72d5758`：

- 1 file changed, 135 insertions(+), 0 deletions。
- `git diff --name-status e2b9e718 b72d5758` 只有一条 `A` 记录，与 §2.1 一致。

## 4. 超范围内容核查

| 探针 | 结果 |
|---|---|
| 文件是否全部位于 `docs/architecture-2.0/adr-06-finalization/m-01-prep/` 之下 | **是**（`grep -vE '^docs/architecture-2\.0/adr-06-finalization/m-01-prep/'` 无输出，探针打印 `ALL FILES UNDER m-01-prep/`） |
| 是否触及 `crates/` 产品源码 | **否** |
| 是否触及 `docs/progress.md` | **否** |
| 是否触及 GAP-21 历史证据（`gap-21-*`） | **否** |
| 是否触及 PoC 证据（`poc-adr06-a-02/`） | **否** |
| 是否触及 `adr-06-finalization/` 下的 OR-01～OR-06、C-03、certification、compatibility、identity 等治理文档 | **否** |

探针命令：`git diff --name-only e2b9e718 b72d5758 | grep -E '^(crates/|docs/progress\.md|docs/architecture-2\.0/(gap-21|poc-adr06-a-02|adr-06-finalization/(or-0[1-6]|c03|certification|compatibility|identity|owner-decision|unresolved|README)))'` → 无命中，打印 `NO product/other files touched`。

**结论：本范围不存在超范围内容。**

## 5. 文件归属分类

| 类别 | 文件数 | 文件 |
|---|---:|---|
| Git 归属核查证据 | 1 | `pushed-range-reconciliation.md`（OR-06-GIT-03 报告） |
| OR-06 治理证据 | 0 | — |
| C-01/C-02 产品成果 | 0 | — |
| GAP-21 历史证据 | 0 | — |
| PoC 证据 | 0 | — |
| 其他文件 | 0 | — |
| 无法确认授权来源 | **0** | — |

`pushed-range-reconciliation.md` 确已入库：`git log --oneline --all -- <该路径>` 仅返回 `b72d5758 docs: reconcile pushed commit range c2f4e575..e2b9e718`，说明它由本提交引入，且无后续提交改动它。

## 6. 推送是否已经发生

`git reflog show github/main --date=iso` 头部三条：

| 时间 | 远端 ref 到达 | 记录 |
|---|---|---|
| `2027-01-01 23:20:26 +0800` | `b72d5758` | `update by push` |
| `2027-01-01 23:01:03 +0800` | `e2b9e718` | `update by push` |
| `2027-01-01 22:44:46 +0800` | `c2f4e575` | `update by push` |

`b72d5758` 的 remote-tracking 记录晚于其 commit 时间（23:20:24 → 23:20:26，约 2 秒），与 `git push` 输出的 `e2b9e718..b72d5758  main -> main` 回执一致。

**诚实边界**：reflog 与 push 回执都只是本地记录，只能证明「本地认为推送成功」以及服务端接受了这次 ref 更新；本轮禁止联网/fetch，**未向远端重新取证**，远端实时状态未验证。

`origin`（gitee）侧 `git reflog show origin/main` **无任何记录**，其 ref 停留在 `200187e7`（2026-11-15），说明本地从未通过 push/fetch 更新过该 remote-tracking 引用，或该引用来自更早的克隆。

## 7. 四项结论（分开判定，不互相替代）

| 判定维度 | 结论 | 依据 |
|---|---|---|
| **本次推送实际提交数量** | **1 个**（`b72d5758`），1 文件 +135/−0 | §2、§3 |
| **是否存在超范围内容** | **不存在**。唯一文件在 `m-01-prep/` 下，属 OR-06-GIT-03 核查任务的直接产物 | §4、§5 |
| **当前本地远端引用关系** | `main` = `github/main` = `b72d5758`（同步）；`origin/main` = `200187e7`，`main` 领先 375 个提交且 `origin/main` 无独有提交 | §1、§6 |
| **是否需要 Owner 追认** | **本范围（`e2b9e718..b72d5758`）不需要** —— 内容、范围、授权三者一致，与 OR-06-GIT-03 任务书要求完全吻合。**但 `759f1294` 及其 317 个范围外文件仍需 Owner 追认**，该问题不由本次推送改变 | §5；OR-06-GIT-03 §6 |

## 8. 未解决 / 需 Owner 决策的点（沿用，不由本轮改变）

1. **`759f1294` 追认仍未完成**。它及其 317 个范围外文件已在公开历史中；更正只能 `revert` 或历史重写+强推，均为破坏性操作，需 Owner 单独授权。本轮新增的 `b72d5758` 不改变这一状态。
2. **`origin`（gitee）分叉未决**。`origin/main` 停在 `200187e7`（2026-11-15），`main` 领先 375 个提交；以哪个远端为准、是否同步 gitee，属 Owner 决策，本轮不做任何处理，也未执行 fetch 以确认 gitee 真实状态。
3. **C-01/C-02 功能验收**仍为引用既有报告（`docs/progress.md` 记 58/63 tests + 1 doctest exit 0）。GIT-02/03/04 均未重跑测试；追认提交内容 ≠ 追认功能验收。
4. **EC-04 `declared_build_dependency_edges` 4 vs 92** 内部不一致仍在库中，属 EC-04 阶段既有差异（EC-06 / OR-02 已记录），需独立 errata 处置。

## 9. 本轮边界声明

- 未联网；未执行 fetch / pull / push / commit / amend / reset / revert / merge / rebase。
- 未修改任何文件、索引、本地分支或远端引用。
- 未清理或覆盖工作区；核查前后工作区均为干净状态（`## main...github/main`）。
- 未运行 build / test / 扫描；测试数量引用为既有报告，非本轮复现。
- 未启动 M-01 或 C-03，未创建认证矩阵、Provider 注册、真实认证记录或 Supported 结论。
- 仅新增本文件。

**等待 Owner 决策，不自动启动 M-01 或 C-03。**
