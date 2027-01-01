# EC-01 续跑 01 — Advisory Database 证据

## 1. 数据库获取过程

### 1.1 cargo-audit 自带 update-db 尝试

`cargo audit update-db --help` 可用（`raw/update-db-help.log`），但通过 `cargo-audit` 获取数据库共尝试 4 次，均以 exit `1` 失败：

| 尝试 | 主要错误 | 日志 |
|---|---|---|
| 1 | `git operation failed: Transport handshake failed`；`info/refs?service=git-upload-pack` operation timed out | `raw/db-update-attempt1.*` |
| 2 | 同上；connect operation timed out | `raw/db-update-attempt2.*` |
| 3 | `Failed to consume the pack sent by the remote`；streaming entry timed out | `raw/db-update-attempt3.*` |
| 4 | `Could not decode server reply`；`git-upload-pack` operation timed out | `raw/db-update-attempt4.*` |

这些失败均为工具到 GitHub 的网络/传输异常，不是数据库内容解析错误；但结果相同：`cargo-audit` 自身未能成功获取数据库。

### 1.2 回退获取：官方仓库浅克隆

使用系统 `git` 直接从官方 RustSec 仓库浅克隆到临时目录：

```sh
git -c http.version=HTTP/1.1 \
  -c http.curloptResolve=github.com:443:20.6.7.17 \
  clone --depth 1 https://github.com/RustSec/advisory-db.git \
  /tmp/floom-ec01-cargo-audit-0.23.0/cargo-home/advisory-db
```

记录（`raw/db-clone.*`）：

- Remote：`https://github.com/RustSec/advisory-db.git`
- 结果：exit `0`，成功
- 克隆开始 UTC：`2026-12-31T12:46:03Z`
- 克隆结束 UTC：`2026-12-31T12:46:06Z`
- 路径：`/tmp/floom-ec01-cargo-audit-0.23.0/cargo-home/advisory-db`（仓库外）

说明：这是对官方数据库源的显式回退获取，未替换数据库来源、未使用第三方镜像或手工编写 advisory。

## 2. 实际使用的数据库修订

证据见 `raw/database-metadata.log` 与四个工作区的 `audit-*.json.stdout` / `audit-*.terminal.stdout`：

| 项目 | 记录 |
|---|---|
| Remote | `https://github.com/RustSec/advisory-db.git` |
| 实际使用 commit | `6aaad571bbeecb7ecc298d5f60e29ee591834288` |
| Commit 时间（UTC+01:00） | `2026-12-31T12:27:37+01:00` |
| Author 时间（UTC-06:00） | `2026-12-31T04:48:50-06:00` |
| Commit 标题 | `pqcrypto-dilithium: mark versions before 0.4.0 as unaffected in RUSTSEC-2026-0593` |
| 本地数据库更新时间 | `2026-12-31T12:46:06Z`（克隆结束时间） |
| 工作区状态 | clean（`git status --porcelain` 为空） |
| 克隆类型 | shallow clone（`--depth 1`） |
| 数据库 advisory 文件数 | 1712（`crates/` 1692 + `rust/` 20） |
| cargo-audit 加载 advisory 数 | 1712（四个 JSON 报告均记录 `database.advisory-count = 1712`） |
| 数据库是否完整可用 | 可读取并被 cargo-audit 成功加载；但获取路径含回退，见下方限制 |

## 3. 审计命令与数据库参数

四个 Workspace 均在仓库外 `work/` 目录分别执行，显式使用绝对路径 `--file` 和 `--db`：

```text
cargo audit --file <绝对 lock 路径> \
  --db /tmp/floom-ec01-cargo-audit-0.23.0/cargo-home/advisory-db \
  --no-fetch --format json
```

以及相同参数的 `--format terminal` 版本。完整命令和环境记录于 `raw/audit-*.command.log`。

使用 `--no-fetch` 的原因是：数据库已通过上述官方仓库 clone 固定在临时目录；审计期间不再触发不稳定的网络更新。数据库内容由该 clone 的 commit 和文件数确定，不依赖 cargo-audit 的在线 fetch。

## 4. 工具报告中的数据库字段

四个 JSON 报告的 `database` 字段中 `last-commit` 与 `last-updated` 均为 `null`；`advisory-count` 为 `1712`。因此：

- 数据库身份以 `raw/database-metadata.log` 中的 git remote 与 commit 为准；
- cargo-audit 报告本身未携带可用 revision 字符串；
- 不将 `null` 解释为“无数据库”；数据库确实被加载并用于匹配。

## 5. 数据库结论与边界

- 本次扫描使用的是一份可追溯的官方 RustSec advisory-db commit `6aaad571bbeecb7ecc298d5f60e29ee591834288`，加载 1712 条 advisory。
- `cargo-audit` 自带的 `update-db` 路径失败 4 次，最终使用官方 git clone 作为回退；该事实必须保留在覆盖限制中，不可表述为“cargo-audit 自动更新成功”。
- 数据库可用于本次 lockfile advisory 匹配；但它不等同于未来最新 advisory 状态，也不包含 crates.io sparse index 的完整包元数据（后者导致 yanked 检查部分失败，见 `coverage-limitations.md`）。
