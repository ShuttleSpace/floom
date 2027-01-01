# EC-02 License Files Evidence

## 1. 仓库级与 Workspace 级文件

- Root 仓库根目录存在 `LICENSE` 与 `LICENSES/MIT.txt`。
- 四个 Workspace 的 `[workspace.package] license` 均为 `MIT`。
- floom-ui / floom-editor / floom-plugins 各自 Workspace 根目录没有独立的 `LICENSE` 文件；owner 级许可证文本依赖 Root 仓库文件，该事实不自动等于每个 satellite package 的合法许可结论。
- D-03 metadata 中四个 Workspace 的 `license-file` 声明均为 **0**；实际存在性扫描匹配 package 目录下的 `license` / `licence` / `copying` / `copyright` / `notice` / `unlicense` / `patents` / `third-party` / `legal` 等文件名及其子目录，未执行文件内容识别或法律解释。

## 2. 包级 LICENSE 文件存在性（Metadata 完整图）

| Workspace | Packages | 包目录有许可证文件 | 包目录无许可证文件 | 无文件按来源拆分 | 其中依赖仓库级 LICENSE 的 Path/Git |
|---|---:|---:|---:|---|---:|
| Root | 497 | 378 | 119 | path 59, registry 60 | 59 |
| floom-ui | 133 | 98 | 35 | path 29, registry 6 | 29 |
| floom-editor | 378 | 304 | 74 | path 29, registry 45 | 29 |
| floom-plugins | 271 | 223 | 48 | path 29, registry 19 | 29 |

- “包目录无许可证文件”不等于“无许可证”：可能是 manifest `license` 声明、依赖仓库级文件、包名对应的其它许可证文件名，或 registry 包未附带独立文件；均需进一步法律/来源核验。
- Root 119 个无包级文件 = 59 个 path package + 60 个 registry package；其中 59 个 path package 依赖仓库级 `LICENSE` / `LICENSES/MIT.txt`。
- floom-ui 35 = 29 path + 6 registry；floom-editor 74 = 29 path + 45 registry；floom-plugins 48 = 29 path + 19 registry。
- floom-plugins 的 **12 个 Git package** 均检出包级 `LICENSE`（其中 `dpi` 另有 `LICENSE-LIBM-MIT`），因此不落入无文件集合；它们来自固定 Git revision `133268de675a4fda70816d78a7a1435eb972fea1`（`https://github.com/lapce/winit`）。

### 2.1 无包级文件的 registry 包示例

| Workspace | 包示例（version；完整逐包见 `raw/analysis/ec02-packages.json`） |
|---|---|
| Root | `accesskit 0.24.1`, `accesskit_consumer 0.38.0`, `accesskit_macos 0.26.3`, `accesskit_windows 0.34.0`, `anes 0.1.6`, `ast_node 6.1.0`, `better_scoped_tls 1.0.1`, `block 0.1.6` 等 |
| floom-ui | `objc2 0.6.4`, `objc2-core-foundation 0.3.2`, `objc2-core-text 0.3.2`, `objc2-encode 4.1.0`, `objc2-foundation 0.3.2`, `taffy 0.9.2` 等 |
| floom-editor | `accesskit 0.24.1`, `accesskit_consumer 0.38.0`, `accesskit_macos 0.26.3`, `accesskit_windows 0.34.0`, `block 0.1.6`, `block2 0.5.1`, `block2 0.6.2`, `dispatch2 0.3.1` 等 |
| floom-plugins | `block2 0.6.2`, `dispatch2 0.3.1`, `jni 0.22.4`, `jni-macros 0.22.4`, `jni-sys-macros 0.4.1`, `ndk 0.9.0`, `ndk-context 0.1.1`, `ndk-sys 0.6.0+11769913` 等 |

### 2.2 无包级文件的 path 包示例

- **Root**：`floom 0.2.0`, `floom-accessibility 0.2.0`, `floom-accuracy 0.2.0`, `floom-android-example 0.1.0`, `floom-animation 0.2.0`, `floom-app 0.2.0`, `floom-cli 0.2.0`, `floom-core 0.2.0` 等（完整列表见逐包 JSON）。
- **floom-ui**：`floom-accessibility 0.2.0`, `floom-animation 0.2.0`, `floom-app 0.2.0`, `floom-core 0.2.0`, `floom-core-theme 0.1.0`, `floom-cupertino 0.2.0`, `floom-design 0.2.0`, `floom-fluent 0.2.0` 等（完整列表见逐包 JSON）。
- **floom-editor**：`editor 0.1.0`, `floom 0.2.0`, `floom-accessibility 0.2.0`, `floom-animation 0.2.0`, `floom-app 0.2.0`, `floom-core 0.2.0`, `floom-dsl 0.2.0`, `floom-editor 0.1.0` 等（完整列表见逐包 JSON）。
- **floom-plugins**：`floom-accessibility 0.2.0`, `floom-native 0.2.0`, `floom-native-ffi 0.2.0`, `floom-platform 0.2.0`, `floom-platform-android 0.2.0`, `floom-plugin-background-work 0.2.0`, `floom-plugin-battery 0.2.0`, `floom-plugin-camera 0.2.0` 等（完整列表见逐包 JSON）。

## 3. cargo-deny list 图中的文件存在性

| Workspace | 模式 | Packages | 有包级文件 | 无包级文件 |
|---|---|---:|---:|---:|
| Root | 默认 | 423 | 313 | 110 |
| Root | all-features | 424 | 314 | 110 |
| floom-ui | 默认 | 90 | 67 | 23 |
| floom-ui | all-features | 90 | 67 | 23 |
| floom-editor | 默认 | 332 | 264 | 68 |
| floom-editor | all-features | 332 | 264 | 68 |
| floom-plugins | 默认 | 235 | 189 | 46 |
| floom-plugins | all-features | 235 | 189 | 46 |

- Root all-features 相对默认多出的 `floom-winit-ohos 0.4.11` 包目录有 `LICENSE` 和 `NOTICE.md`，因此有文件数从 313 增加到 314，无文件仍为 110。
- 其余三个 satellite 的默认/all-features 文件计数相同。

## 4. 来源与分类边界

- **Registry**：按 D-03 lock 固定版本取得的只读 metadata；读取临时 registry cache 中包目录的许可证文件名。
- **Path**：读取仓库内已有包目录许可证文件；Root 有仓库级 `LICENSE`/`LICENSES/MIT.txt`，卫星 Workspace 根目录无独立文件。
- **Git**：floom-plugins 的 12 个 Git 包由固定 revision 的现有 cache 读取；均有包级 `LICENSE`。
- **Vendor**：`crates/vendor/floem-winit` internal workspace 不作为独立受控 Workspace，但其 path package 若进入 Root/Editor 图则按 path package 计入；`floom-winit-ohos` 仅在 Root all-features 图中出现。vendor 自带 `deny.toml` 不是本轮适用策略配置。
- **未判定项**：`LICENSE_FILE_UNRECOGNIZED` 未执行内容识别；所有包的实际许可证文本与声明是否一致、是否存在其它源代码义务、以及许可证兼容性/义务履行均仍为 `NOT VERIFIED`。
