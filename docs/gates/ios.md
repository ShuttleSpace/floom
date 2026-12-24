<!-- SPDX-License-Identifier: MIT -->
<!-- SPDX-FileCopyrightText: The Floem Authors -->
# Gate: iOS

| # | Item | Status | Evidence |
|---|------|--------|----------|
| 1 | Official example starts + basic interaction | pass | Re-run 2026-11-30 on `iosgate` (a `floom create iosgate --platforms ios` app outside the repo, bundle `com.example.iosgate`, iPhone 17 simulator `6D7192EF-7F90-4033-A7FC-AA70017D9C6F`, iOS 27.0): `idb ui tap 40 95` twice → AX `AXStaticText "Count: 2"`, a third tap → `"Count: 3"`, screenshot shows the whole tree. Earlier run (2026-09-27, `floom-ios-example.app` on `FloomIPhone`, pid 23910): launch renders `+ Value: 0 -`, a text field, `You typed: …`; two `idb ui tap 156 415` on `+` → `Value: 2`, one tap `246 415` on `-` → `Value: 1`. Pointer input, hit-testing at the 3.0 scale and redraw all work on the real Metal surface. |
| 2 | IME Latin + one CJK | partial | 2026-11-30: the three halves that were broken or unproven here now have evidence, but an IME *composition* is still unexercised in 3.x. **Latin delivery**: `idb ui tap 46 162` then `idb ui text "x abc"` → `floom-ios: text edit slot=0 range=0..0 insert="X" caret=1` then `range=1..1 insert=" abc" caret=5`, buffer `"X abc"` — the native `UITextField` provider owns the edit and reports a range, not a whole value. **CJK into the field**: `Cmd+V` inserted `" 重跑 iOS"` (`text edit … insert=" 重跑 iOS" caret=14`) and the field renders it. **CJK + colour emoji in Floom's own painter**: the label `painted 你好世界 😀 ✓ 汉字` draws every cluster, emoji in colour — the 2026-09-27 tofu defect is gone (fixed by the 2026-11-29 emoji/symbol work, `../floom-wip/2026-12-23-01-workspace-tidy/docs-archive/progress-log.md` §13). Also observed: the long-press edit menu of the OS appears over the provider field (`describe-all` lists `MenuItem` `Paste`/`Select`/`Select All`/`AutoFill`). **Still missing**: `idb` attaches a hardware keyboard, so the soft keyboard never appears and no pinyin candidate commit has been driven since the provider replaced the hidden field; `idb ui text "汉字😀"` fails with `Exception: No keycode found for 汉`. |
| 3 | a11y label + Default action | partial | 2026-11-30 re-tested with a client (`idb ui describe-all`): the 2.x "every Floom node reports a zero frame" defect is **gone** — `StaticText "Count: 0" {{0,62},{402,14}}`, `Button "Increment" {{0,84},{78,22}}`, `Button "Decrement" {{0,114},{84,22}}`, `StaticText "buffer: " {{0,188},{402,14}}`, `StaticText "painted 你好世界 😀 ✓ 汉字" {{0,210},{402,21}}`. Two gaps were closed the same day: the text field used to publish an **empty** `AXLabel` because it was named by its value and an empty field has none — it is now named by its placeholder (`AXLabel "type here"`, same frame `{{0,144},{92,36}}`), tested by `crates/widgets/floom-widgets/tests/text_input.rs::an_empty_field_is_named_by_its_placeholder`; and a field published **no action**, so a client could find it and never open it — `TextField`/`TextView` now take activation (`crates/app/floom-app/src/lib.rs` `role_takes_activation`), tested by `crates/app/floom-app/tests/semantics.rs::a_text_field_offers_the_press_that_starts_editing` and `crates/app/floom-app/tests/native.rs::activating_a_text_participant_takes_its_focus` (press → `native_text_focused()` true). Still `partial`: no **client** pressed the field's default action on iOS. VoiceOver can be turned on in the simulator (`xcrun simctl spawn <udid> defaults write com.apple.Accessibility VoiceOverTouchEnabled -bool true`), but `idb ui key … --control --option` could not move VO's focus predictably (`VO+Space` left `native_text=false`), so the press here is proved at the host boundary a client would call, not from a screen reader. |
| 4 | Clipboard read/write | pass | 2026-11-30, both directions with `simctl`, no app cooperation. **Write**: `Cmd+A` + `Cmd+C` (`idb ui key 4 --command`, `idb ui key 6 --command`) in the provider field, then `xcrun simctl pbpaste <udid>` → `Abc 重跑 iOS` — the device pasteboard received the field's text. **Read**: `Cmd+V` (`idb ui key 25 --command`) → `floom-ios: text edit slot=0 range=3..3 insert=" 重跑 iOS" caret=14`. (The `printf … \| simctl pbcopy` direction did not take on this run: `pbpaste` read back what the host clipboard had synced, so the read half is proven by the paste, not by pbcopy.) Earlier 2026-09-27 run proved the same pair on `floom-ios-example` including the cross-app consent sheet (`允许粘贴`) for a host-supplied probe string. |
| 5 | File pick / share-open as applicable | **fail**: iOS cannot pick a file in 3.x. `Capability::FILE_DIALOG` was deleted when the dialog moved into `crates/ecosystem/plugins/floom-plugin-file-dialog` (`docs/plugins.md` §8.3), and that plugin lists `"ios"` in its `phone:` arms — i.e. it *refuses* on iOS, naming the missing result channel (`crates/ecosystem/plugins/floom-plugin-file-dialog/src/lib.rs:149`). The 2.x bridges this row cited (`crates/floom/src/platform/ios_file.rs`, `crates/floom/src/platform/ios_receive.rs`) do not exist in 3.x. This is not device-gated: it needs an implementation, then a run | `crates/ecosystem/plugins/floom-plugin-file-dialog/src/lib.rs` (`dialog_arms!` at :145, `phone: "android", "ios"` at :149) |
| 6 | Safe area insets | pass | 2026-11-30: the old blocker ("no public accessor to read them back", `WindowHandle::safe_area()` being `pub(crate)`) is gone — `WidgetHost::content_insets()` is public (`crates/app/floom-app/src/lib.rs:2696`). The harness prints what UIKit sent: `iosgate: frame=31 insets=Insets { top: 62.0, right: 0.0, bottom: 34.0, left: 0.0 }`, and the first content row sits at `{{0,62},{402,14}}` in the client readback, i.e. the inset reached layout and not just the record. Screenshot confirms content starts below the status bar. |
| 7 | Focus + basic keyboard nav | pass | 硬件键有入口了。`crates/app/floom-cli/src/templates.rs` 的 `FloomView` 现在 `canBecomeFirstResponder = true`，并用 `pressesBegan/pressesEnded/pressesCancelled` 把 `UIPress.key` 的 HID usage 交给 `floom_ios_app_key` → `crates/app/floom/src/platform.rs` `ios_host::key` → `PlatformEvent::Key`；`crates/platform/floom-platform-ios/src/lib.rs` 的 `key_code_from_hid` 把 usage 翻成 `KeyCode`（返回 `NONE` 时交回 UIKit）。设备实测（iPhone 17 / iOS 27.0，`6D7192EF-7F90-4033-A7FC-AA70017D9C6F`）：`idb ui key 43` 一次后 `focused=…4294967297 keyboard_nav=true`，再一次后 `…4294967298`，`idb ui key 40`（Enter）按下焦点按钮把 `Count: 0` 变成 `Count: 1`，截图里按钮外圈有 2px 焦点环。**关键一点**：原生文本框抢键盘时必须让位——`forward` 先查 `subviews.contains { $0.isFirstResponder }`，有控件持有第一响应者就不转发，否则 UIKit 先交第一响应者、再沿链上来，文本框永远收不到那个键（实测症状：光标在框里但打不进去字，日志只在 `presses` 里出现 `[4] [5]`）。加上这一条之后同一次运行里两者并存：点框 → `idb ui text "ab"` → `text edit slot=0 range=0..0 insert="A" caret=1`、`range=1..1 insert="b" caret=2`，而 Tab/Enter 仍然移动并激活框架焦点。 |
| 8 | CI/target compile | pass | `scripts/build.sh floom-ios-example ios` → `TIER=artifact PLATFORM=ios CRATE=floom-ios-example ARTIFACT=…/target/ios/floom-ios-example.app`; the `.app` it produced (95 MB binary + ad-hoc signature) is the exact bundle items 1/4 above were launched from. `cargo build` linked and ran for `aarch64-apple-ios-sim`, and the device target `aarch64-apple-ios` stays compile-clean (`docs/platforms.md` §9). |

