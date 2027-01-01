# EC-01 续跑 01 — cargo-audit 0.23.0 安装记录

## 1. 授权与隔离环境

- 执行日期（UTC）：2026-12-31
- 固定版本：`cargo-audit 0.23.0`
- 安装方式：`cargo install --version 0.23.0 --locked --root <临时 install>`
- 仓库外临时根目录：`/tmp/floom-ec01-cargo-audit-0.23.0/`
- 临时 `CARGO_HOME`：`/tmp/floom-ec01-cargo-audit-0.23.0/cargo-home/`
- 临时安装目录：`/tmp/floom-ec01-cargo-audit-0.23.0/install/`
- 命令执行目录：`/tmp/floom-ec01-cargo-audit-0.23.0/work/`

未使用 `--force`，未写入全局 Cargo bin，未更新或修改现有 Rust/Cargo 工具链。审计及安装命令均在仓库外执行，`CARGO_HOME` 指向临时目录；临时目录在证据归档后删除。

基线检查（`raw/precheck.log`）：

- Branch：`main`
- HEAD：`4bec0234eecf9409fd9121a37de61336c275375e`
- Tracked changes：无
- 已有 untracked：`docs/architecture-2.0/gap-21-d03/`、`docs/architecture-2.0/gap-21-d04/`、`docs/architecture-2.0/gap-21-ec-01/`
- Cargo：`cargo 1.99.1 (5f94df478 2026-08-27)`
- Rustc：`rustc 1.99.1 (58cf8f9c3 2026-10-13)`
- Cargo 预检输出了用户目录下同时存在 `~/.cargo/config` 与 `~/.cargo/config.toml` 的既有 warning；安装和审计命令使用临时 `CARGO_HOME`，未修改用户 `~/.cargo`。

## 2. 安装尝试

安装耗时超过单次命令超时，共尝试 3 次，只有第 3 次完成：

| 尝试 | 超时/结果 | 退出码 | 日志 |
|---|---|---:|---|
| 1 | 600 秒超时，进程被终止 | `124` | `raw/install-attempt1.*` |
| 2 | 1800 秒超时，进程被终止；已下载部分依赖但未安装 | `124` | `raw/install-attempt2.*` |
| 3 | 成功；编译并安装完成（build 约 10m56s） | `0` | `raw/install-attempt3.*`, `raw/install-attempt3.command.log` |

第 3 次命令（完整环境见 command log）：

```sh
cd /tmp/floom-ec01-cargo-audit-0.23.0/work
CARGO_HOME=/tmp/floom-ec01-cargo-audit-0.23.0/cargo-home \
CARGO_HTTP_MULTIPLEXING=false \
cargo install cargo-audit --version 0.23.0 --locked \
  --root /tmp/floom-ec01-cargo-audit-0.23.0/install
```

安装成功输出：

```text
Finished `release` profile [optimized] target(s) in 10m 56s
Installing /tmp/floom-ec01-cargo-audit-0.23.0/install/bin/cargo-audit
Installed package `cargo-audit v0.23.0` (executable `cargo-audit`)
```

## 3. 工具与来源校验

来源与校验记录见 `raw/checksums.log`：

| 项目 | 结果 |
|---|---|
| Crate | `cargo-audit 0.23.0`（crates.io registry 缓存） |
| Crate archive SHA-256 | `956f85aedfb64db887ec38466f982fc2b1ae55de726d4a12f2fddd5b812c6446` |
| Registry index metadata checksum | `956f85aedfb64db887ec38466f982fc2b1ae55de726d4a12f2fddd5b812c6446` |
| 安装后二进制路径 | `/tmp/floom-ec01-cargo-audit-0.23.0/install/bin/cargo-audit` |
| 安装后二进制 SHA-256 | `d2891549ad1024b80d999616c09a4383c0b211e3a699ed90406cd38bc8a3f2e0` |
| 包内 VCS 信息 | `git.sha1 = e3cf3703ed640854af152d019c976ae78211aa22`, `path_in_vcs = cargo-audit` |
| Registry config | `dl = https://static.crates.io/crates`, `api = https://crates.io` |

Registry 包来源为 crates.io；registry index 中版本元数据的 checksum 与 crate archive SHA-256 一致。

## 4. 安装后验证

验证记录见 `raw/preaudit-verify.log`，执行环境为临时 `CARGO_HOME`、临时 `work/`、PATH 优先指向临时 `install/bin`：

- `which cargo-audit` → `/tmp/floom-ec01-cargo-audit-0.23.0/install/bin/cargo-audit`
- `cargo audit --version` → `cargo-audit-audit 0.23.0`（exit `0`）
- `cargo audit --help` → 正常输出，exit `0`
- `--file` / `-f` 参数受支持；同时确认 `--db`、`--no-fetch`、`--no-yanked`、`--format json|terminal` 等选项存在
- `CARGO_HOME` 仍为临时目录

结论：固定版本 `0.23.0` 已在隔离环境安装并通过版本、来源校验及命令可用性检查。安装过程未修改仓库内文件。
