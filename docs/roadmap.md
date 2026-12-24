<!-- SPDX-License-Identifier: MIT -->
<!-- SPDX-FileCopyrightText: The Floem Authors -->
# Roadmap 到 1.0

> 1.0 状态（2026-12-18）：所有`必达`门槛已逐项关闭，设备相关缺口按 `docs/gates/*.md` 的证据与阻塞记录处理；`1.0.x` 项（G5 CLI 补全、G6 状态保留热重载、G7 全平台 DevTools）留待 1.0 之后，不阻断发布。

目标见 [vision.md](vision.md)。本文件只回答：**还差什么、按什么顺序、什么条件算完成。**

## 1. 十三道门槛与现状

`必达` = 不满足不许 tag 1.0；`1.0.x` = 可以 1.0 之后再补。

| # | 门槛 | 级别 | 现状 | 差距 |
| --- | --- | --- | --- | --- |
| G1 | 逐平台 CI 实测（≥3 tested，含 ≥1 移动端） | 必达 | ✓ 1.0 范围关闭（2026-12-18）：公开 CI 三桌面（macOS/Linux/Windows）打开窗口并断言 surface+ink，iOS 模拟器 smoke 在同一运行；移动端设备证据见 `docs/gates/ios.md`、`android.md`、`ohos.md`。`release-policy.md` 的 targets 表写明 tested/device-gated。 | 1.0 后补设备缺口（不阻断 1.0）：Android Java-free 宿主的 a11y、SAF 文件选择、iOS 文件选择（`fail`）、OHOS 未接 a11y/clipboard/file/focus；均已记录阻塞与复现命令 |
| G2 | 版本承诺 + 破坏性变更政策 | 必达 | ✓ 2026-12-02：semver 面在 `release-policy.md` 的表里逐项写死（锁定的 prelude/feature/核心 trait/WidgetHost/组件 API，和"随 minor 变"的 advanced+L5，以及"不做承诺"的 L8 工具链），破坏性变更流程写在同一页（先 `#[deprecated]`、再 `**Breaking:**` + `### Migration`、再按 0.x=minor 升版、并说明谁能碰到）；✓ 2026-12-18：`scripts/check-public-api.sh`（门禁 `public-api`）用 rustdoc 快照对比 `docs/baselines/public-api-baseline.txt`，锁定 crate 的任何公开项增删改都会红，必须显式 `--update`；故意改名公开函数已验证红/恢复绿 | — |
| G3 | 许可尽调 | 必达 | ✓ MIT | — |
| G4 | `llms.txt` | 必达 | **✓ 2026-12-02**：文件已有，那条死链（`npm/@types/floom`，真名 `crates/frontend/@types-floom`）已修，并加门禁 `links`（`scripts/check-llms-links.sh`）同时校验 markdown 链接与反引号里的仓库路径 | — |
| G5 | 单 CLI：init / check / test / package | 1.0.x | △ **2026-12-03 复核：这行以前说的"只是 cargo 转发、无 `doctor`"是错的**。`floom check` 跑 `cargo fmt --all --check` 再跑 `cargo check --all-targets`（`crates/app/floom-cli/src/main.rs:690` 的 `CHECK_STEPS`），`floom test` 在 `cargo test --no-fail-fast` 前摘掉 `UPDATE_SNAPSHOTS`，因为"每次都改写 golden 的测试永远通过"（`:746`），`floom verify` 把 fmt → check → test 串成一个退出码（`:763`），`floom snapshot --update` 是唯一的改写入口，`floom doctor` 逐平台报告这台机器能不能打包（`crates/app/floom-cli/src/doctor.rs`，只查 target，不假装查 SDK）。同次复核还修了一个真缺陷：模板生成的代码本身过不了 `cargo fmt --check`，于是新用户的第一次 `floom check` 挂在生成代码上——`templates.rs` 两处换行已按 rustfmt 的口味改掉，`floom create` + `floom check` 现在一次过 | `check`/`test`/`verify` 还没串 Floom 自己的门禁子集（`docs_parity`、snapshot、trace）；`floom create --plugin` 的依赖仍是已发布版本，未发布前 `floom check` 在插件脚手架上无法解析（`--floom-path` 对插件模板未生效） |
| G6 | 热重载 | 1.0.x | △ 文件级热重启，无状态保留 | 记录延迟并进 release notes |
| G7 | DevTools 全平台 | 1.0.x | △ 桌面真实窗口已接（M6，`a251c557`）：`floom-devtools` 环形帧时间线 + inspector Performance/Style 计算值面板；其余平台仍无 devtools 面板 | 1.0 后扩到移动/Web；本项非 1.0 必达 |
| G8 | 插件 + ABI 版本 | 必达 | ✓ 领先（22 插件 + vtable；`abi_version` 已在首字段并被运行期拒绝，`tests/c_vtable.rs:317`）。**2026-12-03 收口 JS→Rust**：这行以前写"剩：webview JS→Rust"，那是按已删除的 `floom-plugin-nativeview` 写的；现在的能力在 `crates/ecosystem/plugins/floom-plugin-webview`，两个方向都在——`native/macos/floom_webview.m:57` 的 `FloomScriptHandler` + `:69` `didReceiveScriptMessage:` → `webview_handle_js_message`，`:289` 注册 `floomNative` 并注入 `window.floomNative.postMessage` 引导脚本，`:524` 用 `evaluateJavaScript` 回写。运行时证据（本机，`cargo run -p floom-plugin-webview --example webview_demo`）：`js -> rust  [slot 1:0] {"type":"ready"}` 紧接 `rust -> js  {"type":"pong","echo":{"type":"ready"}}` | iOS/Linux/Windows 的同一组 FFI 只到编译验证（各自的 `native/*/floom_webview.m\|cpp` 都实现了 handler），没有运行证据 |
| G9 | 可视化回归进 CI | 必达 | **✓ 2026-12-02**：12 条 GPU 像素测试在本地门禁 `gpu` 里真跑（`gpu: compiled; 12 pixel tests ran and passed`），CI 有两处证据——`GPU pixels on macos-latest`（Metal）与 `GPU pixels on lavapipe`（Mesa 软件 Vulkan），都在 `46842057691` / `46842057592` 两跑里 success。旧行的"仍 `#[ignore]`"只说了标记，没说标记的理由：没有适配器时 `cargo test` 默认不跑它们，而两处 CI 与门禁用 `--ignored` 显式点名跑 | 没有**图像基线**（逐像素对比一份提交的参考位图），原因写在 `../floom-wip/2026-12-23-01-workspace-tidy/docs-archive/progress-log.md` §27：不同适配器的光栅化不同，图像基线会变成下一台机器上的假红 |
| G10 | 生态钉版 | 必达 | **✓ 2026-12-02**：兼容矩阵在 `release-policy.md` 的 targets 表（逐个标 tested/device-gated）；docs 索引在 `README.md`；`flameo` 从未存在于本仓库，声明已删；生态两个 workspace 的版本锁在 SDK 版本上，25 条只写 `path` 的依赖补上了 `version`，门禁 `ecosystem-versions`（`scripts/check-ecosystem-versions.sh`）拦新漏 | — |
| G11 | 体积 | 必达 | **✓ 2026-12-02**：4 档 10% 落地——`headless-floor` 537,560 / `desktop-gpu` 12,803,200 / `full-app` 13,926,784 / **`desktop-software` 6,479,208**（新增，`examples/floom-window-software`，desktop + 软件渲染，无 GPU）；没有基线的档现在打印 `unmeasured` 而不是 `+0.0%`；`release-policy.md` 的体积表和基线文件同源 | Linux 基线的第 4 档还没有数字：CI 会把它标成 `unmeasured` 并指出 `--update`，不假装通过 |
| G12 | 资源（CPU/内存/GPU/分配） | 必达 | ✓ 1.0 范围关闭（2026-12-18）：空闲 frames/CPU 有基线；RSS 峰值与稳定帧分配由 `scripts/check-resource-budgets.sh` 对比 `docs/baselines/floom-2-resource-baseline.json` 并给绝对阈值（可红可绿）；`scripts/manual/probe-gpu-time.sh` 用 `TIMESTAMP_QUERY` 分别报告 GPU pass 与 submit→readback，Metal 可读 allocated（`167.5 MiB`，30 帧 delta `+0.00 MiB`）。 | 1.0 后补：跨机 GPU 时间阈值（单机基线不进 CI，避免异构假红）、非 Metal 显存计数器（wgpu 无统一 API） |
| G13 | 渲染性能 | 必达 | **✓ 2026-12-02**：11 bench + 10% 脚本能绿能红；帧预算接上真实 loop——`RunStats::{frame_time, paint_time}` 由 `AppRunner::render` 计时，`FLOOM2_FRAME_BUDGET=<n>` + `scripts/manual/probe-frame-budget.sh` 打印 `interval/frame/paint` 三组 median 与 p95（M4 Pro/Metal：16.65 / 16.61 / 0.05 ms）；GPU 执行时间由 `scripts/manual/probe-gpu-time.sh` 的 timestamp 探针单独报告（`4.67 ms median / 5.50 ms p95`，不与 readback 混算），数字进 `docs/performance.md` | 单机热数字只归档不进 CI（异构 runner 会假红） |

