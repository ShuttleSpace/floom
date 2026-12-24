<!-- SPDX-License-Identifier: MIT -->
<!-- SPDX-FileCopyrightText: The Floem Authors -->
# Gate: macOS

| # | Item | Status | Evidence |
|---|------|--------|----------|
| 1 | Official example starts + basic interaction | pass | `examples/floom-macos --features real`, hand-driven on the real window server. Startup: `GPU adapter: Apple M4 Pro (Metal)`, `widget tree mounted (4 nodes)`, window `x:720 y:183 w:480 h:352` on screen (320 pt of content plus a 32 pt title bar). Two clicks on the button produced `focus Some("TextField@2") -> Button@3` — the press hit-tested onto the button, not the field — followed by `pointer -> button click, counter = 1` and `counter = 2`, and the screenshot of the window reads `clicked 2 times`. |
| 2 | IME Latin + one CJK | pass | Both halves in a single run, through the real input method (Pinyin), hand-driven. **Latin**: `text="n"` → `"ni"` → `"nih"` → `"niha"` → `"nihao"`, every line `composing=false`, then backspaced away one character at a time. **CJK**: `preedit="n"` → `"ni"` → `"ni h"` → `"ni ha"` → `"ni hao"` all with `composing=true` (a live composition, correctly *not* the field's text), then the commit — `text="你好" preedit="" composing=false`. That is OS IME → winit `WindowEvent::Ime(Preedit/Commit)` → `PlatformEvent::ImePreedit/ImeCommit` → runner → focused `TextField`: the same seam `docs/gates/android.md` records for Android, reached through a completely different backend. The characters arrive **and are drawn**: the field's preloaded `你好世界` now renders as real Han glyphs (screenshot), where it used to be four tofu boxes — see *CJK tofu* below. |
| 3 | a11y label + Default action | pass | An assistive client now reads *and operates* the tree (2026-11-29). `System Events` lists `group 1 of window 1` with `button "Alpha"` and `button "Beta"` inside it, each reporting `AXButton`, a screen position, a size and the action `AXPress`; performing `AXPress` runs the widget's own `on_click` (`macfocus: alpha pressed`, then `macfocus: beta pressed`), so a screen reader's press reaches the same handler a mouse does. Two defects had to be fixed for that: the bridge used the plain `accesskit_macos::Adapter`, which assumes the view already answers `accessibilityChildren` — winit's does not, so AppKit never asked for the tree and the window exposed its title bar alone (now `SubclassingAdapter` + an `ActivationHandler` that keeps the latest tree for the client that activates it); and no widget ever published an action, so nothing was pressable (`build_semantics_node` now adds `SemanticsAction::Activate` for clickable roles, `Platform::take_accessibility_actions` carries the OS's request to the runner, which delivers it through `WidgetHost::activate`). Details and the earlier `partial` history are under "The accessibility bridge" below. |
| 4 | Clipboard read/write | pass | On macOS `Clipboard` is `NSPasteboard`, not a `String` field (`crates/platform/floom-platform-desktop/src/clipboard.rs`). The example writes `floom-macos clipboard probe 3e7b` and reads it back (`clipboard write=true read_back=Some("…") matched=true`), and the same string was then read **out of the process entirely** by the driver: `pasteboard=floom-macos clipboard probe 3e7b`. That cross-process read is the half a `String` field cannot fake. Two unit tests cover the round trip, including a CJK string, on a private pasteboard so the person's own clipboard is not disturbed. |
| 5 | File pick / share-open as applicable | pass | The dialog is the `file-dialog` plugin, not a core trait — `Capability::FILE_DIALOG` was deliberately deleted when the plugin took the job (`docs/plugins.md` §8.3), so this row was written against a seam that no longer exists and read as `fail`. Exercised 2026-11-29 inside a real Floom app (`/tmp/macfd`, three buttons calling the plugin): pressing `Pick file` through AX opened the system `Open` panel, Return returned `Ok(Some("/Users/humphrey/Documents/hiddify.csr"))`, and Escape the second time returned `Ok(None)`; `Save file` opened the `Save` panel and `Pick folder` the directory panel, both answering `Ok(None)` on Escape. The same call from a console process shows nothing at all — `NSOpenPanel` needs an `NSApplication` to put a panel on screen (the process sat blocked inside `runModal` with no window), which is why this arm's proof has to be an app. |
| 6 | Safe area insets | n/a | Desktop: the window is the surface. Nothing between the window frame and the content view shrinks it — content is exactly the requested `480x320` inside a `480x352` frame, and the 32 pt is the title bar, which is chrome rather than an inset. |
| 7 | Focus + basic keyboard nav | pass | Two of the three halves are now done and machine-checked headlessly; the third (re-drive on the real window) is still blocked on TCC. **Binding**: `Tab` / `Shift+Tab` are consumed in `WidgetHost::dispatch` (`crates/app/floom-app/src/lib.rs`) and routed to `focus_next()` / `focus_prev()`, instead of being left unhandled — `grep -rn "focus_next"` now finds the binding plus `tab_moves_focus_between_controls` and the new `tab_key_moves_focus_and_flags_keyboard_navigation` test. **Indicator**: `Button` paints a 2px focus ring when `state.focused` (`crates/widgets/floom-widgets/src/controls.rs`), and the host flips `keyboard_navigation` on Tab so a keyboard-moved focus can be distinguished from a click. **Verified headlessly**: the new test dispatches a real `KeyEvent::Tab`, asserts focus advances, Shift+Tab walks it back, and `keyboard_navigation()` is flagged. **Not yet re-driven on the device** (would need TCC — see *Blocked on TCC*); the focus trace and ring still have to be confirmed on the real window server. **2026-11-29, real window:** the last half is now driven on the window server — see *Focus on the real window* below. |
| 8 | CI/target compile | pass | `cargo check` clean with zero warnings for `floom-platform-desktop --features winit`, `floom-macos --features real` and `floom-window --features real` on `aarch64-apple-darwin`. The `--features real` configuration is the one the run above used: same crate, same feature set, same target. |

