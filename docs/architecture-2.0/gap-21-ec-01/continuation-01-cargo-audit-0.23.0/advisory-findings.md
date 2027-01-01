# EC-01 续跑 01 — Advisory Findings

## 1. 汇总

- Vulnerability 命中总数：**8** 条（Root 5 + floom-ui 0 + floom-editor 0 + floom-plugins 3）
- 去重受影响 package：**4** 个（`quick-xml`, `serde_json`, `zbus`, `zvariant`）
- 全部命中 package 的 Cargo source：`registry+https://github.com/rust-lang/crates.io-index`
- 未发现来自 Git 或 Path 来源的 vulnerability 记录；但非默认 registry 依赖未被 cargo-audit 查询（见 §4）
- 未使用 `--ignore`、exemption、suppress，也未执行 `cargo audit fix`

## 2. Vulnerability 明细

| Advisory | Package / 版本 | Workspace | 公告严重度与来源 | 受影响范围 / 修复版本（公告字段） | 公告来源与 URL | 来源类型 |
|---|---|---|---|---|---|---|
| `RUSTSEC-2026-0195` | `quick-xml 0.38.4` | Root | **7.5 high**（cargo-audit terminal 从 advisory CVSS 计算；`CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:N/I:N/A:H`） | 当前 0.38.4 受影响；`patched = [">= 0.41.0"]`, `unaffected = []` → 按公告范围 `< 0.41.0` | 2026-06-29；`https://rustsec.org/advisories/RUSTSEC-2026-0195`；问题 `https://github.com/tafia/quick-xml/issues/970` | Registry |
| `RUSTSEC-2026-0194` | `quick-xml 0.38.4` | Root | **7.5 high**（同上；`CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:N/I:N/A:H`） | 当前 0.38.4 受影响；`patched = [">= 0.41.0"]`, `unaffected = []` → 按公告范围 `< 0.41.0` | 2026-06-29；`https://rustsec.org/advisories/RUSTSEC-2026-0194`；问题 `https://github.com/tafia/quick-xml/issues/969` | Registry |
| `RUSTSEC-2026-0650` | `serde_json 1.0.149` | Root | **Unknown**（公告无 CVSS，terminal 无 Severity 行；按 D-02 证据不足保持 Unknown / PX，不降级） | 当前 1.0.149 受影响；`patched = [">= 1.0.157"]`, `unaffected = ["< 1.0.29"]` → `>= 1.0.29, < 1.0.157` | 2026-12-06；`https://rustsec.org/advisories/RUSTSEC-2026-0650`；问题 `https://github.com/serde-rs/json/issues/1383` | Registry |
| `RUSTSEC-2026-0649` | `serde_json 1.0.149` | Root | **Unknown**（公告无 CVSS；D-02：Unknown / PX） | 当前 1.0.149 受影响；`patched = [">= 1.0.157"]`, `unaffected = ["< 1.0.131"]` → `>= 1.0.131, < 1.0.157` | 2026-12-06；`https://rustsec.org/advisories/RUSTSEC-2026-0649`；问题 `https://github.com/serde-rs/json/issues/1382` | Registry |
| `RUSTSEC-2026-0659` | `serde_json 1.0.149` | Root | **Unknown**（公告无 CVSS；D-02：Unknown / PX） | 当前 1.0.149 受影响；`patched = [">= 1.0.156"]`, `unaffected = ["< 1.0.105"]` → `>= 1.0.105, < 1.0.156` | 2026-12-06；`https://rustsec.org/advisories/RUSTSEC-2026-0659`；问题 `https://github.com/serde-rs/json/issues/1364` | Registry |
| `RUSTSEC-2026-0740` | `zbus 5.19.0` | floom-plugins | **5.5 medium**（cargo-audit terminal 从 advisory CVSS 计算；`CVSS:3.1/AV:L/AC:L/PR:L/UI:N/S:U/C:N/I:N/A:H`） | 当前 5.19.0 受影响；`patched = ["^5.19.2", ">= 6.10.0"]` | 2026-12-29；`https://rustsec.org/advisories/RUSTSEC-2026-0740`；PR `https://github.com/z-galaxy/zbus/pull/2272` | Registry |
| `RUSTSEC-2026-0724` | `zbus 5.19.0` | floom-plugins | **5.5 medium**（同上 CVSS；`AV:L/AC:L/PR:L/UI:N/S:U/C:N/I:N/A:H`） | 当前 5.19.0 受影响；`patched = ["^5.19.1", ">= 6.9.0"]` | 2026-12-26；`https://rustsec.org/advisories/RUSTSEC-2026-0724`；PR `https://github.com/z-galaxy/zbus/pull/2251` | Registry |
| `RUSTSEC-2026-0741` | `zvariant 5.15.1` | floom-plugins | **5.5 medium**（同上 CVSS；`AV:L/AC:L/PR:L/UI:N/S:U/C:N/I:N/A:H`） | 当前 5.15.1 受影响；`patched = [">= 5.15.2"]` → `< 5.15.2` | 2026-12-29；`https://rustsec.org/advisories/RUSTSEC-2026-0741`；PR `https://github.com/z-galaxy/zbus/pull/2273` | Registry |

