<!-- SPDX-License-Identifier: MIT -->
<!-- SPDX-FileCopyrightText: The Floom Authors -->

# Floom

[English](README.md) | **简体中文**

一个原生 Rust UI 库，具备细粒度响应式与出色的开发体验。

[![CI core](https://github.com/ShuttleSpace/floom/actions/workflows/ci-core.yml/badge.svg)](https://github.com/ShuttleSpace/floom/actions/workflows/ci-core.yml)
[![MSRV 1.91](https://img.shields.io/badge/MSRV-1.91-orange.svg)](Cargo.toml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Floom 用保留式 widget 树构建原生桌面、移动端与嵌入式界面。你在 Rust 中描述一次树结构并保持其存活，状态变化时通过 host 更新它。渲染使用基于 wgpu 的 [vello](https://github.com/linebender/vello)，同时提供 CPU 光栅化、终端字符网格与 canvas 后端，用于没有可用 GPU 或窗口的场景。

Floom 延续自 [Floem](https://github.com/lapce/floem) 项目，感谢 Floem 的作者与贡献者。

_项目仍在成熟中（当前 0.2.0）。在迈向 v1 的过程中，我们会不定期引入破坏性变更并补齐缺失功能。_

> **命名与发布说明。** crates.io 上名为 `floom` 的包属于无关项目。本库 1.0 的发行包名为 **`flooming`**，Rust 导入 crate 名保持 `floom`（`use floom::prelude::*`）。目前尚未在 crates.io 发布——在发布切换完成前，请通过本仓库（path 或 git）依赖。详情：[docs/release-policy.md](docs/release-policy.md#naming--decided-for-10-2026-12-18)。

## 特性

- **原生渲染，多种后端。** [vello](https://github.com/linebender/vello) on wgpu（Metal / Vulkan / GL / WebGPU）是 GPU 路径。CPU 光栅化器（`floom-renderer-software`）覆盖没有可用 GPU 的机器，字符网格后端（`tui`）运行在终端中，`<canvas>` blit 覆盖 Web 目标。没有浏览器运行时，也没有 Skia submit 路径——Skia 只是一个命令记录器，用来统计真实 submit 路径会兑现的内容。各后端覆盖情况见：[docs/renderer-backend-support.md](docs/renderer-backend-support.md)。
- **跨平台。** macOS、Linux 与 Windows 在 CI 中打开真实窗口；iOS 模拟器在 CI 中完成构建、安装与启动；Android 与 OpenHarmony 经过模拟器测试。Web 与嵌入式为 target-gated。各目标当前状态（包含哪些属于 device-gated）见：[docs/platforms.md](docs/platforms.md) 与 [docs/gates/](docs/gates/)。
- **保留式 widget 树。** `build` 只运行一次。widget 保持挂载，你通过 host 修改或重新挂载它们，因此视图函数不会在每次状态变化时重跑。
- **细粒度响应式。** `floom::reactive` 接口（基于 `floom-signal`）提供信号与作用域；`SyncBaseSignal` 可跨越挂载 widget 工厂所需的 `Send + Sync` 构建边界。灵感来自 [leptos_reactive](https://crates.io/crates/leptos_reactive)。
- **Flexbox 与 Grid 布局。** [Taffy](https://crates.io/crates/taffy) 通过 `LayoutStyle` 为每个节点提供 flexbox、grid 与 block 布局。
- **可定制 widget。** 内置 widget 覆盖基础组件、控件、表单、文本输入、表面、浮层、焦点、画布、滚动、列表、网格与导航。数据类 widget（图表、数据网格、树、媒体）放在隔壁的 `floom-widgets-data` 中，另有 [virtual list](crates/widgets/floom-virtual/src/lib.rs) 用于长列表。
- **样式、主题与设计系统。** 布局与绘制样式来自类型化样式值；设计 token、全局主题以及 Material、Cupertino、Fluent 套件位于 `floom-ui` 项目（见 [生态](#生态)）。
- **过渡与动画。** 支持属性补间、关键帧轨道、重复模式、缓动曲线与阻尼弹簧——可从样式与动效 API（`floom::animation`）使用。Presence 过渡覆盖子树的出现与消失。
- **开发者工具。** `floom` CLI 覆盖项目生命周期；类 Chrome 的 Inspector（树、拾取器、逐帧预算、样式、语义）在接入的 App 中按 F12 打开；独立的浏览器 DevTools 会话通过 loopback 发布实时树。`floom run --watch` 在源码变化时重新构建并重启。
- **无障碍与原生文本输入。** OS 无障碍桥接与原生文本输入 provider 在桌面与移动端目标暴露 Floom 控件与输入框，并跟随各平台的 IME 与文本编辑会话。各能力当前状态记录在 [docs/gates/](docs/gates/)。
- **Agent 工具。** 运行中的 App 可通过进程内或 loopback 传输暴露 agent 协议（树、语义、点击、输入、截图、性能），[`floom-mcp`](crates/app/floom-mcp/README.md) 将其适配为 Model Context Protocol。`floom skill` 打印内置的 agent 指南。

## 快速开始

### 使用 CLI 脚手架

从本仓库检出到运行窗口的最短路径：

```sh
# 1. 安装 CLI（一次）
cargo install --path crates/app/floom-cli

# 2. 创建 App 并运行
floom create myapp --platforms macos --floom-path "$PWD/crates/app/floom"
cd myapp
cargo run
```

`--platforms` 接受 `macos,linux,windows,android,ios,ohos,web,tui` 的逗号分隔子集；省略时会为所有平台生成宿主文件。`--floom-path` 让生成的 `Cargo.toml` 指向本仓库（目前没有 crates.io 发布）。改用 `--style tsx` 会生成单文件 `app.tsx` 项目，由 `floom run app.tsx` 编译并启动。

### 添加到已有 crate

```toml
# Cargo.toml
[dependencies]
floom = { path = "path/to/floom/crates/app/floom", features = ["desktop", "renderer-gpu"] }
```

```rust
use std::sync::atomic::{AtomicI32, Ordering};

use floom::prelude::*;

static COUNT: AtomicI32 = AtomicI32::new(0);
static SHOWN: AtomicI32 = AtomicI32::new(0);

fn main() {
    floom::run("Counter", Size::new(360.0, 240.0), |host| {
        let root = Stack::new(Axis::Vertical)
            .gap(8.0)
            .child(Child::new(ChildKey::index(0), LayoutRequest::new(), || {
                Box::new(Text::new("Count: 0"))
            }))
            .child(Child::new(ChildKey::index(1), LayoutRequest::new(), || {
                Box::new(Button::new("Increment").on_click(|| {
                    COUNT.fetch_add(1, Ordering::Relaxed);
                }))
            }));
        host.mount_root(LayoutStyle::default(), root);

        // `on_click` 处理器是 `'static`，无法捕获 host，所以标签在下一帧读取计数器。
        host.on_frame(|host| {
            let count = COUNT.load(Ordering::Relaxed);
            if SHOWN.load(Ordering::Relaxed) == count {
                return;
            }
            if let Some(node) = host.node_at(1)
                && let Some(text) = host.widget_mut::<Text>(node)
            {
                text.set_content(format!("Count: {count}"));
                SHOWN.store(count, Ordering::Relaxed);
            }
        });
        host.frame();
    })
    .expect("open a window");
}
```

`cargo run` 会打开窗口。这段代码背后有三点：

- **默认 feature 为空。** 不启用任何 feature 时，`floom` 不编译任何后端。`desktop` 添加 winit 窗口/输入后端，`renderer-gpu` 添加 vello + wgpu。在没有可用 GPU 的机器上，改为只启用 `desktop` 与 `renderer-software`（不要启用 `renderer-gpu`）——`floom::run` 会打开同样的窗口，由 CPU 光栅化器绘制。
- **构建闭包只运行一次。** 树是保留式的；处理器修改状态，`host.on_frame` 通过 `host.widget_mut::<T>(node)` 对账 widget。
- **`host.frame()` 绘制第一帧。** 之后由平台事件循环驱动帧。

首个 crates.io 发布上线后，依赖行变为 `floom-gui = { version = "0.2", features = ["desktop", "renderer-gpu"] }`，导入名仍为 `floom`。

### Cargo features

| feature | 增加内容 |
| --- | --- |
| `desktop` | winit 窗口 / 输入后端（macOS、Linux、Windows） |
| `mobile` | Android 后端 |
| `ios`、`harmony`、`harmony-winit` | iOS 与 OpenHarmony 后端 |
| `web` | wasm canvas 后端 |
| `tui` | 终端字符网格后端 |
| `embedded` | 面向开发板的 framebuffer + 软件后端 |
| `renderer-gpu` | 基于 wgpu 的 vello 渲染器 |
| `renderer-software` | CPU 光栅化器 |
| `devtools` | inspector、独立 DevTools、热重载支持 |
| `full` | 其余开发期工具 crate（`floom-accuracy`、`floom-snapshot`、`floom-testkit`、`floom-ui-events-winit`） |

`default = []`。为目标选择后端组合与一个渲染器即可；未启用 feature 的可选 crate 不会被链接。

## CLI

`floom` 是项目级入口（从本仓库执行 `cargo install --path crates/app/floom-cli`）：

| 命令 | 作用 |
| --- | --- |
| `floom create <name>` / `floom init <name>` | 创建 App 脚手架（`--template app|plugin`、`--style rust|tsx`、`--platforms`、`--floom-path`）；`init` 写入当前目录 |
| `floom run <app.tsx>` | 编译 TSX App 并启动；`--watch` 在变更时重新构建并重启，`--features` 选择后端，`--release` / `--no-run` 按名生效 |
| `floom check <dir>` | 对指定目录的项目做类型检查（默认当前目录） |
| `floom test <dir>` | 运行项目测试，产物导出到 `target/floom-artifacts/<name>/` |
| `floom verify <dir>` | 一条命令完成格式检查、类型检查与测试；`--host <host>` 还会启动 App 并驱动一次真实交互 |
| `floom snapshot <dir>` | 运行快照测试；`--update` 重写 golden |
| `floom package <dir>` | 构建 release 二进制，或用 `--platform android|ios|ohos|web|windows|linux|macos` 构建指定目标产物 |
| `floom devtools [--at HOST:PORT] [--open]` | 连接运行中的独立 DevTools 会话（以 `FLOOM_DEVTOOLS=1` 启动 App 可发布会话） |
| `floom doctor <dir>` | 报告本机能构建哪些平台、缺少哪些目标 |
| `floom skill` / `floom errors` | 打印内置 agent 指南 / CLI 错误参考 |

## 示例

```sh
cargo run -p floom-showcase              # 应用：覆盖整套技术栈的七个路由
cargo run -p floom-showcase -- --headless
cargo run -p floom-window --features real          # winit + vello GPU 窗口
cargo run -p floom-window-software                 # winit + 软件渲染器
cargo run -p floom-native-plugin                   # 原生 provider 插件，headless
```

`floom-showcase` 挂载了全部 Tier-0 widget（`/components`）、信号（`/signals`）、移植的设计系统套件（`/kits`）、完整的 Material/Cupertino/Fluent 画廊（`/gallery`）、编辑器（`/editor`）与 devtools 页面（`/devtools`）。在其窗口中按 F12，或用 `FLOOM_DEVTOOLS=1` 启动以发布独立 DevTools 会话。

其余示例是平台与设备门槛（`floom-android`、`floom-ios`、`floom-ohos`、`floom-macos`、`floom-probe`、`floom-plugin-demo`）。各自需要的命令见 [examples/README.md](examples/README.md) 与 [docs/examples.md](docs/examples.md)。

## 平台支持

| 目标 | 后端 | 状态 |
| --- | --- | --- |
| macOS（`aarch64-apple-darwin`） | winit + vello Metal | CI 实测（真实窗口、像素测试） |
| Linux（`x86_64-unknown-linux-gnu`） | winit X11 + 软件渲染器 | CI 在 Xvfb 下实测；GPU 像素测试使用 lavapipe |
| Windows（`x86_64-pc-windows-msvc`） | winit Win32 + 软件渲染器 | CI 实测（真实窗口） |
| iOS 模拟器（`aarch64-apple-ios-sim`） | UIKit 宿主 + 软件渲染器 | CI 实测；真机需要签名身份 |
| Android（`aarch64-linux-android`） | Android 后端 | 模拟器测试，device-gated |
| OpenHarmony | N-API 宿主 + 软件渲染器 | 模拟器测试，CI 交叉构建 |
| Web（`wasm32-unknown-unknown`） | canvas + Web 后端 | target-gated |
| 嵌入式 / 裸机 | framebuffer + 软件渲染器 | target-gated |

各目标的权威依据见 [docs/release-policy.md](docs/release-policy.md)；各能力的证据见 [docs/gates/](docs/gates/)。headless 核心（不启用后端 feature）不依赖 OS，因此工作区测试套件无需显示器即可运行。

### 各平台能力与不足

`✓` 已实测，`~` 部分完成 / 已接但未在设备上读回，`—` 缺失，`n/a` 不适用，`gated` target-gated。

| 能力 | macOS | Linux | Windows | iOS | Android | OpenHarmony | Web / TUI |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 上屏 / 渲染 | ✓ vello Metal | ✓ 软件渲染（CI；GPU 窗口内未验） | ✓ 软件渲染（CI；GPU 窗口内未验） | ✓ 模拟器 | ✓ Vulkan 模拟器 | ✓ 软件 blit 模拟器 | gated |
| 指针 / 触摸 | ✓ | ✓ | ✓ | ✓ 模拟器 | ✓ 模拟器 | ✓ 模拟器 | gated |
| 键盘 / 焦点环 | ✓ 含 Tab/Shift+Tab | ~ 仅 headless 派发 | ~ 仅 headless 派发 | ✓ 硬件键 | ✓ 模拟器 | ~ 触摸 + 返回键；缺焦点环 | gated |
| IME / 原生文本输入 | ✓ 拼音 + CJK | ~ X11 组合桥未完成 | ~ Win32 组合桥未完成 | ~ 拉丁/CJK 粘贴；软键盘组合未验 | ✓ 软键盘 + CJK | ✓ 原生 ArkUI 输入框，范围编辑 | ~ Web DOM 覆盖层 / TUI n/a |
| 剪贴板 | ✓ NSPasteboard | ~ 依赖外部工具，桥未完成 | ~ 桥未完成 | ✓ 模拟器 | ✓ 模拟器 | — | — |
| 无障碍 | ✓ AX 树 + AXPress | — 无 AT-SPI 桥 | ~ UIA 适配器已挂，未读屏验证 | ~ frame/label 已验；VoiceOver 按下未验 | ✓ TalkBack 模拟器 | — | — |
| 文件选择（插件） | ✓ 在 App 内验证 | ~ 插件臂存在，未驱动 | ~ 插件臂存在，未驱动 | — 不支持（插件拒绝） | ~ SAF 代码完整，缺结果回传 | — | — |
| 安全区 insets | n/a | n/a | n/a | ✓ 模拟器 | ✓ 模拟器 | — | n/a |

已知缺口（按各平台门禁账本的描述）：

- **macOS**：Intel 目标未测；其余各项 [docs/gates/macos.md](docs/gates/macos.md) 全部通过。
- **Linux**：AT-SPI 无障碍、X11 IME 组合、焦点桥与文件选择插件臂均未验证；CI 窗口用软件渲染器（runner 无 GPU 适配器）。
- **Windows**：UIA 适配器已挂但没有 Narrator/UIA 客户端读回；IME/焦点桥与文件选择插件臂未验证；CI 窗口用软件渲染器。
- **iOS**：文件选择为 `fail`（无实现，file-dialog 插件在 iOS 拒绝）；IME 组合与读屏按下文本框未经机器验证；真机需要签名身份。
- **Android**：文件选择需要 `FloomNativeActivity` 子类承接 SAF 结果；`AccessibilityNodeInfo.isFocused` 未映射；设备证据只在模拟器。
- **OpenHarmony**：无障碍、剪贴板、文件选择、安全区与焦点环尚未实现；`floom-winit-ohos` 路径已冻结且不参与构建。
- **Web / TUI / embedded**：target-gated；Web 是 canvas blit + DOM 文本覆盖层，TUI 是字符网格，嵌入式是 framebuffer + 软件渲染器。

## 插件

每个插件对应一个能力，位于 `crates/ecosystem/plugins/`，不在根 workspace 内、默认不链入 SDK。插件通过带版本的 C vtable（`FloomNativeProviderV1`，`ABI_VERSION = 1`）声明能力：Rust 侧按平台分派，原生侧按 `native/<platform>/`、Android gradle 与 `index.d.ts` 组织。某平台没有实现时必须返回“不支持 + 原因”，不允许静默 no-op。目前还没有插件市场/索引；下表就是索引。

`✓` 有原生实现，`·` 仅 Rust 或降级实现，`—` 该平台无产物。括号内为 Rust `src/*.rs` 文件数。

| 插件 | 能力 | Rust | Android | iOS | OHOS | Linux | Win / mac |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [camera](crates/ecosystem/plugins/floom-plugin-camera) | 原生相机视图 | 11 | ✓ | ✓ | ✓ | ✓ | ✓ |
| [webview](crates/ecosystem/plugins/floom-plugin-webview) | 原生 WebView + JS ↔ Rust 消息 | 9 | ✓ | ✓ | — | ✓ | ✓ |
| [secure-storage](crates/ecosystem/plugins/floom-plugin-secure-storage) | 加密 secrets 存储 | 8 | ✓ | · | — | · | · |
| [battery](crates/ecosystem/plugins/floom-plugin-battery) | 电池状态 | 7 | ✓ | · | — | · | · |
| [open-url](crates/ecosystem/plugins/floom-plugin-open-url) | 用 OS 处理器打开 URL | 7 | · | · | — | · | · |
| [tray](crates/ecosystem/plugins/floom-plugin-tray) | 托盘图标 + 菜单 | 6 | — | · | ·（占位） | ✓ | ✓ |
| [wakelock](crates/ecosystem/plugins/floom-plugin-wakelock) | 保持亮屏 | 6 | ✓ | · | — | · | · |
| [connectivity](crates/ecosystem/plugins/floom-plugin-connectivity) | 网络连接状态 | 5 | ✓ | · | — | · | · |
| [device-info](crates/ecosystem/plugins/floom-plugin-device-info) | 设备标识 / 环境信息 | 5 | ✓ | · | — | · | · |
| [local-auth](crates/ecosystem/plugins/floom-plugin-local-auth) | 生物识别 / 设备所有者认证 | 5 | ✓ | · | — | · | · |
| [location](crates/ecosystem/plugins/floom-plugin-location) | 设备定位 | 5 | ✓ | · | — | · | · |
| [paths](crates/ecosystem/plugins/floom-plugin-paths) | 可写 App 目录 | 5 | · | · | — | · | · |
| [prefs](crates/ecosystem/plugins/floom-plugin-prefs) | OS 键值偏好存储 | 5 | ✓ | · | — | · | · |
| [share](crates/ecosystem/plugins/floom-plugin-share) | 系统分享面板 | 5 | ✓ | · | — | · | · |
| [file-dialog](crates/ecosystem/plugins/floom-plugin-file-dialog) | 打开 / 保存 / 选目录 | 4 | — | · | — | ✓（zenity → kdialog） | ✓（NSOpenPanel / IFileDialog） |
| [notifications](crates/ecosystem/plugins/floom-plugin-notifications) | 通知授权 | 4 | ✓ | · | — | · | · |
| [package-info](crates/ecosystem/plugins/floom-plugin-package-info) | 运行中 App 的身份信息 | 4 | · | · | — | · | · |
| [sensors](crates/ecosystem/plugins/floom-plugin-sensors) | 运动 / 环境传感器 | 4 | ✓ | · | — | · | · |
| [vibration](crates/ecosystem/plugins/floom-plugin-vibration) | 触觉 / 振动 | 4 | ✓ | · | — | · | · |
| [background-work](crates/ecosystem/plugins/floom-plugin-background-work) | 定时唤醒 App | 2 | ✓ | · | — | · | · |
| [network-info](crates/ecosystem/plugins/floom-plugin-network-info) | Wi-Fi 名称 / 本机地址 | 3 | ✓ | · | — | · | · |
| [mdns](crates/ecosystem/plugins/floom-plugin-mdns) | mDNS / DNS-SD 发现 | 1 | — | · | — | · | · |

插件缺口（源自 [docs/plugins.md](docs/plugins.md)）：只有 camera 与 webview 在所有列出平台都有原生实现；其余 20 个里 18 个没有桌面原生实现；OpenHarmony 几乎空白（仅 camera）；尚无 provider 契约测试套件，也还没有插件市场/索引（1.0 之后）。

## 路线图与待办

1.0 必达门槛已于 2026-12-18 关闭；实时台账见 [docs/roadmap.md](docs/roadmap.md) 与 [docs/progress.md](docs/progress.md)。剩余工作：

- **1.0.x 工具链**：`floom check` / `test` / `verify` 还没串上 Floom 自己的门禁子集（`docs_parity`、snapshot、trace）；`floom create --plugin` 仍解析已发布 crate，`--floom-path` 暂不支持插件脚手架（G5）。热重载是文件级重启，不保留状态（G6）。DevTools 只在桌面可用（G7）。
- **设备缺口**：Android 的 SAF 文件选择与 Java-free 宿主无障碍；iOS 文件选择（`fail`）、软键盘 IME 组合与 VoiceOver 按下验证；OpenHarmony 的无障碍、剪贴板、文件选择、安全区与焦点环；Linux/Windows 的 IME、剪贴板、无障碍桥与文件选择插件臂；Windows 机制需要真实窗口/UIA 读回验证；Intel macOS 未测。
- **插件**：补齐桌面原生覆盖（secure-storage、prefs、notifications 优先）、OpenHarmony 原生臂，并为每个插件增加 provider 契约测试。
- **性能 / 资源**：跨机 GPU 时间阈值与非 Metal 显存计数器；图像基线的视觉回归有意不进 CI（不同适配器差异会造成假红）。
- **下一步**：选定下一条主线任务，并把恢复点写入 `.work/STATUS.md` / `.work/todo.md`。

## 文档

从 **[docs/README.md](docs/README.md)** 开始——那里有全部文档的地图以及带证据的状态看板。

| 阅读 | 内容 |
| --- | --- |
| [llms.txt](llms.txt) | 15 分钟入门层与 agent 入口 |
| [docs/vision.md](docs/vision.md) | 目标、Floom 向各项目借鉴了什么、非目标 |
| [docs/architecture.md](docs/architecture.md) | 分层、ABI、渲染与线程模型 |
| [docs/developer-experience.md](docs/developer-experience.md) | CLI 生命周期、watch 模式、devtools |
| [docs/components.md](docs/components.md) | widget 清单与组件契约 |
| [docs/performance.md](docs/performance.md) | 体积、内存、帧时间与延迟预算 |
| [docs/roadmap.md](docs/roadmap.md) | 通往 1.0 的门槛、当前缺口与顺序 |
| [docs/ai-first.md](docs/ai-first.md) | agent 协议与 MCP server |
| [docs/plugins.md](docs/plugins.md) | provider 契约与能力插件矩阵 |

## 生态

- **`floom-ui`**（`crates/ecosystem/floom-ui` 下的独立 workspace）包含设计系统——`floom-material`、`floom-cupertino`、`floom-fluent`——以及 `floom-core-theme` token、主题类型和跨设计系统组合组件（`floom-ui-composites`：对话框、标签页、日期选择器、滑块、文本框等）。
- **`floom-editor`**（`crates/ecosystem/floom-editor`）提供富文本 / 代码编辑器。
- **插件**位于 `crates/ecosystem/plugins`：文件对话框、路径、剪贴板及其它实现 provider vtable 的能力提供者。
- **`floom-tsx`** 与 **`floom-dsl`** 提供 TSX 前端与 UI IR/代码生成器；TypeScript 声明位于 [`crates/frontend/@types-floom`](crates/frontend/@types-floom)（仅用于编辑器补全，不发布到 npm）。
- **`floom-mcp`** 将运行中的 App 暴露给 MCP 客户端。

设计系统与编辑器不属于 Floom 1.0 核心保证——见 [docs/roadmap.md](docs/roadmap.md)。后端作者可以试用公开但不稳定的 [`floom::embedder`](docs/architecture.md) API；普通 App 应使用 `floom::run(...)`。

## 贡献

[欢迎贡献！](CONTRIBUTING.md) 如果你想改进 Floom 的工作方式或修复问题，请提交 issue 或 PR。提交修改前请运行 `bash scripts/gate.sh`——这是完整的本地检查（fmt、clippy、测试、文档、架构、平台交叉检查、示例、体积、资源、链接）。

## 许可证

[MIT](LICENSE)。