## CJK tofu — found by this spot-check, then fixed

**CJK glyphs were drawn as empty boxes (`.notdef` tofu).** The repro needed no
typing: `examples/floom-macos` preloads `你好世界` into the text field, and the
window screenshot showed four empty boxes where the four Han characters should
be, while every ASCII run in the same window (`clicked 0 times`, `click me`, the
title bar) rendered normally.

**Root cause.** Not the renderer, and not the font collection. A diagnostic
(`crates/widgets/floom-text/src/layout.rs`, `FontContext` + `shape("Hello 你好世界")`) showed:

- The collection *does* contain Han-capable faces — `Hiragino Sans GB` among 606
  families (`has HiraginoSansGB = true`).
- parley splits the line into two runs (Latin, Han), so the fallback *is*
  consulted — but both runs came back with the **same** font blob
  (`data.len=2369592`) and the Han run's glyph ids were `[0, 0, 0, 0]`, i.e.
  `.notdef`. Naming `Hiragino Sans GB` explicitly gave a different, larger blob
  (`data.len=23522052`) and real glyph ids `[2886, 1914, 3415, 2232]`.

So the failure was **family selection for Han script**: parley's automatic
per-script fallback resolved the Han run back to the same Latin-covered generic
sans (which has no Han coverage) instead of the available CJK face. (The skip
path in `crates/render/floom-renderer-vello/src/gpu.rs` — drop a run whose `font.data`
is empty — was already ruled out: it draws *nothing*, whereas boxes were drawn.)

**Fix** (`crates/widgets/floom-text/src/layout.rs`): the default `FontStack` is now a
*list* — the generic sans-serif first, then explicit CJK fallback families
(`PingFang SC`, `Hiragino Sans GB`, `Microsoft YaHei`, `Noto Sans CJK SC`, …).
This is the ordinary UI-toolkit approach to CJK: do not rely on OS auto-fallback,
name the faces. Names that are not installed are ignored by the resolver, so one
stack covers macOS / Windows / Linux / Android. A regression test
(`cjk_glyphs_are_not_tofu`) asserts no Han glyph resolves to `.notdef`; it would
have been red before the fix, when the ids were `[0, 0, 0, 0]`.

