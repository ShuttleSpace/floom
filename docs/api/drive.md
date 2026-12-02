# 驱动一套 Floom 应用

> 2026-12-01。凡是本文件说的"能"，都有 `crates/app/floom-app/tests/drive.rs`、`tests/drive_server.rs` 或一次真实运行的输出在后面；说"还不能"的地方也写清楚。

## 1. 为什么要一套词汇表

在 2026-11 之前，同一个问题在四个平台上要问四遍：iOS 用 `idb`，Android 用 `adb`，OpenHarmony 用 `hdc` 加 `uitest`，macOS 用 `osascript`。四套命令的措辞、坐标含义、成功判据都不一样，于是 `docs/gates/*.md` 里的证据不可横向比较，也常常过期。

Expo 的 Exact 把这件事做成了一个 driver：`tree`、`screenshot`、`tap`、`type`、`state`、`settle` 等操作，每个 host 只负责把调用搬过自己的边界（见 `docs/competitors/expo-exact.md`）。Floom 抄的是这一层，不抄它的 DSL、JS 逻辑层和自研布局引擎。

**判据**：驱动不是录屏回放。每个操作合成的都是真实的 `PlatformEvent`，应用分不清是手指还是驱动。

## 2. 词汇表

定义在 `crates/app/floom-app/src/drive.rs`：

| 操作 | 参数 | 回答 |
|---|---|---|
| `tree` | — | 每个节点一行：`index\|role\|label\|value\|x0,y0,x1,y1\|actions`，按 (y0, x0, label) 排序 |
| `state` | — | `focused=… nodes=… keyboard_nav=… native_text=… native_slot=…` |
| `tap` | `x y` | 在该逻辑坐标按下并抬起 |
| `tap-label` | `label` | 按名字命中控件再点 |
| `type` | 文本 | 向持有键盘的输入框输入 |
| `key` | `tab`/`enter`/`escape`/`backspace`/`space`/`arrow-*`/单字符，可加 `shift` | 一次按下 |
| `settle` | 帧数上限 | 跑到应用不再要求新帧为止，返回跑了多少帧 |
| `press` | 标签 | 以辅助技术客户端的身份投递 `Activate`（不是点心，是走 `take_accessibility_actions` 那条门） |
| `clipboard get` | — | 读桌面剪贴板；`clipboard=none` 表示这个后端够不到剪贴板，不是"剪贴板是空的" |
| `clipboard set` | 余下整行即文本 | 写桌面剪贴板，返回 OS 是否收下 |
| `screenshot` | 文件路径 | 把**上一帧的像素**写成 BMP（不是重画一帧）。没有可读帧的后端答 `shot=none` |

`tree` 按坐标排序而不是按元素 id，因为 id 每次运行都不同，账本要引用的是"第几行的哪个控件"。

`type` 有两条路，因为应用真的有两套文本框：框架自绘的框走 `ImeCommit`；**系统控件持有的框**走向共享缓冲区的区间编辑——和平台自己的输入法报上来的形状一样。对系统控件合成按键是故意被丢掉的（框架不许编辑平台正在编辑的文本），所以驱动如果只会"发按键"，就会输进空气并把它当作通过。

## 3. 怎么用

应用侧：启动时带上环境变量即可，宿主在 `window_created` 里绑定端口并在每一轮循环处理请求。
端口而不是 unix socket，因为桌面宿主也要在 Windows 上跑，只存在于一个平台上的通道不是"一套"通道。
写 `:0` 让系统挑一个空闲端口，启动日志会把真正绑上的地址打出来。

```sh
FLOOM_DRIVE=127.0.0.1:7878 ./target/debug/myapp
# 或
FLOOM_DRIVE=127.0.0.1:0 ./target/debug/myapp     # floom: driving on 127.0.0.1:53412
```

驱动侧（`crates/app/floom-cli/src/drive.rs`）：

```sh
floom drive tree                      # 默认读 FLOOM_DRIVE，也可以 --at 127.0.0.1:7878
floom drive tap-label Increment
floom drive type "hello"
floom drive state
floom drive settle
```

线上格式刻意不是 JSON：一行请求进去，若干行回答出来，最后一行是单独的 `.`（SMTP 的形状）。原因有二——`floom-app` 没有 serde 依赖，以及驱动输出要被人和 agent 直接读、直接抄进账本，`button|Increment|0,0,78,22|activate` 比 JSON 好读。

