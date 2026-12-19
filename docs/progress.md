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

命令证据：`cargo test -p floom-platform-harmony`、`cargo check --workspace --all-targets`、`git diff --check` 均通过；HAP `assembleHap` → `sign.sh` → `hdc install -r` 成功。完整门禁在干净副本、Rust 1.99.1 下运行：21 项全部通过，0 失败。此前失败的 3 项已修复：macOS 辅助功能桥接明确 `unsafe` 边界；Windows 跨目标 `cargo check` 不再尝试在 macOS 主机编译 Windows 原生代码；体积基线按 Rust 1.99.1 重新生成，本次改动相对同工具链基线仅增长 0～0.2%。
## 6. 2026-11-28 收尾：原生文本编辑真正进到 host

§5 的设备证据只证明了 ArkUI 那一半：字段里看得到字、`nativeTextSet` 也收到区间，但 **host 侧的共享 buffer 从未变化**（日志里只有启动那一批 `"kind":"set"`，编辑之后没有新的 set，`on_change` 也不触发）。原因是路由而不是渲染：`TextEdit` 不带 slot，provider 排的是一个全局队列，runner 用 `host.native_text_buffer()` 按“当前聚焦字段”取 buffer；而人手点原生字段时 ArkUI 自己拿焦点，Floom 侧的 `native_focus` 是 `None`，于是每条 edit 都撞在
`debug_assert!(false, "a native text edit arrived without a bound buffer")` 上——debug 崩，release 静默丢。

修法（最小面）：把 slot 变成 drain 的入参而不是 `TextEdit` 的字段。

- `NativeViewProvider::take_text_edits(&mut self, slot: NativeSlot) -> Vec<TextEdit>`；`NativeViewController`、`Box<P>` 转发；
- `NativeProviderRegistry::take_text_edits(slot)` 只问拥有该 slot 的 provider；
- `WidgetHost::take_native_text_edits()` 返回 `Vec<(NativeSlot, TextEdit)>`，`native_text_buffer(slot)`、`set_native_text_state(slot, …)` 都按 slot；
- runner `apply_native_text_edits` 对每条 edit 取该 slot 的 buffer，校验 `is_char_boundary` 后 `replace_range`；
- OHOS provider 的 `TEXT_EDITS` 由 `Vec<TextEdit>` 变为 `Vec<(u32, TextEdit)>`，按 slot 过滤，别的字段的 edit 留在队列里。

同时修掉一个会让 range 整体左移一位的换算错误：ArkTS `codePointOffset` 原来在字符边界返回**上一个**字符的起点（`if (next >= offset) return units`），末尾插入会被算成 `0..0`。现在返回 ≤ offset 的最大边界。这个错误在 §5 时被“buffer 从不更新”掩盖了。

回归测试：`crates/app/floom-app/tests/native.rs` 的 `native_edit_lands_in_the_field_that_is_not_focused`（断言 `!native_text_focused()` 时 edit 仍落到该字段 buffer 并触发一次 `on_change`），加 `cargo test -p floom-native` 的 slot 过滤用例、`cargo test -p floom-platform-harmony` 的按 slot 取/保留用例。

设备复验（DevEco 模拟器 `127.0.0.1:5555`，HAP 5086141 B，`11-28 18:37`，`hilog -x` 原文）：

- 输入 `abc`：`native text edit slot=0 range=0..0 insert=a caret=1 accepted=1` → `native text commands [{"kind":"set",…,"value":"a"}]`，随后 `range=1..1 insert=b caret=2` → `value":"ab"`，`range=2..2 insert=c caret=3` → `value":"abc"`。host buffer 与字段同步。
- 删除：`uinput -K -d 2055 -u 2055 -i 100` → `range=2..3 insert= caret=2` + `set value="ab"`；再输入 `X` → `range=1..1 insert=X caret=2`，字段 `abX`。
- 多行：点第二个字段后只有 `slot=1` 的 edit 与 `set`，`slot=0` 仍是 `ab`；`多行输入测试 wrapped lines here to force scrolling inside the box 😀@#%&*[]{}` 自动折行、在固定框内纵向滚动，单行框不串值。
- emoji：`😀` 在原生字段里出字形；62 字符单行仍裁剪并横向滚动到尾部、光标可见；长按出系统菜单（粘贴/全选/自动填充/拍摄输入/小艺帮写）。
- 顺带清掉死接口：`nativeTextFocus` / `nativeTextBlur` / `nativeTextDestroy` 与 `floom_harmony_text_slot_event` 删除（焦点回声本来就是空操作，destroy 会把命令回推给发起方）；`native text commands` 日志只在非空时打印，不再每帧 60 次。

命令证据：`cargo test -p floom-app --test native`（33 passed，含新用例）、`cargo test -p floom-native`（21/34/7/6 passed）、`cargo test -p floom-platform-harmony`（11 passed）、`cargo check --workspace --all-targets` 无 error、`hvigorw assembleHap` + `sign.sh` + `hdc install -r` 成功。

## 7. 2026-11-28 Android 接入原生文本控件

同一套 SDK API 的第二个 provider：`AndroidTextProvider`（`crates/platform/floom-platform-android/src/text.rs`）+ Java 半边 `dev.floom.android.FloomTextField`。业务代码不变，`TextInput` 在 Android 上从“自绘 + append-only IME”变成“系统 `EditText` 承担编辑”。

关键结构决定：

- **一个 activity 一个窗口装所有输入框**。Floom 的 Android surface 就是 `NativeActivity` 的窗口 surface，兄弟 view 会撕裂，所以只能用 `TYPE_APPLICATION_PANEL` 子窗口；而输入法跟“有焦点的窗口”走，子窗口被点击不会抢回焦点。先按“每字段一个窗口”实现，真机上是首个字段永远收不到输入；改成共享窗口后正常。
- **唤醒**。原生输入框的文本变化没有 winit 事件，事件循环停在 `ControlFlow::Wait`，不唤醒就得等下一次触摸。`about_to_wait` + `wait_duration` 试过无效（winit Android 只在启动和事件后调它），改为 provider 持有一个进程级线程，每 50 ms 调 `floom_platform_android::request_redraw()`。
- **Java 半边随 crate 走**。`scripts/android-plugin-modules.py` 会扫描依赖闭包里带 `android/src/main/java` 的 crate 并编译进 `classes.dex`，所以这半边不需要上层写 Java、也不需要额外配置。

真机证据（Redmi K30 Pro Zoom / Android 12，`adb -s 3acc2e3b`，包名 `com.example.floom`，logcat 原文）：

- 输入：`text edit slot=0 range=0..0 insert="a" caret=1` → `range=1..1 insert="bc" caret=3`，且示例自己的日志 `text field text="abc…"` 证明 host 的 buffer 跟着变。
- 删除：`input keyevent 67` → `text edit slot=0 range=56..57 insert="" caret=56`（是区间删除，不是整段重插）。
- 单行裁剪与横向滚动：62 字符输入后框内只显示尾部 `…9abcdefghijklmnopqrstuvwxyz`，光标可见，文字不出框。
- 多行：`.multiline(true)` 字段自动折行，行数超过框高后纵向滚动，前面的行滚出框外、光标仍在框内。
- CJK：中文输入法的候选字经原生字段进入 host buffer（`text field text="abc还好…会贝vv"`）。
- 未通过：长按拉不出系统文本选择菜单，logcat 为 `W TextView: TextView does not support text selection. Selection cancelled.`。原因是选择菜单挂在 activity 窗口上，而输入框在子窗口里；复制/粘贴因此暂不可用，已记入 `docs/api/native-text-input.md` 的已知限制。

命令证据：`cargo test -p floom-platform-android --lib`（15 passed，含 `text_offsets` 的 4 个纯函数用例）、`cargo ndk -t arm64-v8a check -p floom-android-example` 无 error、`bash examples/floom-android/scripts/build-apk.sh` 出包、`adb install -r`（MIUI 需在 1.6 s 后点“继续安装”）+ `am start` 成功。

## 8. 2026-11-28 iOS 接入原生文本控件

同一套 SDK API 的第三个 provider：`IosTextProvider`（`crates/platform/floom-platform-ios/src/text.rs`）。业务代码不变，`TextInput` 在 iOS 上从“自绘 fallback”变成“系统 `UITextField`/`UITextView` 承担编辑”。

关键结构决定：

- **注册在 SDK 里，不在应用里**。iOS 的宿主就是 SDK（`crates/app/floom/src/platform.rs` 的 `ios_host::start`），所以 provider 直接在那里注册；OHOS 和 Android 的注册点在各自宿主/示例里，因为那两边的宿主不是 SDK。
- **没有第二语言半边**。Android 需要一个 Java 类（窗口操作必须在 UI 线程、需要 Looper），iOS 的宿主本来就是 UIKit 应用，Rust 直接 `objc2` 发消息即可。
- **偏移换算上移**。`text_offsets`（`diff_range` / `utf16_index` / `byte_offset`）从 Android 平台 crate 移到 `floom-types`，两个适配器共用，主机侧测试跟着走。
- **两个运行时坑**，都表现为 `msg_send!` 直接 panic 而不是编译错误：`-[UIColor CGColor]` 的返回类型码必须是 `^{CGColor=}`（所以干脆不用图层边框，单行用 `UITextBorderStyleLine`、多行用浅底）；`resignFirstResponder` 返回 `BOOL`，声明成 `()` 会在 blur 时 `expected return to have type code 'B', but found 'v'`。

模拟器验证（iPhone 17、iOS 27 模拟器，`simctl launch --console-pty` 原文）：

- 建字段：`floom-ios: text field created slot=0` / `slot=1`；焦点 `text focus slot=0 became=true`。
- 输入：`text edit slot=0 range=0..0 insert="abc" caret=3` → buffer `"abc"`；删除 `range=2..3 insert="" caret=2` → `"ab"`；CJK/emoji `range=2..2 insert="汉字😀" caret=12`。
- 单行裁剪：追加 62 字符后 `range=12..12 insert=" ABC…xyz" caret=75`，字段显示 `ab 汉字…`，不出框。
- 多行折行与滚动：`slot=1 range=0..0 insert="the quick brown fox…" caret=145`，固定高度框内折行并纵向滚动。
- 自动化边界：模拟器没有命令行触摸/按键注入，脚本用“demo 自己调 `set_focus`”代替点击、用 `sendAction:@selector(insertText:)` / `deleteBackward`（UIKit 按键时发给第一响应者的消息）代替键盘；其余（OS 控件、range edit、共享 buffer）都是真实路径。系统长按选择菜单未做自动化验证，已记入 `docs/api/native-text-input.md`。

命令证据：`cargo test -p floom-types text_offsets`（4 passed）、`cargo test -p floom-platform-android --lib`（11 passed）、`cargo test -p floom-app --test native`（33 passed）、`cargo check -p floom-platform-ios --target aarch64-apple-ios-sim` 无 error、`cargo clippy -p floom-platform-ios -p floom-types -p floom-platform-android` 无 warning、`cargo fmt --all -- --check` 通过、`floom package --platform ios` 出包 + `simctl install/launch` 成功。

## 9. 2026-11-28 macOS 接入原生文本控件

同一套 SDK API 的第四个 provider：`MacTextProvider`（`crates/platform/floom-platform-desktop/src/text.rs`）。桌面应用不改一行：`WinitClosureApp::window_created` 在 SDK 里注册 provider。

关键结构决定：

- **注册在 SDK 里**。和 iOS 相同，桌面宿主是 SDK 自己的（`crates/app/floom/src/platform.rs`），所以注册点在 `window_created`，用 `platform.native_view_parent(window)` 拿 parent。
- **唤醒靠 poll，不靠线程**。AppKit 的编辑在主线程发生且不产生 winit 事件；`poll_interval` 在 `live_fields() > 0` 时返回 50 ms 即可，Android 的 `request_redraw` 线程在这里是多余的。
- **单行的两行 bug**。只设 `setUsesSingleLineMode(true)` 时 `NSTextField` 仍然折行（cell 决定），必须 `cell.setWraps(false)` + `setScrollable(true)`，否则“单行框”会变成两行小文本框。
- **拼音候选串会被当成编辑**。组合期间字段里有 marked text，先在 `hasMarkedText` 为真时跳过，否则 `"a"`、`"a b"`、`"a b c"` 会逐条上报。`hasMarkedText` 的返回类型码是 `B`，绑定成 `i8` 会在运行时报 `expected return to have type code 'B', but found 'c'`。
- **焦点要等窗口**。第一帧就请求焦点的字段还没进 window，`makeFirstResponder` 无效；把焦点请求记在 `wants_focus` 上，等 `place()` 真正 `addSubview` 之后再补发。另外 `firstResponder` 是共享 field editor，不是 `NSTextField` 本身，拿它判等永远是 false。
- **多行要自带容器**。`NSTextView::initWithFrame` 没有 text container，正确形状是 `NSTextView::scrollableTextView` 的 documentView。换 view（单行↔多行）之后必须清掉 `last_place` 并按 `last_state` 立刻重放一次布局，否则新控件停在零尺寸。

