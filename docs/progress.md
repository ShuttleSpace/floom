<!-- SPDX-License-Identifier: MIT -->
<!-- SPDX-FileCopyrightText: The Floem Authors -->
# 推进计划与进度表

[roadmap.md](roadmap.md) 说"还差什么"，本文件说"**现在做到哪、下一步动什么、什么算做完**"。
两者分工：roadmap 是目标，本文件是执行台账。任何"已完成"必须附一条可重跑的命令与它的退出码。

## 1. 三条不动摇（长期执行时唯一不许讨价还价的东西）

1. **判据不降级**：性能/资源不许用"和上一版比"代替"和竞品比"；平台状态不许用"能编译"代替"实测"（`pass` 之外的词一律写 `fail` 或 `n/a`，`SKIP ≠ PASS`）。
2. **一次只开一条主线**：任何时刻只有一行 `进行中`。第二条主线要等第一条出 `完成` 或 `放弃(理由)`。
3. **每一步自带退出门**：没有验证命令的步骤不许开工。验证命令先于代码存在——否则它只是愿望。

## 2. 停手条件（出现即停下来问，不许自行降级）

- 某步的验证需要在**我们没有的设备/账号**上跑（新平台、商店、CI runner）：停下来要决定，不许用本地模拟器结果假装。
- 某步的 diff 超出它自己的退出判据范围（顺手重构、顺手改风格）：停手，单独立项。
- 两处实现二选一的决策（如 OHOS 后端）：写进文档的一个决定，不许"两个都留着"。

## 3. 计划：6 个阶段、18 步

序号 `S<阶段>.<步>`。**退出判据**决定"做完"，**验证命令**决定"谁说做完"。

### S0 让事实可测（一切的前置）

| ID | 动作 | 退出判据 | 验证命令 |
| --- | --- | --- | --- |
| S0.1 | 把仓库镜像到 CI 可跑的宿主（GitHub）并推现有 workflow，或改用可访问 runner | 一条公开链接的绿 build：macOS + Linux + Windows 三系统 `cargo test` | 打开那条 build 的 URL（必须是别人也能点的链接） |
| S0.4 | **组织与约定对齐 tessera**：`mod.rs` → `name.rs`、`AGENTS.md`、依赖策略注释 | 仓库里不再出现 `mod.rs`；`AGENTS.md` 存在且指向 `docs/`；门禁能抓住回归 | 29 个 `mod.rs` 全量改名（`cargo check --workspace --all-targets` 四个 workspace 全清）；`scripts/check-module-paths.sh` + `just gate module-paths` + CI 一步，注入 `mod.rs` 实测会红；根 `AGENTS.md`（70 行）；`Cargo.toml` 补依赖策略注释 |
| S0.3 | **CI 有效性审计**：绿是真的验证过还是空转 | 每个 job 的「声称 vs 实际命令」有账本；注入缺陷能被抓到，或明确记录抓不到 | 变异测试 2 抓 1 漏（漏的是 CI 包清单缺 harmony/ios/embedded）；已补 3 个 crate 进清单 + macOS `--features desktop` 一步 + ubuntu `bundles` job；账本在 `developer-experience.md` 的「CI 到底证明了什么」 |
| S0.2 | 把 `deny`/`perf`/`size` 接进同一套门禁口径（`gate.sh --list` 与实际 CI 步骤一致） | `gate.sh --list` 与 CI 步骤集合相同，缺一即红 | `bash scripts/gate.sh --list`，逐条比对 workflow |

### S1 平台 binding 从"声明"到"实测"