This was not one of the gate rows (those are defined in `docs/platforms.md` §8 and consumed by
`docs/release-policy.md`; the 2.x design doc `docs/superpowers/specs/2026-08-31-floom-industrial-1.0-design.md`
is not in the tree), and this
was a rendering defect rather than a macOS integration one — but it **blocked 1.0 for
any user who types Chinese, Japanese or Korean**, so it is recorded here as a
finding this gate surfaced, now closed.

## Sign-off

- Spot-check date: 2026-09-24
- Environment (device/simulator): Apple M4 Pro (arm64), macOS 26 (`swift-driver`
  reports `arm64-apple-macosx26.0`), Metal GPU (vello over wgpu). Window:
  `examples/floom-macos`, `--features real`, `480x320` content, `scale=1`,
  Pinyin input method (Simplified) alongside ABC.
- Reviewer: spot-check driven **by hand** on the real window server, with
  `scripts/manual/macos-gate/` used for the parts that can run without extra OS
  grants — the clipboard read from another process (item 4) and the target
  compiles (item 8) are machine-checked; items 1 and 2 are recorded from a
  hand-driven run and would have to be re-driven to be reproduced (see
  *Blocked on TCC* for why the driver cannot do it yet). Item 7 is now implemented
  and verified headlessly (Tab binding + focus ring, see its row) but still needs a
  real-window re-drive. Items 3 and 5 are **not** signed off: each reason is
  written down rather than left blank, because "it worked when someone tried it"
  is not a gate result.

## Blocked on TCC

Driving a macOS app from another process needs **Accessibility** granted to the
process that launches the driver — here `WorkBuddy.app`, the responsible process
for this shell. Measured: `AXIsProcessTrustedWithOptions` is `false`, and both
synthetic-input paths are **silently discarded** — `CGEvent.post(tap:
.cghidEventTap)` and `CGEvent.postToPid` alike. A click aimed at the button's
own reported rect produced no `pointer -> button click` line, and
`NSRunningApplication.activate` did not change the frontmost process either. It
is worth writing down that the failure is *silent*: nothing errors, nothing
logs, the window simply does not react, so a spot-check that does not check the
TCC state would read "the app ignores clicks".

**Screen Recording** was granted during this session (`CGRequestScreenCaptureAccess()`
flipped to `true`), which is how the window, the permission dialog and the tofu
repro were captured — `screencapture -x -o -l <window id>` grabs one window
without bringing it to the front, which matters on a machine where the app runs
behind an editor.

Once Accessibility is granted (and the app restarted):

```sh
bash scripts/manual/macos-gate/build-drv.sh          # builds `drv`, prints the TCC state
cargo run -p floom-macos --features real     # prints its control geometry
drv activate <pid>; drv click <x> <y>         # -> "pointer -> button click, counter = 1"
drv vkey 45; drv vkey 34; ...                 # -> "text field text=… preedit=…"
drv vkey 48                                   # Tab: the focus trace says whether it moved
```

The geometry to aim at comes from the app (`button logical=(0.0,92.0 160.0x40.0)`)
**plus** the window frame from `drv windows` **plus** the 32 pt title bar:
content-relative coordinates are not screen coordinates. That offset is the
macOS version of the trap `docs/gates/android.md` records for the Android status
bar.

## 2026-12-01 驱动证据（`floom drive` 命令 + 它的输出）

```bash
FLOOM_DRIVE=127.0.0.1:7914 ./target/debug/mactext &
floom drive --at 127.0.0.1:7914 tree
```

```
0|group|||0,0,360,240|
1|static_text|host buffer: [httpsa//github.com/sld272/Ximalaya-Downloader,…] […]||0,0,360,70|
2|text_field|httpsa//github.com/sld272/Ximalaya-Downloader,…||0,78,320,122|activate
3|text_field|httpsa//github.com/sld272/Ximalaya-Downloader,…||0,130,320,226|activate
```

- 行 2：`tap-label "<字段的标签>"` → `tapped=true`，`state` = `native_text=true native_slot=Some(0)`；`type "abc"` → `typed=true`（桌面 provider 直接回读 `NSTextField`/`NSTextView`，所以这里 `typed=true` 是硬的）。
- 行 7：`key tab` → `pressed=true`，`state` = `focused=Some(ElementId(GenerationalId { raw: 4294967297 })) keyboard_nav=true`。

