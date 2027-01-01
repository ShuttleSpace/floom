# D-03 Evidence Index

## 1. 执行基线与环境

| 项目 | 记录 |
|---|---|
| 分支 | `main` |
| 基线 HEAD | `4bec0234eecf9409fd9121a37de61336c275375e` |
| 执行前工作区 | clean（无未提交修改） |
| 执行日期/时区 | 2026-12-31，CST（UTC+08:00） |
| Cargo | `1.99.1 (5f94df478 2026-08-27)` |
| Rustc | `1.99.1 (58cf8f9c3 2026-10-13)` |
| `cargo audit` | 不可用（未安装；未安装/升级） |
| `cargo deny` | 不可用（未安装；未安装/升级） |

工具版本记录：[`raw/tool-versions.txt`](raw/tool-versions.txt)。

## 2. 实际执行策略

在显式使用 Rust 1.99.1 工具链的环境下，分别对四个 workspace 执行以下只读命令，stdout/stderr 分开保存，并记录退出码：

```sh
# Root
cargo metadata --locked
cargo tree --locked --workspace
cargo tree --locked --workspace --duplicates
cargo tree --locked --workspace --target all --duplicates

# floom-ui
(cd crates/ecosystem/floom-ui && cargo metadata --locked)
(cd crates/ecosystem/floom-ui && cargo tree --locked --workspace)
(cd crates/ecosystem/floom-ui && cargo tree --locked --workspace --duplicates)
(cd crates/ecosystem/floom-ui && cargo tree --locked --workspace --target all --duplicates)

# floom-editor
(cd crates/ecosystem/floom-editor && cargo metadata --locked)
(cd crates/ecosystem/floom-editor && cargo tree --locked --workspace)
(cd crates/ecosystem/floom-editor && cargo tree --locked --workspace --duplicates)
(cd crates/ecosystem/floom-editor && cargo tree --locked --workspace --target all --duplicates)

# floom-plugins
(cd crates/ecosystem/plugins && cargo metadata --locked)
(cd crates/ecosystem/plugins && cargo tree --locked --workspace)
(cd crates/ecosystem/plugins && cargo tree --locked --workspace --duplicates)
(cd crates/ecosystem/plugins && cargo tree --locked --workspace --target all --duplicates)
```

执行封装将 stdout、stderr 与退出码分别写入 `raw/<name>.out`、`raw/<name>.err`、`raw/<name>.exit`。16 条 Cargo 证据命令退出码均为 `0`。

此外：

- 检查 `cargo audit` / `cargo deny` 的安装状态与 PATH：均不可用（`no such command`）；未安装工具。
- 使用只读 Python 3 脚本读取四个 metadata 输出与 lockfile，生成 [`raw/analysis-summary.json`](raw/analysis-summary.json)。脚本未修改任何输入；其计算字段见该 JSON。
- 读取 `deny.toml` 作为静态规则证据（未执行 `cargo deny`）。
- 未运行 `cargo build`、`cargo test`、`cargo bench`、CI、benchmark、PoC 或插件原生构建。

## 3. 证据 ID 到原始文件映射

| 证据 ID | 原始文件 | 用途 |
|---|---|---|
| `EV-ROOT` | `raw/root-metadata.out/.err/.exit`、`raw/root-tree.out/.err/.exit`、`raw/root-tree-duplicates.out/.err/.exit`、`raw/root-tree-duplicates-all.out/.err/.exit` | Root Cargo 解析、依赖图、重复项与警告 |
| `EV-UI` | `raw/ui-metadata.out/.err/.exit`、`raw/ui-tree.out/.err/.exit`、`raw/ui-tree-duplicates.out/.err/.exit`、`raw/ui-tree-duplicates-all.out/.err/.exit` | UI 解析、依赖图、重复项、未使用 patch 警告 |
| `EV-EDITOR` | `raw/editor-metadata.out/.err/.exit`、`raw/editor-tree.out/.err/.exit`、`raw/editor-tree-duplicates.out/.err/.exit`、`raw/editor-tree-duplicates-all.out/.err/.exit` | Editor 解析、依赖图与重复项 |
| `EV-PLUGINS` | `raw/plugins-metadata.out/.err/.exit`、`raw/plugins-tree.out/.err/.exit`、`raw/plugins-tree-duplicates.out/.err/.exit`、`raw/plugins-tree-duplicates-all.out/.err/.exit` | Plugins 解析、22 个 build-script、git/path 来源、重复项 |
| `EV-ANALYSIS` | `raw/analysis-summary.json` | 汇总计数、来源、重复包、license 字段、依赖路径统计 |
| `EV-TOOLS` | `raw/tool-versions.txt` | Cargo/rustc 版本与工具可用性记录 |
| `EV-DENY` | `deny.toml` | Root 范围许可证/advisory/bans/sources 静态规则（未执行） |

