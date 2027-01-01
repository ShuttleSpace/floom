# D-03 Dependency Sources and Integrity Evidence

## 1. 来源统计

以下统计来自四个 workspace 的 `cargo metadata --locked` 与对应 `Cargo.lock`，原始数据见 [`raw/analysis-summary.json`](raw/analysis-summary.json) 与各 `raw/*-metadata.out`。

| Workspace | Lock 中 registry / git / path-workspace | 外部来源类型 | Checksum 观察 | 来源验证状态 |
|---|---|---|---|---|
| Root | 425 / 0 / 73 | registry 425、path 21（外部） | registry 锁条目具有校验和字段；path 条目无 registry checksum；分析脚本未报告缺失 checksum | **PARTIALLY VERIFIED**（解析成功；来源真实性与完整性未验证） |
| floom-ui | 104 / 0 / 29 | registry 104、path 20（外部） | 同上 | **PARTIALLY VERIFIED**（解析成功；来源真实性与完整性未验证） |
| floom-editor | 337 / 0 / 41 | registry 337、path 37（外部） | 同上 | **PARTIALLY VERIFIED**（解析成功；来源真实性与完整性未验证） |
| floom-plugins | 230 / 12 / 29 | registry 230、git 12、path 7（外部） | 12 个 git lock 条目无 checksum；分析脚本记录 `lock_missing_checksums: {"git": 12}`；path 条目亦无 registry checksum | **PARTIALLY VERIFIED**（解析成功；git/path 来源完整性与 12 个 git 包未验证） |

## 2. Git 依赖

仅 floom-plugins 存在 git source package，共 12 个，全部指向同一 fork revision：

`git+https://github.com/lapce/winit?rev=133268de675a4fda70816d78a7a1435eb972fea1#133268de675a4fda70816d78a7a1435eb972fea1`

包为：`dpi` 0.1.2、`floem-winit`、`floem-winit-android`、`floem-winit-appkit`、`floem-winit-common`、`floem-winit-core`、`floem-winit-orbital`、`floem-winit-uikit`、`floem-winit-wayland`、`floem-winit-web`、`floem-winit-win32`、`floem-winit-x11`（版本字段为 `25.10.0`，除 `dpi` 外）。锁文件记录了 git URL 与 revision，但 12 个 lock 条目均没有 checksum 字段；本轮没有执行上游仓库真实性、分支历史、补丁差异或完整性验证。

Root、floom-ui、floom-editor 的 metadata 中没有 git-source package。

## 3. Path / Workspace 依赖

外部 path/workspace package 统计（不含当前 workspace 自身成员）：

- **Root（21）**：`dpi` 与 11 个 `floem-winit*` vendor path package（共 12 个 vendor package），8 个 floom-ui crate，1 个 `floom-editor`。
- **floom-ui（20）**：从 root 引用的路径依赖（UI 相关 crate），由 metadata 的 source 类型统计得到。
- **floom-editor（37）**：12 个 `dpi`/`floem-winit*` vendor path package 以及 root/UI crate 路径依赖。
- **floom-plugins（7）**：`floom-accessibility`、`floom-native`、`floom-native-ffi`、`floom-platform`、`floom-platform-android`、`floom-types`、`floom-virtual`。

Path 依赖在 `Cargo.lock` 中以路径/workspace source 记录，没有 registry checksum。其内容完整性、与源目录的一致性、是否包含未跟踪/本地修改以及供应链可追溯性均未在本轮验证。

## 4. Patch 与配置观察

- floom-ui 的 `cargo metadata` / `cargo tree` 在 stderr 报告 3 个未使用 patch：
  - `dpi` 0.1.2：`/Users/humphrey/Project/Rust/floom/floom/crates/vendor/floem-winit/dpi`
  - `floem-winit` 25.10.0：`/Users/humphrey/Project/Rust/floom/floom/crates/vendor/floem-winit/winit`
  - `floem-winit-core` 25.10.0：`/Users/humphrey/Project/Rust/floom/floom/crates/vendor/floem-winit/winit-core`
  警告称它们未在当前 crate graph 中使用。该事实仅记录，未修改 manifest/patch。
- `deny.toml` 的 `[sources]` 声明允许 crates.io registry 与 `https://github.com/lapce/winit`，但本轮未运行 `cargo deny`，不能将其视为已经验证来源合法性。
- 四个 metadata/tree 命令均提示 `~/.cargo/config` 与 `~/.cargo/config.toml` 同时存在；未修改配置。

## 5. 对应风险记录

| Finding ID | Workspace | 维度 | Severity | Priority | 证据缺口 |
|---|---|---|---|---|---|
| `SRC-ROOT-01` | Root | R-04, R-05, C-01 | Unknown | PX | 21 个 external path/vendor package 无可追溯校验；来源完整性未验证 |
| `SRC-UI-01` | floom-ui | R-04, R-05, C-01 | Unknown | PX | 20 个 external path package 无可追溯校验；来源完整性未验证 |
| `SRC-EDITOR-01` | floom-editor | R-04, R-05, C-01 | Unknown | PX | 37 个 external path/vendor package 无可追溯校验；来源完整性未验证 |
| `SRC-PLUGINS-01` | floom-plugins | R-04, R-05, C-01 | Unknown | PX | 12 个 git package 无 checksum；7 个 external path package 无可追溯校验 |

## 6. Evidence 与限制

- **Evidence**：`raw/analysis-summary.json` 的 source 统计；四个 `raw/*-metadata.out`；四个 `raw/*-tree.out` 与 `raw/*-tree-duplicates-all.out`；`Cargo.lock` 中的 source/checksum 条目；UI 的 stderr patch 警告；`deny.toml` 静态配置。
- **Assessment**：可以确认来源类型、URL/revision 与 lock 中出现/缺失的 checksum 字段；不能确认上游可信度、git revision 内容完整性、path/vendor 内容一致性或供应链完整性。
- **Severity / Priority**：证据不足以判定具体影响，按 D-02 为 **Unknown / PX**；不因 path/git 来源类型本身判 High。
- **Recommended next action**：后续按授权分别进行 git/vendor/path 来源核查（VND-01 边界）、lock checksum 与 patch parity 复核、以及上游仓库审计；本轮不修改 patch 或来源。
- **Verification status**：四个 workspace 来源维度均为 `PARTIALLY VERIFIED` 下的未完成项；对应 finding 为 Unknown / PX。
