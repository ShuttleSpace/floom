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
| `clock` | 可选秒数 | 读宿主的逻辑动画时钟；带秒数则推进该时钟并请求一帧，返回推进后的值（随后那一帧本身再加一个名义步长） |
| `perf` | — | 已呈现帧数与最后一帧耗时：`frames=<n> frame_ms=<ms\|none> paint_ms=<ms\|none>`；还没有帧时两项时间为 `none` |
| `press` | 标签 | 以辅助技术客户端的身份投递 `Activate`（不是点心，是走 `take_accessibility_actions` 那条门） |
| `clipboard get` | — | 读桌面剪贴板；`clipboard=none` 表示这个后端够不到剪贴板，不是"剪贴板是空的" |
| `clipboard set` | 余下整行即文本 | 写桌面剪贴板，返回 OS 是否收下 |
| `insets` | — | 平台报告的"被系统界面盖住"的边距：`insets=top 62 right 0 bottom 34 left 0`。答 0 的意思是**这个后端没往宿主报过**（不是"设备没有状态栏"），所以它同时是一个后端能力的读数 |
| `screenshot` | 文件路径 | 把**上一帧的像素**写成 BMP（不是重画一帧）。GPU 后端回读最后一帧纹理；没有可读帧的后端答 `shot=none` |
| `receipt` | — | 正在回答的构建：`receipt=mtime_ns=<u128> exe=<路径> bytes=<大小>`（可执行文件的 mtime，纳秒）。不比源码，源码比较在知道源码树的一侧做 |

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
floom drive clock            # 读逻辑时钟
floom drive clock 60         # 跳过一段动画，不用等 60 秒
floom drive perf             # 帧数与最后一帧耗时（毫秒）
```

线上格式刻意不是 JSON：一行请求进去，若干行回答出来，最后一行是单独的 `.`（SMTP 的形状）。原因有二——`floom-app` 没有 serde 依赖，以及驱动输出要被人和 agent 直接读、直接抄进账本，`button|Increment|0,0,78,22|activate` 比 JSON 好读。

未知命令必须回答而不是忽略：`tpa 1 2` 得到 `unknown=tpa 1 2`。驱动拿到沉默就会去怪应用。

## 4. 已经证明的

- 通道本身在真的端口上跑通（`crates/app/floom-app/tests/drive_server.rs`，10 个测试）：请求到达才回答、`tree` 到的是有序的管道行、**按 `tree` 给出的矩形中心点一下就能按下那个按钮**（驱动不需要知道布局）、未知命令有回答、`clock` 读/推进可解析、`perf` 在无帧时有 `none` 且呈现后带帧数/耗时、`Server` 销毁后端口能被重新绑定。
- 词汇表本身（`crates/app/floom-app/tests/drive.rs`，9 个测试）：按名字按按钮并观察到回调、按占位符找到输入框并输入、`key tab` 点亮键盘焦点环并移动焦点、**输进系统控件持有的输入框**（`typing_reaches_a_field_the_os_owns`：`FakeNativeProvider` 授权后点开框，`type "hi"` 落进共享缓冲区）、`clock` 推进逻辑时钟让动画走到目标而不用等墙钟、`perf` 随请求帧增加并给出最后一帧的 frame/paint 时间。
- 真机（macOS，`/tmp/mactext`，2026-12-01）：`floom drive tree` 返回 `0|group|||0,0,360,240|`、`2|text_field|😀汉 emoji||0,22,320,66|activate`、`3|text_field|multiline||0,74,320,170|activate`；`tap` 返回 `tapped=true`；`state` 返回 `native_text=true native_slot=Some(0)`；`type` 返回 `typed=true` 且缓冲区确实被写（同一次运行里 `mactext: buffer = …` 与驱动写入的指针一致）。

## 5. 顺带修掉的真缺陷

- `WidgetHost::set_native_text_state` 改了共享缓冲区却**不请求新帧**。平台那边编辑文本时不发 winit 事件，此前靠 50 ms 的轮询遮住了，于是"改了文本但标签/`on_frame` 还是上一帧"。现在它置 `content_dirty`，一次编辑必然换来一帧。
- **驱动写入之后没有帧**。`content_dirty` 只说明"这一帧的内容变了"，事件驱动的循环（macOS/Windows/Linux 的 winit）仍要有人去要一帧；之前只有窗口事件会去要，于是一次驱动 `type` 写进缓冲区、语义树也更新了，屏幕上却还是上一帧。现在 `WinitClosureApp::about_to_wait` 在 `runner.host().needs_frame()` 为真时主动 `request_frame`（`crates/app/floom/src/platform.rs`），驱动那一侧用 `Driver::needs_frame()` 断言这件事（`tests/drive.rs`）。
- **macOS 字段编辑器的第二份文本**。NSTextField 进入编辑后，真实文本在共享 field editor 里，`text()` 读的是它；而 `set_text` 只写 `stringValue`，编辑器里那份保持旧值，下一次读回来就是一次"删除"编辑，把刚写进去的内容又覆盖掉。现在 `set_text` 在存在编辑器时同步写两份（`crates/platform/floom-platform-desktop/src/text.rs`）。
- **线上格式把用户能打的空格吃掉**。`Request::parse` 之前 `trim()` 整行再 `trim_start()` 掉分隔符，于是 `type " world"` 到宿主手里变成 `world`，连打两个空格也只留一个。现在只去掉行尾换行、再只去掉一个分隔字符，`type` 之后的内容原样保留（`tests/drive_server.rs::the_wire_keeps_every_space_a_person_could_type`）。
- `NativeTextState` 的语义标签只在控件自己重建节点时更新。所以**账本要引用输入后的值，必须读应用状态，不要读 `tree` 那一行的 label**（测试里明确写了这一点）。

## 6. 还不能的

（2026-12-17 更新：`press`、`clipboard`、`screenshot` 都已补上；GPU presenter 也能回读最后一帧；三个移动宿主也已接线；文件选择仍未补。）

- **`screenshot` 读的是 presenter 自己最后呈现的像素，不是重画一帧**。软件 presenter 直接交 CPU 缓冲；GPU presenter 复制最后一帧的 target 纹理并回读（会停顿设备），只在有人要截图时付这个代价。没有帧的后端仍答 `shot=none`。
- **`perf` 只报最后一帧，不是分位数**。`frames` 是 runner 启动以来呈现的帧数，`frame_ms` 是最后一帧的墙上时间（含 presenter 的等待/同步），`paint_ms` 是宿主自己的布局/绘制部分；要分布或 GPU pass 时间，仍需探针脚本。
- **时钟是逻辑时钟，不是墙钟**。`clock <seconds>` 推进宿主的动画时钟并请求一帧，用来跳过 60 秒动画而不用真的等；它不是墙钟计时器，也不驱动平台定时任务。`settle` 仍只等应用自己不再要求帧。
- **文件选择没有驱动词**。`pick-file` 一类的操作会让驱动卡在一个必须有人按的模态框上，所以刻意没做；行的证据仍是 `/tmp/macfd` 那种手工记录。
- **`type` 的回读仍然是"宿主知道的缓冲区"，不是"屏幕上看到的字"**。2026-12-02 之后 macOS 上两者已经一致（字段编辑器、帧、语义树三处都跟上，
  证据见 §5），但 `typed=true` 的定义没变：它说的是"几帧之后缓冲区里仍然是写入的值"。要证明"显示了什么"，用 `screenshot` 或人眼。
- **Windows / Linux 没有驱动证据**。通道代码对它们同样有效（同一段 `WinitClosureApp`），但这两台机器眼下不可用，账本里那两行仍是手工命令。

## 7. 下一步

1. Windows / Linux 各跑一遍 `floom drive`，给那两本账补上同一节。
2. 收掉 §6 最后一条：查清 AppKit 字段编辑器的回灌，让"驱动输入"能直接当证据。
3. 文件选择：一个不会卡住自动化的形态（预置选择 + 记录"谁被问了"），而不是让驱动等人按按钮。

## 一条命令验证（`floom verify --host`）

Exact 的 `verify` 是"构建 + 测试 + 明暗 + 多屏宽 + a11y 树"一份报告；Floom 先做能做的部分：
`floom verify <DIR> --host macos` 在三条 source 步骤之后启动 app、经驱动通道问它能否真正呈现并响应，
任一失败则非零退出：

| 检查 | 问的是 |
|---|---|
| `fresh-build` | 应用的 `receipt` mtime 不早于 `DIR` 里最新的源码（`rs/toml/tsx/ts/ets` 等，跳过 `target`/`.git`/`node_modules`/`build`）——拒绝驱动过期的构建；失败时提示重跑 `cargo build` 和 `floom verify` |
| `settles` | `settle` 在 8 帧上限内停下——app 会静止，而不是每帧都要重画 |
| `tree-non-empty` | 至少有一个语义节点——它真的画了东西，不是空窗口 |
| `controls-are-named` | button / text_field / link 等控件都有非空 label（`static_text` 不算） |
| `interaction` | `tree` 里至少有一个具名且带 `activate` 的控件；对它发 `press <label>`，要求 `pressed=true`，随后 `settle`、`perf`、`tree` 都仍应答，目标控件、前后帧数与 settle 帧数写进 `detail`（`settle` 到上限是允许的动画帧数，不是失败；没有可激活控件或未具名会明确失败） |
| `process-still-running` | 交互后启动的 app 进程仍在运行（`try_wait` 没有拿到退出状态） |
| `frame-has-content` | 交互之后 `screenshot` 写出的 BMP 至少有一个像素与背景不同——不是一张只有底色的空白帧；失败说清是 `shot=none`、文件读不到还是全空白 |

端口不写死：app 用 `FLOOM_DRIVE=127.0.0.1:0` 绑定并打印 `floom: driving on <addr>`，CLI 读
那一行。报告写在项目命令的默认工件目录（`<app>/target/floom-artifacts/<name>/verify-report.json`，可用
`--artifact-dir` 覆盖）的 `verify-report.json`，带 `host`、`commit`、`build_mtime_ns` 和
`source_mtime_ns`（证据会过期，先把"哪个提交、哪台宿主、哪个构建"记下来）。截图的 BMP 写到同目录的
`verify-shot.bmp`，检查通过时作为 artifact 记进报告；`--no-artifacts` 时报告只打印、临时截图用完即删。软件 presenter 和 GPU presenter（回读最后一帧纹理）都能答，
读不到帧的后端仍写 `shot=none` 并让检查失败。`--host` 只接受本机宿主，手机/模拟器
的验证仍是 `docs/testing/manual-checks.md` 里的行。实现在
`crates/app/floom-cli/src/host_verify.rs`，客户端共用 `crates/app/floom-cli/src/drive.rs` 的 `ask`。
