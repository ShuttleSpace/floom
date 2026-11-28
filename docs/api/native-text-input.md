<!-- SPDX-License-Identifier: MIT -->
<!-- SPDX-FileCopyrightText: The Floem Authors -->
# TextInput 的原生适配：SDK API

状态：**已实现**；provider 有 OpenHarmony 和 Android 两个，其他平台继续使用自绘 fallback。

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

## 非目标

- 不新增 `NativeTextInput` 类型。
- 不重写 framework-painted fallback 的 clip/scroll/多行；无 provider 时仍保留现有已知限制。
- 不实现通用原生选择手柄、菜单 UI；菜单由各平台原生控件提供。
- 不在本版同时接 iOS/Desktop/Web provider；它们继续用 fallback，后续按同一协议补（Android 已接）。
- 不改 `ImeCommit` 的旧语义；旧路径仍兼容，原生 TextInput 不再走那条 insert-only 路径。

## 验证门槛

- headless：`floom-native` / `floom-app` 测试覆盖 grant/refuse、create/apply/set_text/focus/blur/destroy、range edit 应用、非法 offset 拒绝、multiline 配置透传。
- device：用现有 `TextInput` 的 demo 复验删除、emoji/符号、单行横向滚动、多行纵向滚动、长按菜单；hilog 必须看到 range edit 而不是整段 append。
- gate：`scripts/gate.sh` 全绿；OHOS HAP 构建、签名、安装成功。