未知命令必须回答而不是忽略：`tpa 1 2` 得到 `unknown=tpa 1 2`。驱动拿到沉默就会去怪应用。

## 4. 已经证明的

- 通道本身在真的端口上跑通（`crates/app/floom-app/tests/drive_server.rs`，5 个测试）：请求到达才回答、`tree` 到的是有序的管道行、**按 `tree` 给出的矩形中心点一下就能按下那个按钮**（驱动不需要知道布局）、未知命令有回答、`Server` 销毁后端口能被重新绑定。
- 词汇表本身（`crates/app/floom-app/tests/drive.rs`，4 个测试）：按名字按按钮并观察到回调、按占位符找到输入框并输入、`key tab` 点亮键盘焦点环并移动焦点、**输进系统控件持有的输入框**（`typing_reaches_a_field_the_os_owns`：`FakeNativeProvider` 授权后点开框，`type "hi"` 落进共享缓冲区）。
- 真机（macOS，`/tmp/mactext`，2026-12-01）：`floom drive tree` 返回 `0|group|||0,0,360,240|`、`2|text_field|😀汉 emoji||0,22,320,66|activate`、`3|text_field|multiline||0,74,320,170|activate`；`tap` 返回 `tapped=true`；`state` 返回 `native_text=true native_slot=Some(0)`；`type` 返回 `typed=true` 且缓冲区确实被写（同一次运行里 `mactext: buffer = …` 与驱动写入的指针一致）。

## 5. 顺带修掉的两个真缺陷

- `WidgetHost::set_native_text_state` 改了共享缓冲区却**不请求新帧**。平台那边编辑文本时不发 winit 事件，此前靠 50 ms 的轮询遮住了，于是"改了文本但标签/`on_frame` 还是上一帧"。现在它置 `content_dirty`，一次编辑必然换来一帧。
- `NativeTextState` 的语义标签只在控件自己重建节点时更新。所以**账本要引用输入后的值，必须读应用状态，不要读 `tree` 那一行的 label**（测试里明确写了这一点）。

## 6. 还不能的

（2026-12-01 更新：`press` 与 `clipboard` 已经补上，见 §5.1；文件选择仍未补。）

- **只有一个宿主接上了**。目前是桌面（winit，macOS / Linux / Windows 共用这段）路径：`crates/app/floom/src/platform.rs` 的 `WinitClosureApp::window_created` 绑定、`answer_driver` 应答。iOS、Android、OpenHarmony 的循环还没有各自调 `poll()`/`serv()`，路线图 P0-4 的"四个 host 都把调用搬过边界"因此只完成了四分之一。
- **`screenshot` 还没有**。Exact 的驱动能截图、能出胶片（filmstrip）；Floom 的驱动目前只能读树和状态，要看画面还得走系统截图工具。
- **没有可寻址时钟**。`settle` 只等应用自己不再要求帧，不能把时间往前拨 60 秒去跳过动画。
- **账本还没有一行引用驱动跑出来的结果**。`docs/gates/*.md` 里 2026-12-01 之前的行仍然是 `idb`/`adb`/`hdc`/`osascript` 的记录。
- **`type` 打进系统控件之后，回读还不可信**。`typed=true` 的确切含义是"宿主知道的那个缓冲区在几帧之后仍然等于写入值"，
  **不是**"字段上显示出来了"。macOS 演示应用里这两个就会分叉：缓冲区写进去了，控件自己的缓冲区没跟上，
  标签还是旧值，还出现过一次由 AppKit 字段编辑器回灌的替换（`HI` 两个字符），原因未查清。
  因此**在查清之前，不要把"驱动输入"写进任何平台的账本行**。

## 5.1 三个新 op 为什么存在

账本里有三类行，指针、键盘、文字都到不了：辅助技术的 `AXPress`、剪贴板、文件选择。以前这三行的证据只能靠"人眼看 + 另一个脚本"，于是每次重跑都要重学一遍工具。