本机验证（Redmi 那台手机之外的第一台桌面机，真实按键注入）：

```
floom-macos: text edit last="" current="a" range=0..0 insert="a" caret=1
floom-macos: text edit last="a" current="ab" range=1..1 insert="b" caret=2
floom-macos: text edit last="abc" current="ab" range=2..3 insert="" caret=2      # key code 51
floom-macos: text edit last="" current="你好" range=0..0 insert="你好" caret=6    # 拼音输入法
```

截图：62 字符单行只在框内露出一段（原生裁剪 + 横向滚动），多行在 96 pt 框里折成 4 行；`mactext: buffer = [] [abc… twelve]` 与字段一致。emoji 的渲染用初值 `😀汉 emoji` 验证（彩色 emoji 正常显示）；emoji 的**输入**在当时未验证：`System Events` 的 `keystroke` 只认 ASCII（发 `"😀汉"` 实际输入 `a`），而 `Cmd+V` 因为外壳没有主菜单而不触发 `paste:`。主菜单问题已在 §14 修掉，emoji 输入随之验证通过。

命令证据：`cargo test -p floom-platform-desktop --lib text::`（2 passed）、`cargo test -p floom-app --test native`（33 passed）、`cargo clippy -p floom-platform-desktop -p floom --all-targets` 无新增 warning、`cargo fmt` 通过。

## 10. 2026-11-29 自绘回退的文本输入：裁剪 + 横向滚动

原生 provider 覆盖了 OpenHarmony、Android、iOS、macOS；其余平台仍然走
`floom_widgets::TextInput` 的自绘回退，而回退此前会把比框宽的值直接画到框外。
这一轮补上裁剪与横向滚动，没有新增 API，也没有新的绘制操作。

- **裁剪不是新能力，是没接上**。场景已有 `SceneNode::ClipPush { region }` /
  `ClipPop`，宿主已有 `write_clip_push`/`write_clip_pop`/`resolve_clip`
  （`crates/app/floom-app/src/lib.rs:3486`），软件与 vello 后端都已按标记裁剪。
  缺的只是控件没有声明：`Widget::clip` 默认返回 `None`。控件现在返回
  `Some(ClipShape::Box)`，宿主就会把该节点自己的绘制夹在一对标记之间——这正是
  旧文档以为"`PaintContext` 没有裁剪操作"而绕开的那一步。
- **滚动量取最小值**。光标列用 `text_width_at(&shown[..caret])` 量到光标处，
  滚动量 = `(光标列 + 光标宽 - 内宽).max(0)`；未聚焦不画光标也就没有滚动，
  字段显示开头。与各平台单行框一致：值比框宽时露出的尾部，不是画到框外。
- **三层证据**，缺一层就可能"看起来对"：
  - 控件层 `crates/widgets/floom-widgets/tests/text_input.rs`：
    `a_long_value_asks_to_be_clipped_to_the_field`、`a_long_value_scrolls_so_the_caret_stays_visible`
    （修复前快照是 `Text (12.0, 12.0) …` + 200 宽框上的 `Rect (1612.0, 12.0, 1613.0, 28.0)`）；
  - 宿主层 `crates/app/floom-app/tests/fallback_text_input.rs`：`ClipPush` 夹住字段自己的
    文本、且裁剪区域就是 260×40 的字段框，不是整窗；
  - 渲染层 `crates/render/floom-renderer-software/tests/text_clip.rs`：裁剪后框外零墨迹，
    并用"去掉标记则框外一定有墨迹"作对照，避免夹具根本不溢出却静默通过。
- **仍缺点击定位光标**：`EventContext` 没有文本测量，无法把 x 换成字节偏移。
- **多行回退仍是单行绘制**：`.multiline(true)` 只改发给 provider 的语义请求。

命令证据：`cargo test -p floom-widgets --test text_input`（37 passed）、
`cargo test -p floom-app --test fallback_text_input`（2 passed）、
`cargo test -p floom-renderer-software --test text_clip`（2 passed）、
`bash scripts/gate.sh` → `gate: 21 passed, 0 skipped, 0 failed`。

## 11. 2026-11-29 自绘文本的彩色字形（emoji）

**问题**：`😀` 在 buffer 里、在原生控件里都正常，但 Floom 自己画的文本（label、
没有原生 provider 时的 `TextInput`）上是空白。上一节把它记成"字体注册问题"，
实测根因在**光栅化**。

**根因**：`crates/widgets/floom-text/src/glyph.rs` 只返回 alpha 掩码，
`rasterize_glyph` 在 `image.content != Content::Mask` 时返回 `None`；软件渲染器
随即 `continue`，于是彩色字形（sbix / CBDT / COLR）被静默丢弃。掩码路径把 pictogram
压成一个实心色块也画不对，彩色字形必须以 RGBA 位图走。

**改法**：

- `floom-text::glyph` 新增 `GlyphColor`（RGBA8，预乘）与
  `GlyphImage::{Mask, Color}`，以及 `rasterize_glyph_image`：按 swash 的顺序试
  `ColorOutline` → `ColorBitmap` → `Outline`，按返回的 `Content` 分流。
  `rasterize_glyph` 保留为"只要掩码"的薄包装，彩色字形返回 `None`。
- 软件渲染器（`crates/render/floom-renderer-software/src/lib.rs`）的字形缓存改成
  `Arc<GlyphImage>`，绘制时 `Mask` 走原来的 `blend`，`Color` 走新增的
  `blend_rgba`（预乘 RGBA、src-over、同样受裁剪栈的分数覆盖率约束）。彩色字形
  不使用 run 的 `color`：用文本色画 emoji 只会得到剪影。

**证据**：

- `crates/render/floom-renderer-software/tests/emoji_pixels.rs::an_emoji_reaches_the_surface_in_colour`
  （macOS，彩色面在这台机器上由 fontique 的 fallback 解析到；用
  `latin_text_paints_in_a_single_colour` 作对照，确保测的是颜色而不是"有墨迹"）。
- vello 后端本来就画得出彩色字形，现已用
  `crates/render/floom-renderer-vello/tests/gpu_pixels.rs::an_emoji_is_drawn_in_colour_by_the_gpu_presenter`
  固定（需要 GPU adapter，`--features gpu -- --ignored`）。
- `cargo test -p floom-text -p floom-renderer-software` 全部通过；`cargo fmt`、
  `cargo clippy` 干净。

**仍缺**：OHOS 没有 fontique 后端，`crates/widgets/floom-text/src/system_fonts.rs`
的 `OHOS_FACES` 只登记 `HarmonyOS_Sans_SC.ttf` 与 `HarmonyOS_Sans.ttf`，设备上的
`/system/fonts/HMOSColorEmojiCompat.ttf` 没有登记，所以自绘文本在 OHOS 上仍然没有
emoji。本次没有设备可验（`hdc list targets` 为空），故未写无法验证的注册代码。

## 12. 2026-11-29 Web 接入原生文本控件

**做法**：`crates/platform/floom-platform-web/src/text.rs` 的 `WebTextProvider` 在 `<canvas>`
上叠绝对定位的 `<input>`/`<textarea>`。浏览器里这就是"原生控件"：选区、光标移动、横向/纵向滚动、
IME 组词、右键菜单、自动填充、手机软键盘都是它的，Floom 只摆放和收发 range edit。和 Android/iOS/
macOS 一样，value 的真相在平台侧，`TextInput` 的 buffer 由 range edit 驱动。

**关键决定**：

- `PlatformCapabilities::web_default` 加上 `NATIVE_VIEW`，并改掉那条"浏览器没有子窗口"的断言：
  现在有的就是叠加的 DOM 元素，只有 `TextInput` 注册了 provider。
- 打字不产生 Floom 输入事件，所以字段挂 `input` 监听器 → `crate::wake()` → `runloop::run` 装的钩子
  推进事件并 `schedule` 一帧。这是浏览器版的 Android redraw pump。
- `multiline` 变化直接换元素类型（`<input>` ↔ `<textarea>`），不试图用 CSS 伪装单行/多行。

**顺带修掉**：`crates/app/floom/src/platform.rs` 的 web 后端把未定义的 `windows` 传给
`floom_platform_web::run(canvas_id)`，同时 `WebApp` 里没有注册任何 provider。这两处只有在
`wasm32-unknown-unknown` 真被编译时才暴露，本机之前没装 target（现已装）。

**证据**：

- `cargo check -p floom-platform-web --target wasm32-unknown-unknown`、
  `cargo check -p floom --features web --target wasm32-unknown-unknown` 干净。
- 真实 Chrome（`--headless=new --dump-dom`）里用未入库的 wasm 探针驱动 DOM，逐键得到
  `range=0..0 insert="a"`、`range=1..1 insert="b"`、`range=2..2 insert="c"`、
  删除 `range=2..3 insert=""`、emoji `range=2..2 insert="😀" selection=6`（UTF-8 byte）、
  回写同值不产生 edit、`multiline` 换成 `TEXTAREA` 且值保留、`destroy` 后页面上没有元素。
  完整输出见 `docs/api/native-text-input.md`。

**未验证**：软键盘唤起、长按菜单、真实 IME 组词；本机没有能注入触摸/组词的浏览器会话。

## 13. 2026-11-29 OHOS 自绘文本：彩色 emoji 与符号

**症状**：emoji 与 `✓` 这类符号在 OHOS 上不出现（缓冲区里有、`ime commit` 里有，画面上是空白），拉丁与汉字正常。

**根因分两层**：

1. fontique 没有 OpenHarmony 后端，只有我们自己登记的面可见。`HarmonyOS_Sans_SC` 不含 pictograph，emoji 面根本没被登记。
2. 光登记还不够：parley 的按脚本 fallback 走 `collection.fallback_families`，那条路要系统后端，OHOS 上没有。所以**登记的面必须被字体栈点名**才会被用到。

**做法**：

- `OHOS_LAST_RESORT_FACES` 登记 `/system/fonts/HMOSColorEmojiCompat.ttf`、`HMOSColorEmojiFlags.ttf`、
  `NotoSansSymbols-Regular.ttf`、`NotoSansSymbols2-Regular.ttf`，并把它们挂到 `GenericFamily::Emoji`。
- `DEFAULT_FONT_STACK` 末尾加 `FontFamily::Generic(GenericFamily::Emoji)`（所有平台都加）：只有前面
  所有面都不覆盖的字形才会走到这里，其它平台由各自后端解析成系统 emoji 面。
- 代价写进了注释：emoji 面 16.8 MB 常驻，只在这一步无路可走的平台上付。

**证据**（模拟器 127.0.0.1:5555，`Pura 90 Pro`，`uitest screenCap`）：

- 改之前：label 只有 `汉字   emoji`，emoji 与 `✓` 都是空白。
- 只登记 emoji 面、不动字体栈：仍空白 —— 这条中间结论就是上面第 2 层的证据。
- 挂上 `Emoji` 通用族之后：`😀🎉👍 汉字 ✓→★ emoji` 全部出字形，emoji 是彩色的。
- 这个 label 由 Floom 自绘（不是 ArkUI 原生字段），所以证明的是 framework 画出来的 emoji。
- 截图：`/tmp/emoji2.png`（只登记 emoji 面，仍有空白）、`/tmp/label3_small.png`（全绿）。

**验证**：`cargo test -p floom-text` 全部通过（29 + 15）；OHOS 交叉编译、`hvigorw assembleHap`、
`sign.sh`、`hdc install` 均成功。

## 14. 2026-11-29 CI 第一次真跑：三次红，都是本地看不见的缺陷

