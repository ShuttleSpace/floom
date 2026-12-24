<!-- SPDX-License-Identifier: MIT -->
<!-- SPDX-FileCopyrightText: The Floem Authors -->
# TextInput 的原生适配：SDK API

状态：**已实现**；provider 有 OpenHarmony、Android、iOS、macOS 四个，其他平台继续使用自绘 fallback。

## 目标

不新增控件类型；直接把现有 `floom_widgets::TextInput` 变成“有 native provider 时由 OS 控件承担编辑，没有时继续自绘 fallback”的统一控件。

业务代码仍然写：

```rust
use floom::prelude::*;

TextInput::new(text.clone())
    .placeholder("输入 CJK…")
    .multiline(false)
    .on_change(|value| { /* 新完整值 */ })
```

- API 符号、共享 buffer、`on_change(String)` 全部保持原样；只新增 `.multiline(bool)`。
- 单行、多行、滚动、裁剪、光标可见性、emoji、长按菜单由平台原生控件提供。
- Rust 侧只描述“当前文本、选区、placeholder、是否多行”，接收“哪一段被什么文本替换”的 range edit。
- 没有原生 provider 的平台退回现有 framework-painted `TextInput`，业务代码不写平台分支。

## 为什么不另建控件或第二套桥

仓库里已经有 `NativeViewKind::TextInput`、`NativeSurface`、`NativeViewProvider`、`WidgetHost::register_native_provider`：地图、视频、Web 视图这些“OS 自己画”的组件都走这条 seam。文本输入是同一种组件，只是它需要额外两件事：

1. host → provider 的文本状态（当前值、选区、placeholder、单行/多行）；
2. provider → host 的 range edit 事件。

所以本方案是**让现有 `TextInput` 接入并加深现有 native-view 模块**，不新建 `NativeTextInput`、`TextInputSession`、方法通道或第二套插件协议。删除这个模块后，这些复杂度会重新散落到每个平台的应用外壳里；它值得成为一个模块。

## 公共 API（对调用者的变化）

`floom_widgets::TextInput` 仍是唯一对外文本输入控件，prelude 不变。

```rust
impl TextInput {
    pub fn new(buffer: SharedBuffer) -> Self;
    pub fn with_text(text: impl Into<String>) -> Self;
    pub fn placeholder(self, text: impl Into<String>) -> Self;
    pub fn style(self, style: TextInputStyle) -> Self;
    pub fn on_change(self, callback: impl Fn(String) + Send + Sync + 'static) -> Self;

    // 新增：传给原生控件的配置；无 provider 的 fallback 仍按现有单行逻辑绘制。
    pub fn multiline(self, enabled: bool) -> Self;
}
```

`on_change` 仍收到新的完整字符串，由 host 应用 provider 的 range edit 后走现有 buffer 比较路径触发；不暴露 range 类型给业务层。这样现有调用点不用改。

## widget → provider 状态

扩展 `floom_core::NativeRequest`，加一个可选字段：

```rust
pub struct NativeRequest {
    pub kind: NativeViewKind,
    pub modes: &'static [NativeCompositionMode],
    pub input: InputMode,
    pub key: u64,
    pub text: Option<NativeTextState>,
}

pub struct NativeTextState {
    pub value: String,
    pub selection: TextSelection,
    pub placeholder: String,
    pub multiline: bool,
    pub enabled: bool,
}

pub struct TextSelection {
    pub anchor: usize, // UTF-8 byte offset
    pub focus: usize,  // UTF-8 byte offset
}
```

`TextInput::update` 每帧重新声明 `NativeRequest::new(NativeViewKind::TextInput).with_text(...)`，和 `NativeSurface` 一样由 host 做幂等处理。host 若 grant，则 widget 不画自己的文本和 caret，避免双画；若 refuse，则走原来的 paint 路径。

偏移量统一为 **UTF-8 byte offset**，且必须落在字符/字形簇边界。平台适配器负责把 ArkUI 的 UTF-16 offset、Android 的 Java char offset 等转换过来；emoji 的删除范围必须覆盖整个字形簇，不能只删半个代理对。

## provider → widget 事件

扩展 `floom_native::NativeViewProvider`，不新增独立 trait：

```rust
fn set_text_input(&mut self, slot: NativeSlot, state: &NativeTextState) {}
fn take_text_edits(&mut self, slot: NativeSlot) -> Vec<TextEdit> { Vec::new() }
```

