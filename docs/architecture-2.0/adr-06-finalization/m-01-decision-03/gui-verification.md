<!-- SPDX-License-Identifier: MIT -->
# M-01-DECISION-03 — GUI Verification (Authorized, Targeted)

**授权:** M-01-DECISION-03 §3 定向 GUI 验证；只允许验证与提出记录建议。
**基线:** HEAD `ad6eeb331931723dbe981bc1b408b7ba6139a43d`，branch `main`。
**采集时间:** 2027-01-02T11:27Z–11:33Z（UTC）。

## 1. 环境与隔离判定

| 项 | 值 |
|---|---|
| 主机 | macOS 26.7 (25G229)，Darwin arm64，Apple M4 Pro |
| 会话 | `launchctl managername` = `Aqua`（真实 Window Server 会话） |
| 工具链 | 显式 `PATH=/Users/humphrey/.rustup/toolchains/1.99.1-aarch64-apple-darwin/bin`；`RUSTC`/`RUSTDOC` 未设置；shell 默认 1.100.1 未用于本轮 |
| 独立环境 | **不可得** —— `dscl . list /Users` 只有 `daemon, humphrey, nobody, root`；UTM / Parallels / VMware Fusion / VirtualBox / docker / tart / lume / multipass 均不存在 |

隔离判定：任务要求"使用隔离 macOS 测试环境"且"不写入用户日常使用的通用系统剪贴板"。
**产品路径** `system_write_text` 硬编码 `NSPasteboard::generalPasteboard()`
（`crates/platform/floom-platform-desktop/src/clipboard.rs:49-53`），没有环境变量、feature 或公共参数
可把它重定向到私有 pasteboard。因此**产品路径的端到端隔离验证在本环境不可执行**，按任务 §3
"如果无法获得隔离环境，停止执行并报告"处理。

以下三项是**隔离的、不触碰通用剪贴板的**实际执行；第四项是授权范围内被停止的产品路径验证。

## 2. 已执行项

### 2.1 仓库自带私有 pasteboard 单元测试（隔离，但断言被跳过）

```text
cargo test -p floom-platform-desktop --features winit --offline --locked clipboard -- --nocapture --test-threads=1
```

- 退出码 **0**；`running 2 tests`；`test result: ok. 2 passed`。
- 关键诊断（`raw/logs/cargo-clipboard-test.log`）：

```text
test clipboard::tests::text_round_trips_through_the_pasteboard ... floom-platform-desktop:
this process has no pasteboard daemon (write=true, changeCount=0), skipping the round trip;
the general pasteboard is covered by scripts/manual/macos-smoke.sh
```

- 该 `ok` 来自提前 `return`：`crates/platform/floom-platform-desktop/src/clipboard.rs:315`
  `if !wrote || pasteboard.changeCount() == 0 { eprintln!(..); return; }`，其后的
  `assert_eq!(read_text(&pasteboard)..)` 与 `"你好，世界"` UTF-8 往返断言**均未执行**。
- 同日志里的 `tests/lifecycle.rs::desktop_clipboard_and_ime` 只断言能力位
  （`crates/platform/floom-platform-desktop/tests/lifecycle.rs:14-19`），不能升级本项。

**结论: SKIPPED / NOT VERIFIED。退出码 0 不等于通过。**

### 2.2 独立命名 pasteboard 探针（隔离，通过）

探针在仓库外（`/tmp/m01d03/pbprobe3.swift`，源码存档 `raw/logs/pbprobe3.swift.txt`），
写入 `NSPasteboard(name:)` 而非 `generalPasteboard()`，随机 nonce
`93cbfe8bfbdbd85e68c1bf651e485765`，writer 持有 8s，两个独立 reader 进程读取。

Writer（`raw/logs/pbprobe3-writer.log`）：

