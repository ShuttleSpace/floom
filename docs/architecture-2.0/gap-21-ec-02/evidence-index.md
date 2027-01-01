# EC-02 Evidence Index

## 1. 任务基线

- Repo root: `/Users/humphrey/Project/Rust/floom/floom`
- Branch: `main`
- HEAD: `4bec0234eecf9409fd9121a37de61336c275375e`
- 执行前 tracked changes: 无；原有 untracked 目录：`docs/architecture-2.0/gap-21-d03/`、`gap-21-d04/`、`gap-21-ec-01/`
- 执行前工具链（仓库 precheck）：`cargo 1.99.1`、`rustc 1.99.1`（`raw/tool/precheck.log`）
- 临时目录：`/tmp/floom-ec02-cargo-deny-0.22.3/`（独立 `cargo-home/`、`install/`、`work/`、`logs/`）
- 任务范围与约束来源：Owner EC-02 授权（GAP-21）；以 D-01 四个受控 Workspace 为准。

## 2. 工具安装与校验

| 项目 | 记录 |
|---|---|
| 命令 | `cargo install cargo-deny --version 0.22.3 --locked --root <tmp>/install`（仓库外中立 cwd，`CARGO_HOME=<tmp>/cargo-home`） |
| 退出码 | 0（`raw/install/cargo-deny-install.log`） |
| 版本输出 | `cargo-deny 0.22.3`（`raw/tool/tool-checks.log`） |
| 二进制 SHA-256 | `d951f193d34840fc3b0955c4e14091b935daf952b95ee500a9d6752ef1b7b931`（`raw/install/binary-sha256.txt`） |
| 来源 | crates.io registry，crate `cargo-deny` 0.22.3；crate 文件 SHA-256 `39c10a2c29076ff15e0d74433ec96de99e81b24b8d96d1d45dd9cea2b6cfd506`（`raw/install/source-metadata.txt`） |
| VCS SHA-1 | `ad2e4bfa0993badcdc05f40041a967f181494886`（来自 crate `.cargo_vcs_info.json`） |
| 构建 rustc 记录 | `.crates2.json` 记录 `rustc 1.100.1 (20ddd0171 2026-11-25)`；仓库 precheck 记录 `1.99.1`；均高于 `rust-version = 1.95.0` |
| 工具命令校验 | `cargo deny --version`、`--help`、`list --help`、`check licenses --help` 均返回 0（`raw/tool/tool-checks.log`） |

## 3. 命令与退出码

| 阶段 | 命令/范围 | 退出码 | 原始证据 |
|---|---|---:|---|
| Precheck | branch / HEAD / status / 版本 / 四份 lock SHA-256 | 0（记录） | `raw/tool/precheck.log` |
| List Root | `cargo deny --manifest-path Cargo.toml --workspace --locked list --format json --layout crate` | 0 | `raw/list/list-root-default.json`、`raw/list/list-root-default` |
| List Root all-features | 同上 + `--all-features` | 0 | `raw/list/list-root-all-features.json`、`raw/list/list-root-all-features` |
| List UI | manifest `crates/ecosystem/floom-ui/Cargo.toml` × 默认/all-features | 0 / 0 | `raw/list/list-ui-default.json`、`raw/list/list-ui-all-features.json` |
| List Editor | manifest `crates/ecosystem/floom-editor/Cargo.toml` × 默认/all-features | 0 / 0 | `raw/list/list-editor-default.json`、`raw/list/list-editor-all-features.json` |
| List Plugins | manifest `crates/ecosystem/plugins/Cargo.toml` × 默认/all-features | 0 / 0 | `raw/list/list-plugins-default.json`、`raw/list/list-plugins-all-features.json` |
| Root check licenses（在线） | `cargo deny --manifest-path Cargo.toml --workspace --locked --config deny.toml check licenses` | 600s 超时，无退出码 | `raw/check-root/check-root-licenses-default.log` |
| Root check licenses（离线重试） | 上述 + `--offline` | 0（但诊断不完整；stderr 报 fetch/`web-sys` 错误） | `raw/check-root/check-root-licenses-default-offline.*` |
| 卫星 check licenses | 未执行：无适用已批准配置 | — | — |

- 8 次 list 的 stdout JSON 均非空，stderr 为 0 字节；逐包匹配和统计见 `raw/analysis/ec02-summary.json`、`raw/analysis/ec02-packages.json`。
- 在线 check 日志只含命令行，没有可通过退出码验证的完整结果；离线 check 原始 stdout 为 `licenses ok`，但 stderr 有 `failed to fetch crates` 与 `error: no matching package named web-sys found`，不能作为合规通过。

## 4. 锁文件 SHA-256（执行前 = 执行后）