`github` remote 一直存在（`ShuttleSpace/floom`），但 local main 领先 47 个 commit，所以从 2026-11-27 之后
workflow 一次没跑过。这次推上去，CI core 连红三轮，每一轮都是本地 `gate: 22 passed` 看不见的东西：

1. **gate 的包列表比 CI 少 16 个**（41 vs 24）。少掉的正好是 `cfg(target_os/env)` 藏在后面的那些 crate，
   于是 `floom-platform-harmony` 在本地每个 `ohos` 交叉检查里都绿，却在 host 构建上撞 `-D warnings`
   （`static BACK_REQUESTS is never used`、`u32 as u32`）。补齐后又冒出 9 条 `floom` 的真实警告
   （死掉的 `run_os_frames`、没名字的 observer 类型、可合并的 `if`、冗余闭包、三条缺文档）。
   `scripts/check-gate-parity.sh` 现在比较两份包列表，下一次这种漂移会在本地就红。
2. **两个测试抢同一个全局 IME 队列**（`floom-platform-harmony` 的 `input_tests`）。队列是进程级的，
   因为 shell 从自己的线程往里推；两个测试并行 drain 它，谁先谁就吃掉对方的提交。macOS/Ubuntu 靠调度运气过，
   Windows 红了。用一个锁把两个测试串起来，并在拿锁时先清空上一轮残留。
3. **剪贴板测试在"先断言、后判断"**：它在 `changeCount() == 0` 时跳过往返，但先 `assert!(write_text(...))`，
   而 CI 的 macOS runner 恰恰写不进去。现在两种症状（写被拒 / 计数不动）都当跳过，并把话说清楚：
   本机实测 `write=true, changeCount=0` —— 唯一命名 pasteboard 接受了文本但从不计数，
   因为 AppKit 通过 `NSApplication` 连 pasteboard 服务，而 `libtest` 在它自己 spawn 的线程上跑测试。
   强证据不在单测里，在 `scripts/macos-smoke.sh`：同一个 job 里它报 `matched=true`。
4. 顺手：GPU 探针改成 `#[ignore]`。没有适配器的机器上 `VelloGpuPresenter::new()` 不会优雅返回 `None`，
   wgpu 走 DX12 枚举，Windows 直接 `STATUS_ACCESS_VIOLATION` —— 一个测量探针不该让跑不动测量的机器变红。

最终那次运行（https://github.com/ShuttleSpace/floom/actions/runs/46276607790）三个系统的 `cargo test`
加上 Clippy/Rustfmt/MSRV/Typos/Cargo deny/Size budgets/GPU pixels/bundles 全绿，
`CI platform`、`CI plugins`、`Deploy documentation` 也是绿的。P0-1 因此收口：
**公开的绿 build 有了，而且它是三次修出来的，不是第一次就绿。**


## 14. 2026-11-29 macOS 应用外壳补上标准 Edit 菜单

macOS 上 `Cmd+V` 不会变成按键事件：Cocoa 先把它翻译成菜单动作 `paste:`，没有对应的菜单项就什么也不发生。
vendored winit 的菜单条只装了 About / Services / Hide / Quit（`crates/vendor/floem-winit/winit-appkit/src/menu.rs`），
于是**任何 Floom macOS 应用都粘贴不了**，包括 SDK 自己装的原生文本字段；这也正是此前「macOS 上 emoji 输入无法验证」
的真正原因，不是模拟器限制。

- 新文件 `crates/platform/floom-platform-desktop/src/macos_menu.rs`：`install_edit_menu()` 在菜单条上追加一个
  `Edit` 子菜单（Undo / Redo / Cut / Copy / Paste / Select All），每一项 target 为 `nil`，交给响应链决定谁处理。
  幂等（已有 Edit 子菜单就跳过）、只在主线程执行（拿不到 `MainThreadMarker` 或菜单条还没建成就返回）。
- 调用点在 SDK 的桌面后端 `WinitClosureApp::window_created`（`crates/app/floom/src/platform.rs`），
  和原生文本 provider 的注册放在一起：菜单条属于外壳，不属于应用。
- `objc2-app-kit` 补 feature：`NSApplication` / `NSMenu` / `NSMenuItem` / `NSEvent`。

**本机证据**（`/tmp/mactext`，窗口 360×272 pt，`osascript` 注入真实按键）：

- 菜单条：`Apple, mactext, Edit`；`Edit` 的子项是 `Undo Typing, Redo, —, Cut, Copy, Paste, Select All, —, AutoFill, Start Dictation…, Emoji & Symbols`
  —— 后三项是系统自己追加的，说明这确实是它认得的 Edit 菜单。
- 粘贴：`printf 'PASTED' | pbcopy` + `Cmd+V` → `mactext: buffer = [PASTED] []`。
- 全选 + 复制：`Cmd+A` + `Cmd+C` 之后 `pbpaste` 返回字段全文 `PASTEDx y z`。
- emoji **输入**（此前唯一的 macOS 缺口）：`printf '😀🎉汉子' | pbcopy` + `Cmd+V` → `mactext: buffer = [😀🎉汉子] []`。

**验证**：`cargo check -p floom-platform-desktop` 干净；`cargo build`（`/tmp/mactext`）后按上面的键序列复现。

## 15. 2026-11-29 macOS 无障碍：辅助技术既读得到也按得下

`docs/gates/macos.md` 第 3 项此前只能是 `partial`：桥接装上了，但没人问过 AppKit 到底暴露了什么。
`System Events` 本身就是 AX 客户端，直接读同一个窗口就能回答——修复前它只列出标题栏和
`static text macfocus`，修复后是：

```
group 1 of window macfocus, button "Alpha" of group 1 of window macfocus,
button "Beta" of group 1 of window macfocus, …
```

两个独立缺陷叠在一起：

1. **视图从没实现 AppKit 的 AX 方法。** 桥接用的是裸 `accesskit_macos::Adapter`，它的约定是
   调用方的视图**已经**实现了 `accessibilityChildren` 等方法；winit 的 `NSView` 子类一个都没实现，
   于是 AppKit 从不来取树。插桩后实测连推 143 帧，适配器全程 `inactive`。
   改用 `SubclassingAdapter`（它把方法装到视图的类上）并配一个 `ActivationHandler`：
   `update_if_active` 在客户端激活前会丢弃更新，所以最近一帧的树必须留在桥里等对方来取——
   激活可能发生在产生这帧树的很多帧之后。
2. **没有任何节点声明动作。** 角色、标签、坐标都有，`actions` 恒为空，于是
   `System Events` 报不出 `AXPress`，按下也没反应。现在 `WidgetHost::build_semantics_node` 对
   “点击真会做事”的角色（按钮、图像按钮、链接、复选、单选、开关、标签页、菜单项；文本输入框
   除外，它的编辑路径是改值）补上 `SemanticsAction::Activate`；
   `Platform::take_accessibility_actions` 把 AppKit 的请求带过接缝；runner 用
   `WidgetHost::activate` 交付——它合成的是一次真实指针 press，而不是一条会与鼠标路径漂移的
   无障碍专用通道。

往返证据（同一窗口、逐个按钮）：

```
$ … perform action "AXPress" of button "Alpha" of group 1 of window 1
macfocus: alpha pressed
$ … perform action "AXPress" of button "Beta" of group 1 of window 1
macfocus: beta pressed
```

**回归覆盖**：`crates/app/floom-app/tests/semantics.rs::a_button_offers_the_press_a_screen_reader_delivers`
（按钮发布 `Activate`、纯文本标签不发布）。AppKit 那两半需要真实窗口和 AX 客户端，证据与第 7 项
的焦点环同一套路：脚本 + 截图，而不是单元测试。

**未验证**：VoiceOver 实际“说什么”（本机没有语音回读）；能自动化的部分是树和按下。

## 16. 2026-11-29 macOS 文件选择：不是缺失，是改由插件承担

`docs/gates/macos.md` 第 5 项一直写着 `fail`，理由是没有可执行的能力：`floom-platform` 里没有
对话框 trait，`Capability` 也没有对应的位。这个理由今天已经不成立——文件对话框在
`crates/ecosystem/plugins/floom-plugin-file-dialog` 里，`SUPPORTED`、`pick_file`、
`pick_save_file`、`pick_directory` 齐备，macOS/Linux/Windows 三臂都有实现。`Capability::FILE_DIALOG`
是当年把它交给插件时**主动删掉**的（`docs/plugins.md` §8.3），所以这项不是"没做"，而是"检查表
问的还是旧的接缝"。

在真实应用里跑了一遍（`/tmp/macfd`，三个按钮分别调三个函数，按钮用 AXPress 点，面板用
`System Events` 回键）：

```
macfd: pick_file = Ok(Some("/Users/humphrey/Documents/hiddify.csr"))   # Return 选中
macfd: pick_file = Ok(None)                                          # Escape 取消
macfd: pick_save_file = Ok(None)                                     # Save 面板，Escape
macfd: pick_directory = Ok(None)                                     # 目录面板，Escape
```

同一份代码在控制台进程里调用则**什么都看不到**：进程停在 `runModal` 里，屏幕上没有窗口——
`NSOpenPanel` 需要 `NSApplication` 才能把面板放出来。这条反证也解释了为什么这一项必须用应用
验证，而不是像其它几项那样写成单元测试；插件里两处"用 floom-capabilities 画廊的按钮验证"的
注释（`src/lib.rs`、`src/macos.rs`）指向的消费者并不存在，已改成指向上面这段记录。

## 15. 2026-11-29 门禁账本的自查：路径全是 2.x 的

`docs/gates/` 下六个平台账本是"发布时能拿来对账"的唯一凭据，但它们里的证据路径几乎都还是 2.x 布局（`crates/floom/*`、`crates/floom-platform-desktop/*`、`crates/floom-renderer-*/*`），照着一行也打不开。这一轮把每个被引用的路径对着 3.x 的树核了一遍，凡 3.x 不存在的文件，句子改成说明现状，而不是留一个死链接：

- 重命名映射（`crates/floom/*` → `crates/app/floom/*` 等）已批量核对，映射目标存在才替换。
- 3.x 里根本没有的文件：`crates/floom/src/event/dispatch.rs`（键盘/IME 派发现在是 `crates/app/floom-app/src/runner.rs`）、`crates/floom-platform-desktop/src/ime/`（现在是 `winit_backend.rs`）、`crates/floom/src/platform/ios_file.rs` 与 `ios_receive.rs`、`crates/floom/src/platform/ohos_bridge.rs`（现在是 `crates/platform/floom-platform-harmony/src/lib.rs`）。
- 一个判定真的变了：iOS 第 5 条（文件选择）从 `device-gated` 改成 `fail`。2.x 的 `ios_file.rs`/`ios_receive.rs` 不存在了，`Capability::FILE_DIALOG` 随 `floom-plugin-file-dialog` 落地被删，而该插件把 `"ios"` 放在 `phone:` 臂里，即明确拒绝（缺结果通道，`crates/ecosystem/plugins/floom-plugin-file-dialog/src/lib.rs:149`）。这不是设备问题，是先缺实现。
- iOS 第 3 条（无障碍）的"零 frame"是 2.x 结论：3.x 的记录带 bounds，宿主模板写了 `accessibilityFrameInContainerSpace`；判定仍是 `device-gated`，因为没重新读回。
- `docs/gates/README.md` 原来只列 `pass`/`fail`/`n/a` 三种状态，而账本里实际用了 `partial` 和 `device-gated`；现在把这五个值的含义写清楚，并写明"`device-gated` 不是安静的 `pass`"。

证据：`bash scripts/gate.sh parity` → `PASS parity`；`git diff --check` 干净。这一轮没起模拟器、没装 `idb`，所以 iOS 的 1/4/6/7 条和 2/3 的客户端半边都还是原样。

于是它现在是一个门禁：`scripts/check-gate-paths.sh` 扫 `docs/gates/*.md` 里反引号包裹的仓库路径，凡指向不存在的文件就退出 1；说 `2.x` 的行豁免，因为那些句子存在的目的正是"这个旧路径已经没了"。能变红才算门禁，所以给它做过红测：往 `docs/gates/linux.md` 加一行 `crates/does/not/exist.rs` → `docs/gates/linux.md:22 cites a path that does not exist`，退出码 1；删掉后 `ok: every path the platform ledgers cite exists`。门禁数 22 → 23。

