<!-- SPDX-License-Identifier: MIT -->
<!-- SPDX-FileCopyrightText: The Floem Authors -->
# 性能与资源

本库的硬性要求不是"跑分"而是**预算**：每个数字都有定义、有当前值、有门禁、有证据位置。
低于预算才允许发布；下降必须有书面理由，不能靠删功能达成。

## 指标台账

| # | 指标 | 定义 | 当前值 | 门禁 | 证据 |
| --- | --- | --- | --- | --- | --- |
| P1 | headless 体积底线 | 空 floom 应用 release 二进制 | **485,904 B（≈0.5 MiB）** | `just gate size`，3 档各 10% | `docs/baselines/floom-2-size-baseline.json` |
| P2 | 实际应用体积 | showcase / 带窗口 demo | `floom-showcase` 11.9 MiB；`floom-window --features real` 11.1 MiB | 同上 | 同上 |
| P3 | 默认 feature 图 | 默认不链窗口/GPU/工具 | 由 `feature_graph.rs` 守 | `cargo test -p floom --test feature_graph` | `crates/app/floom/tests/feature_graph.rs` |
| P4 | 空闲帧数 | 无输入 8 s 内的重绘次数 | **2** | 冒烟测试，人工比对 | `FLOOM2_WINDOW_IDLE=1 FLOOM2_WINDOW_IDLE_SECS=8 cargo run -p floom-window --features real` |
| P5 | 空闲 CPU | 同上区间的 CPU 时间 | **0.15 s（≈0.5% 核）** | 同上 | 同上 |
| P6 | RSS / 峰值内存 | 常驻与峰值 | **峰值 14.8 MiB**（1,000 行树 + 300 帧后 15.0）；`WidgetHost` 基线 9 MiB（字体上下文） | 有（`just gate resources`：峰值 ≤ 基线 +10%，基线 15,908,864 B；单测另有 300 帧增长 < 8 MiB） | `crates/app/floom-app/tests/memory.rs` + `docs/baselines/floom-2-resource-baseline.json` |
| P7 | GPU 时间 / 显存 | GPU pass 时间（timestamp query，Vello 提交前后的两个 stamp）；另报 submit→readback 墙钟时间（含一次像素拷贝） | **GPU pass 4.67 ms median / 5.50 ms p95**；submit→readback 7.53 ms median / 8.82 ms p95（Apple M4 Pro / Metal，1280×800 @2×，141 rect + 300 glyph run，30 帧）；显存 **167.5 MiB allocated，30 帧 delta +0.00 MiB**（只 Metal 能答，见下） | **无**（探针有数字，阈值待多机样本） | `scripts/manual/probe-gpu-time.sh` + `crates/render/floom-renderer-vello/tests/gpu_time.rs` |
| P8 | 逐帧分配 | 稳定态每帧 heap 分配次数 | 稳定态帧 **1 次分配**（预算 ≤8），到 100k 节点不随节点增长（10/100/1k/10k 组 × 10 叶） | 有（`just gate resources` 按 1 次/帧的基线卡，单测另有 ≤8 的断言） | `crates/app/floom-app/tests/allocation.rs` + `floom-2-resource-baseline.json` |
| P9 | 帧时间 | 热基准 median，10% 阈值 | 9 条预算 best-of-N 全绿，能绿能红；**真实 window loop 已有探针**（2026-12-02） | `scripts/check-perf-budgets.sh`、`scripts/manual/probe-frame-budget.sh` | `floom-2-budget-baseline.json` |
| P10 | 首帧 | 启动→首次绘制 | 2,000 节点树首帧 **≤1 帧**内全部绘制，之后无欠账（本机 6.4 ms，无头） | 有（帧数） | `crates/app/floom-app/tests/latency.rs` |
| P11 | 输入延迟 | tap → 画面提交 | tap **不需要额外帧**：点击自身的那一帧就把新状态画进场景（本机 308 µs，无头）；提交后 `needs_frame` 与 damage 均为空 | 有（帧数） | `crates/app/floom-app/tests/latency.rs` |
| P12 | 损伤面积 | 一帧内脏矩形占比 | `DamageRegion` ≥8 区溢出为整帧；`SceneFrameQueue` 有界、丢最旧 | 隐含在 P4 | `crates/core/floom-scene` |

**判据**：P1–P6、P8–P11 已有门禁；P6/P8 的门禁是 `just gate resources`（2026-11-29 起有基线、能绿能红）；P7 现在有**探针**（2026-11-29，单机可复现数字）但没有阈值——阈值要等多机样本，否则就是一台笔记本的阈值。显存仍是缺口：wgpu 没有 VRAM 查询接口。P12 只有机制，没有量化。

## 基准清单（Criterion，9 组预算 + 11 个 bench 目标）