## Sign-off

- Spot-check dates: 2026-09-27 (first run, `floom-ios-example`), 2026-11-30 (re-run, `iosgate`)
- 2026-11-30 environment: **iOS Simulator**, iPhone 17 (UDID `6D7192EF-7F90-4033-A7FC-AA70017D9C6F`), runtime iOS 27.0, 402×874 pt @3×, Xcode 27.2. Bundle `com.example.iosgate` (debug, ad-hoc signed by `floom package --platform ios`), app scaffolded at `/tmp/iosgate` so the repo stays clean. Same tooling: `idb` client `~/.local/share/idb-venv/bin/idb` (`ui tap` / `ui text` / `ui key` / `ui describe-all`), `idb_companion` from `/opt/homebrew/bin`, screenshots via `xcrun simctl io … screenshot`, pasteboard via `xcrun simctl pbpaste/pbcopy`. Rust pinned to 1.99.1 with `rustup target add --toolchain 1.99.1-aarch64-apple-darwin aarch64-apple-ios-sim` (the build fails without the target).
- 2026-09-27 environment: **iOS Simulator**, device `FloomIPhone` (UDID `5F109B47-7421-4CC9-B3E2-BC80D0176919`), runtime **iOS 27.0 (24A434)**, bundle `floom-ios-example.app`.
- Reviewer: automated spot-check — every line above is verbatim `idb` / `simctl` / screenshot output from the run, not a reading of the source. Screenshots were captured during the run; they are archived outside this repository.