## 16. 2026-11-30 iOS 硬件键：给框架接键盘，同时别把键盘从文本框手里抢走

iOS 账本第 7 条（焦点 + 基本键盘导航）一直挂着 `fail`，理由是"宿主没有按键入口"——`crates/app/floom-cli/src/templates.rs` 里既没有 `pressesBegan` 也没有 `UIKeyCommand`，`crates/app/floom/src/platform.rs` 也没有导出给 Swift 调的函数，所以硬件键进了原生 `UITextField` 就停在那里（旧记录里那四个 `\t` 就是这么来的）。

这一轮把这条链接上了，但在做的过程中撞到一个方向相反的问题，值得记下来：**框架一旦接管所有按键，原生文本框就再也收不到键**。

- 入口：`crates/platform/floom-platform-ios/src/lib.rs` 新增 `key_code_from_hid`（USB HID usage → `KeyCode`，认不出的返回 `NONE`，宿主据此把按键交回 UIKit）；`crates/app/floom/src/platform.rs` 新增 `ios_host::key`，把按下/抬起与四个修饰位合成 `PlatformEvent::Key`；`crates/app/floom/src/lib.rs` 的 `ios_app!` 导出 `floom_ios_app_key`；模板里 `FloomView` 变成 `canBecomeFirstResponder = true`，并用 `pressesBegan/pressesEnded/pressesCancelled` 转发。
- 设备实测（iPhone 17 / iOS 27.0）：`idb ui key 43` 让 `focused` 从 `None` 走到 `4294967297`、`keyboard_nav=true`，再一次走到 `4294967298`；`idb ui key 40`（Enter）按下焦点按钮，`Count: 0` → `Count: 1`；截图里焦点环是 2px。
- 反方向的坑：加完按键入口后，点进文本框打字**一个字都进不去**，日志里只有 `presses [4] [5]`。原因是 UIKit 把按键先交给第一响应者，`UITextField` 处理不了之后再沿响应链往上抛，于是 `FloomView.pressesBegan` 先把它当成 `Key::Char` 收走了。修法是在 `forward` 里先问层级：`guard !subviews.contains(where: { $0.isFirstResponder }) else { return false }`——有控件持有第一响应者就让位。这一条问的是 UIKit 的真相，而不是 Rust 的 `native_text_focused()`，因为用户点文本框时 UIKit 自己就把第一响应者交出去了，框架根本看不到那个 touch。
- 两者并存的证据（同一次运行）：点框 → `idb ui text "ab"` → `text edit slot=0 range=0..0 insert="A" caret=1`、`range=1..1 insert="b" caret=2`；重启后再按 Tab/Enter，焦点移动与激活照旧。

证据：`cargo test -p floom-platform-ios -p floom-types`（12 + 102 通过）；`cargo fmt --all`；`cargo clippy -p floom-platform-ios -p floom -p floom-cli --all-targets` 无新告警。

## 17. 2026-11-30 无障碍：空文本框没有名字，也不发布动作

iOS 账本第 3 条（a11y 标签 + 默认动作）留着两个缺口，都出在共用的语义层，而不是 iOS 适配器：

- **空字段没有名字**。`crates/widgets/floom-widgets/src/text_input.rs` 的 `hint()` 用字段的**值**当名字
  （`SemanticsHint::labeled(Role::TextField, self.text())`），空值的字段于是发布一个空 `AXLabel`——客户端念
  "文本栏"，用户分不出它是哪一个。现在空值回落到 placeholder：`idb ui describe-all` 从
  `GenericElement ""` 变成 `GenericElement "type here"`，frame 不变（`{{0,144},{92,36}}`）。
  测试：`an_empty_field_is_named_by_its_placeholder`。
- **字段不发布动作**。`crates/app/floom-app/src/lib.rs` 的 `role_takes_activation` 把 TextField 排除在外，注释理由是
  "编辑走 `SetValue`"——但 `SemanticsAction::SetValue` 至今既没有生产者也没有消费者，实际效果是"客户端能找到、
  却永远打不开"。现在 TextField/TextView 也发布 `Activate`，宿主按下时走的是和手指一样的指针序列，即
  `yield_native_focus` → provider `focus` → 原生控件拿到键盘。
  测试：`a_text_field_offers_the_press_that_starts_editing`（发布）、
  `activating_a_text_participant_takes_its_focus`（按下后 `native_text_focused()` 为真）。

第 3 条仍未 `pass`，差的只有"真客户端按一下"：模拟器里能把 VoiceOver 打开
（`xcrun simctl spawn <udid> defaults write com.apple.Accessibility VoiceOverTouchEnabled -bool true`），
但 `idb ui key … --control --option` 无法稳定驱动 VO 的焦点移动与激活（`VO+Space` 之后 `native_text=false`），
所以这一轮的证据停在客户端会调用的宿主边界。这一条记在账本里，而不是靠"看起来能按"结案。

证据：`cargo test -p floom-app --test semantics`（5 通过）、`cargo test -p floom-app --test native`（34 通过）、
`cargo test -p floom-widgets --test text_input`（38 通过）、`cargo test -p floom-snapshot`（golden 无变化）。

## 17. 2026-12-01 一套驱动词汇表：从四个平台四套命令，到一条 socket

账本这些年最贵的一课是"证据会过期，而且不可比较"：同一件事在 iOS 用 `idb`、Android 用 `adb`、
OpenHarmony 用 `hdc uitest`、macOS 用 `osascript`，坐标含义和成功判据都不同。读了 Expo 的 Exact 之后，
先把它的 agent driver 这一层抄下来（存进 `docs/competitors/expo-exact.md`），其余部分明确不抄。

本轮落地的是**词汇表 + 通道**两件：

1. `crates/app/floom-app/src/drive.rs`：`tree` / `state` / `tap` / `tap-label` / `type` / `key` / `settle`。
   每个操作合成真实 `PlatformEvent`；`tree()` 按 (y0, x0, label) 排序，因为元素 id 每次运行都不同。
2. `crates/app/floom-app/src/drive/server.rs`：框架自己的服务端（回环端口，一行请求、若干行回答、末行 `.`）。
   刻意不用 JSON（`floom-app` 没有 serde，且输出要被人和 agent 直接读）。宿主只需 `poll()` + `serve()`，
   所以"接一个平台"是几行代码，不是一套新命令。
3. `crates/app/floom-cli/src/drive.rs`：`floom drive [--socket PATH] tree|state|tap|tap-label|type|key|settle`，
   默认 socket 取 `FLOOM_DRIVE`。应用侧只加一个环境变量。

真机证据（macOS，`/tmp/mactext`）：`tree` 返回四行（group、两个 text_field、一个 static_text），
`tap` 返回 `tapped=true`，`state` 返回 `native_text=true native_slot=Some(0)`，`type` 返回 `typed=true`
且共享缓冲区确实被写（驱动写入的 `Arc` 指针与应用打印的指针一致）。

顺带修掉一个真缺陷：`WidgetHost::set_native_text_state` 改写缓冲区后不置 `content_dirty`，
于是文本变了却没有新帧——平台的编辑不发 winit 事件，此前被 50 ms 轮询掩盖。现在一次编辑必然换来一帧。

诚实的边界：只有桌面宿主接上了；`screenshot` 和可寻址时钟还没有；账本还没有一行引用 driven run；
`type` 打进系统控件之后，macOS 演示应用里出现过一次由 AppKit 字段编辑器回灌的替换（`HI`），原因未查清，
所以在查清之前不把"驱动输入"写进任何平台的账本行。这些写在 [api/drive.md](api/drive.md) 第 6 节。

## 18. 2026-12-01 文字画到盒子外面：标签也声明裁剪

macOS 演示里输入一段超长多行文本后，画面上有字形落在窗口右边缘之外，直接画到桌面上（实测：窗口 780.5–1139.0 pt，墨迹到 1238.5 pt，越界 100 pt）。

原因是 `Text` 测量时申请的是不折行的自然宽度，而布局最后给它的盒子是窗口宽度，绘制路径没有任何裁剪。修复是让 `Text` 自己声明 `ClipShape::Box`——和 `TextInput` 同一个机制，宿主按节点自己的边界写 `ClipPush`/`ClipPop`。

- 证据：`crates/app/floom-app/tests/fallback_text_input.rs::a_label_longer_than_its_box_is_bracketed_by_a_clip`（改回 `None` 立刻变红：`got ["Text"]`）；macOS 复现前后同一段文本，越界墨迹消失，多行框仍折行并有滚动条。
- 剩下没查清的一半：演示里那段长文本在第 3 行被切断。现场量到 `box=360 wrap=360 max=360`，所以不是「按自然宽度排版再裁掉」；更像测量与绘制用了不同的折行宽度，或长 token 的断行机会不同。要单独测，不能猜。
- 文档：`docs/api/editor-text-layout.md`「一段比盒子长的文字」。

## 18. 2026-12-01 驱动通道接上 Android

同一条通道，第四个宿主。Android 没有可继承的环境变量（进程是 shell fork 的），所以地址走系统属性 `debug.floom.drive`，`FLOOM_DRIVE` 仍然优先。绑定监听套接字需要 `android.permission.INTERNET` —— 第一次在设备上试就撞在 `Operation not permitted (os error 1)` 上，加权限后通。

设备证据（Redmi K30 Pro，Android 12）：`floom-android: driving on 127.0.0.1:7912`，`tree` 返回 5 行；`tap-label "click me"` 后 `clicked 1 times`；`tap-label "tap me, then type"` 后 `native_text=true native_slot=Some(0)`；`type "abc"` 之后截图里字段是 `abc`。

**一处必须说清的地方**：`type` 当场返回 `typed=false`。原因是写入走 Android UI 线程，两帧内读不回来；停一下再读就是 `3|text_field|abc|`。也就是说 `typed=true` 的含义是"宿主知道的缓冲已经变了"，不是"屏幕已经画出来了"——这条在 `docs/api/drive.md` 里写着了。

## 19. 2026-12-01 驱动通道接上 OpenHarmony

第四个宿主，也是最难传地址的一个：ability 没有可继承的环境变量，`param set debug.floom.drive` 在模拟器上返回 `errNum 1001`（`persist.` 同样不行）。最后用启动参数：`aa start … --ps floom_drive 127.0.0.1:7912` → `EntryAbility.onCreate` 的 `want.parameters` → `nativeApi.drive()` → `floom_harmony_drive` 存进静态量 → `drive_server()` 读它。绑定监听套接字要 `ohos.permission.INTERNET`。

设备证据（DevEco 模拟器）：`tree` 返回 6 行；`tap-label "Floom on OpenHarmony"` 后 hilog 出现 `FloomHarmony: tapped`；`tap-label "输入 CJK…"` 后 `native_text=true native_slot=Some(0)`，ArkTS 收到 `{"kind":"focus","slot":0}`；`type "hi"` 之后收到 `{"kind":"set",…,"value":"hi","selection":{"anchor":2,"focus":2}}` —— 这和 OHOS 自己的 IME 走的是同一条命令流，所以 `typed=true` 在这里比 Android 更硬。

**踩到的坑**：给 `floom_harmony_drive` 加 `#[unsafe(no_mangle)]` 时，把原来贴给 `floom_harmony_back` 的那行属性挤掉了，`back` 于是丢了 C 导出符号，HAP 链接报 `undefined symbol: floom_harmony_back`。Rust 里属性贴在下一个 item 上——插入函数要在属性行之前，不是之后。

## 20. 2026-12-01 账本改成引用驱动输出

P0-4 的退出判据是"每个 `gates/*.md` 行都引用一次被驱动的运行"。四份账本各加了一节「2026-12-01 驱动证据」：命令、输出、以及哪一行靠它成立，逐字抄的设备输出，不是重新描述。

能驱动的行：起得来 + 引脚（四平台都有 `tree` + `tap`/`tap-label`）、文本输入（`tap-label` → `native_text=true` → `type` → `tree` 里那一行的值）、Tab 焦点（`key tab` → `keyboard_nav=true` + `focused=…`）。

驱动表达不了的行留白写明：a11y 客户端的 `AXPress`、剪贴板、文件选择都不是"指针/键盘/文字"能表达的 op。要把这几行也变成驱动证据，得先给 `drive` 加 op，而不是把现有证据改写成看起来像驱动。