| crate | bench | 测什么 |
| --- | --- | --- |
| `floom-layout` | `incremental` | 子树变更后的重排 |
| `floom-runtime-core` | `element_arena` | 元素查找与脏传播 |
| `floom-virtual` | `scroll` | 可视区计算 |
| `floom-text` | `shaping` | 文本整形 |
| `floom-renderer-software` | `self_draw` | CPU 光栅化 |
| `floom-renderer-vello` | `scene_render` | GPU 场景渲染 |
| `floom-native` | `rows` | 原生视图槽复用 |
| `floom-signal` | `selector` | 选择器订阅成本 |
| `floom-animation` | `frame_rates` | 动画时钟 |
| `floom-accessibility` | `tree` | 语义树更新 |
| `floom-widgets-data` | `virtual_rows` | 虚拟化数据行 |

纪律：基线是**单主机**数字（macOS / Apple M4 Pro）。异构 runner 上比绝对时间会假红，所以热基准不进 CI，进的是"固定参考机 + 归档数字 + 人工复核"。`SKIP` 不算 `PASS`。

## 竞品对照（官方自报，未在同机复测）

| 项目 | 体积 | 空闲 / CPU | 内存 | 性能 |
| --- | --- | --- | --- | --- |
| BUI | 单文件 6.3–6.9 MB（按 features 裁剪） | idle 0% CPU，hover 只重画碰到的 widget | 图片缓存预算 256 MiB | 稳定帧 0 分配；1000 缩略图 p99 2.9 ms / 100 MB；~5 ms 首帧 |
| nsh.dev | Web ~1.1 MB；Rust 版 12.4–16.5 MB | 引擎启动 75–155 µs | macOS ~19 MB（裸窗 17 MB） | 120 FPS；p95 <4 ms；tap→commit ~0.12 ms |
| slint | runtime <300 KiB RAM | 嵌入式导向 | 极低 | AOT，可纯 CPU |
| tauri | ~600 KB（借系统 WebView） | 前端 HMR | 借 WebView | 由前端决定 |
| dioxus | Web hello ~50 KB；桌面 <3 MB | — | — | VDOM 粗粒度 |
| makepad | `--strip / --wasm-opt / --brotli / --profile=small / --no-threads` | — | — | 自研 GPU 2D/3D |
| flutter | 引擎自带（大） | Impeller 预编译 shader | — | stateful hot reload ~978 ms |

读法：floom 的 P1（0.5 MiB）与 nsh(1.1 MB)/dioxus(<3 MB)/BUI(6.3 MB) 同量级或更优；P4/P5 是 BUI "idle 0% CPU" 的可测等价物；P9 是本清单里最严的性能证据。
**差距不在引擎，在"预算没接线"**：P7（GPU/VRAM）有探针数字但没有阈值；P6、P8、P10、P11 已有门禁（见上表）。

## 命令

```sh
just gate size                        # P1/P2，3 档 10%
just gate resources                   # P6/P8，峰值 RSS +10%，稳定态分配次数
./scripts/check-resource-budgets.sh --update   # 重录基线（连测三次取最差）
./scripts/manual/probe-gpu-time.sh           # P7，真实适配器上的帧成本（探针，无阈值）
./scripts/manual/probe-frame-budget.sh       # P9，真实 window loop 的间隔/整帧/绘制三组数字（探针，无阈值）
just gate perf                        # P9，读基线 JSON
./scripts/check-perf-budgets.sh       # 直接跑热基准
FLOOM2_WINDOW_IDLE=1 FLOOM2_WINDOW_IDLE_SECS=8 \
  cargo run -p floom-window --features real   # P4/P5
```

## 已知会伤害预算的实现缺陷