`NativeCapabilities` 增加 `text_input: bool`。注册 `NativeViewKind::TextInput` 时若该位为 false，host 拒绝 grant。`apply` 仍只负责 rect/clip/scale/visible/z/input/mode，文本状态走独立方法，避免把字符串塞进每帧几何状态。

```rust
pub struct TextEdit {
    pub range: Range<usize>, // UTF-8 byte offsets in the previous value
    pub insert: String,
    pub selection: TextSelection,
}
```

host 每帧：

1. 对已 grant 的 TextInput participant 调 `set_text_input`；
2. 在 runner 取 native captures 的同时，按 participant 的 slot 逐个 `take_text_edits(slot)`；
3. 校验 offset 边界，把 range edit 应用到共享 buffer，更新 caret，标脏；
4. `TextInput::update` 发现 buffer 变化后触发原有 `on_change(String)`；
5. 原生 participant focus 时，host 的 framework IME 让位，不再把整段 `ImeCommit` 当字符插入。

**slot 为什么是 drain 的入参，而不是 `TextEdit` 的字段。** 人手点原生字段时，ArkUI 自己拿到焦点，Floom 侧的
`native_focus` 仍是 `None`；host 若用“当前聚焦字段”去猜 buffer，这条 edit 会被丢掉（release 下是静默 no-op）。
`TextEdit` 保持只描述“哪段文本被替换成什么”，由 `take_text_edits(slot)` 把“哪个字段”问清楚，
和 `set_text_input(slot, …)` 对称。实现上 `NativeProviderRegistry::take_text_edits(slot)` 只向拥有该 slot 的
provider 取，OHOS provider 的全局队列按 slot 过滤，其他字段的 edit 留在队列里等下一帧。

## OHOS 适配器（第一版唯一新增平台适配器）

- Rust 侧：`floom-platform-harmony` 提供实现 `NativeViewProvider` 的 text-input provider；N-API 负责 create/destroy/apply/focus/blur/set_text，接收 ArkTS 回传的 `TextEdit`。
- ArkTS 侧：把当前 demo 里的两个硬编码控件抽成可复用的宿主组件（例如 `FloomNativeTextHost`），按 slot 绑定 `TextInput` / `TextArea`，按 `NativeState` 定位，按 `NativeTextState` 更新值。
- onChange 不再转发整段字符串；使用 ArkUI `TextChangeOptions.oldContent/rangeBefore/rangeAfter`（API 15+）或 insert/delete 回调，计算并回传 `TextEdit`。
- UTF-16 → UTF-8 的换算必须落在“≤ offset 的最大字符边界”上：把边界算成上一个字符的起点会让每个 range 左移一位（插入变成前插、删除删错字符）。`Index.ets` 的 `codePointOffset` 就是这条规则，别再写成 `if (next >= offset) return units`。
- demo 只做 provider 注册和展示，不再自己决定怎么放输入框。

C plugin ABI v1 本版不改：外部 C provider 暂时不能提供 TextInput；Rust provider 和 OHOS N-API 适配器可以先落地。C ABI 扩展另开一次变更。

## Android 适配器（第二个平台）

- Rust 侧：`floom-platform-android` 的 `AndroidTextProvider` 实现 `NativeViewProvider`；每个 slot 一个 `EditText`，由 JNI 建、放、配、写、读。文本与选区由 Java 侧 `TextWatcher` 抄进 volatile 字段，Rust 线程只读字段，不碰 view。
- Java 侧：`crates/platform/floom-platform-android/android/src/main/java/dev/floom/android/FloomTextField.java`，由 `scripts/build-apk.sh` 自动编译进 `classes.dex`（`scripts/android-plugin-modules.py` 会扫描依赖闭包里带 `android/src/main/java` 的 crate），所以任何链接该平台 crate 的应用都自带这一半，不需要上层写 Java。
- 为什么是一个窗口装所有输入框：Floom 的 Android surface 就是 `NativeActivity` 的窗口 surface，渲染器直接画进去，兄弟 `View` 会撕裂；`TYPE_APPLICATION_PANEL` 子窗口是唯一能叠在上面的位置。而输入法跟着“有焦点的窗口”走，子窗口被点击不会把焦点抢回来——每个输入框一个窗口会让除最后一个之外的输入框都收不到输入。所以同一 activity 的所有输入框共享一个按并集定位的窗口，焦点、光标、键盘在窗口内部按 Android 常规行为移动。
- 唤醒：原生输入框的文本变化不产生 winit 事件，而事件循环停在 `ControlFlow::Wait`。provider 在有输入框时起一个进程级线程，每 50 ms 调 `floom_platform_android::request_redraw()`（`android.rs` 里保存的窗口句柄），循环因此按帧把 range edit 取走。
- UTF-16 → UTF-8 的换算在 `text_offsets`：`diff_range` 求前后缀差异并回收字符边界，`utf16_index` / `byte_offset` 做单位换算；这些是纯函数，主机侧有测试。
- 已知限制：长按仍无法拉起系统的文本选择 ActionMode，logcat 打印 `W TextView: TextView does not support text selection. Selection cancelled.`。原因是选择菜单由 activity 的窗口承载，而输入框在子窗口里；要修得么把输入框放回 activity 内容视图（会撕裂），要么自己承载一个浮动菜单。复制/粘贴因此暂不可用，普通输入、删除、单行横向滚动、多行折行与纵向滚动、CJK 均已在真机验证。