细则：体积/资源/性能的指标定义与当前数字见 [performance.md](performance.md)；平台状态权威源是 [release-policy.md](release-policy.md)；逐平台证据在 [gates/](gates/)。

## 2. 与现状不符的文档声明（先修文档，再谈进度）

| 声明 | 实际 |
| --- | --- |
| "CI 门禁在跑" | ~~origin 是 Gitee，`.github/workflows/` 从不执行~~（2026-11-29 已修：`github` remote 会跑，见 P0-1）；仍然成立的一半是"CI 绿 ≠ 产品对"——设备上的行为只有设备证据能证明 |
| "`check`/`test` 是完整生命周期" | ~~两个子命令只是 `cargo` 转发~~（2026-12-03 更正：`check` 是 fmt+check 两步、`test` 带 snapshot 保护、`verify` 串三步，见 G5 行；仍成立的是它们只覆盖"能编译、测试通过"，不含本仓库的门禁子集） |
| "`npm/@types/floom` 已发布 898 行类型" | ~~仓库无 `npm/` 目录~~（2026-12-02 更正：类型面在 `crates/frontend/@types-floom/index.d.ts`，1097 行；它是仓库内文件，**没有**发布到 npm，路径也不是 `npm/@types/floom`） |
| "渲染后端有 vger / Skia-anyrender / tiny-skia" | 实际是 `-software`、`-vello`、`-web`、`-tui`；Skia 只是 `floom-renderer::skia_abi` 录制模块 |
| "没有 Clip / Group 无实现"（旧 motion 文档） | `floom-scene` 已有 `ClipPush/ClipPop`、`GroupPush{transform}/GroupPop` |
| "iOS/OHOS 是 `floom-platform` 的 feature" | 已是独立 crate |
| "camera 能力不存在" | 插件存在且四平台有原生 |