一个诚实的细节记在 Android 那节：`type "hi 汉"` 之后 `typed=false`，因为 Android 的字段值由 provider 每帧从 `EditText` 回读，回读经过一次"删除 + 插入"，所以"写进去的串逐字相等"不成立；值到了字段里（`tree` 的 `3|text_field|hi 汉|` 与 logcat 的 `text field text="hi 汉"`）是另一回事。

## 21. 2026-12-01 驱动补了三个 op：客户端按、剪贴板

账本里有三类行指针/键盘/文字都到不了：辅助技术的 `AXPress`、剪贴板、文件选择。以前它们的证据靠人眼 + 另一个脚本，重跑一次就要重学一遍工具。

补了两个（第三个留白，理由写在下面）：

- `press <label>`：不是点心，是把 `Activate` 投进后端那道客户端门（`Platform::push_accessibility_action` → `take_accessibility_actions` → `WidgetHost::activate`）。后端没这道门就返回 `false`，不许假装成功——Android 与 OpenHarmony 目前就是这么返回的，于是它们账本里那两行仍然写着"无驱动面"。
- `clipboard get` / `clipboard set <text>`：`Platform::clipboard()` 为 `None` 时输出 `clipboard=none`，与"剪贴板是空的"区分开。macOS 上 `clipboard set "driven text 汉字"` 之后宿主 shell 的 `pbpaste` 读到的就是它——进程内字符串不算。
- 文件选择**没补**：它要回答"面板弹出来了吗、选了哪个"，需要平台把对话结果回传给驱动，比前两个大，而且不想为了账本好看先做一个假的。

设备证据（macOS）：`floom drive --at 127.0.0.1:7915 press Alpha` → `pressed=true`，应用自己打印 `macfocus: alpha pressed`；`clipboard set` → `set=true`，`clipboard get` → `clipboard="driven text 汉字"`，`pbpaste` 同值。

**一个坑**：`cargo test --workspace` 并行跑时 `crates/system/floom-accuracy/tests/agent_bridge.rs` 偶发 `Io("Can't assign requested address (os error 49)")`——纯 `TcpStream::connect(127.0.0.1:port)` 也失败，但同一台机器上 python 立刻能连，重跑三次又全过。把改动 stash 掉在干净 HEAD 上也复现了，所以不是这次改出来的；`--test-threads=1` 必过。

## 22. 2026-12-02 驱动补了 `screenshot`：只能是自己保留的像素

`Presenter::capture()` 是可选方法，默认 `None`：软件 presenter 手里本来就有一块 RGBA8 缓冲，所以它能答；GPU presenter 的帧在设备上，要"事后拷一份"就等于再画一帧，而重画的图与用户看到的不一定一样——那样截图不配当证据，所以它答 `none` 并写进文档。

写 BMP 而不是 PNG：PNG 编码器是一个依赖，BMP 是五个头字段 + 每行倒序 + 4 字节对齐。BMP 里的透明按白底预乘展开（透明窗口的截图不该是黑的）。

证据：`cargo test -p floom-app --test drive` 7 passed，其中 `a_screenshot_is_the_pixels_the_presenter_kept` 断言文件以 `BM` 开头、头里的宽度与驱动报告的一致、像素不是一张白纸。

**没做的**：`screenshot` 在图形宿主（Vello + 窗口）上答 `none`。要让账本在真窗口里也能截，得给每个平台接系统截图（macOS `CGWindowListCreateImage`、Android `screencap`、OHOS `uitest screenCap`），那是三条平台路径，不是一条词汇表的事。

## 23. 2026-12-02 在真窗口上驱动：三个只有事件循环才暴露的缺陷

P0-4 的驱动通道此前只在无头 harness 里证明过。用 `/tmp/mactext`（窗口 360×240，两个原生文本框）接上 `floom drive` 之后，一次 `type` 的链路里露出三个缺陷，都是无头测试看不见的：

1. **字段编辑器的第二份文本**。NSTextField 进入编辑后真实文本在共享 field editor 里，provider 的 `text()` 读的就是它；而 `set_text` 只写 `stringValue`。于是驱动写入的值在下一帧被"读回来"当成一次删除编辑，覆盖掉刚写的内容——就是 `docs/api/drive.md` 里那条一直没查清的"AppKit 回灌"。现在 `set_text` 同时写两份。
2. **写进缓冲区不等于要求一帧**。`set_native_text_state` 置了 `content_dirty`，但事件驱动的 winit 循环只有窗口事件才去要帧，所以屏幕停在写入前的样子（语义树也停在上一帧）。`WinitClosureApp::about_to_wait` 现在在 `needs_frame()` 为真时主动 `request_frame`。
3. **线上格式吃掉空格**。`Request::parse` 先 `trim()` 再 `trim_start()`，`type " world"` 到宿主手里成了 `world`。现在只去行尾换行、只去一个分隔字符。

证据（同一次运行）：`floom drive --at 127.0.0.1:7928 tap-label "single line"` → `tapped=true`；`type "hello"` → `typed=true`，紧接着 `tree` 的标签行变成 `1|static_text|buffer: [hello] []|`，应用自己打印 `mactext: frame buffer = [hello] []`；再 `type " world"` 得到 `[hello world] []`；切到多行 `tap-label "multiline"` + 两次 `type` 得到 `3|text_field|line one and two|`。没有按键、没有鼠标，画面自己更新了。

测试：`crates/app/floom-app/tests/drive.rs` 的 `typing_reaches_a_field_the_os_owns` 现在断言 `driver.needs_frame()`；`crates/app/floom-app/tests/drive_server.rs::the_wire_keeps_every_space_a_person_could_type` 钉住空格规则。`cargo test -p floom-app -p floom-platform-desktop -p floom-renderer` 全绿。

## 24. 2026-12-02 版本承诺有了牙：一次 gate，三条规则

G2 之前的状态是"semver 面已经写在 `release-policy.md` 的表里，但破坏性变更的流程只是散文"。散文不会失败，所以它没有牙。现在三条规则各自有失败方式：

1. **版本和账本不能分家**。`Cargo.toml` 的 workspace 版本必须等于 `CHANGELOG.md` 最新的带日期标题；升了版本没写账、或写了账没升版本，都红（`fail: workspace version is 0.3.0 but the newest release heading is 0.2.0`）。
2. **破坏性变更必须带迁移**。`**Breaking:**` 条目所在的那一节必须有一个 `### Migration` 块；只标不写迁移，红（`fail: ## Unreleased lists a breaking change with no ### Migration block`）。
3. **废弃必须有日期，且不能在未来**。`#[deprecated(since = "…")]` 里的版本不得高于当前版本（把 `memo.rs` 的 `since = "0.2.0"` 改成 `9.9.9` 立刻红：`fail: … names a release newer than 0.2.0: 9.9.9`）。

`scripts/check-release-notes.sh` 实现这三条，进 `scripts/gate.sh` 作为 `release`（本地，因为全部是树里的文件），并写进 `scripts/gate-ci-map.txt`。当前树：`ok: 0.2.0 matches the newest release heading, 26 deprecations name shipped releases, no unmarked breaking change`。

第三条现在就有 26 个废弃项在引用它——它们从 `0.2.0` 起就标着"下一版删"。这个 gate 第一次把它们变成了"到点必须处理"的东西。

规则里也写明了这条 gate **查不到**什么：查不到"一次 API 改动到底有没有被标成 breaking"。那需要拿上一个发布做 public-API diff（`cargo public-api`），本树还没有；路线图 G2 行原文写了这一点，不假装 gate 比它实际更强。

## 25. 2026-12-02 G4 收口：把"文档先说"换成一条能红的门禁

`llms.txt` 里那条死链的真相不是"文件没了"，而是**名字写错**：文档写的是 `npm/@types/floom/index.d.ts`，仓库里的是 `npm/@types-floom/index.d.ts`（1097 行）。所以 898 行、`npm/` 目录不存在这类话也跟着错了三处（`docs/roadmap.md` 的 G4 行与风险表、`docs/ai-first.md` 第 4 条、`docs/developer-experience.md` 的 tsx 段），全部按当前树改掉。

光改字不改机制，下次还会错——`llms.txt` 是 agent 读的第一个文件，而且树里没有任何代码读它，写坏了不会有人报错。所以加了 `scripts/check-llms-links.sh`（门禁 `links`，本地）：同时校验两种写法，markdown 链接 `[text](path)` 和反引号里的仓库路径，跳过 URL、命令和 `{a,b}.rs` 这种简写。

先证明能红：往 `llms.txt` 追加一条 `[the npm types](npm/@types/floom/index.d.ts)` 与一个 `docs/gone.md`，得到

```
fail: llms.txt links to a path that does not exist: npm/@types/floom/index.d.ts
fail: llms.txt names a path that does not exist: docs/gone.md
```

删掉后 `ok: every path llms.txt names exists`。

这样 G4 就不只是"文件存在"，而是"文件里每一条都能打开"——判据从"有 llms.txt"变成"有 llms.txt 且它是对的"。

## 26. 2026-12-02 G10 收口：生态 crate 自己说出它要哪个 SDK

`crates/ecosystem` 是两个独立 workspace（`plugins/` 与 `floom-ui/`），所以 SDK 的构建**看不见**它们怎么依赖 SDK。`publish = false` 让"只写 `path`、不写 `version`"合法，于是漏了 25 条：`floom-plugin-camera` 一条（`floom-platform-android`），`floom-editor` 十条，`floom-ui` 十四条（含十二个 `[workspace.dependencies]` 条目）。版本文本已经是 `version.workspace = true` → `0.2.0`，缺的是**依赖那一侧**没写。

补法是一行一条 `, version = "0.2.0" }`，但真正的交付是 `scripts/check-ecosystem-versions.sh`（门禁 `ecosystem-versions`）：

1. 两个生态 workspace 的 `version` 必须等于 SDK 的，否则插件会报一个 SDK 从未有过的版本号；
2. 生态 crate 里每条 `path = "../../…"` 依赖都必须带版本，`example*/` 与 `vendor/` 豁免——前者是扔掉的示例，后者是 vendor fork，它们的版本号是上游的。

先证明能红：把 camera 那行的 `version` 删掉，`gate ecosystem-versions` 立刻 `FAIL`；恢复后 `ok: every ecosystem workspace is 0.2.0 and every path dependency into the SDK pins it`。

过程中踩了一个真坑：机械替换把 `[patch]` 里三个 vendor 入口（`floem-winit`、`floem-winit-core`、`dpi`）也钉成了 `0.2.0`，`cargo metadata` 立刻报 error: patch `dpi` version mismatch：patch location contains version 0.1.2, but patch definition requires ^0.2.0——这正是"版本书写在两处"会咬人的样子，也说明豁免 vendor 不是洁癖。

## 27. 2026-12-02 G9 收口：`#[ignore]` 不等于没跑

G9 那一行写着"GPU 像素测试仍 `#[ignore]`，剩：进 CI"。这句话把**标记**当成了**事实**：`#[ignore]` 只是说"默认 `cargo test` 不跑"，而真正决定跑不跑的是谁点名跑它。查过之后，三条证据都在：

- 本地门禁：`bash scripts/gate.sh gpu` → `gpu: compiled; 12 pixel tests ran and passed`（`scripts/gate.sh:508` 的 `gpu_check`，没有适配器时打印 `gpu: compiled; pixel tests skipped — no GPU adapter on this machine`，`FLOOM_REQUIRE_GPU=1` 时直接失败）。
- CI core：`GPU pixels on macos-latest` → `success`（`46842057691`），命令 `cargo test -p floom-renderer-vello --features gpu -- --ignored --test-threads=1`。
- CI platform：`GPU pixels on lavapipe` → `success`（`46842057592`），`VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.x86_64.json WGPU_BACKEND=vulkan` 跑同一批测试，于是这批证据不依赖某一块 GPU。

`crates/render/floom-renderer-vello/tests/gpu_pixels.rs` 的 12 条测试都是"墨迹在哪"，并且每条都带一个对照场景（`an_empty_scene_is_transparent_and_a_filled_rect_is_not` 里空场景必须全透明，否则后面的"有墨"断言毫无意义）。