- 行 3（a11y 的 Default action）：`floom drive --at 127.0.0.1:7915 press Alpha` → `pressed=true`，应用自己打印 `macfocus: alpha pressed` —— 走的是客户端的门（`take_accessibility_actions` → `WidgetHost::activate`），不是把点击路径再证一遍。`tree` 里 `1|button|Alpha||0,0,52,22|activate`。
- 行 4（剪贴板）：`floom drive --at 127.0.0.1:7914 clipboard set "driven text 汉字"` → `set=true`；`clipboard get` → `clipboard="driven text 汉字"`；同时在宿主 shell 里 `pbpaste` 读到的就是 `driven text 汉字` —— 写进的是**系统**剪贴板，不是进程内字符串。
- 行 5（文件选择）仍没有对应 op：它要回答"面板弹出来了吗、选了哪个"，需要平台把对话结果回传给驱动，账本里仍以 `/tmp/macfd` 那次的输出为准。


## Notes

- Item 4 was a real gap, now closed: the winit backend used to implement
  `Clipboard` as an in-process `String`, which passes every unit test a
  clipboard can be asked to pass while being unusable outside its own process.
  `NSPasteboard` is the fix; the other desktop targets still carry the
  placeholder, and their gate files should say so.
- Item 3's `NATIVE_BRIDGE` claim deserved its own follow-up, and has had it
  (2026-10-22): the adapter no longer claims a bridge it does not have, and
  the claim is derived from the bridge's presence. A capability bit no backend
  honours is the accessibility version of a gate that cannot fail, and it
  cannot fail now.
- Item 7: the *traversal* was always implemented and tested headlessly; the
  *binding* (`Tab` → `focus_next` / `focus_prev`) and the *indicator* (a focus ring
  on `Button`) now exist too. The binding and the ring are covered by
  `tab_key_moves_focus_and_flags_keyboard_navigation`, which dispatches a real
  `KeyEvent::Tab` and asserts focus advances, Shift+Tab walks back, and
  `keyboard_navigation()` flips. The one thing still missing is a re-drive on the
  real window server, which needs the Accessibility (TCC) grant — see *Blocked on
  TCC*.
- The tofu finding came out of this spot-check, not out of a test: the log says
  the characters arrived and only a screenshot said they were not drawn. That is
  the argument for the pixel half of the gate — `floom-snapshot`'s golden frames
  are ASCII, so nothing in CI would have noticed. It was then fixed and now has a
  regression test, but the test only exists *because* the pixel check found it.
- The fix is in shared text code (`floom-text`), so it is not macOS-specific:
  any target whose font collection has a named fallback gets CJK for free. The
  macOS gate is simply where it was found.
- This is the second gate file to be filled in (Android was the first). The
  remaining files in this directory are untouched, which is not a claim that
  they are fine.

## 2026-11-29: the Edit menu, and paste into a focused field

Item 4 above proved the `NSPasteboard` bridge from the app's side. What it could
not prove was the *other* half: `Cmd+V` inside a Floom window did nothing,
because the shell installed no Edit menu and Cocoa turns that chord into the menu
action `paste:` rather than a key event. `crates/platform/floom-platform-desktop/src/macos_menu.rs`
now appends `Undo/Redo/Cut/Copy/Paste/Select All` (target `nil`, responder chain),
called from `WinitClosureApp::window_created`.

Evidence, `/tmp/mactext` on this machine with real injected keys:

- `System Events` reports the menu bar as `Apple, mactext, Edit`, and `Edit`
  carries `Undo Typing, Redo, —, Cut, Copy, Paste, Select All, —, AutoFill,
  Start Dictation…, Emoji & Symbols` (the last three are macOS appending its own).
- `printf 'PASTED' | pbcopy` then `Cmd+V` → `mactext: buffer = [PASTED] []`.
- `Cmd+A` then `Cmd+C` → `pbpaste` returns the field's whole text.
- Emoji entry, previously unverifiable here: `printf '😀🎉汉子' | pbcopy` then
  `Cmd+V` → `mactext: buffer = [😀🎉汉子] []`.

