<!-- SPDX-License-Identifier: MIT -->
<!-- SPDX-FileCopyrightText: The Floem Authors -->
# Gate: OpenHarmony

| # | Item | Status | Evidence |
|---|------|--------|----------|
| 1 | Official example starts + basic interaction | pass | `examples/ohos` (arm64-v8a HAP via `cargo ohos-app package`, DevEco SDK 26.0.0) on the DevEco emulator instance `Mate X7` (HarmonyOS 7.0.0): hilog `ffi: surface_created 2210x2416 density=3.125` then `first RedrawRequested dispatched` — no panic; the screenshot shows the complete counter UI (fonts included — `HarmonyOS_Sans*` registered from `/system/fonts` because OHOS has no fontconfig). Interaction, both directions, on the emulator tap: `+` → `Value: 0` becomes `Value: 1` (render #2–#6 dispatched), `-` → back to `Value: 0`. Took three root-cause fixes to get here: the XComponent touch callback's second parameter is a `NativeWindow` handle, not the event (must go through `OH_NativeXComponent_GetTouchEvent`); the ui-events reducer built touch `PointerState` with `scale_factor: 1.0` so hit-testing divided physical pixels by 1 instead of 3.125; and nothing ever calls `ohos_winit_runtime_frame`, so `frame_ready` gated all repainting after the first frame. **Re-verified 2026-09-27** on the same image, after the N-API single-module + cross-thread marshalling work (see Notes): `surface_created 2210x2416 density=3.125` → `dispatching can_create_surfaces` → `create_window` → `first RedrawRequested dispatched`, with `0` occurrences of `ecma_vm cannot run in multi-thread` / `Failed to register platform bridge` / `SIGABRT` and a stable pid. The tap leg (`+` / `-`) was not re-driven in that run. **Re-verified again 2026-09-27** with the HAP rebuilt after the native-lib packaging fix (Notes): same startup chain plus `[floom] a11y tree updated: {…}` ×3 logged from the JS thread (tid 7491 = pid), and the tap leg **was** re-driven this time — tapping `+` renders `Value: 1`, tapping `-` renders `Value: 0` (emulator screenshots), pid 7491 stable throughout, `0` crash markers.  **2026-11-27 — the 2.x path (`floom-platform-harmony` + `examples/floom-ohos`).** HAP `com.honorbox.reminder` (1.7 MB) installed on the DevEco emulator at `127.0.0.1:5557`: hilog shows `buffer w=2210 h=2208 stride_raw=8840 size=19518720` (stride in bytes, one frame exactly), `ink=40461 bbox=0x0-540x74` (a 173x24-point button at density 3.125), `presented 2210x2208 stride=8840 flush_rc=0`, and `host size=Size { width: 707.2, height: 706.56 } scale=3.125 nodes=3`. The screenshot shows the label and the button at the right size. Interaction: `uitest uiInput click 200 158` -> `touch points=1 x=200.000000 y=37.000000` -> `FloomHarmony: tapped`, i.e. hit-test and click handler both ran. This took one root cause, not three: **fontique has no OpenHarmony backend**, so `GenericFamily::SansSerif` resolved to nothing, text measured 0x0 and the button collapsed to its padding — registering `HarmonyOS_Sans` *and* calling `set_generic_families` is what fixed it. Touch reaches Rust through `DispatchTouchEvent` -> `floom_harmony_touch(x, y, phase)` (component pixels) -> queue -> drained before each pump as `PointerMoved`/`PointerButton` with the coordinates divided by the display scale. |
| 2 | IME Latin + one CJK | pass | `floom_harmony_text_input(bytes, len)` queues UTF-8 and the frame loop turns each entry into `PlatformEvent::ImeCommit` (2 tests: a commit is taken once; null/empty/invalid UTF-8 is refused). The C++ bridge exports it as `textInput(str)` on the module, and `hvigorw assembleHap` links it. Originally missing: an ArkUI `TextInput` overlay that gets focus when a Floom field does — until that existed nothing called `textInput`; it was added and is verified below. The shape it took, so nobody has to rediscover it: `Index.ets` puts a 1x1 transparent `TextInput` in a `Stack` over the XComponent, `onChange` calls `nativeApi.textInput(value)`; it is focused *only* while a Floom field has focus, which needs one exported predicate (`floom_harmony_wants_ime() -> bool`, polled by a 200 ms `setInterval` in the page, `focusControl.requestFocus('floom-ime')` / `clearFocus()`). **2026-11-27 进展**：`Index.ets` 现在有那个覆盖层（1×1、`opacity(0)`、`hitTestBehavior(HitTestMode.None)`），`onChange` 调 `nativeApi.textInput`；`examples/floom-ohos` 多了一个 `TextInput`（`nodes=4`，第二块 25×39 点）。设备证据：`ime commit "汉字 selfcheck"` —— ETS → napi → Rust → `PlatformEvent::ImeCommit` 整条链在模拟器上通了（这句由 `aboutToAppear` 推入）。**2026-11-27 收口（设备复验）**：**键盘可以驱动** —— 早前 `uitest uiInput inputText` 的 `29201` 是把命令用错了（该命令是 `inputText <x> <y> <text>`，先点坐标再输入）；字段已聚焦时应使用 `uitest uiInput text '汉字abc'`。XComponent 触摸 y = 设备 y − 121（状态栏），于是 `uitest uiInput click 300 260` → `FloomBridge: touch points=1 x=300.000000 y=139.000000` 命中字段；随后注入 → `FloomHarmony: ime commit "汉字abc"`（17:03:59.403, pid 14656）。截图显示字段里 `汉字abc` + 光标，汉字正常出字形；另一张截图显示 placeholder `输入 CJK…`。HEAD `d4abda0d` 重编的 HAP 安装到 `127.0.0.1:5557` 后复验；文本落到字段的 Rust 侧（3.x 现状：这条链已由原生 provider 的 range edit 取代，2.x 的 `crates/floom/src/platform/text_field_host.rs` 这个名字不存在了——Rust 侧用例见 `crates/platform/floom-platform-harmony/src/text.rs` 与 `crates/app/floom-app/tests/native.rs::native_edit_lands_in_the_field_that_is_not_focused`）。 |
| 3 | a11y label + Default action | device-gated: not exercised on emulator | accessibility tree retained in-process; OHOS native bridge not yet wired |
| 4 | Clipboard read/write | device-gated: not exercised on emulator | clipboard adapter pending |
| 5 | File pick / share-open as applicable | device-gated: not exercised on emulator | file picker UI/bridge pending |
| 6 | Safe area insets | device-gated: not exercised on emulator | `WindowHandle::safe_area()` public accessor pending |
| 7 | Focus + basic keyboard nav | device-gated: not exercised on emulator | focus indicator/ring not yet painted in root `floom` example |
| 8 | CI/target compile | pass | The `ohos-check` job also builds `--package=floom-ohos`, so the example link (harmony + widgets + text + `native_window`) is covered, not only the backend crate; both OHOS targets build: `cargo build -p ohos --target aarch64-unknown-linux-ohos` → `libohos.so` (ARM64 ELF), and `--target x86_64-unknown-linux-ohos` → x86-64 ELF; `cargo check` for `floom-platform-harmony` clean on both. The arm64-v8a HAP from item 1 was packaged by `cargo ohos-app package` (hvigor chain) with the same source tree. |

**2026-11-28 收口（SDK 原生 provider）**：item 2 的正式通路不再是 1×1 隐藏框 + 整串提交，而是 `floom_widgets::TextInput` 每帧请求 `NativeViewKind::TextInput` 并带 `NativeTextState`；`HarmonyTextProvider` 把 create/layout/set/focus/blur 命令以 JSON 交给 ArkTS，ArkTS 按 slot 渲染 ArkUI `TextInput`/`TextArea`，`onChange` 把 `TextChangeOptions` 的 UTF-16 区间换算成 UTF-8 字节区间，经 `nativeTextSet` 回到 Rust，host 按 **slot** 把 `TextEdit` 应用到该字段自己的共享 buffer，再触发原有 `on_change(String)`。设备证据（`hdc -t 127.0.0.1:5555`，HAP 5086141 B，`11-28 18:37`）：输入 `abc` 得到 `slot=0 range=0..0 insert=a caret=1`、`range=1..1 insert=b caret=2`、`range=2..2 insert=c caret=3`，每次都跟一条 `"kind":"set"` 且 `"value"` 依次为 `a`/`ab`/`abc`；`uinput -K -d 2055 -u 2055 -i 100` → `range=2..3 insert= caret=2` + `set value="ab"`；多行框输入后只有 `slot=1` 的 edit 与 set，`slot=0` 仍为 `ab`；`😀@#%&*[]{}` 在原生字段里出字形；62 字符单行仍裁剪并横向滚动到尾部且光标可见；多行自动换行并在固定框内纵向滚动；长按出系统菜单（粘贴/全选/自动填充/拍摄输入/小艺帮写）。**同日修掉的两个真缺陷**：(1) `TextEdit` 不带 slot、host 用 `native_focus` 猜 buffer，人手点原生字段时 Floom 侧没有焦点，edit 被 `debug_assert!(false, "a native text edit arrived without a bound buffer")` 丢掉（release 下静默）——改为 `NativeViewProvider::take_text_edits(slot)` 按 slot 取，host 按 slot 写 buffer；(2) ArkTS `codePointOffset` 在字符边界返回上一个字符的起点，导致 range 整体左移一位——改为返回 ≤ offset 的最大边界。回归覆盖：`cargo test -p floom-app --test native` 的 `native_edit_lands_in_the_field_that_is_not_focused`，`cargo test -p floom-native`、`cargo test -p floom-platform-harmony`。

## Sign-off

- Spot-check date: 2026-09-24
- Re-verified: 2026-09-27 (item 1; same image), and again 2026-09-27 (item 1 incl. the tap leg, HAP rebuilt after the native-lib packaging fix)
- Re-verified: 2026-11-27 (item 1 on the 2.x path: render at the right size + tap reaching a click handler; see the dated paragraph in item 1)
- Re-verified: 2026-11-28 (item 2, the SDK path: `floom_widgets::TextInput` declares a native request, `HarmonyTextProvider` supplies it, ArkUI owns `TextInput`/`TextArea`; delete `range=2..3 insert= caret=2` → host `"kind":"set"` value `"ab"`, emoji `😀` renders inside the native field, 62-char single-line stays clipped and scrolled with the caret visible, multiline wraps and scrolls inside a fixed box, long-press raises the native menu — see the dated paragraph in item 2 and `../floom-wip/2026-12-23-01-workspace-tidy/docs-archive/progress-log.md` §6)
- Environment (device/simulator): DevEco Studio emulator instance `Mate X7` (HarmonyOS 7.0.0 / API 26 image), on macOS / Apple M4 Pro. HAP: `com.example.ohos`, arm64-v8a, packaged with `cargo ohos-app package --target arm64-v8a --sdk-version 26.0.0`; deployed over `hdc` to `127.0.0.1:5557`. (The 2026-09-27 re-verification rebuilt the HAP with `hvigorw assembleHap` directly and deployed to `127.0.0.1:5555`; the emulator is started with `Emulator -start "Mate X7" -instancePath ~/.Huawei/Emulator/deployed -imageRoot ~/Library/Huawei/EmulatorImages -bootMode coldboot`.)
- Reviewer: automated spot-check — every line above is verbatim hilog / screenshot from the run, not a reading of the source.

## 2026-12-01 驱动证据（`floom drive` 命令 + 它的输出）

地址走启动参数（ability 没有可继承的环境变量，`param set debug.floom.drive …` 返回 `errNum 1001`）：

```bash
hdc shell "aa start -a EntryAbility -b com.honorbox.reminder --ps floom_drive 127.0.0.1:7912"
hdc fport tcp:7912 tcp:7912
floom drive --at 127.0.0.1:7912 tree
```

`tree`（行 1 的渲染与命中面、行 2 的两个字段都在里面）：

```
0|group|||0,0,707,707|
1|group|||0,0,707,192|
2|button|Floom on OpenHarmony||0,0,173,24|activate
3|static_text|😀🎉👍 汉字 ✓→★ emoji||0,24,320,52|
4|text_field|输入 CJK…||0,52,320,96|activate
5|text_field|多行输入…||0,96,320,192|activate
```

- 行 1（起得来 + 引脚到底）：`floom drive --at 127.0.0.1:7912 tap 100 12` → `tapped=true`，hilog `FloomHarmony: tapped`；`tap-label "Floom on OpenHarmony"` 同样 `tapped=true`。
- 行 2（Latin + 一次 CJK）：`tap-label "输入 CJK…"` → `state` 给出 `native_text=true native_slot=Some(0)`，ArkTS 侧 `native text commands [{"kind":"focus","slot":0}]`；随后 `type "hi"` → `typed=true`，ArkTS 侧 `{"enabled":true,…,"kind":"set","multiline":false,"placeholder":"输入 CJK…","selection":{"anchor":2,"focus":2},"slot":0,"value":"hi","visible":true,"width":320.0,"x":0.0,"y":52.0}`。值走的是 OHOS 自己 IME 的同一条命令流。
- 行 3/4/5 仍无驱动面：OpenHarmony 后端没有 a11y 桥、没有剪贴板适配、没有文件选择能力，`press`/`clipboard` 在这条链上到不了东西。
- 行 7（焦点 + 键盘导航）：`key tab` → `pressed=true`，随后 `state` = `focused=Some(ElementId(GenerationalId { raw: 4294967298 })) nodes=6 keyboard_nav=true native_text=true native_slot=Some(0)`。**焦点确实移动了、ring 由 `HostPaintContext` 画（`keyboard_nav=true` 才画）**，但这一轮没有截到 ring 的图（截图时机 app 已退到后台），所以这一行保持 `device-gated`，只把"能驱动"这半记下来。


## Notes

- Items 1 and 8 are recorded with evidence rather than left blank: "it worked last
  session" is not a gate result.
- The tap coordinates were found by pixel-scanning the screenshot (sips → PNG →
  zlib), not by guessing from the layout: the `+` button's physical bbox is
  x 929–996 / y ~1055–1153, center (962, 1104). Same lesson as the Android run:
  log-derived coordinates are not click coordinates.
- Rendering itself needed its own fix chain earlier in the day: DGLES segfaults on
  EGL debug registration (drop `InstanceFlags::VALIDATION|DEBUG` on OHOS),
  desktop-limit device requests fail on the GLES adapter (`required_limits:
  adapter.limits()`), vger needs `VERTEX_STORAGE` that GLES 3.0 lacks and
  softbuffer has no OHOS backend — so tiny-skia presents through a wgpu GL
  surface blit.
- **2026-09-27 — N-API module wiring.** napi-rs 2.x never calls
  `napi_module_register` on OHOS, so the Rust cdylib was not an N-API module:
  `import … from 'libohos.so'` resolved to the wrong module and every floom
  export came back `undefined` (`register_platform_bridge is not callable`).
  A HAP links one N-API module, so `entry/src/main/cpp/napi_init.cpp`'s `Init`
  now ends with `napi_register_module_v1(env, exports)` — libohos.so fills in
  the very `exports` object `libentry.so` registers — and ArkTS imports floom
  from `'libentry.so'`. napi-rs also renames Rust `snake_case` exports to
  `camelCase`, so `FloomBridge.ets` calls `registerPlatformBridge` /
  `onFilePicked` / `onSharedFiles` / `onAccessibilityAction` / `onIme*`.
- **2026-09-27 — the HAP must contain `libohos.so`, and a green build does not
  prove it.** `libentry.so` carries `DT_NEEDED libohos.so` (CMake links the Rust
  runtime as a shared library), and hvigor only packs CMake outputs plus
  prebuilt `.so` under `entry/libs/<abi>/`. Removing the stale duplicate there
  (`ProcessLibs … Duplicated files found`) also removed the *only* packaged copy,
  so `clean` + `assembleHap` succeeded and produced a **1.4 MB** HAP with no
  native runtime — it would install and then fail at load, with no rendering.
  The correct state is a ≈ 43.9 MB HAP containing
  `libs/arm64-v8a/libohos.so` (42.6 MB stripped) **and** no duplicate from a
  second, differently-built copy. Check with
  `unzip -l entry/build/default/outputs/default/entry-default-unsigned.hap`.
- **2026-09-27 — cross-thread marshalling.** Registering the bridge exposed the
  next failure: once a bridge call actually ran, the process aborted with
  `Fatal: ecma_vm cannot run in multi-thread! thread:11644 currentThread:12000`
  (the a11y push, called from the event-loop worker). N-API values belong to the
  JS thread, and floom's OHOS runtime pumps the event loop on a worker. The fix
  is in `crates/platform/floom-platform-harmony/src/lib.rs` (2.x path `crates/floom/src/platform/ohos_bridge.rs` no longer exists): a thread-safe function is created at
  registration, and `call_bridge` runs inline when already on the JS thread or
  otherwise posts the closure and waits on a `Condvar`, degrading to `None` after
  5 s. Positive evidence that the round trip really crosses threads — not a
  silent timeout — is the ArkTS-side log emitted on the JS thread:
  `A03D00/JSAPP: [floom] a11y tree updated: {"root":…,"nodes":[{"id":…,"role":"button","label":"+"…}]}`
  (3×, tid 29653 = pid).

### 2026-11-27 三个未决：决定 + 当日设备收口

1. **返回键：选 B（语义正确的那条）**。`EntryAbility.onBackPressed` → napi → 新 `PlatformEvent::Back { window }`；host 默认"有可返回栈就 pop，没有就退出应用"。不做 A（映射成 `KeyCode::Escape`）——那会把"返回"这件事伪装成按键，等真做导航时两套语义会打架。改动跨 `floom-platform`（新变体）、`floom-app`（处理）、`examples/floom-ohos/ohos-demo`（`onBackPressed` + cpp 导出）三处，各配一个测试。
  **已收口（2026-11-27 设备复验）**：`uinput -K -d 2 -u 2 -i 100`（`KEYCODE_BACK = 2`，见 `multimodalinput/oh_key_code.h`）→ hilog `FloomHarmony: back`（17:10:09.756, pid 20030）→ 进程退出，`pidof com.honorbox.reminder` 为空。`onBackPressed → napi back() → floom_harmony_back → take_back_requests → PlatformEvent::Back → runner` 全链跑通；demo 没装 back handler，走系统默认退出（未处理的 `eprintln!` 不进 hilog），没有映射成 Escape。
2. **英文文本与光标高度/居中不一致**：光标现在用 `text_line_height_at(font_size)`（`measure_text("Hg")`），而文字基线是 `padding_vert + ascent(=line*0.8)`。两者对 Latin 应该一致；设备上看到"光标比字高且不居中"，说明还有一处用的是**框高**（可能是 `TextInputStyle` 之外的默认值，或 host 侧的 focus ring/caret 绘制路径）。下一步：在设备上把 `line`, `ascent`, `bounds` 三个数一起打出来（`crates/widgets/floom-widgets/src/text_input.rs` 的 paint 里已有全部输入），看是画错还是量错。
  **已收口（2026-11-27 设备复验）**：根因不是 host 框高，而是 `fill_text` 的原点用了框顶；`96a183e1` 把光标改成字形高度（`baseline - text_ascent_at`），`d4abda0d` 把文字顶改成 `bounds.y0 + (bounds.height() - font_size) / 2.0`。原始像素截图里光标从字形顶到字形底，与 `汉字abc` 的文字盒等高且垂直居中。
3. **CJK 打不进 TextInput（显示不出来）**：`examples/floom-ohos` 的 shaper 已注册 HarmonyOS Sans 且 `set_generic_families` 过，按钮文字因此能画；但 `fill_text` 走的是渲染器自己的字体上下文 —— 需要确认它与 `floom_text` 的注册是同一份。查法：在 `floom-renderer-*` 的 `fill_text` 里打印解析到的 face id，若与 shaper 注册的不一致，就是第二处字体上下文（macOS 上踩过同样的坑：一个进程三处字体库）。
  **已收口（2026-11-27 设备复验）**：不是第二处字体上下文；`21ad7c87` 修的是 OHOS 面表路径 —— 不存在的 `/system/fonts/HarmonyOS_Sans_SC_Regular.ttf` → `/system/fonts/HarmonyOS_Sans_SC.ttf`。错路径静默失败（Latin 仍画，汉字不画）；新 HAP 注入 `汉字abc` 后 hilog `ime commit "汉字abc"`，截图里汉字可见。
