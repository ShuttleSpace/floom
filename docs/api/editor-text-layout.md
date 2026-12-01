<!-- SPDX-License-Identifier: MIT -->
<!-- SPDX-FileCopyrightText: The Floem Authors -->
# Editor-grade text layout

`floom_text::editor_layout` exists because a text editor needs more than "shape
this string". It needs to answer:

- where is the caret when the cursor is at byte *n*?
- which byte is under the pointer?
- what rectangle does the selection cover?
- how many visual lines does this paragraph occupy, and where do they start?

All four questions are about the *same* layout, so they have to come from the
same object. Two layouts — one for the geometry, one for the paint — would
drift, and the drift shows up as a caret that sits between glyphs.

So `TextLayout` is that single object: it owns the shaped result and answers
every question about it.

## Agreement with the painted result

The editor paints the text it laid out. If the host shaped the text *again*, on
its own, the two shapings could differ — a different font fallback, a different
tab expansion — and the caret would land somewhere the pixels are not.

The layout carries the *shaped* result, and the paint path paints exactly that
result rather than re-shaping a string. `TextLayout::runs` hands out the runs
that were shaped; the host interns them and paints them.

## 一段比盒子长的文字：裁掉，而不是画到盒子外面

`Text` 在测量时申请的是**不折行的自然宽度**，而布局最后给它的盒子可能更窄（父级把它压到窗口宽度）。此前这条路径没有裁剪，于是超出盒子的字形直接画到盒子外面——macOS 上实测过：一个装着长 URL 列表的演示标签，墨迹一直画到窗口右边缘之外 100 pt，落在桌面上。

2026-12-01 起 `Text` 自己声明 `ClipShape::Box`（`crates/widgets/floom-widgets/src/primitives.rs`），宿主据此在它自己的场景节点两侧写 `ClipPush`/`ClipPop`，和 `TextInput` 是同一个机制：**裁剪是控件的一句声明，不是绘制时的额外操作**。证据是 `crates/app/floom-app/tests/fallback_text_input.rs::a_label_longer_than_its_box_is_bracketed_by_a_clip`（把声明改回 `None`，该测试立刻变红并打印 `got ["Text"]`）。

### 还没查清的一半

裁剪修好的是「墨迹跑到盒子外面」，**没有解释演示里那段长文本为什么在第 3 行被切断**。

2026-12-01 现场量过（临时打印 `fill_text_in` 的三个数，量完即删）：长文本那一帧是 `box=360 wrap=360 max=360`，也就是绘制取到的换行宽度**就是盒子宽**，不是自然宽度——所以截断不是「按自然宽度排版再裁掉」造成的，而更像**测量时与绘制时用的宽度不同**（量出的高度按另一种折行算，绘制时多出来的行落到盒子高度之外），或者长 token 的断行机会不同。这条要单独测，不能靠猜。

真要动它，前提是让「按盒子宽折行」成为一种**控件声明**：单行 `TextInput` 要的恰恰相反（不折行 + 横向滚动 + 裁剪），在 `fill_text_in` 里一刀切会把输入框的文字折进框里，那是比截断更严重的回归。

## Styled ranges

A range of text can differ from the rest: syntax highlighting bolds a keyword,
an error underlines a span. `floom_types::StyledText` describes that as *data* —
the text, the base style, and the ranges that differ — and this module turns it
into a layout.

The description is deliberately data rather than a shaped result, because the
same description is what the *paint* path is given. See
`floom_types::StyledText`.

## What changed from the 1.x layout

The 1.x `TextLayout` was a mutable bag of setters (`set_text`, `set_size`,
`set_tab_width`, …) that re-shaped on every call, and it leaked Parley's
`Cursor` and `Selection` into its callers. This one is a *value*:
`TextLayout::new` takes a `floom_types::StyledText` and returns a layout that is
already shaped, and a change of text is a new layout. The geometry and the runs
then belong together, because there is only one of each.

The offsets crossing the boundary are *source* byte offsets — the same
coordinates the buffer uses — so a caller never has to think about which text it
is holding.