## iOS 适配器（第三个平台）

- Rust 侧：`floom-platform-ios` 的 `IosTextProvider` 实现 `NativeViewProvider`，单行用 `UITextField`、多行用 `UITextView`，都挂在 Floom 自己的 `UIView` 上（`UIApplication` → key window → `rootViewController.view`）。
- 自动注册：`crates/app/floom/src/platform.rs` 的 `ios_host::start` 在装配 host 时注册 provider，所以 iOS 应用不需要写任何注册代码。这一点和 OHOS/Android 不同：那两边的宿主是宿主代码，这里是 SDK 自己的宿主。
- UIKit 侧没有单独的语言半边（不像 Android 有 Java）：iOS 应用本来就是 UIKit 应用，直接用 `objc2` 发消息。
- 换算复用 `floom_types::text_offsets`（`diff_range` / `utf16_index` / `byte_offset`），这个模块从 Android 平台 crate 上移到了 `floom-types`，两个适配器共用。
- 已知限制：
  - 系统文本选择菜单（长按）未做自动化验证。模拟器没有命令行触摸/按键注入，脚本只能走下面那条 `UIKeyInput` 通道；菜单本身由系统 `UITextField`/`UITextView` 提供。
  - `UITextView` 没有 placeholder 属性，多行字段的提示语只在单行字段生效。
  - 顺带确认了一个与 provider 无关的旧缺陷：Floom 自绘文本（label）在 iOS 上不渲染 emoji，buffer 里有 `😀` 但画面上是空白；原生字段本身正常显示彩色 emoji。**2026-11-29 已修**：根因不在字体注册，而在软件渲染器只接受 8-bit alpha 掩码，彩色字形被整块跳过（见 `../floom-wip/2026-12-23-01-workspace-tidy/docs-archive/progress-log.md` §11）。OHOS 上的 emoji 是另一回事：那一侧 fontique 没有后端，登记了也**找不到**——`OHOS_LAST_RESORT_FACES` 现在把彩色 emoji 和两个 Noto Symbols 面挂到栈尾的 `Emoji` 通用族上，2026-11-29 设备截图已见彩色 emoji 与 `✓ → ★`（见 `../floom-wip/2026-12-23-01-workspace-tidy/docs-archive/progress-log.md` §13）。

### 模拟器上的验证方式（自动化部分）

`xcrun simctl` 不能注入触摸或按键，所以验证脚本用两步代替人手，其余全是真实路径：

1. demo 在首帧把焦点给单行字段：`host.native_text_focused()` 为假时取 `host.node_at(2)`，`set_focus(host.node_id(node))` —— 和一次点击走同一条路径，provider 因此收到 `focus(slot)` 并 `becomeFirstResponder`。
2. 之后用 `[[UIApplication sharedApplication] sendAction:@selector(insertText:) to:nil from:@"abc" forEvent:nil]` 和 `deleteBackward` 打字 —— 这正是 UIKit 在按键时发给第一响应者的消息，不是直接改 Rust 侧字符串。

`simctl` 侧只做截图与取日志。证据（iPhone 17 模拟器，`simctl launch --console-pty` 原文）：

