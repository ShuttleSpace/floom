<!-- SPDX-License-Identifier: MIT -->
<!-- SPDX-FileCopyrightText: The Floem Authors -->
# Gate: Android

| # | Item | Status | Evidence |
|---|------|--------|----------|
| 1 | Official example starts + basic interaction | pass | `examples/floom-android` (arm64-v8a APK, `--features real`) on the API 34 emulator (`floom2api34`, `-gpu host`): logcat `GPU adapter: Apple M4 Pro (Vulkan)`, `widget tree mounted (3 nodes)`; three `input tap`s → `pointer -> button click, counter = 3` and the label reads `clicked 3 times` in the screenshot. **Re-verified 2026-09-25** on the current example (`examples/floom-android`, package `com.example.floom`, `floom_android_example-arm64-v8a-release.apk` signed by `scripts/build-apk.sh`): launch renders the counter (`+ Value: 0 −`) and the share-receive status line (`../floem-archive/docs/android/screenshots/launch.png`); one `input tap 455 1231` → label reads `Value: 1` (`tap_plus.png`), logcat shows `Displayed … +145ms` and Vulkan layer loading, no fatal lines. |
| 2 | IME Latin + one CJK | pass | Both halves, on device. **Latin**: typing on the soft keyboard produced `text field text="" preedit="gg" composing=true` (a composition, correctly *not* treated as text), then `text field text="gg " preedit="" composing=false` once space committed it. **CJK**: `text field text="你好世界" preedit="" composing=false` — four Han characters through `commitText`, intact (the screenshot shows them rendered in the field). The path is IME → anchor `EditText.Editable` → `BaseInputConnection.getComposingSpanStart/End` → `ImeCommit`/`ImePreedit` → the focused `TextField`; see *IME text* in `../floem-archive/docs/android.md`. |
| 3 | a11y label + Default action | pass | `AccessibilityNodeProvider` half landed 2026-11-22 (`crates/platform/floom-platform-android/src/accessibility.rs` + the scaffold's `FloomA11y.java`). On the API 34 emulator with TalkBack enabled, `uiautomator dump` shows the virtual nodes with device pixels — `text="Count: 0" class="android.widget.TextView" bounds="[0,137][945,179]"`, `text="Increment" class="android.widget.Button" clickable="true" bounds="[0,200][207,266]"` — and three TalkBack activations moved the counter to `Count: 3` (the label lands in the tree only after its first frame; TalkBack intercepts touch, so the path is `ACTION_CLICK` → `Java_dev_floom_android_FloomA11y_activate` → `WidgetHost::activate`). |
| 4 | Clipboard read/write | pass | One-shot probe in the example writes `floom-android clipboard probe 9f3c` and reads it back. The first read is denied (`ClipboardService: Denying clipboard access to com.example.floom, application is not in focus`) because it runs ~30 ms before `Displayed` — so the example re-reads after the first tap: `clipboard read after focus = Some("floom-android clipboard probe 9f3c") (probe survived: true)`. Confirmed independently from *outside* the process: `ClipboardService`'s own suggestion path logs a clip item whose text is the probe string, and the screenshot shows Android's paste-suggestion chip above the keyboard reading `floom-androi…`. Both directions, and the value outlived our process. |
| 5 | File pick / share-open as applicable | device-gated: SAF `open_file`/`save_as` code-complete but result delivery needs `FloomNativeActivity` subclass (see `../floem-archive/docs/android.md`); not exercised on emulator | needs `FloomNativeActivity` + Gradle/AGP integration |
| 6 | Safe area insets | pass | Safe-area applied through `WidgetHost::set_content_insets` 2026-11-22: the scaffold's content starts below the status bar (`Count: 0` at y=137 device px) and a tap on the button centre lands (`Count: 1`). Two readings are both correct and indistinguishable from the screenshot alone: a fullscreen window reports non-zero `systemBars()` insets, a non-fullscreen one has the space already yielded by the system and reports zero — the app pads to whichever it gets. **2026-12-04 更正**：脚手架那一半成立，但 `examples/floom-android` 曾经一点安全区都没应用（它自带 `AndroidWindowApp` 宿主，`apply_safe_area` 只在门面 `AndroidBackend` 里，`crates/app/floom/src/platform.rs:1332-1375`）。示例现在自己应用了，真机读数（Redmi `3acc2e3b`, 1080x2400）：`insets=top 0 right 0 bottom 16 left 0`，修之前同一条命令答全 0。`top 0` 这次是**对的**：该窗口是 `LAYOUT_IN_SCREEN FULLSCREEN`、`mFrame=[0,0][1080,2400]`，状态栏整个不画（截图顶部没有时钟），没有要躲的东西；会盖住内容的是底部手势条，那 16dp 就是 `bottom 16`。所以这条命令单独读不出它想分开的两件事——`top 0` 既可能是后端没报、也可能是真的没有系统条，这里是靠 `dumpsys window` 的窗口标志判掉的。 |
| 7 | Focus + basic keyboard nav | pass | Verified on device 2026-11-22 (API 34 emulator). `adb shell input keyevent 61` reaches the app — logcat `D floom : floom_platform_android::android: key KeyCode(3) pressed=true` — and the host-built ring follows the traversal: after the first Tab the ring's colour (26,115,232 ±25) fills 8,931 pixels in the label band (device y 120–175) and none in the button band; after the second Tab it is 0 there and 1,106 in the button band, i.e. focus moved from `Count: 0` to `Increment`. The ring itself is `WidgetHost::paint_focus_ring` (`crates/app/floom-app/src/lib.rs`, `FocusRing::DEFAULT`, four filled rects so every backend can draw it); `set_focus`/`move_focus` now mark the frame dirty, which is why focus moves at all. `AccessibilityNodeInfo.isFocused` is still not mapped from `SemanticsState::FOCUSED`, so the a11y side of focus stays open. The crash fixed 2026-09-25 stays fixed: 0 `Fatal signal`/`No pending exception` lines in the run. |
| 8 | CI/target compile | pass | `cargo check --package=floom-platform-android --target aarch64-linux-android` clean; the same `--features real` configuration produced the `.so` inside the APK item 1 launched from. Packaged by `scripts/build-apk.sh` (aapt2 → zipalign → apksigner), no Gradle/AGP. |

## Sign-off

- Spot-check date: 2026-11-22; items 3, 6 and 7 re-verified on the API 34 emulator (a11y provider, safe area, focus ring); item 7's crash had been fixed 2026-09-25
- Environment (device/simulator): Android emulator `floom2api34` (API 34, AVD), launched with `emulator -avd floom2api34 -gpu host` on macOS / Apple M4 Pro (host GPU → MoltenVK → Metal, so vello's compute pipelines run). APK: `floom-android-example` (09-24) / `floom-android-example` package `com.example.floom` (09-25), arm64-v8a, `--features real`.
- Reviewer: automated spot-check — every line above is verbatim logcat / `dumpsys` / screenshot from the run, not a reading of the source.

## 2026-12-01 驱动证据（`floom drive` 命令 + 它的输出）

先开通道，再起 app（`debug.floom.drive` 是系统属性，adb 可写；监听需要 `android.permission.INTERNET`）：

```bash
adb -s 3acc2e3b shell setprop debug.floom.drive 127.0.0.1:7913
adb -s 3acc2e3b forward tcp:7913 tcp:7913
adb -s 3acc2e3b shell am start -n com.example.floom/android.app.NativeActivity
floom drive --at 127.0.0.1:7913 tree
```

```
0|group|||0,0,360,640|
1|static_text|clicked 0 times||0,0,393,23|
2|button|click me||0,39,160,79|activate
3|text_field|tap me, then type||0,95,260,135|activate
4|text_field|multiline…||0,151,260,247|activate
```

- 行 1：`tap-label "click me"` → `tapped=true`，再 `tree` → `1|static_text|clicked 1 times||0,0,393,23|`（应用自己的状态动了）。
- 行 2：`tap-label "tap me, then type"` → `native_text=true native_slot=Some(0)`；`type "hi 汉"` → `tree` 里 `3|text_field|hi 汉||0,95,260,135|activate`，logcat `floom-android: text edit slot=0 range=0..6 insert="" caret=0` 然后 `range=0..0 insert="hi 汉" caret=0`，以及 `text field text="hi 汉" preedit="" composing=false` —— 值是从 `EditText` 回读出来的，不是我们写进去就算。注意 `typed=false`：这一行说的是"host 知道的缓冲变了"，而这个字段在 Android 上是 provider 每次 pump 回读的，回读值经过一次删除+插入，所以与"写进去的那个字符串"逐字相等并不成立。
- 行 7：`key tab` → `pressed=true`，`state` = `focused=Some(ElementId(GenerationalId { raw: 4294967297 })) nodes=5 keyboard_nav=true native_text=true native_slot=Some(0)`。
- **2026-12-04：行 3 的证据来自脚手架，不是 `examples/floom-android`。** 用真机（Redmi `3acc2e3b`）跑 `examples/floom-android`（`com.example.floom`，NativeActivity）时，`adb shell uiautomator dump` 只回三条节点 —— `FrameLayout [0,261][715,679]`、`EditText "tap me, then type"`、`EditText "multiline…"` —— 全是文本 panel 里的原生 `EditText`，Floom 自己的 `button "click me"` 与 `static_text "clicked 0 times"`（`floom drive tree` 里都在）**一个都没有**。原因不是 a11y 半没写：`crates/platform/floom-platform-android/src/accessibility.rs` 的 Rust 半在，但它要靠宿主里的 `dev.floom.android.FloomA11y` + `FloomSurfaceView` 的 `AccessibilityNodeProvider` 去拉树，而 `examples/floom-android` 只有 `AndroidManifest.xml`（`android.app.NativeActivity`，零 Java），仓库里唯一的 JVM 半是 `floom create --platforms android` 生成出来的（模板在 `crates/app/floom-cli/src/native_project.rs`），不是这个 example 的 APK 自带的。所以行 3 的 `pass` 描述的是 `floom create --platforms android` 生成的那个 Java 宿主，**不是这个 example 的 APK**；拿 example 当起点的人得到的是空的无障碍树。
- **2026-12-04：行 6 的安全区同样只对脚手架成立。** `examples/floom-android` 自带 `AndroidWindowApp` 宿主，从不调 `packages::safe_area::safe_area_insets()`；应用这一步的是门面里的 `AndroidBackend::apply_safe_area`（`crates/app/floom/src/platform.rs:1332-1375`）。新加的驱动操作 `insets` 直接在真机上把这个说清楚了：

```
$ floom drive --at 127.0.0.1:7913 insets
insets=top 0 right 0 bottom 0 left 0
```

  同一台机器（Redmi `3acc2e3b`，1080x2400，状态栏与手势条都在）上 `tree` 的第一个节点是 `1|static_text|clicked 0 times||0,0,393,23|`，内容从 y=0 开始 —— 也就是说这个宿主的窗口根本没给自己留边。`insets` 答 0 有两种含义（后端没报 / 设备确实没有系统条），这里靠第二个读数把两者分开了。
- **2026-12-04 待查（示例的绘制，不是 SDK）**：同一个示例窗口里 `clicked 0 times` 与 `click me` 画在同一块蓝色区域上，
  而 `tree` 给的是两个不同的框（label `0,0,393,23`、button `0,39,160,79` dp，密度 2.748）。文本字段和按钮的绘制位置与树一致，
  只有这个 label 的墨迹落在按钮框里。没有查到原因，也没改动 —— 记下来，免得下次当成"安全区改动弄坏了绘制"。
- 行 3/4 仍无驱动面：Android 后端没有 a11y 桥（`push_accessibility_action` 走默认实现，`press` 返回 `false`），剪贴板服务也未接进 `Platform::clipboard()`。这两行的证据仍然是人眼与 `adb` 命令，不是驱动输出 —— 记在这里，免得下次以为"四个宿主都通了"就等于"每一行都通了"。


## Notes

- Items 1, 2, 4, 7 and 8 are recorded here with evidence rather than left blank:
  "it worked last session" is not a gate result.
- Item 2 was closed the hard way. The channel (keyboard shown) was easy and the
  characters were not: `winit-android` implements no IME events at all, so the
  text had to be read back out of the platform's own anchor view — see *IME
  text* in `../floem-archive/docs/android.md` for the two traps that cost the most time (the
  composing span is on `BaseInputConnection`, not `Spannable`; and a soft-keyboard
  tap does not wake the app, so nothing is read until some other event arrives).
- Item 7's crash is a class of bug worth remembering: *swallowing a JNI `Err`
  without `exception_clear()` is a deferred process abort*. The exception sits
  pending on the thread and the next JNI call — sometimes seconds later, on an
  unrelated code path — kills the app with `No pending exception expected`.
  `AndroidJni::with_env` now clears on exit so the mistake cannot recur for
  Rust-initiated JNI; the `Java_dev_floom_*` entry points called *from* Java
  deliberately leave exceptions to propagate to the caller.
- This is the first gate file to be filled in. It is not a claim that the
  others are fine — see the other files in this directory.
