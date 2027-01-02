<!-- SPDX-License-Identifier: MIT -->
# M-01-DECISION-02 — Initial Record Verification

**对象:** `desktop_macos` × `clipboard` × `nspasteboard`
**基线:** HEAD `867c8677e14e61f946080fc7fd19cf1197ebb205`，branch `main`，工作区干净
**日期:** 2027-01-02（UTC）
**授权:** M-01-DECISION-02 Stage 2 定向 GUI 验证；仅允许验证和提出记录建议

## 1. 环境与既有验证入口

- 主机：macOS 26.7 (build 25G229)，Darwin arm64；WindowServer pid 436；`launchctl managername` = `Aqua`。
- Swift：`/Applications/Xcode.app/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/bin/swiftc`。
- 工具链：显式 `PATH=/Users/humphrey/.rustup/toolchains/1.99.1-aarch64-apple-darwin/bin`，`RUSTC`/`RUSTDOC` 未设置；shell 默认 1.100.1 未用于本轮验证。
- 复用的既有入口：
  - Gate 定义：`docs/gates/macos.md:10`（item 4，历史为 **pass**），TCC 说明 `:75-97`，drive clipboard 证据 `:128`。
  - 实现：`crates/platform/floom-platform-desktop/src/clipboard.rs:43,49,56,62,70`；`winit_backend.rs:831-833`。
  - 单元测试：`clipboard.rs:303`（`text_round_trips_through_the_pasteboard`）、`:332`（empty read）。
  - Driver 源码：`scripts/manual/macos-gate/drv.swift`（SHA-256 `251326bb...`）。
  - 既有 smoke 断言：`scripts/manual/macos-smoke.sh:35-40` 要求 `matched=true` 与 focus 行。

## 2. 权限与 driver 检查

命令：

```text
bash scripts/manual/macos-gate/build-drv.sh /tmp/floom-macos-drv
/tmp/floom-macos-drv trust
```

结果（exit 0）：`ax trusted=true`；`screen-recording hint: CGRequestScreenCaptureAccess=true`。
TCC 已具备；本轮未修改系统隐私权限，也未尝试绕过 TCC。

## 3. 结果

| 检查 | 命令 | 退出码 | 实际结果 |
|---|---|---|---|
| Driver 构建 | `bash scripts/manual/macos-gate/build-drv.sh /tmp/floom-macos-drv` | 0 | 生成 `/tmp/floom-macos-drv` |
| TCC 检查 | `/tmp/floom-macos-drv trust` | 0 | `ax trusted=true`；Screen Recording 可用 |
| Headless clipboard 测试 | `cargo test -p floom-platform-desktop --features winit --offline --locked clipboard -- --nocapture` | 0 | 测试通过但关键断言被跳过；**NOT VERIFIED** |
| GUI 构建 | `cargo build --package=floom-macos --features real --offline --locked` | 0 | 生成 `target/debug/floom-macos`；仅有警告 |
| GUI 读写与 round-trip | `FLOOM2_MACOS_EXIT_SECS=8 ./target/debug/floom-macos > /tmp/m01d02-app.log 2>&1` | 0 | `matched=true`，真实断言执行 |
| 跨进程读取 | `/tmp/floom-macos-drv pb-read` | 0 | 读回 `pasteboard=floom-macos clipboard probe 3e7b`；比较断言 `CROSS_PROCESS_ASSERT=pass` |
| Pasteboard 变更计数 | 临时 `/tmp/m01d02-pbinfo` | 0 | `changeCount` 377 → 378；types 含 `public.utf8-plain-text` |

关键 GUI 日志（文件已在清理时删除，内容转录于 `raw/verification-results.json`）：

```text
GPU adapter: Apple M4 Pro (Metal)
floom-macos: window surface 480x320 at scale 2
floom-macos: widget tree mounted (4 nodes)
floom-macos: clipboard write=true read_back=Some("floom-macos clipboard probe 3e7b") matched=true
floom-macos: text field focused
floom-macos: focus None -> TextInput@2
floom-macos: exit watchdog fired after 8s
```

### Headless 跳过说明（不得记为 PASS）

单元测试输出：

```text
floom-platform-desktop: this process has no pasteboard daemon (write=true, changeCount=0), skipping the round trip; the general pasteboard is covered by scripts/manual/macos-smoke.sh
test clipboard::tests::an_empty_pasteboard_reads_as_no_text ... ok
test clipboard::tests::text_round_trips_through_the_pasteboard ... ok
```

退出码为 0，但私有 pasteboard 的 round-trip 断言因 `changeCount=0` 被跳过；因此 headless 路径
标记为 **SKIPPED / NOT VERIFIED**，不用于支撑 `Present` 结论。

### GUI 结论

实际执行并成立的断言：

1. 写入后应用内读回、比较：`write=true`，`read_back` 等于探针字符串，`matched=true`。
2. 写入后 NSPasteboard `changeCount` 增加（377 → 378）。
3. 独立跨进程 driver 读取到相同字符串，shell 比较通过（`CROSS_PROCESS_ASSERT=pass`）。
4. 既有 gate 的等价检查（window surface、matched、focus）均出现在日志中。

因此建议的认证事实为：

- `ImplementationEvidence = Present`
- `CertificationStatus = Pending`
- **不声明 `Supported`**；无正式记录、无矩阵条目、无 Provider 注册、无独立 Review 完成。

## 4. 边界与副作用

- 通用系统剪贴板被既有 example 探针写入 `floom-macos clipboard probe 3e7b`；写入前的内容未保存，
  也未恢复。私有 pasteboard 的 headless 路径未被实际验证（见上）。
- 仅覆盖当前 macOS 26.7 / Apple M4 Pro 环境；未验证其他平台、target、feature 或构建链。
- 未修改源码或测试；未创建矩阵文件、Provider 注册或 `CertificationRecord`。
- raw 记录：`raw/verification-results.json`、`raw/baseline.json`。