**没有做的那一半**，说清楚而不是含糊过去：没有提交参考位图的逐像素对比。原因是适配器差异——Metal 与 lavapipe 的抗锯齿与半透明合成不完全一致，一份提交的位图会在另一台上假红，而假红的门禁会被关掉。属性断言（clipping 在边内、shadow 在矩形外、alpha 范围）是可移植的那一半；图像基线要等到有一个固定的参考后端（软件光栅器）再谈，那正是 `floom-renderer-software` 已经在 CI 里跑的东西。

## 28. 2026-12-02 G11 收口：第 4 档量出来了，顺带堵住一个静默通过

三档变四档要有一个真的能构建的 bundle。`examples/floom-window-software` 恰好就是它（`floom = { features = ["desktop", "renderer-software"] }`，CI 里由 `Linux app in a window (software renderer)` 跑着），于是第 4 档不是新造一个示例，而是把这个已有的示例纳入预算：

```
tier                          bytes     baseline      delta  budget
headless-floor               537560       537560    +0.0%   +10%
desktop-gpu                12803200     12803200    +0.0%   +10%
full-app                   13926784     13926784    +0.0%   +10%
desktop-software            6479208      6479208    +0.0%   +10%
```

顺带发现并修掉一个静默通过：`baseline_bytes == 0` 的档，`delta` 被算成 `0.0`，于是打印 `+0.0%`，读起来像通过。这正是 `resource-gate-needs-baseline` 记过的同一类错误。现在它打印

```
desktop-software            6479208            0  unmeasured   +10%

no baseline on this host (a size with nothing to compare against is not a pass):
  ? desktop-software: 6479208 B — run `bash scripts/check-size-budgets.sh --update` here
```

红证据：把 `desktop-software` 基线压到 5,000,000 → `x desktop-software: 6479208 B vs baseline 5000000 B = +29.6% (budget +10%)`，退出码 1。

Linux 基线（`floom-2-size-baseline-linux-x86_64.json`）里第 4 档以 0 列出并在 `note` 里写明原因：它是在 macOS 上测的，Linux 还没有人跑过 `--update`，所以 CI 会把它标成 `unmeasured` 而不是给一个编出来的数字。

## 29. 2026-12-02 G13 收口：真实 loop 里的帧成本，分两个数说

之前所有帧时间数字都来自无头 runner 或离屏渲染。"接真实 loop"要能在 winit + Metal 的循环里回答一个问题：**这一帧到底花了多久，花在哪**。做法是让 runner 自己计时，而不是在外面套一个秒表：

- `RunStats::frame_time`：`AppRunner::render` 里从 `WidgetHost::frame()` 之前到 `present` 之后的墙钟时间；
- `RunStats::paint_time`：其中宿主自己那半（布局 + 绘制 + 场景编码），`present` 之前取。

两个数缺一不可：只测后者会低估循环真实阻塞的时间，只测前者会看不出时间花在谁身上。测试 `a_frame_reports_its_paint_and_its_whole_cost` 断言两者都存在且 `paint <= frame`。

`examples/floom-window` 加了 `FLOOM2_FRAME_BUDGET=<n>`：跑满 n 帧后打印并退出，`scripts/probe-frame-budget.sh` 负责构建、detach 运行（GUI 应用会挂住终端）、等它那一行、打印：

```
adapter=Apple M4 Pro (Metal) frame-budget: frames=180 interval_median=16.65ms interval_p95=17.46ms frame_median=16.61ms frame_p95=17.44ms paint_median=0.05ms paint_p95=0.07ms
```

**诚实的读法**（写进 `docs/performance.md`）：`interval` 在 vsync 下就是刷新率，它证明这一帧装得下，不证明还有余量；`frame` 含 `present`，而 Metal 上 `present` 阻塞到 swap chain 给出 drawable，所以它几乎等于 `interval`，描述的是显示器不只是帧；`paint` 0.05 ms 说明 CPU 侧不是瓶颈。GPU 真正执行了多久当时仍要 timestamp query，presenter 不申请 device feature，所以不去叫它"GPU 时间"。（后续 P7 已接 `TIMESTAMP_QUERY`，离屏探针现在分别报 `gpu_pass_*` 与含 readback 的 `submit_to_readback_*`。）

没有阈值：单机毫秒数在下一台机器上就是假红。

## 30. 2026-12-03 清账：两套画廊合成一个，`persistence` 搬出宿主

两个例子在回答同一个问题。`examples/floom-showcase` 是「那一个应用」（七条路由，进体积门禁与 golden 脚本），`examples/floom-demo` 是 11.8k 行 / 98 个组件 × 三套设计系统的画廊——它有 8 个测试文件，CI 从来不跑，`cargo test -p floom-demo` 只有打算清理的人会想起来。留着两套，读者必须先知道哪套是「真的」。

现在画廊是 showcase 的 `/gallery` 路由：

- `examples/floom-showcase/src/gallery/`：`pages/`（六个分类，7.9k 行）、`ds.rs`、`props_sources.rs`、`shell.rs`（自己的左侧导航 + 详情面板）原样搬过来，模块引用从 `crate::x` 改成 `crate::gallery::x`，97 处 `include_str!` 多一层 `../`；
- 8 个测试文件搬进 `src/gallery/tests/`，因为 showcase 是 bin crate——画廊成了模块，`cargo test -p floom-showcase` 同时跑应用和 98 页的覆盖（53 个测试，23 秒）；
- `tools/gen.py` 搬到 showcase，只再生成 `ds.rs` / `props_sources.rs`；不再生成 `Cargo.toml`（清单属于应用），改为检查三套 kit 仍在清单里且 `features = ["full"]`；
- `AppRoute::Gallery`（`/gallery`，第 4 位）挂在 shell 的侧栏里，`--headless` 从 6 条路由变 7 条，`/gallery painted 293`。

顺带删掉一处真重复：`categories.rs` 原来每个分类都把 98 页再挂一遍，与 `pages.rs` 的 `every_page_mounts_and_paints` 是同一件事。分类测试真正的职责是「这个名字在 registry 里有没有页」，现在只做这件事。

同一批把 `crates/app/floom-app/src/persistence.rs`（459 行）搬成 `crates/core/floom-persistence`。它在仓库里**零消费者**——只有 `lib.rs` 的一行 re-export——而 `floom-plugin-prefs` 的 README 已经把 `floom-persistence` 当成一个独立 crate 来对比它的分工。文档承诺的名字现在真的存在，`floom_app::{FileStore, MemoryStore, RestorationSnapshot, ...}` 仍然可用。`services.rs`（382 行）留在原地：`runner.rs` 真的用它。`image_codec.rs`（62 行）也留着：`register_image_decoded` 用它。

## 31. 2026-12-03 G8 收口：webview 的 JS→Rust 早就在，只是没人去跑

`docs/roadmap.md` 的 G8 行一直挂着"剩：webview JS→Rust"。那句话是按 `floom-plugin-nativeview` 写的——那个 crate 的 `addScriptMessageHandler` 确实缺一个 ObjC handler，CHANGELOG 里记着"still missing: the JS ← Rust bridge"。后来能力换成了 `crates/ecosystem/plugins/floom-plugin-webview`，两个方向一起实现，而行没跟着改：**一行过期的差距描述，比没有描述更贵**，它会让人去写已经写过的代码。

代码侧的两个方向（macOS，`native/macos/floom_webview.m`）：

- JS→Rust：`:57` 的 `FloomScriptHandler : NSObject <WKScriptMessageHandler>`，`:69` `didReceiveScriptMessage:` 把 body 交给 `webview_handle_js_message(slot, body)`，`:289` 用 `addScriptMessageHandler:name:@"floomNative"` 注册，同时注入引导脚本 `window.floomNative = { postMessage: … }`；
- Rust→JS：`:524` `evaluateJavaScript` 调页面里的 `window.floomNative.onMessage(...)`，slot 跟着消息走，多参与者不会答错窗口。

运行时证据不需要点任何东西——示例页在 document start 之后自己发一条 ready：

```
$ cd crates/ecosystem/plugins && cargo run -p floom-plugin-webview --example webview_demo
web view placed, backing scale 2
loaded the built-in demo page
bridge ready — press the button in the window, or close it to quit.
js -> rust  [slot 1:0] {"type":"ready"}
rust -> js  {"type":"pong","echo":{"type":"ready"}}
```

第一行是 `WKScriptMessageHandler` 真的收到了浏览器的话，第二行是 `evaluateJavaScript` 把回答送回页面。**这条证据只覆盖 macOS**：iOS/Linux/Windows 的对应 handler 都写了（`native/ios/floom_webview.m:52`、`native/linux`、`native/windows`），但只有编译验证，没有各自的运行记录——G8 行里写明了这半边。

顺带把 `docs/roadmap.md` 的 G8 差距栏改成"iOS/Linux/Windows 只有编译证据"。


## 32. 2026-12-04 测试要言之有物：规则、门禁、人工清单

用户的要求是三句话：单测/联调要言之有物，目的和标准明确，不要为了 pass 而 pass；机器覆盖
不了的写成人工清单；CI 不要设长等待。已有的
[`.pi/skills/verification-budget/SKILL.md`](../.pi/skills/verification-budget/SKILL.md)
只管时间，这次补的是"值不值得写"。

**规则落在三处。** skill 新增第 2 节：一个测试只回答一个能被说出来的问题——*这段代码错了
它会不会红*；先让它红一次再看它绿；`is_ok()` 不是断言（你怕的 bug 正是返回 `Ok` 但字段
错）；同一条已被别的测试覆盖就删；"编译即证明"的文件写一行
`// compile-only: <只能靠编译回答的问题>`。四层职责也写清了：单测 <1 s、集成 <10 s、
真机循环 ≤10 min、人眼进清单——下两层的任何东西都不该进 per-push 的 job。

**门禁让它可执行，不只可读。** `scripts/check-test-assertions.sh`（gate
`tests-assert`，`scripts/gate-ci-map.txt` 里登记为 local）扫 527 个
`*/tests/*.rs`：要么有 `assert*!`，要么头 20 行有那行标记，否则点名失败。先证能红
（把 `crates/app/floom/tests/short_aliases.rs` 的标记改成普通注释 → exit 1 并点名该文件），
再让它绿。写这个检查时抓到一处真问题：`crates/frontend/floom-tsx/tests/create_template.rs`
只 `expect("must parse")`，空文档照样解析成功——补上"节点数不为零"的断言，因为这正是脚手架
会坏的形状。

**人工清单加了验收标准。** `docs/testing/manual-checks.md` 四列改为
目的 / 操作 / 验收标准 / 结果，讲清楚验收标准要同时写出"什么算通过"和"什么算不通过"，
结果列由跑的人填（附机型、系统、提交号）。

**CI 等待也是缺陷。** skill 第 6 节新增：workflow 和探针脚本里不许有固定间隔的 `sleep`，
要轮询条件并给上限（`scripts/probe-frame-budget.sh` 就等 20 s 一行日志，等不到 exit 2）；
贵的东西要预热而不是重建（共享 `CARGO_TARGET_DIR`、按 target 分键的 rust-cache，且 cache
key 不会被改写，改了路径就得换新 key——v2 就是这么来的）；按失败概率排 job 顺序，让坏
commit 死在第一分钟，而不是最后一个 job 之后。

## 33. 2026-12-04 抄 Exact 的 `verify`：`floom verify --host <host>`

竞品文档（`docs/competitors/expo-exact.md` §4）里"现在就抄"的第三条：一条命令验一个
app、一个 host。`floom verify` 原先只跑 fmt / check / test——答的是"源码是否自洽"，答不了
"这个 app 在这个宿主上有没有画出东西"。源码全绿而窗口空白，是它抓不到的那一类。

`floom verify <DIR> --host macos` 在三条 source 步骤之后真的把 app 跑起来
（`FLOOM_DRIVE=127.0.0.1:0`，从 stderr 的 `floom: driving on <addr>` 读端口，端口不写死），
用驱动问三件事，任一失败则非零退出：

| 检查 | 问的是 | 第一次真跑的结果 |
|---|---|---|
| `settles` | `settle` 在 8 帧上限内停下——app 会静止，不是每帧都要重画 | PASS, 1 frame |
| `tree-non-empty` | 至少有一个语义节点——它真的画了东西 | PASS, 3 nodes |
| `controls-are-named` | button / text_field / link 等控件都有非空 label（`static_text` 不算） | PASS |