## Focus on the real window (the half item 7 was missing)

Headless tests already showed `Tab` reaching `focus_next()`. What they cannot
show is that the ring a keyboard user needs is actually on screen, so the same
two `Button`s were built into a throwaway app (`/tmp/macfocus`) and driven with
real injected keys through `System Events`.

Trace, printed from `host.focused()` / `host.keyboard_navigation()` each frame:

```
macfocus: focused=4294967295 keyboard_navigation=false   # nothing focused
macfocus: focused=1 keyboard_navigation=true             # Tab  -> Alpha
macfocus: focused=2 keyboard_navigation=true             # Tab  -> Beta
macfocus: focused=1 keyboard_navigation=true             # Shift+Tab -> Alpha
```

Pixels, from two `screencapture -x` frames of the same window (2x, 360x272 pt
window at 780,253), counting ring-coloured pixels inside each button's rect and
how many of them sit within 5 device px of its edge:

| frame | focused | Alpha rect | Beta rect |
|---|---|---|---|
| A | 1 (Alpha) | 848 ring px, 712 on the edge | 0 |
| B | 2 (Beta)  | 0 | 736 ring px, 600 on the edge |

So the ring is not merely flagged: it moves with focus, sits on the focused
element's outline, and disappears from the previously focused one. The counts
also confirm the ring is a band along the edge rather than a repaint of the
button's fill.

## The accessibility bridge, read by a real client

Item 3 sat at `partial` because nothing had ever asked AppKit what it exposes.
`System Events` is an AX client, so the same throwaway `/tmp/macfocus` window
answer it directly:

```
$ osascript -e 'tell application "System Events" to tell process "macfocus" to get entire contents of window 1'
group 1 of window macfocus, button "Alpha" of group 1 of window macfocus,
button "Beta" of group 1 of window macfocus, button 1 of window macfocus, …
```

Before the fix the same command listed the title bar and `static text macfocus`
only — no `group`, no buttons. Two separate defects produced that.

**The view never answered AppKit.** The bridge used the plain
`accesskit_macos::Adapter`, whose contract is that the caller's view already
implements `accessibilityChildren`, `accessibilityFocusedUIElement` and
`accessibilityHitTest:`. winit's `NSView` subclass implements none of them, so
AppKit never asked for a tree and nothing was ever activated: an instrumented
build counted 143 consecutive pushes with the adapter still inactive. The fix is
`SubclassingAdapter`, which installs those methods on the view's class, plus an
`ActivationHandler` that hands over the latest tree — the client that activates
the adapter can arrive many frames after the frame that produced the tree, and
`update_if_active` drops anything pushed before that.

**Nothing was pressable.** Every node published a role, a label and bounds, and
no action, so `System Events` reported an empty action list and pressing did
nothing. `WidgetHost::build_semantics_node` now adds
`SemanticsAction::Activate` for the roles a click acts on (button, image button,
link, checkbox, radio, switch, tab, menu item — not text fields, whose edit path
is a value change), `Platform::take_accessibility_actions` carries AppKit's
request across the seam, and the runner delivers it through
`WidgetHost::activate`, which synthesises the pointer sequence a finger would
produce instead of an a11y-only path that could drift from it.

Round trip, in one window:

```
$ … perform action "AXPress" of button "Alpha" of group 1 of window 1
macfocus: alpha pressed
$ … perform action "AXPress" of button "Beta" of group 1 of window 1
macfocus: beta pressed
```

Each press reached its own widget, so the element-id mapping is exercised in
both directions rather than by one lucky node. What is still unverified is what
VoiceOver *speaks* (there is no speech readback here); the tree and the press are
the parts an automated client can prove.

Regression cover for the publication half:
`crates/app/floom-app/tests/semantics.rs::a_button_offers_the_press_a_screen_reader_delivers`
(one button publishes `Activate`, one label does not). The AppKit halves —
`SubclassingAdapter` and the action round trip — need a window and an AX client,
which is why the evidence above is a script rather than a unit test, the same
arrangement item 7 uses for the focus ring.
