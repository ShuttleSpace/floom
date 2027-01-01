# EC-01 续跑 01 — 四个 Workspace 审计结果

## 1. 执行方式

四个 workspace 均从仓库外的 `/tmp/floom-ec01-cargo-audit-0.23.0/work` 目录单独执行：

```text
cargo audit --file <lock 绝对路径> \
  --db /tmp/floom-ec01-cargo-audit-0.23.0/cargo-home/advisory-db \
  --no-fetch --format json
```

及对应的 `--format terminal` 运行。工具：`cargo-audit 0.23.0`；环境：临时 `CARGO_HOME`；数据库：官方 RustSec `advisory-db` commit `6aaad571bbeecb7ecc298d5f60e29ee591834288`，加载 1712 条 advisory。

## 2. 总览

| Workspace / lock file | D-03 Finding | Cargo 依赖数 | JSON exit | Terminal exit | Vulnerability 数 | Warning 数 | Yanked 检查错误行数 | 建议状态 |
|---|---|---:|---:|---:|---:|---:|---:|---|
| Root — `Cargo.lock` | `SEC-ROOT-01` | 498 | `1` | `1` | 5 | 5（2 unmaintained + 2 unsound + 1 yanked） | 255 | `PARTIALLY VERIFIED` |
| floom-ui — `crates/ecosystem/floom-ui/Cargo.lock` | `SEC-UI-01` | 133 | `0` | `0` | 0 | 3（全部 yanked） | 52 | `PARTIALLY VERIFIED` |
| floom-editor — `crates/ecosystem/floom-editor/Cargo.lock` | `SEC-EDITOR-01` | 378 | `0` | `0` | 0 | 2（2 unmaintained） | 202 | `PARTIALLY VERIFIED` |
| floom-plugins — `crates/ecosystem/plugins/Cargo.lock` | `SEC-PLUGINS-01` | 271 | `1` | `1` | 3 | 8（4 unmaintained + 4 yanked） | 121 | `PARTIALLY VERIFIED` |

说明：

- `Cargo 依赖数` 为各 JSON 报告 `lockfile.dependency-count`。
- Root 与 floom-plugins 的 exit `1` 是 **cargo-audit 检测到 vulnerability 命中**（`vulnerabilities.found = true`）造成的，不是数据库错误或工具崩溃。
- UI 与 Editor 的 exit `0` 只表示没有 vulnerability 命中；其 stderr 仍有大量 yanked 检查错误，不能视为完整无告警扫描。
- 四个 workspace 的 yanked 检查错误合计 `255 + 52 + 202 + 121 = 630` 行，原因及限制见 `coverage-limitations.md`。
- 所有命中均为 lockfile 分析结果；不证明运行时或构建时实际暴露。

## 3. 逐 Workspace 结果

### 3.1 Root — `Cargo.lock`（`SEC-ROOT-01`）

**结果：** 扫描完成；发现 5 条 vulnerability、5 条 warning；exit `1`（漏洞命中）。

Vulnerability 命中（全部为 registry 来源）：

| Advisory | Package | 版本 | 严重度 | 修复版本（公告） |
|---|---|---:|---|---|
| `RUSTSEC-2026-0195` | `quick-xml` | 0.38.4 | 7.5 high | `>= 0.41.0` |
| `RUSTSEC-2026-0194` | `quick-xml` | 0.38.4 | 7.5 high | `>= 0.41.0` |
| `RUSTSEC-2026-0650` | `serde_json` | 1.0.149 | Unknown（公告无 CVSS） | `>= 1.0.157` |
| `RUSTSEC-2026-0649` | `serde_json` | 1.0.149 | Unknown（公告无 CVSS） | `>= 1.0.157` |
| `RUSTSEC-2026-0659` | `serde_json` | 1.0.149 | Unknown（公告无 CVSS） | `>= 1.0.156` |

Warning：