报告写 `verify-report.json`（host、commit、每条检查），证据会过期，所以先记下"哪个提交、
哪台宿主"。`--host` 只接受本机桌面宿主；手机/模拟器仍是 `docs/testing/manual-checks.md`
的行。实现在 `crates/app/floom-cli/src/host_verify.rs`，与 `floom drive` 共用
`crates/app/floom-cli/src/drive.rs` 的 `ask`。

两处调试教训：app 的通告走 `eprintln!`（stderr），最初只读 stdout 于是 45 秒超时；桌面
presenter 的 `capture()` 返回 `None`，所以 `screenshot` 检查先删掉而不是写一条必然 FAIL 的
空检查——等桌面截图落地再补。纯逻辑（控件命名检查、JSON 转义、report.ok）有 3 个单测。

**本地的 Ohm 工具链**：按用户要求装了 Ohm（`ohm-1.100.0-18`，rustup 工具链 `ohm`）。
`cargo +ohm` 在本机不通（`~/.cargo/bin/cargo` 是指向 stable 的符号链接而不是 rustup 代理），
而 `rustup run ohm cargo` 还会找到 stable 的 `rustc` 并报 ``the option `Z` is only accepted
on the nightly compiler``；可用写法是
`OHM_BIN=$(dirname "$(rustup which --toolchain ohm rustc)"); PATH="$OHM_BIN:$PATH" cargo ...`，
清理用 `cargo gc`。它只是本地迭代用的实验分支，gate / CI / 发布证据仍用 1.99.1。


## 34. 2026-12-04 证据会过期：`receipt` 与 `fresh-build`

竞品 Exact 的"证据会过期"和"不驱动过期的构建"落成了可执行的两半：

- 驱动词汇表新增 `receipt`（`crates/app/floom-app/src/drive/server.rs`）：回答正在运行的
  可执行文件 `mtime_ns`、路径和大小（`receipt=mtime_ns=<u128> exe=<路径> bytes=<大小>`）。
  它是"这个构建是什么时候链接的"，不是"源码是什么时候改的"——源码树只有知道 `DIR`
  的一侧才看得见，所以比较留给 CLI，不在应用里假装知道。
- `floom verify --host` 每次先问 `receipt`，再扫 app 目录里最新的源文件（`rs/toml/tsx/ts/ets`
  及原生源扩展，跳过 `target`/`.git`/`node_modules`/`build` 和 `verify-report.json`
  输出），新增检查 `fresh-build`：二进制 mtime 早于最新源码就算失败，并提示重跑
  `cargo build` 与 `floom verify`。`verify-report.json` 现在带 `build_mtime_ns` 与
  `source_mtime_ns`，连同 `host`、`commit` 一起回答"哪次构建、哪台宿主、哪个提交"。

这一节没跑 CI / 全量测试（按用户要求），只在收尾时一次性跑了 fmt、clippy、两个包的
单测和一次真的 `/tmp/verifyapp` `--host macos` 验证。

## 35. 2026-12-17 GPU presenter 读回最后一帧，`floom verify` 接上截图检查

此前 `Presenter::capture()` 是 `&self` 且只有软件 presenter 实现，GPU 后端答 `None`，所以 `floom verify --host` 没有截图检查。
现在把捕获改成 `&mut self`（GPU 读回是真实代价，由调用方决定是否付），`VelloGpuPresenter` 给自己的 target texture 加
`COPY_SRC`，`capture()` 把上一帧纹理复制到 staging buffer 再读回 RGBA，复用 `rasterize_offscreen` 的 256 字节行对齐
读回逻辑；软件 presenter 仍直接返回 CPU 缓冲。没有呈现过帧（`stats.frames == 0`）或没有 surface 时仍答 `None`。

`host_verify` 新增 `frame-has-content`：调用 `screenshot <app dir>/verify-shot.bmp`，解析 `shot=WxH`，按 24-bit BMP
的行填充检查至少一个像素与背景不同；`shot=none`、读不到文件或全空白都明确失败。报告通过时把 `verify-shot.bmp`
记入 `artifacts`。`host_verify` 单测覆盖回复解析、空白帧失败、有墨迹通过、奇数宽度行填充不算墨迹与坏文件。
验证：`cargo test -p floom-cli host_verify` 8 passed，`cargo test -p floom-app --test drive` 7 passed，
`cargo clippy -p floom-renderer-vello -p floom-renderer-software -p floom-app -p floom-cli --all-targets -- -D warnings` 通过；
真机 macOS `/tmp/verifyapp` 上 `floom verify --host macos` 全过：`frame-has-content 720x480 BMP, 7226 pixel(s) differ from the background`。

## 36. 2026-12-18 驱动增加逻辑时钟 `clock`

`Driver` 现在能推进 `WidgetHost` 的动画时钟：`clock(seconds)` 调 `tick_animations(seconds)`，再请求并泵一帧，返回推进后的时钟；`clock_now()` 只读，不渲染。服务端词汇表加 `clock`（无参数读时钟，带非负有限秒数推进并渲染），CLI usage 同步，线格式拒绝负数/非数字。
测试：`cargo test -p floom-app --test drive --test drive_server clock` 两个测试通过（`clock_advances_animations_without_waiting_for_frames` 验证 1 秒淡出在 0.25 秒时未结束、再跳 2 秒后停在 0；`the_wire_carries_the_logical_clock` 验证读/推进/解析）。`docs/api/drive.md` 更新词汇表与限制说明。

## 37. 2026-12-18 提交 §35–36 已验证改动（循环 M0）

将 screenshot 回读、`verify --host` 的 `frame-has-content` 与驱动 `clock` 提交为 `91e2bfd3`。
提交前在 Rust 1.99.1 下重跑验证：`cargo fmt --all --check`、`cargo test -p floom-app --test drive --test drive_server`（8+9 passed）、`cargo test -p floom-cli`（130 passed）、`cargo clippy -p floom-app -p floom-cli -p floom-renderer-software -p floom-renderer-vello -p floom-renderer --all-targets -- -D warnings` 均通过。


## 38. 2026-12-18 驱动增加 `perf`：帧数与最后一帧耗时

`Driver::perf()` 从 `RunStats` 取 `frames`、`frame_time`、`paint_time`（毫秒）；线格式 `perf` 回答 `frames=<n> frame_ms=<ms|none> paint_ms=<ms|none>`，没有帧时两项为 `none`。CLI usage 同步。
测试：`cargo test -p floom-app --test drive --test drive_server`（9+10 passed）覆盖无帧/有帧路径与帧数随请求帧增加；`docs/api/drive.md` 更新词汇表、示例与限制。`cargo clippy -p floom-app -p floom-cli --all-targets -- -D warnings` 通过。

## 39. 2026-12-18 CLI 嵌入代理技能与错误参考（循环 M2）

`floom-cli` 现在随包提供 `floom skill` 与 `floom errors`：前者输出 `crates/app/floom-cli/skills/floom/SKILL.md`（列出 create/run/verify/drive/doctor 的闭环流程），后者输出 `docs/errors.md`（常见失败原因、下一步与退出码约定）。`floom` 的所有失败输出在 `error:` 后追加 `run \`floom errors\` for causes and next steps`，doctor/verify 的启动与报告错误同样走这条路径；usage 与 `--help` 列出两个资源命令。`docs/developer-experience.md` 与 `llms.txt` 同步链接。

验证：`cargo test -p floom-cli` 133 passed（含 `resource_tests` 3 项：随包资源可读、失败行带错误参考提示、usage 列出命令）；`cargo fmt --all --check`、`./scripts/check-llms-links.sh` 通过。

## 40. 2026-12-18 公开 API 快照门禁（循环 M3）

新增 `scripts/check-public-api.sh`：对 7 个锁定 crate（`floom` 门面根/`prelude`/`advanced`/`reactive`/`platform`，以及 `floom-core`、`floom-widgets`、`floom-renderer`、`floom-platform`、`floom-native`、`floom-app`）运行 `cargo doc --no-deps`，把 rustdoc 中的公开模块、条目声明、固有方法和 trait 成员规范化后与 `docs/public-api-baseline.txt`（3049 条）逐条比较；增、删或签名变化都会失败并列出差异，只有显式 `./scripts/check-public-api.sh --update` 才能刷新基线。它只证明文档投影的公开面变化，不证明布局/ABI 或运行时行为。

已接入 `scripts/gate.sh`（`public-api`，local 检查）、`scripts/gate-ci-map.txt` 和 `--list`，并在 `docs/release-policy.md` 与 `docs/roadmap.md` 说明与更新 G2 状态。

验证：`./scripts/check-public-api.sh` → `ok: 3049 public API entries match ...`；临时把 `crates/app/floom/src/lib.rs` 的 `pub fn run` 改名为 `pub fn run_renamed`，脚本 exit 1 并报告 `1 removed/changed, 1 added`，恢复后再次通过；`./scripts/gate.sh public-api parity` 通过（2 passed）；`cargo fmt --all --check` 通过。


## 41. 2026-12-18 GPU timestamp 探针（循环 M4）

`VelloGpuPresenter` 现在在设备支持 `Features::TIMESTAMP_QUERY` 时给每帧的 Vello 提交前后各写一个 1×1 timestamp pass，并把 **GPU pass 时间**（两个 stamp 之间）与 **submit→readback 墙钟时间**分开报告；`GpuFrameTiming` 随 `render_offscreen_scaled_timed` 返回，探针打印 `gpu_pass_median/p95/worst` 与 `submit_to_readback_median/p95/worst`。不支持时 `gpu_pass_ms` / `gpu_pass_*` 为 `none`，行内写 `timestamps=unavailable`。Metal 上 end pass 提交后必须先 `poll` 等完成再 resolve，否则可能读到 0 或上一帧的值；`gpu_pass_*` 因此包含两次极小 timestamp pass 与这次等待，不是裸 kernel 时间。

本机探针（`./scripts/probe-gpu-time.sh`）：`gpu_pass_median=4.67ms gpu_pass_p95=5.50ms`，同轮 `submit_to_readback_median=7.53ms submit_to_readback_p95=8.82ms`；显存 `167.5MiB`，30 帧 delta `+0.00MiB`。`cargo test -p floom-renderer-vello --features gpu --test gpu_time`、`cargo fmt --all -- --check`、`cargo clippy -p floom-renderer-vello --features gpu --tests -- -D warnings` 通过；`docs/performance.md` P7/测量口径与版本表已更新。

## 42. 2026-12-18 代理工件默认目录（循环 M5）

`floom run`、`floom test`、`floom verify`、`floom check`、`floom snapshot` 现在每次启动先把 `<app>/target/floom-artifacts/<包名或 TSX 文件名>/` 清空并重建，把绝对路径作为 `FLOOM_ARTIFACT_DIR` 传给子进程；`--artifact-dir <PATH>` 可覆盖目录，`--no-artifacts` 不清理、不创建、并从子进程环境移除该变量。CLI 自己失败时把 `command.txt` 与 `stdout.log`/`stderr.log` 写到该目录；`AgentSession::new` 默认读取该环境变量写 `failure-NN/`，`assert_pixels` 失败把 `<name>-actual.png` 写到该目录（未设置时仍在 golden 旁），`verify --host` 把 `verify-report.json`/`verify-shot.bmp` 写进去（`--no-artifacts` 时报告只打印，临时 BMP 用完即删）。实现位于 `crates/app/floom-cli/src/artifacts.rs`、`main.rs`、`run_app.rs`、`host_verify.rs` 及上面两个现有记录器；文档同步 `docs/ai-first.md`、`docs/errors.md`、`docs/api/drive.md`、`docs/developer-experience.md`。

验证：`cargo test -p floom-cli -p floom-snapshot -p floom-accuracy --offline` 通过（floom-cli 136 单元 + 3 端到端，snapshot 17 单元 + 3 pixel golden，accuracy 全套）；`cargo fmt --all --check`、`cargo clippy -p floom-cli -p floom-snapshot -p floom-accuracy --all-targets --offline -- -D warnings` 通过。端到端测试在临时离线 Cargo 工程上验证默认清理、覆盖、`--no-artifacts`（含清除继承的环境变量）与失败日志落盘。

## 43. 2026-12-18 Devtools 真实窗口 trace 与 Style 计算值（循环 M6）

