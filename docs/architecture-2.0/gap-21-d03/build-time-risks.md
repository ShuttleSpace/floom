# D-03 Build-time and Native Build Risk Evidence

## 1. 静态构建期表面

统计来自四个 workspace 的 `cargo metadata --locked`；没有执行任何构建脚本、proc-macro、`cc` 编译、原生 SDK 构建或跨平台编译。

| Workspace | Workspace build-script packages | Workspace proc-macro packages | External build-script packages | External proc-macro packages | Workspace dep kind 中的 build |
|---|---:|---:|---:|---:|---:|
| Root | 0 | 0 | 77 | 32 | 未报告（normal 289 / dev 51） |
| floom-ui | 0 | 0 | 20 | 5 | 未报告（normal 55 / dev 30） |
| floom-editor | 0 | 0 | 58 | 23 | 未报告（normal 25 / dev 6） |
| floom-plugins | 22 | 0 | 40 | 18 | 22 |

### 1.1 floom-plugins 的 22 个 workspace build-script

以下 22 个 workspace member 均有 build-script：

`floom-plugin-background-work`、`floom-plugin-battery`、`floom-plugin-camera`、`floom-plugin-connectivity`、`floom-plugin-device-info`、`floom-plugin-file-dialog`、`floom-plugin-local-auth`、`floom-plugin-location`、`floom-plugin-mdns`、`floom-plugin-network-info`、`floom-plugin-notifications`、`floom-plugin-open-url`、`floom-plugin-package-info`、`floom-plugin-paths`、`floom-plugin-prefs`、`floom-plugin-secure-storage`、`floom-plugin-sensors`、`floom-plugin-share`、`floom-plugin-tray`、`floom-plugin-vibration`、`floom-plugin-wakelock`、`floom-plugin-webview`。

它们与 D-01 的静态基线一致：22 个插件各自带 build dependency。本轮仅确认 metadata 中的 build-script 与 build dependency 存在，没有逐个检查 build.rs 行为、外部命令、SDK 检测逻辑或原生编译是否可成功执行。

## 2. 构建期风险观察

- **Workspace 自带构建脚本**：只有 floom-plugins 的 22 个插件 workspace member；Root、floom-ui、floom-editor 的 workspace members 没有 build-script。
- **外部依赖构建期表面**：各 workspace 的 external packages 中有 build-script 与 proc-macro；这些依赖的 `build.rs` 和过程宏代码在本轮未审查，未执行构建。
- **原生构建辅助 package 存在性**：metadata 的 package 集合中出现 `cc`（Root、floom-editor、floom-plugins）、`pkg-config`（四个 workspace）、`autocfg`（四个 workspace）；floom-ui 的 package 集合中未出现 `cc`。这些名称只证明依赖图表面存在相关辅助 crate，不能证明它们被哪些 `build.rs` 调用或产生何种原生构建行为；本轮未审查或执行。
- **原生/平台依赖**：metadata 和 `cargo tree --target all` 显示跨 target 的依赖图；但本轮没有对平台特定依赖、系统库、原生 SDK、交叉编译工具链或 native 代码做分类验证，也没有运行任何跨平台构建。因此不能判断不同 target 的构建需求与失败模式。
- **构建期网络/外部工具**：没有执行扫描构建脚本内容，也没有执行构建，无法确认是否存在构建期网络访问、下载、外部命令或 SDK 探测；标记为未验证。
- **22 个插件原生链**：按授权仅作为独立证据对象记录，未执行逐个原生构建、SDK 路径验证或兼容性验证。
- **Vendor**：仅按 metadata/lock 中当前可见的 vendor path package 记录；未执行 VND-01 的同步、补丁或兼容性整改。

## 3. 对应风险记录

| Finding ID | Workspace | 维度 | Severity | Priority | 证据缺口 |
|---|---|---|---|---|---|
| `BLD-ROOT-01` | Root | R-06, R-07, C-01 | Unknown | PX | 77 个 external build-script、32 个 proc-macro 未审查/未执行；平台与原生构建未验证 |
| `BLD-UI-01` | floom-ui | R-06, R-07, C-01 | Unknown | PX | 20 个 external build-script、5 个 proc-macro 未审查/未执行；平台与原生构建未验证；另有未使用 patch 警告 |
| `BLD-EDITOR-01` | floom-editor | R-06, R-07, C-01 | Unknown | PX | 58 个 external build-script、23 个 proc-macro 未审查/未执行；平台与原生构建未验证 |
| `BLD-PLUGINS-01` | floom-plugins | R-06, R-07, C-01 | Unknown | PX | 22 个插件 build-script、40 个 external build-script、18 个 proc-macro 未审查/未执行；22 个插件原生构建链与 SDK 未验证 |

## 4. Evidence 与限制

- **Evidence**：四个 `raw/*-metadata.out`；`raw/analysis-summary.json` 的 `workspace_build_script_packages` 与 external build-script/proc-macro 计数；`raw/plugins-metadata.out` 中 22 个 build dependency；`raw/*-tree-duplicates-all.out` 的 `--target all` 解析结果。原始记录见 [evidence-index.md](evidence-index.md)。
- **Assessment**：只能确认构建期 surface 存在及数量；静态存在 build-script/proc-macro 不等于恶意或可利用，但在未审查代码、未执行构建、未验证平台工具链的条件下，无法判断实际构建期风险。
- **Severity / Priority**：按 D-02，证据不足为 **Unknown / PX**，不将 build-script 存在本身升级为 High/Medium。
- **Recommended next action**：若 Owner 授权后续构建期审查，应分别评估外部 build-script/proc-macro 的内容与依赖、22 个插件构建入口、平台 SDK/工具链和受控构建验证；本轮不执行修复或原生构建。
- **Verification status**：构建期维度 `NOT VERIFIED`（静态 surface 已记录；行为与平台验证未完成）。
