# EC-01 续跑 01 — Evidence Index

## 1. 文档

| 文档 | 内容 |
|---|---|
| `README.md` | 状态、授权基线、安装/数据库/审计摘要、证据边界、清理与验收 |
| `installation.md` | 固定版本安装、3 次尝试、来源/校验、安装后验证 |
| `workspace-results.md` | 四个 workspace 的命令、exit code、命中、warning、SEC Finding 状态建议 |
| `advisory-findings.md` | 8 条 vulnerability 与 warning 明细、来源/修复版本/严重度、四层证据边界 |
| `database-evidence.md` | update-db 失败过程、官方仓库回退 clone、数据库 commit / 时间 / 加载数量 |
| `coverage-limitations.md` | yanked 检查错误、非 registry 覆盖、运行时/构建暴露、状态判断 |
| `evidence-index.md` | 本索引 |

## 2. 原始证据（`raw/`，共 67 个文件）

### 2.1 预检与安装

| Raw 文件 | 内容 |
|---|---|
| `raw/precheck.log` | 授权基线：branch/HEAD、cargo/rustc 版本、四份 lock SHA-256、初始 untracked |
| `raw/install-attempt1.stdout` / `.stderr` / `.exit` | 第 1 次安装尝试输出与 exit `124`（600s timeout） |
| `raw/install-attempt2.stdout` / `.stderr` / `.exit` | 第 2 次安装尝试输出与 exit `124`（1800s timeout） |
| `raw/install-attempt3.command.log` | 第 3 次成功安装命令与环境 |
| `raw/install-attempt3.stdout` / `.stderr` / `.exit` | 第 3 次安装完整输出、exit `0` |
| `raw/checksums.log` | crate SHA-256、二进制 SHA-256、registry checksum、VCS 信息 |
| `raw/preaudit-verify.log` | 安装后 `cargo audit --version/--help` 与缓存检查 |
| `raw/update-db-help.log` | `cargo audit update-db --help` 输出 |

### 2.2 Advisory Database

| Raw 文件 | 内容 |
|---|---|
| `raw/db-update-attempt1.stdout` / `.stderr` / `.exit` | `cargo audit update-db` 第 1 次失败（exit `1`，transport timeout） |
| `raw/db-update-attempt2.stdout` / `.stderr` / `.exit` | 第 2 次失败（exit `1`，connect timeout） |
| `raw/db-update-attempt3.stdout` / `.stderr` / `.exit` | 第 3 次失败（exit `1`，pack streaming timeout） |
| `raw/db-update-attempt4.command.log` | 第 4 次 update-db 命令 |
| `raw/db-update-attempt4.stdout` / `.stderr` / `.exit` | 第 4 次失败（exit `1`，upload-pack timeout） |
| `raw/db-clone.command.log` | 官方 RustSec advisory-db 回退 clone 命令与时间 |
| `raw/db-clone.stdout` / `.stderr` / `.exit` | 回退 clone 输出、stderr、exit `0` |
| `raw/database-metadata.log` | remote、commit、commit/author 时间、文件数 1712、浅克隆状态 |

### 2.3 四个 Workspace 审计

每个 workspace 均有 8 个原始文件：`{json,terminal}.{stdout,stderr,exit,command.log}`。

| Workspace | Finding | Raw 文件前缀 | 关键结果 |
|---|---|---|---|
| Root | `SEC-ROOT-01` | `raw/audit-root.json.*`, `raw/audit-root.terminal.*` | 498 deps；exit `1/1`；5 vuln；5 warning；255 yanked errors |
| floom-ui | `SEC-UI-01` | `raw/audit-ui.json.*`, `raw/audit-ui.terminal.*` | 133 deps；exit `0/0`；0 vuln；3 yanked warning；52 yanked errors |
| floom-editor | `SEC-EDITOR-01` | `raw/audit-editor.json.*`, `raw/audit-editor.terminal.*` | 378 deps；exit `0/0`；0 vuln；2 unmaintained warning；202 yanked errors |
| floom-plugins | `SEC-PLUGINS-01` | `raw/audit-plugins.json.*`, `raw/audit-plugins.terminal.*` | 271 deps；exit `1/1`；3 vuln；8 warning；121 yanked errors |

完整文件列表：

- Root：`audit-root.json.command.log`, `audit-root.json.exit`, `audit-root.json.stderr`, `audit-root.json.stdout`, `audit-root.terminal.command.log`, `audit-root.terminal.exit`, `audit-root.terminal.stderr`, `audit-root.terminal.stdout`
- floom-ui：`audit-ui.json.command.log`, `audit-ui.json.exit`, `audit-ui.json.stderr`, `audit-ui.json.stdout`, `audit-ui.terminal.command.log`, `audit-ui.terminal.exit`, `audit-ui.terminal.stderr`, `audit-ui.terminal.stdout`
- floom-editor：`audit-editor.json.command.log`, `audit-editor.json.exit`, `audit-editor.json.stderr`, `audit-editor.json.stdout`, `audit-editor.terminal.command.log`, `audit-editor.terminal.exit`, `audit-editor.terminal.stderr`, `audit-editor.terminal.stdout`
- floom-plugins：`audit-plugins.json.command.log`, `audit-plugins.json.exit`, `audit-plugins.json.stderr`, `audit-plugins.json.stdout`, `audit-plugins.terminal.command.log`, `audit-plugins.terminal.exit`, `audit-plugins.terminal.stderr`, `audit-plugins.terminal.stdout`

### 2.4 收尾与状态

| Raw 文件 | 内容 |
|---|---|
| `raw/postcheck-pre-docs.log` | 文档写入前 postcheck：lock SHA-256、branch/HEAD、untracked、tracked 状态 |
| `raw/cleanup-verification.log` | 临时目录删除验证、最终 lock SHA-256、branch/HEAD、untracked、raw 文件数 |
| `raw/final-state.log` | 最终状态汇总，含 `git diff --check`（exit `0`） |

## 3. Finding 与证据映射

| Finding | 主要文档证据 | 主要原始证据 | 建议状态 |
|---|---|---|---|
| `SEC-ROOT-01` | `workspace-results.md` §3.1；`advisory-findings.md` §2–4 | `raw/audit-root.*`；`raw/database-metadata.log` | `PARTIALLY VERIFIED` |
| `SEC-UI-01` | `workspace-results.md` §3.2；`advisory-findings.md` §3–4 | `raw/audit-ui.*` | `PARTIALLY VERIFIED` |
| `SEC-EDITOR-01` | `workspace-results.md` §3.3；`advisory-findings.md` §3–4 | `raw/audit-editor.*` | `PARTIALLY VERIFIED` |
| `SEC-PLUGINS-01` | `workspace-results.md` §3.4；`advisory-findings.md` §2–4 | `raw/audit-plugins.*` | `PARTIALLY VERIFIED` |

## 4. 非证据与明确边界

- 无 `audit.toml`、无 `deny.toml`、无 project config 改动；没有新增 ignore / exemption / suppress。
- 没有执行 `cargo audit fix`、build / check / test / benchmark、插件原生构建或依赖升级。
- cargo-audit 终端未输出依赖树；`advisory-findings.md` 中列出的依赖反向路径为 lockfile 静态补充分析，不是运行时可达性证据。
- 临时环境（`/tmp/floom-ec01-cargo-audit-0.23.0/`）在原始证据复制完成后已删除；本索引中的 raw 文件为归档副本。
- 原始 EC-01 初次阻塞报告及 D-03 / D-04 文件未在本目录中修改。