| Lock | SHA-256 |
|---|---|
| `Cargo.lock` | `5516705366e67feec6f71ec7e803822fa80fe3dd50d0f07a6ec182704825654d` |
| `crates/ecosystem/floom-ui/Cargo.lock` | `4f7657087a29dc38ef0d60119cbcedd966abbad2c05eb5a68502f02fe7cafe26` |
| `crates/ecosystem/floom-editor/Cargo.lock` | `edb0f50d21a6b6328b07350fc19584cf69f26fd5886edb65086af391d0ab0afd` |
| `crates/ecosystem/plugins/Cargo.lock` | `1730aa9fef1943b607e01afb78c7fe105b76cf4a5ce2cc525f8ec2a9baae57e5` |

- 执行后重新计算与执行前完全一致；无 Cargo.toml / Cargo.lock 修改。
- 执行后 `git status --short` 仅显示原有三个 untracked 目录及本轮新增的 `docs/architecture-2.0/gap-21-ec-02/`；无 tracked 文件修改。

## 5. Raw 证据文件清单

| 路径 | 内容 |
|---|---|
| `raw/install/cargo-deny-install.log` | 安装命令、cwd、CARGO_HOME、下载/编译日志、退出码 |
| `raw/install/.crates2.json` | cargo 安装元数据（含构建 rustc 记录） |
| `raw/install/.crates.toml` | cargo 安装登记 |
| `raw/install/binary-sha256.txt` | cargo-deny 二进制 SHA-256 |
| `raw/install/source-metadata.txt` | crate 文件 SHA-256、VCS SHA、最低 rust 版本、工具链记录 |
| `raw/tool/precheck.log` | 执行前 branch/HEAD/status/版本/lock SHA |
| `raw/tool/tool-checks.log` | 版本、help、list/check help 与退出码 |
| `raw/list/list-*.json` | 8 份 cargo-deny list JSON 原始结果 |
| `raw/list/list-*.err` | 8 份 list 对 stderr（均空） |
| `raw/list/list-*` | 每个 list 的命令、退出码、stdout/stderr 字节数 |
| `raw/check-root/check-root-licenses-default.log` | Root 在线 check 命令/超时记录 |
| `raw/check-root/check-root-licenses-default.{out,err}` | Root 在线 check 输出（诊断） |
| `raw/check-root/check-root-licenses-default-offline.{out,err}` | Root 离线 check 不完整诊断输出 |
| `raw/check-root/check-root-licenses-default-offline.exit` | Root 离线退出码 `0` |
| `raw/config/deny.toml` | Root 现有 `deny.toml` 快照（SHA `7efa...`；未获批准） |
| `raw/config/vendor-floem-winit-deny.toml` | vendor internal workspace 配置快照（不适用于受控 Workspace） |
| `raw/analysis/build-evidence.py` | 由 D-03 metadata 与 8 份 list JSON 生成统计/逐包证据的脚本 |
| `raw/analysis/ec02-summary.json` | 汇总统计、表达式分布、文件存在性、default/all 差异 |
| `raw/analysis/ec02-packages.json` | 四个 Workspace 逐 package 证据（1,279 条） |
| `../gap-21-d03/raw/*-metadata.out` | D-03 原始 `cargo metadata --locked` 输出（4 个 Workspace） |

### 5.1 Raw 文件完整性

归档完成后，`raw/MANIFEST.sha256` 记录 `raw/` 下所有归档文件的 SHA-256；本索引引用的关键 JSON 均可由 `raw/analysis/ec02-summary.json` 与逐包 JSON 交叉核对。

## 6. 依赖边界与引用

- 受控范围依据：`docs/architecture-2.0/gap-21-d01-supply-chain-coverage-baseline.md`（第 4、6 节；四个受控 Workspace、25 个排除声明）。
- 许可证声明基线：`docs/architecture-2.0/gap-21-d03/license-compliance.md`、`docs/architecture-2.0/gap-21-d03/raw/*-metadata.out`、`docs/architecture-2.0/gap-21-d03/raw/analysis-summary.json`。
- D-04 / EC-01 证明既有状态：`docs/architecture-2.0/gap-21-d04/`、`docs/architecture-2.0/gap-21-ec-01/`；本任务未修改这些历史证据。
- 未发现 Owner 对 Root `deny.toml` 或任何卫星策略的批准记录；D-03 `evidence-index.md` 与 D-04 `evidence-index.md` 也将 Root `deny.toml` 记为静态、未执行规则。

## 7. 清理状态

- 归档证据已复制到 `raw/` 并完成校验。
- 临时安装目录 `/tmp/floom-ec02-cargo-deny-0.22.3/`（含独立 CARGO_HOME、install、work、logs、下载缓存）已删除。
- 仓库内未留下临时安装/构建/缓存目录；仅保留本任务新增的 `docs/architecture-2.0/gap-21-ec-02/` 证据目录。
