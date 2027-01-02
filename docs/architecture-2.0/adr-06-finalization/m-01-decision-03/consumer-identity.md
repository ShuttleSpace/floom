<!-- SPDX-License-Identifier: MIT -->
# M-01-DECISION-03 — Consumer Identity Reconciliation

**基线:** HEAD `ad6eeb331931723dbe981bc1b408b7ba6139a43d`，branch `main`。
**问题:** 消费者路径是否真实经过 `NSPasteboard`，还是只根据类型名/平台名推断？

## 1. 结论

| 维度 | 结论 |
|---|---|
| 静态调用链 | **闭合（PROVEN）** —— 逐层读取源码，具体泛型实参由签名确定，不是类型名推断 |
| 运行时端到端 | **未闭合** —— 没有任何一次 `clipboard set` / `clipboard get` 请求被真实执行到平台层 |
| `DesktopPlatform`（进程内 `String`）是否被排除 | **是**，但平台 `CLIPBOARD` 位仍由它声明，见 §4 |
| 是否存在身份不匹配 | **否**；但记录的 `reason` 必须限定为 winit 消费者路径 |

## 2. 逐层证据（每层均直接读取）

1. 线上协议：`crates/app/floom-app/src/drive/server.rs:46` `Request::ClipboardGet`，`:54`
   `Request::ClipboardSet(String)`；解析 `:95`、`:98`。
2. 分派入口：`crates/app/floom-app/src/drive/server.rs:143` `pub fn answer<R: Presenter, P: Platform>`；
   `:161` `pub fn serve<R: Presenter, P: Platform>`，`:167`
   `let mut driver = Driver::new(runner, platform, window);`。
3. 请求到方法：`crates/app/floom-app/src/drive/server.rs:225` `Request::ClipboardGet =>
   driver.clipboard_get()`，`:229` `Request::ClipboardSet(text) => driver.clipboard_set(text)`。
4. 具体类型：`crates/app/floom-app/src/drive.rs:114`
   `pub struct Driver<'a, R: Presenter, P: Platform> { platform: &'a mut P, .. }`；`:121`
   `Driver::new`；`:340` `pub fn clipboard_get(&mut self) -> Option<String> {
   self.platform.clipboard()?.get_text() }`；`:345` `clipboard_set` → `clipboard.set_text(text)`。
5. 平台层：`crates/platform/floom-platform/src/lib.rs:128` `pub trait Clipboard { fn get_text(&mut self)
   -> Option<String>; fn set_text(&mut self, text: &str) -> bool; }`；`:122` `Platform::clipboard`
   默认返回 `None`。
6. 真实实现：`crates/platform/floom-platform-desktop/src/winit_backend.rs:831-833`
   `fn clipboard(&mut self) -> Option<&mut dyn floom_platform::Clipboard> { Some(self) }`；`:891`
   `impl Clipboard for WinitPlatform`；`:900-901` `get_text` → `system_read_text().or_else(||
   Some(self.clipboard.clone()))`；`:906-909` `set_text` → `self.clipboard = ..` 然后
   `crate::clipboard::system_write_text(text)`。
7. OS 落地：`crates/platform/floom-platform-desktop/src/clipboard.rs:43-45` `system_read_text()` →
   `read_text(&NSPasteboard::generalPasteboard())`；`:49-53` `system_write_text` →
   `generalPasteboard(); clearContents(); write_text(..)`；`:56` `read_text`；`:62` `write_text`；
   `:70` `string_type`。

具体 `P` 由签名确定，不是推断：

- `crates/app/floom/src/lib.rs:557` `fn answer_driver(&mut self, platform: &mut WinitPlatform)`，
  `:563` `floom_app::drive::server::answer(&mut server, runner, platform, window)`。
- `crates/app/floom/src/platform.rs:490-492` 同一签名，`:502` 同一调用。
- 驱动通道仅在 `FLOOM_DRIVE` 存在时绑定：`crates/app/floom/src/platform.rs:1416`
  `fn bind_drive_desktop()`，`:1417` `std::env::var("FLOOM_DRIVE")`；
  `crates/app/floom/src/lib.rs:787`。

## 3. `DesktopPlatform` 被排除

`crates/platform/floom-platform-desktop/src/lib.rs:198` 定义 `DesktopPlatform`，`:373-382`
`impl Clipboard for DesktopPlatform` 是进程内 `String`（`get_text` 返回 `self.clipboard.clone()`，
`set_text` 只写字段并返回 `true`）。它**从未**进入 `server::answer`：

- 全仓 `answer_driver` 只出现在 `crates/app/floom/src/lib.rs:{557,838,930}`、
  `crates/app/floom/src/platform.rs:{421,490}`，以及移动/OHOS 分支的 `answer_drive<P>`
  （`crates/app/floom/src/platform.rs:1488`）。
- 全仓 `.clipboard()` 调用点只有 `crates/app/floom-app/src/drive.rs:341` 与 `:346`。

因此驱动通道永远拿到 `WinitPlatform`，不会拿到 `DesktopPlatform` 的进程内字符串。

## 4. 已确认的相邻缺陷（不改变 §2/§3，但影响记录范围）

`DesktopPlatform::capabilities()` 调用 `desktop_capabilities(false)`
（`crates/platform/floom-platform-desktop/src/lib.rs:310-316`），而
`crates/platform/floom-platform-desktop/src/native.rs:486-491` 在 `cfg!(target_os = "macos")` 时
无条件置 `Capability::CLIPBOARD`。于是 macOS 上 `DesktopPlatform`——其 `Clipboard` 实为进程内
`String`——也声明了 `capabilities.rs:61-66` 的 `Capability::CLIPBOARD = 1 << 1`，且
`crates/platform/floom-platform-desktop/tests/lifecycle.rs:16-19` 明确断言这一位。

这是**既有**不一致（`native.rs:483-487` 的注释称"另一个进程读不到的剪贴板不是剪贴板"），不是
本轮引入。含义：`desktop_macos × clipboard` 这个能力位本身不能区分真实系统剪贴板与进程内字符串，
所以首条记录的 `reason` 必须写明它是 **winit 驱动消费者路径** 的证据，不得让读者以为该能力位
已被证明。

## 5. 对 raw 证据的两处更正（raw 文件保持原样）

`raw/verification-results.json` 的 `CONSUMER-PATH-TRACE.notes` 列了两条**错误**的调用点证据：
`crates/ecosystem/floom-editor/examples/ide/src/main.rs:123` 与 `examples/floom-macos/src/main.rs:82`。
本轮 shell 复核：两文件对 `answer_driver|server::answer` 的命中数均为 **0**；后者根本没有驱动接线。

按"不修改历史证据"原则，raw 文件保留原样；正确结论以本文件 §2/§3 为准。§2/§3 的结论不依赖那两条
错误引用，仅依赖 `crates/app/floom/src/lib.rs:557,563` 与 `crates/app/floom/src/platform.rs:490-502`。

## 6. 对身份闭合的回答

- **身份不匹配: 否。** 驱动通道的真实 `P` 是 `WinitPlatform`，`clipboard()` 返回 `Some(self)`，
  最终调用 `NSPasteboard::generalPasteboard()`。
- **运行时闭合: 否。** 见 `gui-verification.md` §2：本轮没有执行任何驱动层 `clipboard set/get`；
  既有驱动测试只覆盖"无剪贴板"分支
  （`crates/app/floom-app/tests/drive.rs:261,275-276`）。
- **因此** 消费者身份在**静态**意义上闭合，在**运行时端到端**意义上仍开放，列为
  `unresolved-items.md` U-05。
