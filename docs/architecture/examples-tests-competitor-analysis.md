# Examples & Tests 竞品分析 — NSGo 与 MyGo

来源：实际源码，非 README。两仓库地址在本任务原文中给出，实际访问时发现：

- `https://github.com/mygo-go/mygo` 返回 GitHub 404，实际 MyGo 仓库为 `https://github.com/egoist/mygo`（Go desktop apps with native UI or web frontend，8.7k stars）。此差异需向用户报告并确认，不自行替换研究对象。
- `https://github.com/nsgo-dev/nsgo` 可访问，为 `nsh.dev` Native Shell 的 Go 移植，并非原文的 `nsh.go`；原文中的 `nsh.go` 理解应以本仓库为准。

每项结论均附源码路径；`适合 Floom` 列为结合 Floom 当前运行时、渲染器和平台抽象后的取舍决策，而非直接照搬。

| 能力 | Floom 当前实现（证据） | NSGo（证据） | MyGo（证据） | Floom 建议 |
|---|---|---|---|---|
| Headless Test | `floom-testkit` `TestApp`：FakePlatform + AppRunner + SoftwarePresenter，无窗口，`cargo test -p floom-testkit` 全绿（11 tests）；`floom-accuracy` headless snapshot 示例（9 个 Screen，PNG+JSON）。 | `nsgotest.Start(t, Root)` 默认 headless，`nsgotest.Main(m)`；`app.Advance(d)` / `FastForward(d)` 推进 manual clock，`DisplayRate(120)`；`-target macos -offscreen` 真平台无窗口。`nsgotest/render.go` 无窗口出图比较。 | `ui.NewTester(view, width, height)` 无窗口单位测试；每个输入/窗口步骤结束走一帧，禁止 sleep；`t.Parallel` 需 `ui.TakeTurn(t)`；`apptest` 用于构建后真实 app 的 socket 驱动 e2e。 | Floom 已有 `floom-testkit`，优先复用。不再新增独立 headless runner。可借鉴 NSGo 的 `-target <platform> -offscreen` 真平台无窗口模式作为平台 smoke 测试的补强。 |
| UI Selector | `floom-testkit::Selector { Id(NodeId), Label(String), Role(SemanticsRole) }`；`find`/`node`/`widget`/`tap`/`type_text` 均接受 `Into<Selector>`；标签/角色来自辅助技术树。 | `text:/id:/label:/hint:/value:/live:/state:/role:/view:` + `nth=<i>` + ` >> ` 链 + `/regexp/flags` 引号整串；`parseSelector`（`nsgotest/selector.go`）。 | 元素按 Label 或 text 查找，lookups 先查 overlay 层（dialog/popover/menu/toast），跳过隐藏/退出元素；`Find(s)` 返回展示框（含 pose/变换/drag 偏移）。 | Floom Selector 足够基础场景。可按需补充 `nth=` 链式选择和 overlay 优先，但不必照搬 NSGo 的字符串 DSL，保持 Rust 类型 API。 |
| Interaction | `TestApp::{tap, press, release, click, drag, key, key_with, commit, preedit, type_text, move_to, button}`；`drain()` 返回是否 repainted；`settle()` 等待树稳定（64 轮固定循环）。 | 步骤 Press/Type/Key/Drag/Touch/Scroll/Back/ChooseMenu/Surfaces/Trays/HotKey 等；`app.Find/Exists/Texts/LayoutTree/SpanStyle`；`-trace`、`-v`。 | `tt.Click/HasText/Texts/Untracked()`；`Click` 选第一个可点击且未被遮挡的匹配（按钮 label vs toast 文本消歧）；`tt.Stats()` 统计 Frames/Made/Measured/Arranged/Shaped/Painted/Reused/Moved/Bindings/DisposedMemos/Remakes。 | Floom 交互 API 已较完整。缺失：遮挡感知（MyGo）、响应式正确性诊断（MyGo Stats）、动画/定时的确定性推进（NSGo Manual Clock）。建议按需补充，不全盘照搬。 |
| Manual Clock | 无。`settle()` 用 64 轮固定循环，动画/定时测试非确定性风险。 | `app.Advance(d)` / `FastForward(d)` / `nsgotest.ManualFrames()`；测试时钟固定起 2026-01-01，代码用 `cx.Now()` 而非 `time.Now()`；`nsgotest.Measure()` 真钟测速。 | 虚拟时钟固定 `time.Unix(1_000_000, 0)`；`tt.Frame()` 推进 16ms，`tt.Advance(d)` 按 16ms 帧推进；`c.Now()` 是 tester 时钟。 | Floom 缺少 Manual Clock。动画与定时测试建议在分析 Floom 调度模型后引入显式时钟控制，替代固定循环 `SETTLE_ROUNDS`。 |
| Layout Assertion | `TestApp::bounds(node)` / `centre(node)` 返回 Rect/Point；`scene_nodes()`/`scene_ids()` 读场景；无专门布局断言 DSL。 | `app.LayoutTree` 读布局树；NSGo 选择器按 role/label 定位后读几何。 | `Find(s)` 返回展示框（bounds/unclipped bounds）；`tt.AccessByRole`/`AccessNamed` 返回丰富状态（Checked/Expanded/Selected/Busy/Disabled/Focusable/Focused 等）。 | Floom 已可通过 `bounds()`/`scene_nodes()` 做布局断言。不必新增 DSL，但可考虑暴露更完整的 AccessInfo（MyGo 风格）供语义/布局联合断言。 |
| Screenshot Golden | `floom-snapshot` `PixelSnapshot::assert_pixels`，`UPDATE_SNAPSHOTS=1` 生成 `snapshots/*.png`，失败写 `*-actual.png`；`floom-gallery` 6 个 PNG 金样；`floom-accuracy` headless PNG。 | `nsgotest.Render` 无窗口出图比较；`app.Screenshot("en/library")` 存 `.nsgo/test/screenshots/<target>/`；`-junit report.xml`、`-trace`。 | `ui.Render(view, w, h, scale)` CPU 出图；`golden.Match(t, tt, path, tol ...)`，基准按平台分（字体不同），`MYGO_UPDATE_GOLDEN=1` 显式更新，失败写 `*.got.png`，`Tolerance{Channel, PerMille}` 容差。 | Floom 已有 scene/semantics/pixel 三类金样。可借鉴 MyGo 的平台分基准与容差、NSGo 的跨后端契约截图，建议统一在 `floom-snapshot` 内，不新增 crate。 |
| Accessibility | `floom-accessibility` 语义树；`Selector::Role`/`Label` 读发布的语义；`floom-testkit` 可查 label/role；`role_takes_activation` 决定哪些角色可激活。 | `a11y_contract_test.go`；`nsgotest.RunBackendContract`；`-target` 真平台 a11y 契约。 | `AccessInfo` 结构（ID/Role/Name/Value/Description/Placeholder/Bounds/Checked/Expanded/Selected/Busy/Disabled/Focusable/Focused/SelStart/SelEnd/TextRuns/Lines）；`tt.UseScreenReader()`/`Announcements()`/`Alerts()`。 | Floom 语义树已可用。建议补充 MyGo 风格的 AccessInfo 丰富状态（焦点、选中、展开等）供断言，不必新增 screen runner。 |
| Platform E2E | `floom-window`/`floom-window-software`/`floom-macos`/`floom-android`/`floom-ohos` 分 device-gated；`floom-drive` wire 协议（tree/state/tap/tap-label/type/key/settle/clock/press/screenshot）；`docs/gates/*.md` 逐平台 8 项实测账本。 | `nsgo test -target <platform>` 真平台；`nsgo doctor` 列目标与缺失依赖；CI 分层（PR 按需跑，daily/nightly 全量含 Android emulator、Apple simulators、macOS live-window、stress、performance）。 | `plugins/automation` 通过 socket 驱动真实 app e2e；`apptest.Install()` build-tagged e2e 在 App.Run 前装 fake backend 以 60Hz 泵帧。 | Floom 已有平台矩阵与 drive 通道。缺失：明确的 Skip Reason 与环境缺失报告；建议在平台测试层统一“需哪些工具链/设备/模拟器/未满足即 Skip 并报告原因”。 |
| Test Artifacts | `FLOOM_ARTIFACT_DIR` 控制像素金样失败图写入位置；无 JUnit XML，无统一失败产物目录，无运行平台/renderer 信息记录。 | `-junit report.xml`、`-trace`；截图存 `.nsgo/test/screenshots/<target>/`；失败保留现场。 | 失败写 `*.got.png`；产物未明确统一目录（需源码进一步确认）。 | Floom 缺少 JUnit XML、Skip Reason、运行平台/renderer 元数据。建议在 `floom-testkit` 或测试 runner 层补充最小产物契约，不为形式增加依赖。 |
| Examples / Gallery | `floom-showcase`（7 路由单应用，default=gallery 拉全套）；`floom-gallery` 6 个 fixture（catalog 硬编码）；`floom-native-plugin`、`floom-probe` 等平台示例；`docs/examples.md` 表与 `run-golden-examples.sh` 列表、`docs_parity.rs` 三方一致性门禁。 | `examples/` 24 个（hello/gallery/previews/keyboard/a11ycanvas/widgets/tui/tray/pip/embed-* 等）；`examples/previews/app.go` `demos = map[string]func(cx) core.Node{}` 稳定 ID，`cx.HostParams()["demo"]` 选择 stage，文档 `preview=<id>` 与 demo 一一对应；`app_test.go` `TestEveryDemoShows` 遍历每个 id 断言，`TestDocsNameDemos` 核对 docs 标记与 demo 集一致。 | 无明确 gallery 目录；`ui.NewTester` 测单个 view，`apptest` 测真实 app。 | Floom 的 showcase/gallery 分离合理。可借鉴 NSGo `preview=<id>` 稳定 ID 与 docs/demo 一致性门禁，使 `docs/examples.md` 中的示例与 gallery fixture 可机器核对。 |