公告标题摘要：

- `RUSTSEC-2026-0195`：Unbounded namespace-declaration allocation in `NsReader` enables memory-exhaustion DoS
- `RUSTSEC-2026-0194`：Quadratic run time checking start tag for duplicate attribute names
- `RUSTSEC-2026-0650`：Parsing `Value` from untrusted input can overflow stack
- `RUSTSEC-2026-0649`：Deserializing `RawValue` from `Map` skips JSON validation
- `RUSTSEC-2026-0659`：Deserialization of `bool` in map key can produce non-UTF-8 error message
- `RUSTSEC-2026-0740`：One message can cut a program off from D-Bus or use up its memory
- `RUSTSEC-2026-0724`：A message with an unknown header field can cut a program off from D-Bus
- `RUSTSEC-2026-0741`：Untrusted data can use up memory or cause a panic

修复版本来自 RustSec advisory 的 `patched` 字段；本次 **未** 执行任何升级或依赖变更。

## 3. Warning（非 vulnerability）明细

### 3.1 Advisory warnings

| Advisory | Package / 版本 | 类型 | Workspace | 严重度证据 | 修复版本 | 来源 |
|---|---|---|---|---|---|---|
| `RUSTSEC-2024-0436` | `paste 1.0.15` | unmaintained | Root, Editor | 公告 informational = unmaintained | 无 | `https://rustsec.org/advisories/RUSTSEC-2024-0436`；`https://github.com/dtolnay/paste` |
| `RUSTSEC-2026-0192` | `ttf-parser 0.18.1` | unmaintained | Root | 同上 | 无 | `https://rustsec.org/advisories/RUSTSEC-2026-0192`；`https://github.com/harfbuzz/ttf-parser/issues/217` |
| `RUSTSEC-2026-0192` | `ttf-parser 0.25.1` | unmaintained | Editor, Plugins | 同上 | 无 | 同上 |
| `RUSTSEC-2026-0186` | `memmap2 0.9.10` | unsound | Root | informational = unsound | `>= 0.9.11` | `https://rustsec.org/advisories/RUSTSEC-2026-0186`；`https://github.com/RazrFalcon/memmap2-rs/issues/169` |
| `RUSTSEC-2026-0486` | `rustix 1.1.4` | unsound | Root | informational = unsound | `>= 1.1.6`（`unaffected < 1.0.0`） | `https://rustsec.org/advisories/RUSTSEC-2026-0486`；`https://github.com/bytecodealliance/rustix/commit/8e6aaa6713d2bb64b1fdd8c472e3a32a10a76d70` |
| `RUSTSEC-2026-0371` | `zbus_names 4.3.5` | unmaintained | Plugins | informational = unmaintained | 无 | `https://rustsec.org/advisories/RUSTSEC-2026-0371`；`https://github.com/z-galaxy/zbus/issues/2043` |
| `RUSTSEC-2026-0370` | `zvariant 5.15.1` | unmaintained | Plugins | 同上 | 无 | `https://rustsec.org/advisories/RUSTSEC-2026-0370`；`https://github.com/z-galaxy/zbus/issues/2043` |
| `RUSTSEC-2026-0372` | `zvariant_derive 5.15.1` | unmaintained | Plugins | 同上 | 无 | `https://rustsec.org/advisories/RUSTSEC-2026-0372`；`https://github.com/z-galaxy/zbus/issues/2043` |