- **OHOS 上屏路径**：`RequestBuffer` 之后的早退不 `AbortBuffer`（队列泄漏）、失败仍 `Flush`（脏帧上屏）、三个 atomic 非成组（与 release 竞争）、`stride` 单位按字节用。详见 [platforms.md](platforms.md#已定位缺陷)。
- **iOS 汉字渲染成豆腐**：`parley`/`fontique` 在 iOS 找不到汉字字体，OHOS 有 `ohos_font.rs` 同款修复。这是"渲染 bug"里唯一会让人误判为性能问题的（观感黑块）。
- **组件硬编码颜色**：不影响帧时间，但让主题切换与暗色模式产生整树重绘（因为 token 变了而组件不读 token）。

## 待办（对应 G11–G13）

1. ~~`just gate resources`：RSS / 峰值 / 逐帧分配三类基线与阈值（P6、P8）~~ → 已落地
   （2026-11-29）：`scripts/check-resource-budgets.sh` 跑两个测试、读它们打印的数字、与
   `floom-2-resource-baseline.json` 比（RSS 允许 +10%，分配按绝对次数），退出码 0/1/2 与体积
   门禁一致；`--update` 连测三次取最差，因为峰值 RSS 单次采样会被后续运行反超。
2. GPU 时间与显存采集（P7）——**探针已落地**（2026-11-29，GPU timestamp 已接）：`scripts/manual/probe-gpu-time.sh` 跑
   `crates/render/floom-renderer-vello/tests/gpu_time.rs`，在真实适配器上渲染固定场景 30 帧并打印
   `median/p95/worst`。两列分开读：`submit_to_readback_*` 含 CPU 编码、submit、GPU 完成与一次 readback 拷贝，
   是**窗口上屏成本的上界**；`gpu_pass_*` 用 timestamp query 夹住 Vello 提交前后的 GPU 时间；end pass 要先等提交完成再
   resolve（wgpu 27/Metal 上不等会读到旧值或 0），所以它是两 stamp 之间、含两次极小 timestamp
   pass 与等待的 GPU 跨度，不是裸 kernel 时间。没有 `TIMESTAMP_QUERY` 的适配器
   把 GPU 数字报成 `none` / `timestamps=unavailable`，不编造。显存现在有一个能读的数（2026-12-04）：wgpu 没有 VRAM 查询，但 Metal 设备自己有
   `currentAllocatedSize`，所以 `VelloGpuPresenter::allocated_bytes()` 经 HAL 读它，探针打印
   `gpu-memory: allocated=167.5MiB … delta=+0.00MiB`（30 帧）。读法要说准：这是**驱动自己的分配总量**，
   不是 Floom 需要的显存；有用的是 delta——它说缓存到平台期而不是每帧漏一份缓冲。其它后端没有这个计数器，
   探针就只打时间那一行。两个测量各起一个进程，因为同进程里第二个 presenter 会把总量翻倍。阈值待多机样本。
   像素**正确性**已不再只靠 Metal：`GPU pixels on lavapipe` 在 Mesa 的软件 Vulkan 上跑同一批 11 个测试。
   Apple M4 Pro 上的探针读数：`gpu_pass_median=4.67ms gpu_pass_p95=5.50ms`，同轮 `submit_to_readback_median=7.53ms`。
3. ~~首帧与输入延迟基线（P10、P11）~~ → 已用**帧数**而非毫秒落地（`tests/latency.rs`）：毫秒数在无头 runner 上不可持守，帧数跨机器成立；真机毫秒仍待设备。
4. `floom-devtools` 的 `budget_exceeded` / 分配计数从 headless 协议接到真实 window loop（当前 app wiring pending）。
   **帧时间那一半已接**（2026-12-02）：`RunStats::frame_time` / `RunStats::paint_time` 在真实 loop 里由
   `AppRunner::render` 自己计时，`FLOOM2_FRAME_BUDGET=<n>` 让 `examples/floom-window` 跑 n 帧后打印
   `interval/frame/paint` 三组 median 与 p95（`scripts/manual/probe-frame-budget.sh`）。这台机器上：
   `frames=180 interval_median=16.65ms interval_p95=17.46ms frame_median=16.61ms frame_p95=17.44ms paint_median=0.05ms paint_p95=0.07ms`
   ——**读法**：interval 是"每帧间隔"，vsync 下等于显示器刷新率，只证明这一帧装得下，不证明还有余量；
   `frame` 含 `present`（Metal 上它阻塞到 swap chain 给出 drawable，所以几乎等于 interval）；
   `paint` 是宿主自己那半（布局 + 绘制 + 场景编码），0.05 ms 说明瓶颈不在 CPU 侧。
   GPU 的执行时间由上面的 offscreen timestamp 探针单独报 `gpu_pass_*`，不混进这里的 `frame`/`paint`。
5. ~~体积第 4 档（desktop + software 组合）~~ → 已落地（2026-12-02，6,479,208 B）。
6. ~~发布记录表~~ → 已建（见下表），每次发布加一行。

## 版本记录

六类数字固定：体积 / 空闲 CPU / 内存 / 帧时间 / 分配 / GPU。空着的格子写"未测"，
不写"很快"。

| 版本 | 体积（headless 下限 / showcase / desktop-gpu macOS / Linux） | 空闲 | 内存（1000 行峰値） | 帧时间 | 分配（settled 帧） | GPU |
| --- | --- | --- | --- | --- | --- | --- |
| 0.2.0（未发布，2026-11-25） | 485,904 B / 11.9 MiB / 11,626,912 B / 20,115,008 B | 8 s 内 2 帧，CPU 0.15 s | 14.8 MiB | 2000 行首帧 6.427 ms；tap→提交 308 µs | ≤8 次/帧 | GPU pass 4.67 ms median / 5.50 ms p95；submit→readback 7.6 ms median（M4 Pro/Metal，1280×800@2×） |

## 体积门禁现在两套宿主各一份（2026-11-23）

`Size budgets on ubuntu-24.04` 让 G11 在 CI 里也有牙：Linux 的数字与 macOS 差很多
（`floom-window --features real`：11,626,912 B → 20,115,008 B），所以基线与宿主绑定，
脚本用 `FLOOM_SIZE_BASELINE` 选文件。差距本身记在
`docs/release-policy.md` 的「大小」一节，是待解释的问题而不是放宽预算的理由。

**仍未进 CI**：Criterion 的耗时基线（`check-perf-budgets.sh`）。它比体积更容易受
宿主影响，单机上"同机不同次"的抖动就能吃掉 10% 预算；要么先在 runner 上测出抖动
范围，要么换成"相对某次基线提交"的形式。在那之前它是本地门禁，文档里按本地门禁写。
