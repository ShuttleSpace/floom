<!-- SPDX-License-Identifier: MIT -->
<!-- SPDX-FileCopyrightText: The Floem Authors -->
# 文本输入：形态与已知限制

`combobox` 和 `autocomplete` 都建立在文本输入之上，因此它是本移植中第一个
不是照搬现有实现的 *原语*。

文本输入缓冲区不能用 `RwSignal<String>`：`RwSignal` 基于 `Rc`，而 slot 闭包必须是
`Send + Sync`，原因与 `md-dialog` 不能用 `open` 信号相同。缓冲区用
`Arc<Mutex<String>>`：它既可 `Send + Sync`，能被 builder 捕获，也能被共享，让调用方
继续持有句柄读写。这与 `TreeView` 持有 forest 的做法相同，理由也相同。

- `TextInput::buffer` 返回句柄，`TextInput::text` 读取文本；调用方不需要信号，
  也能从两处使用同一个句柄；
- `TextInput::on_change` 在缓冲区与控件上次看到的内容不同时触发，覆盖两个方向：
  击键和外部写入。外部写入不经过信号，因此需要 `update` 检测。

## 原生输入托管

`TextInput` 是唯一公开的文本输入控件。它仍然支持原有构造方式、
`placeholder`、`style`、`on_change` 和共享缓冲区；新增的 `.multiline(bool)`
只用来请求单行 `TextInput` 或多行 `TextArea` 语义。控件每帧发出带
`NativeTextState` 的 `NativeRequest::new(NativeViewKind::TextInput)`，宿主把
请求交给实现了 `text_input` 能力的 `NativeViewProvider`。

OpenHarmony、Android、iOS 与 macOS 都有 provider（注册点分别是演示宿主、示例
宿主、`ios_host::start` 和 `window_created`）；其余平台继续用自绘回退。

托管成功后，编辑、选区、光标、emoji、上下文菜单、裁剪和滚动由对应平台的原生
控件负责；Floom 不再绘制该字段，也不再把 `ImeCommit` 当成新字符逐个插入。
原生控件通过 UTF-8 字节区间的 `TextEdit` 汇报变更，宿主据此更新共享缓冲区并
触发原有 `on_change(String)`。缺少 provider 或 provider 未声明该能力时，控件
继续使用原来的自绘回退路径。

## 自绘回退的行为与限制

以下内容只适用于没有原生文本 provider 的平台：

- **文本裁剪到框内，并横向滚动。** 控件声明 `ClipShape::Box`
  （`crates/widgets/floom-widgets/src/text_input.rs` 的 `Widget::clip`），宿主据此在
  该节点自己的绘制前后写入 `ClipPush`/`ClipPop`，渲染器照此裁剪。光标列用
  `text_width_at(&shown[..caret])` 量到光标处，滚动量只取"让光标留在框内"所需的
  最小值；未聚焦时光标不画，字段显示开头。与各平台单行输入框一致：值比框宽时
  显示的是尾部，而不是把字画到框外。
- **点击不能定位光标。** `EventContext` 有 `cursor_position` 和 `bounds`，但没有文本
  测量能力，无法把 x 坐标换算成字节偏移。点击只会聚焦并把光标放在末尾；打字、
  退格、Delete、方向键、Home/End、Enter 都能从当前光标继续工作。
- **多行回退仍按单行绘制。** `.multiline(true)` 只改变发给 provider 的语义请求；
  没有 provider 时字段仍是一条横向滚动的单行文本，不会自动折行。

三条证据分别在控件层（`crates/widgets/floom-widgets/tests/text_input.rs` 的
`a_long_value_asks_to_be_clipped_to_the_field` 与
`a_long_value_scrolls_so_the_caret_stays_visible`）、宿主层
（`crates/app/floom-app/tests/fallback_text_input.rs` 断言 `ClipPush` 夹住该字段自己的
文本、且裁剪区域就是字段的框）与渲染层
（`crates/render/floom-renderer-software/tests/text_clip.rs` 断言裁剪后框外没有墨迹，
并用"去掉裁剪标记则框外一定有墨迹"作对照）。

在回退路径获得选择手柄之前，应先补上点击定位光标。