- `press <label>`：客户端不是点一下，而是对语义元素要 `Activate`；runner 走 `take_accessibility_actions` → `WidgetHost::activate`，和点击最终落同一个函数。后端没有这道门就返回 `false`（`Platform::push_accessibility_action` 默认实现），而不是假装成功。
- `clipboard get` / `clipboard set <text>`：`Platform::clipboard()` 返回 `None` 时驱动说 `none`。macOS 上 `clipboard set` 之后 `pbpaste` 能读到，才算真写到系统剪贴板——进程内字符串不算。
- `screenshot <path>`：写的是 presenter 自己保留的像素，不是"再画一帧再存"——重画的图和用户看到的可以不一样，那样截图就不配当证据。因此只有软件 presenter（CI 的像素门禁、无头 harness）能答，GPU presenter 答 `shot=none`：它的帧在设备上，要在 present 之前多拷一份才拿得到，那是另一件事。BMP 而不是 PNG 是因为 PNG 编码器是一个依赖，五个头字段不是；`sips -s format png shot.bmp` 转换即可。
- 文件选择**还没有** op：它要回答"面板弹出来了吗、选了哪个"，而那需要平台把对话结果回传给驱动，比前两个大。

## 6.1 Android：属性而不是环境变量

Android 的应用进程是 shell fork 出来的，没有可以继承的环境变量，所以驱动地址走系统属性：

```bash
adb shell setprop debug.floom.drive 127.0.0.1:7912
adb -s <serial> forward tcp:7912 tcp:7912
floom drive --at 127.0.0.1:7912 tree
```

属性读取在 `crates/platform/floom-platform-android/src/drive.rs`（`__system_property_get`，`debug.` 前缀无需权限）；`FLOOM_DRIVE` 仍然优先，方便能设环境的宿主。绑定一个监听套接字需要 `android.permission.INTERNET`——这是套接字本身的要求，不是通道加的，所以示例的 manifest 显式声明了它，SDK 不会替应用偷偷加。

2026-12-01 在 Redmi K30 Pro（Android 12，serial `3acc2e3b`）上跑通：

```
floom-android: driving on 127.0.0.1:7912
0|group|||0,0,360,640|
1|static_text|clicked 0 times||0,0,393,23|
2|button|click me||0,39,160,79|activate
3|text_field|tap me, then type||0,95,260,135|activate
4|text_field|multiline…||0,151,260,247|activate
```

`tap-label "click me"` → `tapped=true`，再读 `tree` 得到 `clicked 1 times`；`tap-label "tap me, then type"` → `native_text=true native_slot=Some(0)`；`type "abc"` → 设备截图里字段就是 `abc`。一处诚实的说明：`type` 当场返回 `typed=false`，因为写进文本框要走 UI 线程，两帧之内读不回来；停一下再读 `tree` 是 `3|text_field|abc|`。

## 6.2 OpenHarmony：启动参数

ability 既没有可继承的环境变量，`param set debug.*` 在模拟器上也报 `errNum 1001`。所以地址走启动参数：

```bash
hdc shell "aa start -a EntryAbility -b com.honorbox.reminder --ps floom_drive 127.0.0.1:7912"
hdc fport tcp:7912 tcp:7912
floom drive --at 127.0.0.1:7912 tree
```

`EntryAbility.onCreate` 从 `want.parameters['floom_drive']` 取出，经 `nativeApi.drive(address)`（`floom_harmony_drive`）存进 Rust 侧的一个静态量，`drive_server()` 在 `FLOOM_DRIVE` 缺席时读它。绑定监听套接字需要 `ohos.permission.INTERNET`。

2026-12-01 在 DevEco 模拟器（`127.0.0.1:5555`）上跑通：

```
0|group|||0,0,707,707|
2|button|Floom on OpenHarmony||0,0,173,24|activate
3|static_text|😀🎉👍 汉字 ✓→★ emoji||0,24,320,52|
4|text_field|输入 CJK…||0,52,320,96|activate
5|text_field|多行输入…||0,96,320,192|activate
```

`tap-label "Floom on OpenHarmony"` → hilog `FloomHarmony: tapped`；`tap-label "输入 CJK…"` → `native_text=true native_slot=Some(0)`，ArkTS 侧 `native text commands [{"kind":"focus","slot":0}]`；`type "hi"` → `typed=true`，命令 `{"kind":"set",…,"value":"hi","selection":{"anchor":2,"focus":2}}` —— 值真的到了 ArkUI 的输入框里。

## 7. 下一步

1. iOS / Android / OpenHarmony 的循环各接一次 `Server`（每个 host 一次 `poll` + `answer`，词汇表本身不用动）。
2. `screenshot`：给 `Presenter` 一个"读回当前帧"的入口，驱动返回 PNG 路径。
3. 账本改造：每行的证据改写成"一条驱动命令 + 它的输出"，并把当前那批手工命令标注为历史记录。
4. 收掉 §6 最后一条：查清 AppKit 字段编辑器的回灌，让"驱动输入"能直接作为证据。
