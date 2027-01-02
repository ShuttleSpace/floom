<!-- SPDX-License-Identifier: MIT -->
# M-01 — Provider Registration

**Provider ID:** `nspasteboard`
**身份三元组:** `desktop_macos` × `clipboard` × `nspasteboard`
**登记范围:** 只登记首条候选记录实际需要的一个 Provider；不登记其他候选。

## 登记内容

| 字段 | 值 |
|---|---|
| Provider ID | `nspasteboard` |
| Platform scope | `desktop_macos` |
| Capability scope | `clipboard` |
| Implementation | macOS `NSPasteboard` |
| 代码位置 | `crates/platform/floom-platform-desktop/src/clipboard.rs:43,49,56,62,70`；`winit_backend.rs:831-833` |
| 身份来源 | OD-M01-1 批准候选身份；M-01 Stage 2 限定登记；不从 bitflag、诊断字符串或包名推导 |
| 实现负责人角色 | Provider Implementation Owner — `PENDING_OWNER_ASSIGNMENT` |
| 运行时注册/自动发现 | 不创建；不是运行时 Registry |

## 唯一性与边界

- `nspasteboard` 仅对应上述 macOS clipboard 实现；不得与 `tui-osc52` 或其他平台实现合并。
- Provider 身份登记不等于认证记录成立；认证仍需独立 Evidence Review 与矩阵记录。
- 未修改 `or-05/raw/source-mapping.json` 历史文件；其中 `provider_ids.real_ids_approved = []` 是历史
  证据，本轮治理记录只声明此次 M-01 登记的独立来源。
- 未创建运行时全局 Registry、自动注册机制或产品 API。