```
floom-ios: text field created slot=0
floom-ios: text field created slot=1
floom-ios: text focus slot=0 became=true
floom-ios: text edit slot=0 range=0..0 insert="abc" caret=3
floom-demo: host buffer: "abc" / ""
floom-ios: text edit slot=0 range=2..3 insert="" caret=2        # deleteBackward
floom-demo: host buffer: "ab" / ""
floom-ios: text edit slot=0 range=2..2 insert="汉字😀" caret=12
floom-ios: text edit slot=0 range=12..12 insert=" ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789abcdefghijklmnopqrstuvwxyz" caret=75
floom-ios: text edit slot=1 range=0..0 insert="the quick brown fox jumps over the lazy dog. …" caret=145
```

截图显示：单行字段把 `ab 汉字…` 截断（`UITextField` 自己裁剪并横向滚动），多行字段在固定高度的框里折行并纵向滚动，host 的 buffer 标签同时显示两个字段的完整值 —— 说明 range edit 落到共享 buffer，而不是重画。

## macOS 适配器（第四个平台）

- Rust 侧：`floom-platform-desktop` 的 `MacTextProvider`（`crates/platform/floom-platform-desktop/src/text.rs`，仅 macOS）实现 `NativeViewProvider`；单行用 `NSTextField`，多行用放进 `NSScrollView` 的 `NSTextView`（`NSTextView::scrollableTextView`），都挂在窗口 content view 下。
- 自动注册：`crates/app/floom/src/platform.rs` 的 `WinitClosureApp::window_created` 先 `platform.native_view_parent(window)` 拿到 parent，再注册 provider。桌面宿主同样属于 SDK，应用不写平台代码。
- 唤醒：AppKit 的编辑在主线程发生且不产生 winit 事件，所以 `poll_interval` 在有字段存活（`live_fields() > 0`）时返回 50 ms，让 runner 及时 drain range edit。Android 那套 `request_redraw` 线程在这里不需要。
- 单行必须同时 `cell().setWraps(false)` 和 `setScrollable(true)`：只设 `setUsesSingleLineMode(true)` 仍会折成两行，等于把单行框变成了小文本框。
- 输入法：拼音组合期间字段里有 marked text，此时跳过取编辑（`hasMarkedText`），否则 `"a"`、`"a b"` 这种候选串会被当成编辑上报。绑定 `hasMarkedText` 必须用 `bool`，用 `i8` 运行时报 `expected return to have type code 'B', but found 'c'`。
- Edit 菜单：`crates/platform/floom-platform-desktop/src/macos_menu.rs` 的 `install_edit_menu()` 给外壳装上
  `Undo/Redo/Cut/Copy/Paste/Select All`（target 为 `nil`，走响应链），由 `WinitClosureApp::window_created` 调用。
  没有它 Cocoa 把 `Cmd+V` 当成菜单动作而不是按键事件，任何控件都粘贴不了 —— 这是 macOS 上「粘贴/emoji 输入走不通」
  的真正原因，不是模拟器限制。系统随后会自动追加 `AutoFill`、`Start Dictation…`、`Emoji & Symbols`。
- 已知限制：
  - `System Events` 的 `keystroke` 只能注入 ASCII：发 `"😀汉"` 实际输入的是 `a`。emoji 的输入改走剪贴板：
    `printf '😀🎉汉子' | pbcopy` 后 `Cmd+V` → `mactext: buffer = [😀🎉汉子]`。
  - 多行字段没有 placeholder：`NSTextView` 没有这个概念，提示语只在单行字段生效。

### 本机验证证据

真实按键注入（`osascript` 的 `System Events`），窗口 360×272 pt：

```
floom-macos: text edit last="" current="a" range=0..0 insert="a" caret=1
floom-macos: text edit last="a" current="ab" range=1..1 insert="b" caret=2
floom-macos: text edit last="abc" current="ab" range=2..3 insert="" caret=2      # key code 51
floom-macos: text edit last="" current="你好" range=0..0 insert="你好" caret=6    # 拼音输入法
```

截图：62 字符的单行输入只在框内露出一段（原生字段裁剪并横向滚动），多行字段在 96 pt 高的框里折成 4 行；host buffer 与字段内容一致。

## Web 适配器（第五个平台）

`crates/platform/floom-platform-web/src/text.rs` 的 `WebTextProvider`：在 `<canvas>` 上叠一个
绝对定位的 `<input>` / `<textarea>`。浏览器里"原生文本控件"就是表单元素——只有它拥有编辑会话
（选区、光标移动、横向滚动、IME 组词、右键/长按菜单、自动填充、手机软键盘）。Floom 只负责
摆放和 value/selection 往返，value 的真相在 DOM。