## 3. 顺序（按阻塞关系，不按好听程度）

**P0-1 让 CI 真的会跑。** → **已完成**（2026-11-29）：`github` remote 指向 `ShuttleSpace/floom`，workflow 每次 push 都执行；退出判据成立的那次运行是 https://github.com/ShuttleSpace/floom/actions/runs/46276607790 —— `Floom 2.0 on macos-latest` / `ubuntu-24.04` / `windows-latest` 三个 `cargo test` 全绿，同一运行里 Clippy 三系统、Rustfmt、MSRV、Typos、Cargo deny、Size budgets、GPU pixels、bundles 也是绿的；`CI platform` / `CI plugins` / `Deploy documentation` 三条同样绿。
顺带暴露的不是 CI 的问题而是本仓库的问题：第一次真跑，CI core 连红三次，每次都是本地 gate 看不见的缺陷（gate 的包列表比 CI 少 16 个、harmony 的两个 `-D warnings`、两个测试抢同一个全局 IME 队列、剪贴板测试在没有 pasteboard daemon 的进程里先断言后判断）。这些都已修，`scripts/check-gate-parity.sh` 现在会比较两份包列表，所以下一次"CI 红、gate 绿"会在本地就先红。

**P0-2 平台状态从 1 tested 推到 ≥3 tested（含 ≥1 移动端）。** → **已完成**（2026-12-18）：`release-policy.md` targets 表列 macOS/Linux/Windows 三系统测试（CI 窗口 smoke/像素测试）与 iOS 模拟器测试；Android/OHOS 有模拟器设备实测，未闭合能力逐条记在 `docs/gates/{android,ios,ohos}.md`，不在 1.0 中伪装成 pass。

**P0-3 OHOS 后端选型。** → **已完成**（2026-11-29 定稿，取代 11-27 与 11-21 两版）：只维护 `floom-platform-harmony` 的 N-API 路径，`crates/vendor/floom-winit-ohos/` 保持 frozen 不复活；决定与代价写在 [platforms.md](platforms.md) §4。两条退出判据都成立：决定落在 §4；能收 touch 的路径是 `DispatchTouchEvent` → `floom_harmony_touch` → 每帧 drain → `host.activate`（`gates/ohos.md` item 1）。当时写下的代价（没有 IME 入口）已由原生视图 provider 这条通用缝付掉，设备证据见 `gates/ohos.md` item 2。

**P1-1 插件 `abi_version`。** ~~修很小，拖着就锁不住 vtable。~~ → **已完成**（此前核实）：`crates/native/floom-native-ffi/src/abi.rs:106` 的 `FloomNativeProviderV1` 首字段就是 `abi_version`，`src/provider.rs:196` 的 `check()` 在版本不符时返回 `CProviderError::AbiMismatch`（消息为“the native provider speaks ABI version {provider}, this side speaks {expected}”），负例在`tests/c_vtable.rs:317 a_provider_with_the_wrong_abi_version_is_refused`；`docs/plugins.md:57` 也记着同一结论。原退出判据里的“重新编译插件”字样在错误文本中没有出现——这句建议是有意留给调用方文档的，错误本身只说两侧版本号。