```text
PASS named_write_ok
PASS named_changeCount_positive            named_changeCount=1
PASS named_read_back_matches
general_changeCount_before=476 after=476   PASS general_changeCount_unchanged
general_sha256_before=51f1271e81e6c503c06469f1fdf72196c2426f5408511c6f2a389f21dba5aac2 after=same
PASS general_content_unchanged             WRITER_VERDICT=pass
```

Reader 1 / Reader 2（`raw/logs/pbprobe3-reader1.log`、`pbprobe3-reader2.log`，exit 0）：

```text
mode=read changeCount=1 value=floom-m01d03-nonce-93cbfe8bfbdbd85e68c1bf651e485765  READER_VERDICT=pass
```

**结论: PASS —— 但仅证明"隔离可行 + 通用剪贴板未被写入"，不证明产品路径。**
产品路径写的是 `generalPasteboard()`；本探针写的是命名 pasteboard，两者是不同的字节。

### 2.3 用户通用剪贴板未被本轮写入

`general_changeCount` 476 → 476 且内容 SHA-256 前后一致（§2.2）。本轮**没有**写入用户通用剪贴板。

副作用：命名 pasteboard `floom-m01d03-93cbfe8bfbdbd85e68c1bf651e485765` 留在 pasteboard 服务中
（`changeCount=1`）。它不是通用剪贴板，不影响任何应用；系统会在服务回收时清理。记为 U-07。

### 2.4 产品路径隔离 GUI 验证（授权，但停止）

| 字段 | 值 |
|---|---|
| 状态 | **NOT EXECUTED** |
| 原因 | 产品路径硬编码 `generalPasteboard()`，且无独立 macOS 用户会话/虚拟机 |
| 依据 | `raw/verification-results.json` `PRODUCT-PATH-ISOLATED-GUI`；任务 §3 "无法获得隔离环境，停止执行并报告" |

## 3. 既有产品路径证据是否仍描述当前 HEAD

M-01-DECISION-02 曾在真实窗口执行产品路径并得到跨进程读取
（`docs/architecture-2.0/adr-06-finalization/m-01-decision-02/raw/verification-results.json`：
`GUI-CLIPBOARD-ROUNDTRIP` `matched=true`、`CROSS-PROCESS-READ` `CROSS_PROCESS_ASSERT=pass`、
`PASTEBOARD-CHANGECOUNT` 377 → 378）。

本轮 shell 复核该证据是否仍适用于 HEAD `ad6eeb33`：

```text
git diff --stat 867c8677e14e61f946080fc7fd19cf1197ebb205 ad6eeb331931723dbe981bc1b408b7ba6139a43d \
  -- crates/platform/floom-platform-desktop/src/clipboard.rs \
     crates/platform/floom-platform-desktop/src/winit_backend.rs \
     crates/app/floom-app/src/drive.rs crates/app/floom-app/src/drive/server.rs \
     crates/app/floom/src/lib.rs crates/app/floom/src/platform.rs
DIFF_EXIT=0   DIFF_BYTES=0
```

六条链文件在两个基线之间字节相同，因此 D-02 的产品路径结果**事实上描述当前 HEAD**。
这是"前序证据 + 链未变"，不是"本轮隔离产品路径通过"。

## 4. 诚实结论

| 问题 | 回答 |
|---|---|
| 本轮是否真正通过产品路径 GUI 验证？ | **没有。** 该项 NOT EXECUTED。 |
| 是否有可用的隔离环境？ | 没有；已按任务要求停止并报告。 |
| `write` / `read_back` / `changeCount` / 跨进程 是否有本轮实测？ | 命名 pasteboard 探针有（§2.2）；产品路径没有。 |
| 是否触碰用户通用剪贴板？ | 没有（476 → 476，内容哈希不变）。 |
| 因此 `ImplementationEvidence` 应记为什么？ | 本轮证据只到 **`Partial`**。`Present` 需先把证据文件纳入版本控制并修正 `reason`，见 `final-record-proposal.md` §3。 |
