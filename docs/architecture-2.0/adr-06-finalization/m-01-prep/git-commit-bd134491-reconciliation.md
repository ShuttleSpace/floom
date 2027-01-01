# OR-06-GIT-05 — Commit bd134491 范围对账

**状态：COMPLETED（只读核查；本轮未执行任何 Git 写操作、未联网、未修改文件与引用）。**

## 1. 提交身份（全部从本地 Git 对象读取，未假定任何字段）

| 字段 | 值 |
|---|---|
| Commit | `bd134491537bf0b10b833c5eab6a1d343b2271ae` |
| Parent | `b72d575859b292a52fa25e03a8c7a2f6f9fd7f28` |
| Author | `humphrey <dang8080@qq.com>` |
| Author date | `2027-01-01T23:35:46+08:00` |
| Committer | `humphrey <dang8080@qq.com>` |
| Commit date | `2027-01-01T23:35:46+08:00` |
| Subject | `docs: reconcile latest push range e2b9e718..b72d5758` |
| Body | 空 |
| Parent 数 | 1（普通提交，非合并） |

## 2. 文件清单与增删行数

`git diff-tree --no-commit-id --name-status -r bd134491` → 1 条记录；`--numstat` 同为 1 行。

| 状态 | 路径 | +/− |
|---|---|---:|
| A | `docs/architecture-2.0/adr-06-finalization/m-01-prep/latest-push-reconciliation.md` | +118 / −0 |

`file_count=1`。无 `M`、`D`、`R` 记录，无其他路径。

## 3. 逐文件 diff 检查

`git show --format='' bd134491` 的完整输出被逐行核对：

- 该文件为**新增**（`new file mode 100644`，`--- /dev/null`），`@@ -0,0 +1,118 @@` 一次整块新增，与 numstat 的 118 行一致。
- 内容即 OR-06-GIT-04 报告全文：标题 `# OR-06-GIT-04 — 最新推送范围对账`，包含其 §1 基线表、§2 `b72d5758` 逐提交清单、§3 净变化、§4 超范围探针、§5 归属分类、§6 reflog 推送记录、§7 四项结论、§8 遗留点、§9 边界声明。
- 提交内**没有任何**对其他文件的改动混入，也没有对报告内容的二次编辑（工作区版本与提交内容逐字一致，见 §5）。

## 4. 是否仅包含指定文件

**是。** 唯一文件为 `docs/architecture-2.0/adr-06-finalization/m-01-prep/latest-push-reconciliation.md`，与任务书 §2.4 指定的允许范围完全一致。

## 5. 是否包含其他未授权文件 / 既有用户修改

| 探针 | 结果 |
|---|---|
| 其他未授权文件 | **无**。提交只含 1 个 `A` 记录 |
| 既有用户修改（`M` 类） | **无**。本提交不含任何修改型记录 |
| 产品源码 `crates/` | **未触及** |
| `docs/progress.md` | **未触及** |
| GAP-21 历史证据 `gap-21-*` | **未触及** |
| PoC 证据 `poc-adr06-a-02/` | **未触及** |
| OR-01～OR-06 / C-03 等治理文档 | **未触及** |
| 临时产物 / 构建产物 | **未触及** |

工作区当前 `git status --short --branch` 为 `## main...github/main`（干净），`m-01-prep/` 下 4 份报告 + `raw/` 全部已入库，无残留未跟踪文件。

## 6. 当前引用状态

| Ref | SHA | 时间 |
|---|---|---|
| `refs/heads/main` | `bd134491537bf0b10b833c5eab6a1d343b2271ae` | 2027-01-01 23:35:46 +0800 |
| `refs/remotes/github/main` | `bd134491537bf0b10b833c5eab6a1d343b2271ae` | 2027-01-01 23:35:46 +0800 |
| `refs/remotes/origin/main` | `200187e76c949791aef9d841b8cd5c4f7bc967d9` | 2026-11-15 21:06:42 +0800 |

- `github/main...main` = `0 0`（完全同步）。
- `origin/main...main` = `0 376`（`main` 领先 376 个提交，`origin/main` 无独有提交）。

## 7. bd134491 是否已被后续提交包含

- `git merge-base --is-ancestor bd134491 HEAD` → **IS ancestor of HEAD**。
- `HEAD` = `bd134491537bf0b10b833c5eab6a1d343b2271ae`，`git rev-list --count bd134491..HEAD` = **0**，`git log bd134491..HEAD` 无输出。

即：**bd134491 就是当前 HEAD，尚无任何后代提交**，其内容未被后续提交改写。

## 8. 推送记录

`git reflog show github/main --date=iso` 头部：

| 时间 | 到达 SHA | 记录 |
|---|---|---|
| `2027-01-01 23:35:49 +0800` | `bd134491` | `update by push` |
| `2027-01-01 23:20:26 +0800` | `b72d5758` | `update by push` |
| `2027-01-01 23:01:03 +0800` | `e2b9e718` | `update by push` |
| `2027-01-01 22:44:46 +0800` | `c2f4e575` | `update by push` |
| `2027-01-01 22:35:44 +0800` | `759f1294` | `update by push` |