## 4. 原始文件清单

所有文件位于 [`raw/`](raw/)：

### 4.1 元数据与分析

| 文件 | 说明 |
|---|---|
| `raw/tool-versions.txt` | Cargo、rustc 版本及 `cargo audit` / `cargo deny` 可用性结果 |
| `raw/analysis-summary.json` | 四个 workspace 的 package/member/来源/license/build-script/重复项统计 |
| `raw/root-metadata.out` / `.err` / `.exit` | Root `cargo metadata --locked` |
| `raw/ui-metadata.out` / `.err` / `.exit` | floom-ui `cargo metadata --locked` |
| `raw/editor-metadata.out` / `.err` / `.exit` | floom-editor `cargo metadata --locked` |
| `raw/plugins-metadata.out` / `.err` / `.exit` | floom-plugins `cargo metadata --locked` |

### 4.2 依赖树、重复项与目标全集

| 文件组 | 说明 |
|---|---|
| `raw/root-tree.*` | Root `cargo tree --locked --workspace` |
| `raw/root-tree-duplicates.*` | Root `cargo tree ... --duplicates`（host target） |
| `raw/root-tree-duplicates-all.*` | Root `cargo tree ... --target all --duplicates` |
| `raw/ui-tree.*` | floom-ui `cargo tree --locked --workspace` |
| `raw/ui-tree-duplicates.*` | floom-ui host duplicates |
| `raw/ui-tree-duplicates-all.*` | floom-ui `--target all --duplicates` |
| `raw/editor-tree.*` | floom-editor `cargo tree --locked --workspace` |
| `raw/editor-tree-duplicates.*` | floom-editor host duplicates |
| `raw/editor-tree-duplicates-all.*` | floom-editor `--target all --duplicates` |
| `raw/plugins-tree.*` | floom-plugins `cargo tree --locked --workspace` |
| `raw/plugins-tree-duplicates.*` | floom-plugins host duplicates（stderr 提示 `nothing to print`） |
| `raw/plugins-tree-duplicates-all.*` | floom-plugins `--target all --duplicates`（成功输出重复项） |

每个原始命令均对应 `.out`、`.err`、`.exit` 三个文件；上表用 `.*` 表示这三件套。原始文件写入时间约为 2026-12-31 13:48–13:50 CST。

## 5. 工具警告与阻塞

| 项目 | 结果 | 影响 |
|---|---|---|
| `cargo audit` | 缺失 | Security Advisories 四个 workspace 均为 **NOT VERIFIED** |
| `cargo deny` | 缺失 | License Compliance 四个 workspace 均为 **NOT VERIFIED** |
| UI 未使用 patch 警告 | `dpi`、`floem-winit`、`floem-winit-core` 未在当前 crate graph 中使用 | 作为 patch/来源观察记录，未修改配置 |
| Plugins `--duplicates`（host） | 输出 `nothing to print`，提示使用 `--target all` | 已补跑 `--target all --duplicates`；不构成失败 |
| Cargo 配置警告 | `~/.cargo/config` 与 `~/.cargo/config.toml` 同时存在，Cargo 使用前者 | 环境提示；未修改配置 |
| Metadata 格式警告 | 未显式传 `--format-version` | 工具警告；解析退出码仍为 0 |

## 6. 证据限制与未执行项

- 没有执行 advisory 或许可证规则检查；不能用 metadata 成功、license 字段完整或“无缺失 checksum 报告”替代安全/合规结论。
- 没有验证 git/path/vendor 来源真实性、内容完整性或上游同步状态；没有修改 patch 或 vendor。
- 没有检查构建脚本/proc-macro 源码，没有执行任何构建、测试、benchmark、CI、插件原生构建或跨平台验证。
- 没有执行显式网络抓取、registry refresh 或工具安装；Cargo 命令仅按 `--locked` 本地解析，工具内部网络行为未单独审计。
- 未执行 D-04–D-08、PoC-SUP-01、VND-01、DEP-03；未修改任何产品代码、Cargo manifest/lock、`deny.toml`、CI/Gate/脚本/配置；未 commit、push、fetch 或 pull。
- 从 Finding ID 到原始证据的对应关系见 [risk-register.md](risk-register.md) 与上表；每个风险记录的证据引用均可在本索引中定位。