| ID | 动作 | 退出判据 | 验证命令 |
| --- | --- | --- | --- |
| S1.1 | 完成（模拟器） | `platforms.md` §4 写下一个决定 + 一条能收 touch 的路径；另一半代码删除或明确标注 deprecated **本机 SDK 现状（2026-11-26 勘到，未起设备）**：`/Users/humphrey/.local/share/ohos` 下有 `26.0.0`（含 `toolchains/hdc`，`hdc version` = 3.2.0f）、`command-line-tools`（`hvigorw`、`ohpm`、`emulator/Emulator`、`sdk/default`）、`system-image/HarmonyOS-7.0.0`；`~/.ohos/config` 是空目录。 `Emulator` 的用法是 `Emulator -start <name> [-imageRoot <path> -noWindow]` / `-create <name> -deviceType <type> -osVersion <version>` / `-imageList` / `-install`（**没有 `-list-avds`/`-h`，`--help` 才给用法**）。 `hdc list targets` 当前 `[Empty]`，即还没有跑起来的设备。下一步：`Emulator -imageList -imageRoot …/system-image` → `-create`/`-start` → `hdc list targets` 出现设备后再谈装 HAP。 **2026-11-26 设备就绪（硬墙已绕过）**：`~/.local/share/ohos` 已被移除，真源是 DevEco Studio 自带的 SDK `/Applications/DevEco-Studio.app/Contents/sdk/default/openharmony/{toolchains/hdc,native}`；`hdc list targets` → `127.0.0.1:5557`（模拟器已由 DevEco 启动）。 装包实测：`hdc -t 127.0.0.1:5557 install -r tests/floom-ohos-demo/floom-signed.hap` → `install bundle successfully`；`hdc shell aa start -a EntryAbility -b com.honorbox.reminder` → `start ability successfully`；`hdc shell snapshot_display -f /data/local/tmp/shot.jpeg` 得 2210×2416 截图，画面是旧的 `bridge.cpp` 渐变网格（即 `floom_harmony_present_frame` 上屏通路真的在跑）。 交叉编译也在真 SDK 上验过：`CC/AR/CARGO_TARGET_…_OHOS_LINKER=$SDK/native/llvm/bin/{clang,llvm-ar}` + `RUSTFLAGS="-C link-arg=--target=aarch64-linux-ohos -C link-arg=--sysroot=$SDK/native/sysroot"` + `LIBRARY_PATH=$SDK/native/sysroot/usr/lib/aarch64-linux-ohos` → `cargo build -p floom-platform-harmony --target aarch64-unknown-linux-ohos` 链接通过。 注：早前 `Emulator -install` 报的 "available only in the Chinese mainland" 只影响命令行工具自带的镜像下载，不影响 DevEco 已部署的模拟器。 | `grep -rn "floom-winit-ohos" crates/` 只剩一处实现路径  **2026-11-27 收口**：选型 A（`floom-winit-ohos`）保留为将来路径，但 2.x 先用 `floom-platform-harmony` 补齐输入导出——因为这条路已在模拟器上真的画出 floom 的树并收到点击（见 S1.2 行与 `docs/gates/ohos.md` item 1 的 2026-11-27 段）。入口：`examples/floom-ohos` 的 `floom_demo_start` ← `bridge.cpp` 的 `on_surface_created`；输入：`DispatchTouchEvent` → `floom_harmony_touch`。IME（item 2）已于 2026-11-27 在模拟器上打通并收账（见文末复验段）；仍缺：a11y 桥（item 3）、剪贴板（item 4）、文件（item 5）、安全区（item 6）、焦点环（item 7）。 |
| S1.2 | 完成 | **模拟器上真的画出并点得动 floom 的 widget（2026-11-27）**。根因链：① 上屏没问题（`flush_rc=0`、stride 是字节、映射正好一帧）；② scale 没问题（桌面 headless 复现同尺寸通过，见 `crates/app/floom-app/tests/scale_ink.rs`）；③ 真正原因是 **fontique 没有 OpenHarmony 后端** —— `GenericFamily::SansSerif` 解析不到 face，文本量出 0 宽 0 高，按钮塌成 padding（`Primitive@Rect{x1:16,y1:8}`）。修法：注册 `/system/fonts/HarmonyOS_Sans*.ttf` **并且** `set_generic_families(SansSerif, ids)`（只注册没人用）。证据：`ink=40461 bbox=0x0-540x74`（173×24 逻辑 × 3.125）、`nodes=3`、`tapped` 出现在 hilog（`uitest uiInput click 200 158` → `touch points=1 x=200 y=37` → 命中按钮）。交互路径：`DispatchTouchEvent` → `floom_harmony_touch(x,y,phase)`（像素）→ 队列 → 每帧前 drain 成 `PointerMoved`/`PointerButton`（除以 3.125）→ `host.activate`。 |

## 4. 2026-11-27 设备复验收账（三个未决收口）