### 3.2 Yanked warnings（cargo-audit 检测到）

| Workspace | Package / 版本 |
|---|---|
| Root, Plugins | `pin-project-lite 0.2.17` |
| UI, Plugins | `serde 1.0.229`, `serde_core 1.0.229`, `serde_derive 1.0.229` |

这些是 warning，不计入 vulnerability 命中总数；同时 yanked 检查本身存在大量未覆盖包（见 §4 与 `coverage-limitations.md`）。

## 4. 证据边界：四种判断必须分开

| 层次 | 本次证据结论 |
|---|---|
| **Lockfile Presence** | 已确认：cargo-audit 对四个 lockfile 的解析结果分别记录上述 8 条 vulnerability 与 warning；对应 package/version 存在于 `Cargo.lock` |
| **Dependency Reachability** | 部分补充：cargo-audit 默认未输出依赖树（无 `audit.toml`，`show_tree` 默认 false）；文档中的依赖路径为对 lockfile 的静态反向解析，仅证明 lockfile 边存在，不证明编译/运行时实际调用。示例见下 |
| **Target / Feature Applicability** | 未评估：未使用 `--target-arch` / `--target-os` 过滤，也未分析 feature / 平台条件；例如 `quick-xml` 路径经 Wayland 相关包，其对当前构建目标的实际适用性未验证；`serde_json` 在多个 workspace 包中使用，但具体 feature/调用点未验证 |
| **Runtime / Build Exposure** | 未建立：未执行 build / check / test / benchmark / 原生插件构建；命中的 advisory 是否存在于当前运行或构建输入链中，仍需后续证据与授权 |

lockfile 静态反向路径（补充分析，不是 cargo-audit 终端输出）：

- Root `quick-xml 0.38.4` ← `wayland-scanner 0.31.8` ← `smithay-client-toolkit 0.20.0` ← `floem-winit-wayland 25.10.0`
- Root `serde_json 1.0.149` 的直接反向依赖包括 `floom-accuracy`、`floom-devtools`、`floom-dsl`、`floom-gallery`、`floom-inspector`、`floom-mcp`、`floom-platform-harmony`、`criterion`、`tinytemplate` 等
- Plugins `zbus 5.19.0` ← `floom-plugin-tray 0.2.0`
- Plugins `zvariant 5.15.1` ← `zbus 5.19.0` / `zbus_macros 5.19.0` / `zbus_names 4.3.5`

## 5. 来源与非 registry 覆盖

- 8 条 vulnerability 对应 package 的 lockfile source 均为默认 crates.io registry。
- cargo-audit 的 advisory 查询针对 registry 包；floom-plugins 的 12 个 git 依赖以及各 workspace 的 path/vendor 依赖不因“无命中”而被证明安全。
- 这些非 registry 依赖的来源完整性仍属于 D-03 的 `SRC-*-01` 维度，不应与本文件混淆。
- 未对某条命中直接下“运行时可利用”结论；严重度仅按 advisory / cargo-audit 报告记录，`serde_json` 3 条因无 CVSS 证据保留 Unknown / PX。