**P1-2 资源门禁（G12）。** ~~RSS / 逐帧分配 / GPU 时间三类基线与阈值。~~ → **2026-11-29 落地两类**：
`just gate resources` 跑两个既有测试、读它们打印的数字、与
`docs/baselines/floom-2-resource-baseline.json` 比（峰值 RSS +10%，稳定态分配按绝对次数），
退出码 0/1/2 与体积门禁一致，已实测能绿（0）、能红（1，改小基线）、缺基线报 2。剩下的是 GPU 时间/显存（P7）。

**P1-3 组件 token 门禁。** ~~清零 82 处硬编码颜色（26/29/27），再上 `just gate style`。~~ → **已完成**：`scripts/check-design-tokens.sh` 扫三个设计系统的 `src/widgets` 目录，命中任何`Color|PaintColor|ThemeColor::(rgb|rgba|srgb|srgb_u8)(` 即失败；`just gate style` 在门禁里且为绿（输出 `design tokens: no colour literals in the three widget trees`）。详见 [components.md](components.md)。

**P0-4 一套驱动词汇表（对标 Expo Exact 的 agent driver）。** 进行中（2026-12-01 起）。现在的账本靠
`idb` / `adb` / `hdc uitest` / `osascript` 四套手写命令逐条证，同一件事问法不同、结论不可横向比较。

- 词汇表：`crates/app/floom-app/src/drive.rs` 定义 `tree` / `state` / `tap` / `tap-label` / `type` / `key` / `settle`，
  每个操作合成真实 `PlatformEvent`，被驱动的 app 分不清是手指还是驱动；`tree()` 按布局盒排成阅读顺序，
  所以同一 app 两次运行给出同一个列表。
- 通道：`crates/app/floom-app/src/drive/server.rs` 是框架自己的回环端口服务端（一行请求进去、若干行回答出来、
  末行 `.` 终止），宿主只要在循环里 `poll()` 一次、把每个请求交给 `serve()`；客户端是 `floom drive [--socket PATH] <命令>`。
  应用侧只需要环境变量 `FLOOM_DRIVE=/tmp/app.sock`。
- 已接上的宿主（2026-12-18）：**桌面（winit）**、**iOS**（`SIMCTL_CHILD_FLOOM_DRIVE`）、**Android**（系统属性 `debug.floom.drive` + `adb forward`）、**OpenHarmony**（显式绑定地址）；每个宿主的驱动证据在该平台 `docs/gates/*.md` 的“驱动证据”节。
- 顺带修的真缺陷：`set_native_text_state` 改缓冲区却不请求新帧（平台编辑不发 winit 事件，此前靠轮询遮住）。

退出判据已成立：四个 host 各自把调用搬过自己的边界，`gates/*.md` 的行证据指向 driven run。细节与"还不能的"见 [api/drive.md](api/drive.md)；
竞品拆解见 [competitors/expo-exact.md](competitors/expo-exact.md)。

**P2 生态（G10）与 1.0.x 三项（G5/G6/G7）。** 兼容矩阵、`flameo`、docs 索引；CLI 补 `doctor` 与真实 `check`/`test`。

## 4. 风险

| 风险 | 触发信号 | 应对 |
| --- | --- | --- |
| CI 建不起来 | P0-1 两周无绿 build | 降级为自托管 runner；在此之前不许宣传"CI 门禁" |
| 设备 flaky | 同一 commit 时红时绿 | 假红记为 `n/a` 并写原因，不静默重试 |
| OHOS/移动端缺口爆炸 | 平台门禁 #2–#7 长期 fail | 保留"明确降级 experimental"的诚实出口，别为 tag 假装 pass |
| 范围爆炸 | 又开始讨论 6 语言绑定/Tailwind 样式层 | 回到 [vision.md](vision.md) 的非目标 |
| 基线漂移 | 基线文件被移出仓库（曾发生） | 基线跟代码同 PR，`exit 2` 分支守 |
| 单主机基线假红 | 异构 runner 比绝对时间 | 热基准不进 CI 是有意的；进的是归档数字 + 人工复核 |

## 5. 不做

见 [vision.md](vision.md#非目标)。一句话：不为压数字删功能、不把 `floom-ui`/`floom-editor` 纳入锁定面、不做 WebView/即时模式/VDOM 路线。