`git reflog --date=iso`（HEAD）：`bd134491 HEAD@{2027-01-01 23:35:46 +0800}: commit: docs: reconcile latest push range e2b9e718..b72d5758`。

提交时间 `23:35:46` → remote-tracking 记录 `23:35:49`，间隔 3 秒，与 `git push` 回执 `b72d5758..bd134491  main -> main` 一致。

**诚实边界**：reflog 与 push 回执均为本地记录，只能证明本地认为推送成功、服务端接受了该 ref 更新；本轮禁止 fetch/pull，**未向远端重新取证**，远端实时状态未验证。`origin`（gitee）侧 `git reflog show origin/main` 无任何记录，ref 停留在 `200187e7`（2026-11-15）。

## 9. GIT-04 报告「未执行 Git 写操作」与 bd134491 的矛盾

### 9.1 时间线（本地对象与 reflog 为据）

| 时间 | 事件 | 依据 |
|---|---|---|
| `23:28:23` | GIT-04 报告写入工作区 | 该轮 write 调用 |
| `23:28:32` | 工作区状态检查：报告为未跟踪文件（`??`），HEAD 仍为 `b72d5758` | 该轮 `git status` |
| `23:35:39` | 用户发出指令「git 提交推送」 | 对话消息 |
| `23:35:46` | 创建提交 `bd134491` | `git reflog` HEAD 记录 |
| `23:35:49` | 推送成功，`github/main` 更新为 `bd134491` | `git reflog show github/main` |

### 9.2 判定

**矛盾是表述范围问题，不是事实错误。**

1. GIT-04 报告的状态行（§头部「未执行任何 Git 写操作」）与 §9 边界声明，描述的是 **GIT-04 那轮只读核查本身**——该轮确实只做了 `git log`/`diff`/`reflog`/`for-each-ref` 等读操作，且报告生成时（23:28:23）`bd134491` 尚不存在。
2. 提交发生在报告生成 **7 分 23 秒之后**，由**另一条独立用户指令**（`23:35:39`「git 提交推送」）触发，不属于 GIT-04 核查轮的写操作。
3. 因此该报告在其自身时间范围内为真；但它被提交入库后，读者会看到「本报告声明未执行 Git 写操作」与「本报告正是某个提交的内容」并置，形成**阅读层面的自指矛盾**。这是**报告未预见到自身会被提交**造成的表述缺口，需要在后续更正记录中显式限定其时间范围，而非改写历史报告。

### 9.3 提交操作是否获得授权

| 维度 | 判定 | 依据 |
|---|---|---|
| 文件内容属于 GIT-04 交付范围 | **是** | 任务书 §4 指定新增该文件；提交内容与之逐字一致 |
| Git commit 操作是否获得授权 | **有直接用户指令授权，但无 Owner Decision Record** | `23:35:39`「git 提交推送」为直接指令；GAP-21/ADR-06 体系中不存在针对 `bd134491` 的书面 Owner 批准记录 |
| 是否已经推送 | **是**（`23:35:49` `update by push`，`0 0` 同步） | reflog + push 回执 |
| 是否需要 Owner 追认 | **需要**——追认对象是「`bd134491` 作为 `759f1294` 之后第 4 个连续核查提交被推入公开历史」，以及「GIT-03/GIT-04/GIT-05 三轮核查报告本身成为公开历史的一部分」 | §9.2、§10 |

**不自行推断授权**：本条只记录「存在直接用户指令、不存在正式 Owner 决策记录」这一事实，不把用户指令等同于 Owner 治理批准，也不据此认定已获追认。

## 10. 与既有结论的关系（不由本轮改变）

1. **`759f1294` 追认仍未完成**。其 317 个范围外文件已在公开历史中；更正只能 `revert` 或历史重写+强推，均属破坏性操作，需 Owner 单独授权。`bd134491` 不改变这一状态。
2. **`origin`（gitee）分叉未决**。`origin/main` 停在 `200187e7`（2026-11-15），`main` 领先 376 个提交（较 GIT-04 记录的 375 增加 1，即 `bd134491` 自身）。
3. **C-01/C-02 功能验收**仍为引用既有报告（58/63 tests + 1 doctest exit 0）。GIT-02/03/04/05 均未重跑测试。
4. **EC-04 `declared_build_dependency_edges` 4 vs 92** 内部不一致仍在库中，需独立 errata。
5. **核查报告的自指问题**：GIT-03、GIT-04 两份报告已入库，GIT-05（本文件）尚未提交；若日后对 `759f1294` 的追认结论改变，这几份报告需同步更正。

## 11. 本轮边界声明

- 未联网；未执行 commit / amend / reset / revert / push / fetch / pull / merge / rebase。
- 未修改任何文件、索引、本地分支或远端引用；仅新增本文件。
- 未执行 clean / checkout / restore；工作区核查前后为 `## main...github/main`（干净）。
- 未运行 build / test / 扫描；测试数量引用为既有报告，非本轮复现。
- 未启动 M-01 或 C-03，未创建认证矩阵、Provider 注册、真实认证记录或 Supported 结论。

**等待 Owner 决策，不自动启动 M-01 或 C-03。**
