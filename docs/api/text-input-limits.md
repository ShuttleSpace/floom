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

## 自绘回退的限制

以下限制只适用于没有原生文本 provider 的平台：

- **点击不能定位光标。** `EventContext` 有 `cursor_position` 和 `bounds`，但没有文本
  测量能力，无法把 x 坐标换算成字节偏移。点击只会聚焦并把光标放在末尾；打字、
  退格、Delete、方向键、Home/End、Enter 都能从当前光标继续工作。
- **文本不裁剪到框内。** `PaintContext` 没有裁剪操作，尽管宿主已有场景操作
  （`floom-types` 中的 `write_clip_push` 和 `resolve_clip`），所以这是缺失的方法，
  不是缺失的能力。窄于文本的字段会把文字画到自身边界之外。

在回退路径获得选择手柄之前，应先补上这两项。