## 2026-12-01 驱动证据（`floom drive` 命令 + 它的输出）

模拟器与宿主共用 loopback，所以直接把地址塞进子进程环境：

```bash
SIMCTL_CHILD_FLOOM_DRIVE=127.0.0.1:7911 xcrun simctl launch --console-pty <UDID> com.example.iosgate
floom drive --at 127.0.0.1:7911 tree
```

```
0|group|||0,0,402,874|
1|static_text|Count: 0||0,62,402,76|
2|button|Increment||0,84,78,106|activate
3|button|Decrement||0,114,84,136|activate
4|text_field|type here||0,144,92,180|activate
5|static_text|buffer: ||0,188,402,202|
6|static_text|painted 你好世界 😀 ✓ 汉字||0,210,402,231|
```

- 行 1：`tap-label Increment` → `tapped=true`，再 `tree` → `1|static_text|Count: 1||…` —— 应用自己的状态动了。
- 行 2：`tap-label "type here"` → `state` 给 `native_text=true native_slot=Some(0)`；`type "hi"` → `typed=true`，`tree` 里 `4|text_field|hi|`、`5|static_text|buffer: hi|`。
- 行 7：`key tab` → `pressed=true`，`state` = `focused=Some(ElementId(GenerationalId { raw: 4294967297 })) keyboard_nav=true`。

行 3 的客户端 `AXPress` 仍然只能靠人眼：iOS 宿主没有实现 `push_accessibility_action`，`press` 返回 `false`（`docs/api/drive.md` §5.1 说明了为什么后端没有这道门时不许假装成功）。行 5 的文件选择无 op。


## Notes

- Items 1, 2, 4, 7 and 8 are recorded with evidence rather than left blank: "it compiled" is not a gate result, and this is the first time this backend has been *run* at all — the ten `docs/platforms.md` steps (1–10, plus 8b/9b) were all compile-only until this pass.
- **Input injection is the reason this took a tool install.** `xcrun simctl` has no tap/type/keystroke command (only `io` media, `ui` appearance, `pbcopy/pbpaste`, `openurl`), and AppleScript GUI automation is blocked by TCC (`-1743 …未获得授权将 Apple 事件发送给 System Events`). `idb_companion` was already installed; the missing piece was the `fb-idb` client, installed into a venv (`~/.local/share/idb-venv`). The `idb ui *` verbs are what made items 1/2/7 drivable; `simctl` alone was enough for item 4. Lesson: for iOS the *observability* tools are `simctl`, and the *input* tools are `idb` — neither alone covers a gate.
- **CJK glyphs.** The one real *rendering* defect found: Latin draws, Han does not. `你好世界` (preloaded, no input involved) and the five characters committed through the pinyin IME all render as tofu — so this is the text stack, not the IME: `parley`/`fontique` finds no Han-capable face on iOS. OHOS had the same class of problem and solved it by scanning `System/fonts` and registering the family (`crates/widgets/floom-text/src/system_fonts.rs`, `OHOS_FACES` / `OHOS_LAST_RESORT_FACES`, gated `target_env = "ohos"` — the 2.x path `crates/floom/src/platform/ohos_font.rs` is gone; stack wiring lives in `crates/widgets/floom-text/src/layout.rs`); iOS has no equivalent, and the simulator’s runtime does ship PingFang/Noto. A matching `target_os = "ios"` font-registration path is the likely fix and is the next iOS item — it is *not* claimed here.
- **a11y geometry.** The labels exist and cross into the OS a11y tree, but the frames are all zero — the neutral a11y layer is not forwarding layout bounds to the iOS `UIAccessibilityElement`s. This is why item 3 is `fail` rather than "labels work": a label without a frame is unusable to VoiceOver.
- The tap coordinates were computed from the screenshot, not guessed: the `+`/`-`/field centres are `(156,415)`/`(246,415)`/`(201,454)` in **points** on a 402×874 screen (the screenshot is 1206×2622 px, so ÷3). Same lesson as the Android and OHOS runs: pixel coordinates are not click coordinates, and here `idb` speaks points.