## 适合 Floom 的能力（按收益/风险排序）

1. **NSGo `preview=<id>` 稳定 ID 与 docs/demo 一致性门禁** — 低风险，高收益。Floom 已有 `docs_parity.rs`，可扩展为核对 gallery fixture ID 与文档示例一致。
2. **MyGo `Tolerance{Channel, PerMille}` 像素容差 + 平台分基准** — 低风险，中收益。Floom 像素金样目前是精确匹配；跨平台字体差异使容差有价值。
3. **NSGo Manual Clock** — 中风险，高收益。替代 `SETTLE_ROUNDS=64` 固定循环，需先分析 Floom 调度与动画模型。
4. **MyGo AccessInfo 丰富状态（焦点/展开/选中/忙碌）** — 低风险，中收益。扩充 `floom-testkit` 的语义断言。
5. **NSGo `-target <platform> -offscreen` 真平台无窗口** — 中风险，中收益。平台 smoke 测试的补强，需各平台后端支持 offscreen 渲染。

## 不适合 Floom 的能力（不予采纳，记录理由）

- NSGo `nsgotest.Main(m)` 的 Go 测试入口模式：Floom 是 Rust，`cargo test` 已是标准入口，无必要新增 `floom test` CLI。
- NSGo 字符串选择器 DSL（`text:/id:/...`）：Floom 已有类型安全的 `Selector` enum，不必引入字符串解析。
- MyGo `apptest` socket 驱动 e2e：Floom 已有 `floom-drive` wire 协议与本地 `FakePlatform`，功能重叠，无必要新增。
- 照搬 NSGo/MyGo 目录结构（`demos/`、`previews/`、`tui/`）：Floom 已有 `examples/` 与 `crates/devtools/`，移动文件本身不解决问题，违反“先理解现有体系”原则。

## 结论

Floom 当前已拥有较完整的测试基础：`floom-testkit`（headless 交互）、`floom-snapshot`（scene/semantics/pixel 金样）、`floom-gallery`（6 个 fixture）、`floom-accuracy`（headless 9 屏 snapshot）、`floom-drive`（跨平台驱动通道）、`docs_parity.rs`（文档-代码-脚本一致性门禁）。真正缺少的是：Manual Clock、像素容差与平台分基准、丰富的 AccessInfo 断言、JUnit/产物/平台元数据、统一的 Story/Scenario 元数据注册表。以上均可在现有 crate 内逐步补齐，无需新增 workspace 或大规模移动文件。
