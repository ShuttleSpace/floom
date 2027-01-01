# D-03 Workspace Inventory

## 1. 受控覆盖矩阵

| Workspace | Manifest / Lockfile | 存在性 | metadata `--locked` | tree `--locked` | duplicate tree（host） | duplicate tree（`--target all`） | 状态 |
|---|---|---|---|---|---|---|---|
| Root | `Cargo.toml` / `Cargo.lock` | 存在 | exit 0 | exit 0 | exit 0 | exit 0 | **PARTIALLY VERIFIED** |
| floom-ui | `crates/ecosystem/floom-ui/Cargo.toml` / `Cargo.lock` | 存在 | exit 0 | exit 0 | exit 0 | exit 0 | **PARTIALLY VERIFIED** |
| floom-editor | `crates/ecosystem/floom-editor/Cargo.toml` / `Cargo.lock` | 存在 | exit 0 | exit 0 | exit 0 | exit 0 | **PARTIALLY VERIFIED** |
| floom-plugins | `crates/ecosystem/plugins/Cargo.toml` / `Cargo.lock` | 存在 | exit 0 | exit 0 | exit 0 | exit 0 | **PARTIALLY VERIFIED** |

所有命令原始输出与退出码见 `raw/`；具体文件对应关系见 [evidence-index.md](evidence-index.md)。

## 2. Cargo 解析基线

采集时工具版本：Cargo `1.99.1 (5f94df478 2026-08-27)`，rustc `1.99.1 (58cf8f9c3 2026-10-13)`。原始记录见 [`raw/tool-versions.txt`](raw/tool-versions.txt)。

| 指标 | Root | floom-ui | floom-editor | floom-plugins |
|---|---:|---:|---:|---:|
| Metadata packages | 497 | 133 | 378 | 271 |
| Workspace members | 51 | 9 | 4 | 22 |
| External packages | 446 | 124 | 374 | 249 |
| Direct external dependencies | 48 | 17 | 19 | 21 |
| Transitive external packages（由 external − direct external 推得） | 398 | 107 | 355 | 228 |
| All sources: registry / path-workspace | 425 / 72 | 104 / 29 | 337 / 41 | 230 / 12 git / 29 path-workspace |
| External sources: registry / path-workspace / git | 425 / 21 / 0 | 104 / 20 / 0 | 337 / 37 / 0 | 230 / 7 / 12 |
| Cargo.lock package entries | 498 | 133 | 378 | 271 |
| Cargo.lock sources: registry / path-workspace / git | 425 / 73 / 0 | 104 / 29 / 0 | 337 / 41 / 0 | 230 / 29 / 12 |
| Duplicate package names | 35 | 5 | 26 | 8 |
| Workspace package with build-script | 0 | 0 | 0 | 22 |
| Workspace package with proc-macro | 0 | 0 | 0 | 0 |
| External package with build-script | 77 | 20 | 58 | 40 |
| External package with proc-macro | 32 | 5 | 23 | 18 |
| Package without `license` / `license_file` field | 0 | 0 | 0 | 0 |
| Workspace member dependency kinds | normal 289 / dev 51 | normal 55 / dev 30 | normal 25 / dev 6 | build 22 / normal 87 / dev 3 |

说明：

- “Transitive external packages”为 metadata `external_packages − direct_external_count` 的推导值，用于规模概览，不是独立依赖图审计结论。
- Root metadata 为 497 个 package，而 `Cargo.lock` 有 498 个 package entry；差异为 lock 中存在 `floom-winit-ohos 0.4.11`、metadata 当前解析结果中不存在。该差异按证据记录，未修改 lock，也未推断为缺陷。
- Duplicate 计数来自 metadata 中同名多版本 package 的统计；完整重复包名及版本见 [`raw/analysis-summary.json`](raw/analysis-summary.json)。重复本身不等于漏洞或缺陷。

## 3. 分 Workspace 记录

### Root

- Metadata：497 packages，51 workspace members，446 external packages；外部来源为 425 registry + 21 path/workspace。
- Path 外部依赖：12 个 `crates/vendor/floem-winit` 相关 package（`dpi` + 11 个 `floem-winit*`），8 个 UI crate，1 个 `floom-editor`；另含非外部 workspace 成员路径 package。共 21 个 external path package。
- Lock：498 packages，425 registry + 73 path/workspace；未发现缺失 license 字段。
- 重复 package name：35 个（含 `bitflags`、`hashbrown`、`syn`、`windows*` 等）；详见分析摘要。
- 构建期静态表面：external build-script 77 个，external proc-macro 32 个；workspace 本身无 build-script / proc-macro package。
- 状态：**PARTIALLY VERIFIED**。Cargo 解析与图成功；advisory、license 工具未验证；构建期行为与来源完整性未验证。

### floom-ui