- unmaintained：`paste 1.0.15`（`RUSTSEC-2024-0436`）、`ttf-parser 0.18.1`（`RUSTSEC-2026-0192`）
- unsound：`memmap2 0.9.10`（`RUSTSEC-2026-0186`，patched `>= 0.9.11`）、`rustix 1.1.4`（`RUSTSEC-2026-0486`，patched `>= 1.1.6`）
- yanked：`pin-project-lite 0.2.17`

证据：`raw/audit-root.json.{stdout,stderr,exit,command.log}`、`raw/audit-root.terminal.{stdout,stderr,exit,command.log}`。

### 3.2 floom-ui — `crates/ecosystem/floom-ui/Cargo.lock`（`SEC-UI-01`）

**结果：** 扫描完成；0 条 vulnerability；3 条 warning（均为 yanked）；exit `0`。

Warning：

- yanked：`serde 1.0.229`、`serde_core 1.0.229`、`serde_derive 1.0.229`

证据：`raw/audit-ui.json.*`、`raw/audit-ui.terminal.*`。

### 3.3 floom-editor — `crates/ecosystem/floom-editor/Cargo.lock`（`SEC-EDITOR-01`）

**结果：** 扫描完成；0 条 vulnerability；2 条 warning（unmaintained）；exit `0`。

Warning：

- unmaintained：`paste 1.0.15`（`RUSTSEC-2024-0436`）、`ttf-parser 0.25.1`（`RUSTSEC-2026-0192`）

证据：`raw/audit-editor.json.*`、`raw/audit-editor.terminal.*`。

### 3.4 floom-plugins — `crates/ecosystem/plugins/Cargo.lock`（`SEC-PLUGINS-01`）

**结果：** 扫描完成；发现 3 条 vulnerability、8 条 warning；exit `1`（漏洞命中）。

Vulnerability 命中（全部为 registry 来源）：

| Advisory | Package | 版本 | 严重度 | 修复版本（公告） |
|---|---|---:|---|---|
| `RUSTSEC-2026-0740` | `zbus` | 5.19.0 | 5.5 medium | `^5.19.2` / `>= 6.10.0` |
| `RUSTSEC-2026-0724` | `zbus` | 5.19.0 | 5.5 medium | `^5.19.1` / `>= 6.9.0` |
| `RUSTSEC-2026-0741` | `zvariant` | 5.15.1 | 5.5 medium | `>= 5.15.2` |

Warning：

- unmaintained：`ttf-parser 0.25.1`（`RUSTSEC-2026-0192`）、`zbus_names 4.3.5`（`RUSTSEC-2026-0371`）、`zvariant 5.15.1`（`RUSTSEC-2026-0370`）、`zvariant_derive 5.15.1`（`RUSTSEC-2026-0372`）
- yanked：`pin-project-lite 0.2.17`、`serde 1.0.229`、`serde_core 1.0.229`、`serde_derive 1.0.229`

证据：`raw/audit-plugins.json.*`、`raw/audit-plugins.terminal.*`。

## 4. 四条 SEC Finding 的状态建议

| Finding | 建议状态 | 理由 |
|---|---|---|
| `SEC-ROOT-01` | `PARTIALLY VERIFIED` | 已执行 advisory 扫描并取得 5 条漏洞命中；yanked 检查不完整，Git/path 来源与运行时/构建期暴露未评估 |
| `SEC-UI-01` | `PARTIALLY VERIFIED` | 已执行 advisory 扫描且无 vulnerability 命中；yanked 检查不完整，不能称为完整 clean |
| `SEC-EDITOR-01` | `PARTIALLY VERIFIED` | 已执行 advisory 扫描且无 vulnerability 命中；yanked 检查不完整，不能称为完整 clean |
| `SEC-PLUGINS-01` | `PARTIALLY VERIFIED` | 已执行 advisory 扫描并取得 3 条漏洞命中；12 个 git 包及 path 依赖不在默认 registry advisory 查询范围内，yanked 检查不完整 |

建议不将任何 `SEC-*` 直接标为 `VERIFIED`：当前证据足以完成 advisory 匹配，但不足以证明 yanked 状态、非 registry 依赖和实际运行/构建暴露均已覆盖。 remediation 未获授权，本记录不执行任何依赖升级或修复。