- `create` 建 `<input>`，`position: fixed` + `box-sizing: border-box`，样式与其它平台一致；
  `apply` 用 `state.rect`（逻辑单位＝CSS px）+ `z` + `visible` 写 `left/top/width/height/z-index/display`，
  状态没变则一次 DOM 写都不做。
- `set_text_input` 只在 value 不同时才写 `value`（组词中赋值会打断 IME 的 marked text 并把
  光标甩到末尾）；`multiline` 变化时换成 `<textarea>`（两者互换是等价的，不可能用 CSS 伪装），
  值随元素替换保留。
- `take_text_edits` 用 `floom_types::text_offsets::diff_range` 把 DOM 的新值折成 range edit，
  选区按 UTF-16 unit 读、按 UTF-8 byte 报。
- 打字不产生 Floom 输入事件，所以每个字段挂一个 `input` 监听器调用 `crate::wake()`；
  `runloop::run` 装的钩子把事件推进平台队列并 `schedule` 一帧——浏览器版的 Android redraw pump。
- `PlatformCapabilities::web_default` 因此加上 `NATIVE_VIEW`：网页确实有地方放原生参与者。
  今天只有 `TextInput` 有 provider，其它 kind 在注册处失败，和桌面后端同形。

顺带修掉一个从未被编译过的缺口：`crates/app/floom/src/platform.rs` 的 web 后端把未定义的
`windows` 传给 `floom_platform_web::run`，只有装过 `wasm32-unknown-unknown` target 才会暴露。

### 浏览器验证证据

`cargo check -p floom-platform-web --target wasm32-unknown-unknown` 与
`cargo check -p floom --features web --target wasm32-unknown-unknown` 都干净。

行为验证用一个在仓库外的小 wasm 探针（依赖本 crate 的 path，`wasm-bindgen 0.2.126` 与本机 CLI
同版本），在真实 Chrome（`--headless=new --dump-dom`）里跑 DOM：

```
tag=INPUT  left=10px  top=20px  display=block  placeholder=Some("type here")
type "a"   -> TextEdit { range: 0..0, insert: "a",  selection: { anchor: 1, focus: 1 } }
type "ab"  -> TextEdit { range: 1..1, insert: "b",  selection: { anchor: 2, focus: 2 } }
type "abc" -> TextEdit { range: 2..2, insert: "c",  selection: { anchor: 3, focus: 3 } }
delete     -> TextEdit { range: 2..3, insert: "",   selection: { anchor: 2, focus: 2 } }
emoji      -> TextEdit { range: 2..2, insert: "😀",  selection: { anchor: 6, focus: 6 } }
unchanged  -> []
multiline tag=TEXTAREA  multiline value="ab😀"  after destroy, field in page=false
```

emoji 那行是 offset 的关口：`"ab😀"` 的尾端在 DOM 里是 4 个 UTF-16 unit，在 Rust 里是 6 个 byte，
报出来的是 6。**未验证**：软键盘、长按菜单、真实 IME 组词——那需要一个能注入触摸/组词的浏览器会话，
本机没有。

## 非目标

- 不新增 `NativeTextInput` 类型。
- 不重写 framework-painted fallback 的 clip/scroll/多行；无 provider 时仍保留现有已知限制。
- 不实现通用原生选择手柄、菜单 UI；菜单由各平台原生控件提供。
- 不重写 Web 后端的输入管线；Web 用叠加的表单元素，不经 `Ime` 接口（OHOS、Android、iOS、macOS、Web 已接）。
- 不改 `ImeCommit` 的旧语义；旧路径仍兼容，原生 TextInput 不再走那条 insert-only 路径。

## 验证门槛

- headless：`floom-native` / `floom-app` 测试覆盖 grant/refuse、create/apply/set_text/focus/blur/destroy、range edit 应用、非法 offset 拒绝、multiline 配置透传。
- device：用现有 `TextInput` 的 demo 复验删除、emoji/符号、单行横向滚动、多行纵向滚动、长按菜单；hilog/logcat/控制台必须看到 range edit 而不是整段 append。
- gate：`scripts/gate.sh` 全绿；OHOS HAP 构建、签名、安装成功。