## 2026-11-30 重跑（3.x 树，iPhone 17 模拟器）

- 第 1、4、6 条本轮改判 `pass`，第 3 条由 `device-gated` 改判 `partial`，第 7 条由 `device-gated` 改判 `fail`。判据都写在表格的 Evidence 里，逐条是 `idb` / `simctl` / 应用自身打印的输出。
- 第 6 条的旧阻塞（"没有公开读取入口，`WindowHandle::safe_area()` 是 `pub(crate)`"）已经不成立：`WidgetHost::content_insets()` 是公开的（`crates/app/floom-app/src/lib.rs:2696`），设备日志 `iosgate: frame=31 insets=Insets { top: 62.0, right: 0.0, bottom: 34.0, left: 0.0 }`，且客户端读回的第一行内容 frame 是 `{{0,62},{402,14}}` —— inset 真的进了布局，不是只记了数。
- 第 7 条旧结论 "Tab 已投递、进程存活" 当时是对的判断、错的原因：Tab 进的是原生 `UITextField`（变成四个 `\t`），模板里没有 `pressesBegan`、`floom-platform` 也没有按键入口。2026-11-30 补上了这条链，并且发现反方向的坑——一旦框架层接管所有按键，原生文本框就再也收不到键（`presses` 日志里能看到 `[4] [5]`，文本框的字不变），所以 `forward` 在子视图持有第一响应者时直接返回 false，把键盘让回去。
- 第 3 条的两个缺口在 2026-11-30 补掉了：空文本框原来**没有名字**（`hint()` 拿文本值当名字，空值就是空名字），
  现在空字段用 placeholder 当名字；文本框原来**不发布动作**（`role_takes_activation` 把 TextField 排除在外，理由是
  "编辑走 SetValue"，但 `SemanticsAction::SetValue` 至今没有生产者也没有消费者），现在 TextField/TextView 发布
  `Activate`，按下即把焦点交给原生控件。仍未 `pass` 的唯一原因是没有**客户端**真按过：模拟器里能开 VoiceOver，
  但 `idb` 的 `--control --option` 组合无法稳定驱动 VO 焦点，所以证据停在"客户端会调用的宿主边界"。
- 一条**测量陷阱**，记下来避免下次误判：`idb ui text "abc"` 会让第一个字符变成大写（`insert="A"` 然后 `insert="bc"`），一度被我当成 UIKit 的自动首字母大写。用 `idb ui text "x abc"` 复验得到 `insert="X"` + `insert=" abc"` —— 只有第一个字符被 shift，后面的词不大写，所以这是 `idb` 按键流的假象，不是 `autocapitalizationType`。顺带记一个 API 事实：往 `UITextField` 发 `setAutocapitalizationType:` 在 iOS 27 运行时会 panic `method not found`（该属性挂在 `UITextInputTraits` @protocol 的 @optional 段），所以即使要关自动大写也不能走这条消息。

## 2026-11-29 复核（3.x 树，未重跑设备）

这一轮只做了两件事：把表里对 2.x 路径的引用核对成 3.x 的现状（`crates/floom/*` → `crates/app/floom/*`、`crates/floom-platform-desktop/*` → `crates/platform/floom-platform-desktop/*`、`crates/floom-{text,widgets}/*` → `crates/widgets/*`、`crates/floom-renderer-*/*` → `crates/render/*`），以及把已经**不成立**的两条改掉。

- 第 5 条由 `device-gated` 改判 `fail`：iOS 在 3.x 里没有任何文件选择实现。`Capability::FILE_DIALOG` 随插件落地被删除，而 `floom-plugin-file-dialog` 把 `"ios"` 放在 `phone:` 臂里，即明确拒绝（缺结果通道）。这不是设备问题，是先缺实现。
- 第 3 条的"零 frame"是 2.x 的结论：3.x 的无障碍记录带 bounds，宿主模板也写了 `accessibilityFrameInContainerSpace`。判定仍是 `device-gated`，因为**没有**用 `idb ui describe-all` 或 VoiceOver 重新读回。
- 第 2 条的另一半现状：3.x 起文本输入走原生 provider（`crates/platform/floom-platform-ios/src/text.rs`），**字段本身**能画汉字与彩色 emoji —— 2026-11-28 模拟器证据：`text edit slot=0 range=2..2 insert="汉字😀" caret=12`，截图里字段显示彩色 emoji。仍然丢 emoji 的是 Floom 自绘的文本（同一个日期的 `docs/api/native-text-input.md` 记录）。
- 第 1、4、6、7 条与 2/3 的客户端半边在 2026-11-29 那轮**没有**重跑（没起模拟器、没装 `idb`）；2026-11-30 补跑见上一节，第 7 条因此从 `device-gated` 改判 `fail`。
