# 竞品：Expo Exact

> 记录日期 2026-12-01。来源：<https://github.com/expo/exact> 的 README、`docs/testing.md`，以及仓库根目录结构。只写读到的内容，推断的地方标出来。

## 1. 它是什么

一套"同一份源码，每个平台都按自己的方式做到最好"的框架，和 Floom 的定位正面重叠：

| 平台 | 它怎么渲染 |
|---|---|
| Web | 真的 DOM（~20 KB 运行时，不带布局引擎） |
| iOS | UIKit 视图、原生控件、系统栏 |
| macOS | AppKit 视图与原生控件（不用 SwiftUI） |
| Android | 硬件加速 Canvas（`RenderNode`）+ Material 3 外观 + 原生 `EditText`、对话框、Compose 日期选择器 |
| Linux | 自己的 painter 画进 Wayland 窗口 / DRM-KMS / headless buffer |
| Windows | DirectX 11（`ink`）或 CPU painter，带原生文件对话框、IME、UI Automation |

和技术栈的关键差别：**UI 用 Contract 声明**（一个紧凑、强类型的声明式语言，CSS 风格布局），**逻辑用 TypeScript（Hermes）或 Rust**，或者干脆只声明一个 HTTP/GraphQL `source`，这样原生构建里根本不链接 JS 引擎。

它明确写着"Precedence is author → platform → default"：不给颜色、字号、控件外观，各平台就用自己真正的控件、栏、字体、手势、触觉、键盘行为和可访问性。判据是"懂这个平台的人会不会看出破绽"。

## 2. 它的三个立身之本

1. **Agent Native**：一套 10 个操作（`tree`、`screenshot`、`tap`、`type`、`state`、`layout`、`logs`、`clock`、`prefer`、`perf`）通过一个 `scripts/agent.mjs` 驱动 web / macOS / iOS 模拟器 / 真机 iPhone / Linux / Android / Windows。
2. **Speed is King**：冷启动 100 ms、改到呈现 100 ms、首帧前零 JS（常量在构建期烘进 plan，TypeScript 编译成 Hermes 字节码，首像素之后才加载），web 用 Playwright 的 headless shell 冷启 74 ms。
3. **No Compromises**：布局用 web 标准 CSS（以 Chrome 为参照校验），完整 SVG、Canvas 2D、弹簧物理、文字绕排、自定义字体、`wgpu` 着色器；60+ 一方包（相机、passkey、HealthKit…）；`hatch="name"` 拿到真实的 `UIView`/`NSDOM` 对象；原生模块用 Swift/Kotlin/Rust 写。

## 3. 它最值得抄的：驱动的词汇表

`docs/testing.md` 里有几条做法，直接对应 Floom 现在最痛的地方（本仓的账本是靠 `idb` / `adb` / `hdc uitest` / `osascript` 四套手写命令逐条证的，同一件事问法都不同）：

- **驱动力只有一套操作**，每个 host 自己把调用搬过边界，而不是各自发明。
- **时间可寻址**：driven 模式下时间只随驱动前进（`clock +60000`、`clock settle`、`clock until state <path> == <literal> within <ms>`），测试从不 `sleep` 等动画或网络。
- **一条命令验证**：`verify` 构建 + 跑作者写的测试 + 明暗两色 + 多屏宽 + 可访问性树 + 动态字号溢出 + 滚动手感，出一份结构化报告。
- **证据会过期**：`evidence.mjs` 记录每次 drive / test / verify 对应的是哪个 build，当前还是过期说得清楚（过期的说"哪个 host 变了"）；每条 run 留 build receipt。
- **不驱动过期的构建**：驱动拒绝构建早于源码的产物，并打印该跑的重建命令。
- **失败要归因**：`known.mjs` 把失败分成 known/new/unknown，异步通道先复现、再在真正的父提交上确认一次通过，才把失败指派给某个提交。
- **选择最小受影响套件**：`affected.mjs` 由源码/依赖/路径推出该跑哪些套件，`--audit` 用沙箱把未声明的读取全部变成不可读，来发现漏选的输入。
- **驱动也是给 agent 用的**：`testId` 是稳定句柄，开发构建把每个渲染节点映射回它声明的源码行，编译器一次最多报 20 条结构化诊断。

## 4. 该抄什么、不该抄什么（Floom 视角）

### 现在就抄（按性价比排序）

1. **一套驱动词汇表**（已开工）：`crates/app/floom-app/src/drive.rs` 定义 `tree` / `state` / `tap` / `type` / `key` / `settle`，每个操作合成真实 `PlatformEvent`，所以被驱动的 app 分不清是手指还是驱动。这是让账本可横向比较的前提。
2. **证据会过期**：账本每行写清对应的 build / run；构建标识可以先用 git 短哈希 + 产物 mtime，不必先做完整的 receipt 体系。
3. **`verify` 一条命令**：Floom 已有 `scripts/gate.sh` 和 `floom-snapshot`，缺的是"针对某个 app、某个 host"的验证入口（明暗、屏宽、a11y 树、动态字号）。
4. **`clock settle` 语义**：Floom 已经有 `needs_frame()`，`Driver::settle` 就是它的雏形；下一步是把"等一会儿"全部换成"等我触发的活干完"。
5. **失败归因**：本仓 CI 已经吃过大亏（一次 gate 只看 24 个包、CI lint 41 个包，差异掩盖了 17 个 crate 的告警）。known/new/unknown 的分法值得照搬成 CI 报告的一栏。

### 值得学思路、但先别做

- **开发构建的节点 → 源码行映射**：对 agent 改代码极有用，但要 `floom create` 的模板与 DSL 层面配合，成本高。
- **`hatch` 式逃逸口**：Floom 已有 `register_native_provider` 与 `NativeSurface`，但对"我要拿到那个真实 `UIView`"还缺一个官方出口。
- **按需产物**（GPU canvas、Markdown 编辑器单独发）：Floom 靠 feature/crate 已经部分做到，打包层面还没做。

### 不该抄

- **Contract DSL**：又造一门语言，和 Floom 现在"Rust 里写 UI"的路线冲突，收益是给 agent 省 token，代价是全仓重写。
- **Hermes/JS 逻辑层**：Floom 是 Rust 编译进宿主，首帧前没有运行时，这一点已经不比它差。
- **自研 CSS 引擎**（以 Chrome 为参照）：Floom 的布局模型是自己的，改成 web 标准是伤筋动骨的方向性选择，不在"尽快成熟"的范围里。

## 5. 差距清单（诚实版）

| 维度 | Exact | Floom |
|---|---|---|
| Agent 驱动 | 10 个操作全平台 + 可寻址时钟 + 截图/胶片 | 四套手工命令，无统一词汇（本文件所述 `drive.rs` 是第一步） |
| 证据新鲜度 | build receipt，过期会明说 | 账本靠人写日期，已出现过期引用（2026-11-29 修过一次）；2026-12-04 起 `verify-report.json` 带 host/commit/build_mtime/source_mtime，`fresh-build` 拒绝驱动的构建早于源码 |
| 一条命令验证 | `verify` / `verify ios` | `scripts/gate.sh` 只验框架，不验 app |
| 生态 | 60+ 一方包 | 插件体系起步（文件对话框、相机、webview…） |
| 原生控件 | 全平台 | iOS/macOS/Android/OpenHarmony 已有原生文本控件，Windows 尚未 |
| 包体 | 按需产物、~20 KB web 运行时 | 单体分发 |