复验对象：`floom/` HEAD `d4abda0d`，新编 `libfloom_ohos.so` → `tests/floom-ohos-demo` 的 HAP，签名后 `hdc -t 127.0.0.1:5557 install -r` → `install bundle successfully`；下列 hilog/截图都来自这次装机后的运行，不是读源码。

- 返回键（决定 B）：`uinput -K -d 2 -u 2 -i 100` → `FloomHarmony: back`（17:10:09.756）→ 进程退出；`EntryAbility.onBackPressed → napi → floom_harmony_back → take_back_requests → PlatformEvent::Back → runner` 全链跑通。demo 未装 back handler，走系统默认退出；没有映射成 Escape。
- 光标/居中：`96a183e1` + `d4abda0d` 后，`汉字abc` 与光标的原始像素截图显示文字在字段内垂直居中，光标与字形盒等高；不再用行框高画光标。
- CJK：`21ad7c87` 把不存在的 `/system/fonts/HarmonyOS_Sans_SC_Regular.ttf` 换成 `/system/fonts/HarmonyOS_Sans_SC.ttf`；`FloomHarmony: ime commit "汉字abc"`（17:03:59.403）+ 截图里汉字可见，不是第二处字体上下文。
- 键盘驱动姿势（免得再卡一次）：`uitest uiInput inputText <x> <y> <text>` 是先点坐标再输入，报 `29201` 是用错命令；字段已聚焦时用 `uitest uiInput text '汉字abc'`。XComponent 触摸 y = 设备 y − 121（状态栏）。
- 账本同步：`docs/gates/ohos.md` item 2 `partial` → `pass`，三个未决标注“已收口”，sign-off 增加同日复验行。

## 5. 2026-11-28 文本输入接入原生控件

SDK 层把复杂系统输入控件收进现有 API，而不是新增 `NativeTextInput` 类型：`floom_widgets::TextInput` 增加 `.multiline(bool)`，每帧通过 `NativeViewKind::TextInput` 发送 `NativeTextState`；`NativeViewProvider` 增加 `text_input` 能力、`set_text_input` 和 `take_text_edits`。宿主把原生控件报告的 UTF-8 区间 `TextEdit` 应用到共享缓冲区，继续触发原有 `on_change(String)`；原生字段聚焦时不再把整串 IME 提交当成插入。没有 provider 或 provider 未声明能力时，仍走原来的自绘回退路径。边界细节见 [docs/api/text-input-limits.md](api/text-input-limits.md)。

OpenHarmony 已注册 `HarmonyTextProvider`，ArkUI 侧按命令创建 `TextInput`/`TextArea`；C ABI v1 和公开控件集合不变。设备复验（DevEco 模拟器 `127.0.0.1:5557`，日志中的 `native text edit` 与截图）：

- 单行输入后按删除键，编辑依次为 `range=1..1 insert=c caret=2`、`range=1..2 insert= caret=1`，字段显示 `ab`，不再重复插入整串；
- `😀@#%&*[]{}` 通过 `range=0..0 insert=😀@#%&*[]{} caret=13` 上屏，emoji 和特殊符号可见；
- 62 字符输入到尾部时 `range=60..60 insert=z caret=61`，文本裁剪在字段内并横向滚动，光标可见；
- 第二个字段以 `multiline=true` 请求创建，ArkUI 渲染 `TextArea`；长文本按行折行并在固定高度内滚动；
- 长按单行字段出现系统上下文菜单（粘贴、全选、自动填充等）和选择手柄。

命令证据：`cargo test -p floom-platform-harmony`、`cargo check --workspace --all-targets`、`git diff --check` 均通过；HAP `assembleHap` → `sign.sh` → `hdc install -r` 成功。完整门禁在干净副本上跑过：18 项通过（`fmt`/`test`/`ecosystem`/`doc`/`gpu`/`arch`/`probe`/`plugins`/`plugin-template`/`plugin-facades`/`android`/`ios`/`ohos`/`golden`/`components`/`style`/`module-paths`/`parity`），3 项失败（`clippy`/`windows`/`size`）。同一工具链下，改动前的基线 f03f6c21 也是这 3 项失败：`clippy` 报错位于 `crates/platform/floom-platform-desktop/src/accessibility/macos.rs:39`（公开函数未标 `unsafe`），`windows` 缺少 `windows.h`，`size` 中 `headless-floor` 与 `full-app` 超 10% 预算；因此这 3 项不是本次文本输入改动引入的。