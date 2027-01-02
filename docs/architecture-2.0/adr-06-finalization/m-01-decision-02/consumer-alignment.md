<!-- SPDX-License-Identifier: MIT -->
# M-01-DECISION-02 — Consumer Alignment

**结论:** 真实可追溯的 macOS clipboard 调用路径是 `floom-app` drive channel，不是
`TuiPlatform::set_text`。候选消费者与三元组 `desktop_macos` × `clipboard` × `nspasteboard`
一致；但本轮未新增 API、未接入 opt-in 认证，**G5/G6 仍未满足**。

## 1. 真实消费者路径

| 环节 | 位置 | 事实 |
|---|---|---|
| drive API | `crates/app/floom-app/src/drive.rs:340` | `clipboard_get()` → `self.platform.clipboard()?.get_text()` |
| drive API | `crates/app/floom-app/src/drive.rs:345` | `clipboard_set()` → `self.platform.clipboard()?.set_text(text)` |
| 请求解析 | `crates/app/floom-app/src/drive/server.rs:95-98` | `clipboard` / `clipboard set` 命令 |
| 请求执行 | `crates/app/floom-app/src/drive/server.rs:225-229` | `ClipboardGet` / `ClipboardSet` 调用 Driver |
| 平台抽象 | `crates/platform/floom-platform/src/lib.rs:118-122` | `Platform::clipboard()` 默认返回 `None` |
| macOS 实现 | `crates/platform/floom-platform-desktop/src/winit_backend.rs:831-833` | `WinitPlatform::clipboard()` 返回 `Some(self)` |
| Provider 实现 | `crates/platform/floom-platform-desktop/src/clipboard.rs:43,49,56,62,70` | 系统剪贴板读写及 NSPasteboard 类型 |

模块 `drive` 无条件导出（`crates/app/floom-app/src/lib.rs:16`）。该路径是诊断/驱动面，不是产品
UI；它当前不查询 `PlatformCapabilities` 或 `Capability::CLIPBOARD`，也不接收
`CertificationRecord` 切片。

## 2. 为什么不是 TuiPlatform

`TuiPlatform::set_text` 属于 `tui` 平台，对应三元组若建立应为 `tui` × `clipboard` × `tui-osc52`，
与 `desktop_macos` 记录不匹配；M-01-PREP 的 `first-consumer-proposal.md` 将其作为候选已被
`m-01-decision/consumer-alignment.md` 更正。本轮明确不以 TuiPlatform 作为本记录的消费者。

## 3. 未来 opt-in 入口（OD-M01-5 已批准方向）

未来调用方显式传入 `&[CertificationRecord]`，在消费适配层调用
`query_certification(records, "desktop_macos", "clipboard", "nspasteboard")`
（`crates/platform/floom-platform/src/certification.rs:123`；返回 `CertificationLookup`，`:83-139`）。
不设运行时全局 Registry、不自动探测 Provider、不从 bitflag 推导记录。

适配层语义（仅设计说明，未实现）：

| `query_certification` 结果 | 消费行为 |
|---|---|
| Missing | 无认证声明；保留 legacy 行为，不声明 Supported |
| Found | 按记录内容使用；当前候选为 `Pending`，不得升级为 Supported；记录字段见 `certification.rs:14,25,48-87` |
| Conflict | 多记录/同三元组冲突时 fail closed，报告冲突，不静默择一 |
| Deprecated | 以 tombstone 识别，与 Missing 区分；声明 Unsupported；不重新激活或复用身份 |
| SourceDrift | 由消费适配层单独表达，不写入/改写 C-02 的 Missing/Found/Conflict 语义，不改写记录 |

## 4. 未完成事项

- 未修改 `drive.rs`/`drive/server.rs`，未新增 opt-in API 或测试；OD-M01-5 只是输入形状批准。
- 无产品消费者被承诺接入，故 G5 NOT MET；API/测试范围未批准，故 G6 NOT MET。
- 记录创建与矩阵建立均未授权；实现验证仅见 `initial-record-verification.md`。