`Profiler` 的默认时钟改为单调的 `Instant` 起点（此前每次读数新建 `Instant`，耗时恒为零），时间线固定保留最近 240 帧；`FrameTiming` 拆成 `frame`/`paint`/`present`，`AppRunner::set_frame_observer` 在每次真实渲染后回调，`floom` 的桌面循环把它接到 devtools 的 `Performance` 页（`Paint`、`Present` 两个阶段及每帧总时长）。`DevtoolsPanel` 现在在面板打开期间根据树/Style 变化重建行（用 generation key 重挂载，避免复用旧闭包），并避免在 `Performance` 页刷新行时自己触发无限重绘。Style 页输出计算后的 `background`/`color`/`font-size`/`padding`/`radius`/`border-color`/`elevation` 值；桌面 accessibility 适配器同时补上根节点与分离 overlay 根，真实窗口的 devtools overlay 可被发布。

验证：`cargo test -p floom-devtools -p floom-app -p floom -p floom-accessibility`、`cargo test -p floom-platform-desktop accessibility`、`cargo clippy -p floom-devtools -p floom-app -p floom -p floom-accessibility -p floom-platform-desktop --all-targets -- -D warnings`、`cargo fmt --all --check`、`./scripts/check-public-api.sh`（3052 条，含 `FrameTiming`/`set_frame_observer` 迁移说明）均通过。新增覆盖：profiler 默认时钟非零与严格递增时间线索引、`host_measured_frames_use_the_same_bounded_timeline`、panel 计算值渲染、真实窗口 `frame`/`paint`/`present` 行。

真机 macOS（`FLOOM_DRIVE=127.0.0.1:7914 target/debug/floom-showcase`，F12 打开，`floom drive tree`）：Performance 页观察到 `frame 10 0.92 ms ok` / `paint 0.91 ms` / `present 0.01 ms`，以及超预算行 `frame 9 27.66 ms OVER` / `paint 19.99 ms` / `present 7.67 ms`；Style 页选中卡片按钮后读出 `background #2B6CB0@255`、`color`（白色）、`font-size 14`、`radius 6`、`padding 16`、`border-color #E1E5EB@255`。截图临时保存在 `/tmp/floom-m6-style.png`（未入库）。


## 44. 2026-12-18 `floom verify --host` 真实交互检查（循环 M7）

`host_verify.rs` 在 `tree` 非空与控件命名之后新增 `interaction`：选第一个具名且动作带 `activate` 的节点，先问 `perf` 记帧数，再走和辅助客户端相同的 `press <label>` 门；没有带 `activate` 的控件或激活控件无 label 会明确失败（不静默通过）。要求 `pressed=true`，随后依次 `settle`、`perf`、`tree` 都仍应答，detail 记录目标节点（index/role/label）、交互前后帧数、settle 帧数和交互后的 tree 节点数；`settle` 达到 8 帧上限时作为动画帧数记录而不是失败（真实按钮激活可能还在动画中）。另加 `process-still-running` 在交互后检查 launched child 未退出，`frame-has-content` 截图发生在交互之后，证明选择后的帧仍有内容。

fake-host 单元测试（127.0.0.1:0 临时 TCP server）覆盖成功路径与请求序列 `perf → press Open → settle → perf → tree`、拒绝激活 `pressed=false`、无 activate 控件/无 label、交互后空 tree，以及 settle 到 8 帧仍通过并记录帧数。`cargo test -p floom-cli host_verify --quiet` → 12 passed（含 4 个新交互测试）；`cargo fmt --all --check` 通过。

真实 macOS 窗口验证（`/tmp/verifyapp`，`target/debug/floom verify --host macos`）全过：
`PASS fresh-build`、`PASS settles`、`PASS tree-non-empty 3 node(s)`、`PASS controls-are-named`、`PASS interaction activated node 2 button "Increment"; frames 2 -> 4; settle 8 frame(s); tree still 3 node(s)`、`PASS process-still-running`、`PASS frame-has-content 720x480 BMP, 7159 pixel(s) differ from the background`。报告写入默认工件目录的 `verify-report.json`，截图同目录 `verify-shot.bmp`。


## 45. 2026-12-18 1.0 交付收尾（循环 M8）

在 `docs/release-policy.md` 定下分布名 **`floom-gui`**：Rust 导入/公开 crate 名保持 `floom`（`use floom::...` 不变），发布时 facade 用 `[package] name = "floom-gui"` + `[lib] name = "floom"`；不采用已被源码/生态占用的 `floem`，`floom-ui` 留给设计系统生态。`docs/vision.md` 增补 2026-12-18 1.0 收尾快照并把旧六维评估标为历史；`docs/roadmap.md` 逐项关闭 `必达` 项（G1/G12 写为 1.0 范围关闭，G13 记录 timestamp；设备缺口继续逐条记在 `docs/gates/*.md`），P0-2/P0-4 更新到三桌面 CI、iOS 模拟器 smoke、四宿主 drive 的真实状态。`README.md` 徽章与平台声明同步。

验证：`cargo test -p floom --test docs_parity --quiet` 7 passed；`cargo fmt --all --check` 通过。`platform.rs` 的 `mod tests` 移到文件末尾以消除 `clippy::items_after_test_module`（`bind_drive_desktop`/`drive_server` 在测试后触发）。完整 `./scripts/gate.sh`（Rust 1.99.1）：

```
gate: Darwin arm64, 2026-12-18 22:07

PASS  fmt / clippy / test / ecosystem / doc / gpu / arch / probe / plugins /
      plugin-template / plugin-facades / android / ios / windows / linux /
      ohos / golden / size / resources / components / style / module-paths /
      gates / tests-assert / release / public-api / links /
      ecosystem-versions / parity
      gpu: compiled; 12 pixel tests ran and passed
gate: 29 passed, 0 skipped, 0 failed
```

G5/G6/G7 为 1.0.x 项，1.0 后继续；非 Metal GPU 时间与跨机阈值按 `docs/roadmap.md`/`docs/performance.md` 的记录范围不设硬门禁。

## 46. 2026-12-19 Phase 3 — Agent Governance

新增 `docs/agent-governance.md`（前置读取、真实生产路径测试、Rustdoc Examples、设计系统边界），并把验证预算 skill 的入口接到它。门禁新增 `dependencies`（facade 默认图为 `[]`，默认图禁止 devtools/hot-reload/snapshot/testkit/accuracy/mcp/cli 与具体后端；`floom-ui` 设计系统不得依赖后端或工具 crate；保留 `floom-inspector` 公开协议例外）、`platform-evidence`（六份平台账本 1..8 项、状态值、非空证据；修复 `ios.md` 第 7 项缺列与 `ohos.md` 第 8 项未转义 `|`）、`rustdoc-examples`（facade `--all-features` 文档测试）。`governance` 增加 MIT license 检查，补齐 `floom_testing` 的 `license.workspace = true`。

验证：`scripts/gate.sh fmt governance dependencies rustdoc-examples platform-evidence gates links tests-assert release parity` → 10 passed；`cargo test -p floom --test docs_parity --offline --quiet` → 7 passed；三个新门禁分别做过可红变异验证后恢复。报告见 `docs/audits/2026-12-phase3-agent-governance.md`。Phase 4/5 未标记完成。

## 47. 2026-12-19 Phase 4 — 独立 DevTools

在保留既有 `floom-inspector` 1.0 协议和应用内 `DevtoolsPanel` 的前提下，新增 `HostAdapter`/`SnapshotHost`/`ConsoleLog`、回环 HTTP `TcpTransport`（独立 `HttpServer` 生命周期）与内嵌原生 HTML/CSS/JS 前端（Elements、Styles、Layout、Screenshot、Console、Performance Timeline；含 Dock/Undock 和 Open Window）。协议增加可序列化的 `ConsoleSnapshot`、`ScreenshotSnapshot`（原始 RGBA，画布由前端绘制）；`/api/snapshots` 与各字段端点返回 `null` 表示宿主未发布，不伪造快照。实现不新增 crate、不新增依赖，不进入 facade 默认依赖图；现有面板保留为默认可选路径。架构决定记录于 `docs/adr/0003-standalone-devtools-transport.md`，接口与限制见 `docs/api/standalone-devtools.md`。

验证：`cargo test -p floom-inspector -p floom-devtools --offline`（floom-inspector 11 protocol；floom-devtools 109 tests，含 4 个真实 loopback HTTP/snapshot 生命周期测试）；`cargo clippy -p floom-inspector -p floom-devtools --all-targets --offline -- -D warnings`；`cargo test -p floom --test docs_parity --offline --quiet`（7 passed）；`cargo check -p floom --all-features --offline`；`bash scripts/check-size-budgets.sh`（budget 内）；`bash scripts/gate.sh fmt dependencies module-paths tests-assert links parity gates release public-api arch`（10 passed）。浏览器端点击/画布实际渲染与真实应用帧循环接线尚未验证，见 Phase 4 审计报告的未验证事项；Phase 5 尚未开始。

## 48. 2026-12-19 Phase 5 — Component Gallery

新增 L8 开发工具 crate `floom-gallery`（不进入 facade 默认图）：真实 Material/Cupertino/Fluent 组件 fixture（Button、Text、TextInput、Checkbox、Card、List）、可编辑属性/主题/设计系统/缩放/渲染器、确定性软件 Preview Host、PNG 导出、六个 PNG Golden，以及独立 loopback HTTP UI/API。`PreviewRenderer::Web` 复用既有 `WebPresenter`，不可绘制效果写入 diagnostics 而不近似；`floom-testkit` 增加确定性字体配置但不改变普通 `TestApp::new` 行为。架构决定见 `docs/adr/0004-component-gallery-preview-host.md`，接口与限制见 `docs/api/component-gallery.md`。

验证：`cargo test -p floom-gallery -p floom-testkit --offline`（gallery 8 + testkit 11 集成与 1 doctest）；`cargo clippy -p floom-gallery -p floom-testkit --all-targets --offline -- -D warnings`；`cargo test -p floom --test docs_parity --offline --quiet`（7）；`bash scripts/check-architecture-deps.sh`、`python3 scripts/check-dependency-policy.py`、`python3 scripts/check-workspace-governance.py`；`bash scripts/check-size-budgets.sh`（四档预算内）；完整 `bash scripts/gate.sh` 33 passed。headless Chrome 已验证页面加载、目录 fetch 与默认 Button canvas 渲染（脚本化点击与真实 WebGL 未验证），见 `docs/audits/2026-12-phase5-component-gallery.md`。

## 49. 2026-12-19 Phase 4 收尾 — 真实应用接线、认证与 CLI

补齐 §47 的未完成项：`run_desktop_with_devtools` 现在在 `FLOOM_DEVTOOLS=1`（或 `HOST:PORT`）时绑定回环 HTTP 会话，逐帧发布真实 tree/style/layout/scene/performance、presenter 截图、控制台事件和 frame id；未设置环境变量时不打开 socket。传输新增随机 bearer token 与会话 ID、loopback Origin 校验、`X-Floom-Protocol` 版本检查（不兼容明确 400/426）、`since=` 增量快照（保留 64 帧变更掩码）、请求头上限和有界并发 worker（默认 8，超限 503）。零依赖 `floom devtools` CLI 可校验会话、打印帧/已发布字段、明确报告未授权/协议不兼容/应用已关闭，并支持 `--open` 打开独立前端；`docs/adr/0003`、`docs/api/standalone-devtools.md`、架构与开发者体验文档同步更新。无新增 crate，复用已锁定的 `getrandom 0.3` 生成 token。

验证：`cargo fmt --all --check`；`cargo clippy -p floom-inspector -p floom-devtools -p floom --features floom/devtools --all-targets --offline -- -D warnings`；`cargo clippy -p floom-cli --all-targets --offline -- -D warnings`；`cargo test -p floom-devtools -p floom-inspector -p floom-cli --offline`（CLI 144+3、devtools 106、inspector 11）；`cargo test -p floom --features devtools --offline`；架构/依赖/治理与体积预算脚本及完整 `./scripts/gate.sh`（33 passed, 0 skipped, 0 failed）均通过。真实 macOS `FLOOM_DEVTOOLS=127.0.0.1:0 target/debug/floom-showcase` 会话经 CLI 读到 48 节点树、126 行场景与 2360x1640 RGBA 截图，未授权 401、错误 token、协议 2.0 和应用关闭均有明确错误。浏览器点击/PNG 导出未在本轮手工点验，详见更新后的 `docs/audits/2026-12-phase4-standalone-devtools.md`。