- Metadata：133 packages，9 workspace members，124 external packages；外部来源为 104 registry + 20 path（root crates）。
- Lock：133 packages，104 registry + 29 path/workspace；未发现缺失 license 字段。
- 重复 package name：5 个（`font-types`、`miniz_oxide`、`read-fonts`、`skrifa`、`syn`）。
- 构建期静态表面：external build-script 20 个，external proc-macro 5 个；workspace 本身无 build-script / proc-macro package。
- Cargo stderr 警告：metadata/tree 报告三个未使用 patch：`dpi v0.1.2`、`floem-winit v25.10.0`、`floem-winit-core v25.10.0`（均指向 `crates/vendor/floem-winit/...`），提示这些 patch 未进入当前 crate graph。按证据保留，不修改配置。
- 状态：**PARTIALLY VERIFIED**。Cargo 解析与图成功；advisory、license 工具未验证；patch 警告、构建期行为与来源完整性未验证。

### floom-editor

- Metadata：378 packages，4 workspace members，374 external packages；外部来源为 337 registry + 37 path（含 12 个 vendor package 与 root/UI crates）。
- Lock：378 packages，337 registry + 41 path/workspace；未发现缺失 license 字段。
- 重复 package name：26 个（含 `bitflags`、`hashbrown`、`font-types`、`read-fonts`、`skrifa`、`syn`、`windows*` 等）。
- 构建期静态表面：external build-script 58 个，external proc-macro 23 个；workspace 本身无 build-script / proc-macro package。
- 状态：**PARTIALLY VERIFIED**。Cargo 解析与图成功；advisory、license 工具未验证；构建期行为与来源完整性未验证。

### floom-plugins

- Metadata：271 packages，22 workspace members，249 external packages；外部来源为 230 registry + 12 git + 7 path/workspace。
- 22 个 workspace members 全部带 build-script：`floom-plugin-background-work`、`floom-plugin-battery`、`floom-plugin-camera`、`floom-plugin-connectivity`、`floom-plugin-device-info`、`floom-plugin-file-dialog`、`floom-plugin-local-auth`、`floom-plugin-location`、`floom-plugin-mdns`、`floom-plugin-network-info`、`floom-plugin-notifications`、`floom-plugin-open-url`、`floom-plugin-package-info`、`floom-plugin-paths`、`floom-plugin-prefs`、`floom-plugin-secure-storage`、`floom-plugin-sensors`、`floom-plugin-share`、`floom-plugin-tray`、`floom-plugin-vibration`、`floom-plugin-wakelock`、`floom-plugin-webview`。
- Lock：271 packages，230 registry + 12 git + 29 path/workspace；12 个 git source entry 没有 checksum 字段；未发现缺失 license 字段。
- 重复 package name：8 个（`getrandom`、`jni-sys`、`r-efi`、`redox_syscall`、`syn`、`thiserror`、`thiserror-impl`、`windows-sys`）。
- 构建期静态表面：external build-script 40 个，external proc-macro 18 个；workspace build dependency 22 个（每个插件一个）。
- `cargo tree --duplicates`（未指定 `--target all`）曾提示 `nothing to print` 并建议使用 `--target all`；随后 `cargo tree --locked --workspace --target all --duplicates` 成功输出重复项。该警告属于目标过滤限制，不是工具失败。
- 状态：**PARTIALLY VERIFIED**。Cargo 解析与图成功；advisory、license 工具未验证；22 个插件的原生构建链、git source 完整性及构建期行为未验证。

## 4. 解析阻塞与覆盖限制

- 四个 workspace 的 `cargo metadata --locked` 与 `cargo tree --locked` 均未阻塞；没有发现缓存缺失或 manifest/lockfile 缺失。
- `cargo metadata` 与 `cargo tree` 的 stderr 均提示两个 Cargo 配置文件同时存在：`~/.cargo/config` 与 `~/.cargo/config.toml`；Cargo 选择 `~/.cargo/config`。这是环境配置警告，未修改。
- metadata 命令提示未显式指定 `--format-version`，为工具警告而非解析失败。
- 未执行构建目标编译、跨平台验证、插件原生 SDK 构建或网络 registry/advisory 数据刷新；这些限制使所有 workspace 均不能标记为 `VERIFIED`。

## 5. 状态定义

- **VERIFIED**：本 workspace 所需证据均已采集且无未覆盖的工具/构建限制（本轮不满足）。
- **PARTIALLY VERIFIED**：Cargo 解析与图证据成功，但至少一个必需维度（advisory、license、来源完整性、构建期或平台验证）尚未验证。
- **BLOCKED**：关键命令或证据无法执行（本轮无整体阻塞；单项工具检查记入对应文档为 NOT VERIFIED）。
- **NOT VERIFIED**：某维度或对象未取得所需证据。
