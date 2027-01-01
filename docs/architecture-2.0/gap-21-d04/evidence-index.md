# D-04 Evidence Index

> 文档状态：**COMPLETED / PENDING OWNER REVIEW**

## 1. 输入边界

D-04 只使用 D-03 目录作为供应链证据输入：

- 治理文档：`docs/architecture-2.0/gap-21-d03/` 下 8 份文档
- 原始证据：`docs/architecture-2.0/gap-21-d03/raw/` 下 50 个文件

D-04 未运行新的 Cargo/扫描命令，未读取或修改 D-03 以外的源码、manifest、lock 或配置作为风险评估依据。`EV-DENY` 在 D-03 中指向仓库静态 `deny.toml`；D-04 仅引用 D-03 `license-compliance.md` 的规则摘要，未独立读取或执行该文件。

## 2. D-03 治理文档

| 文档 | 路径 |
|---|---|
| D-03 执行摘要 | [`../gap-21-d03/README.md`](../gap-21-d03/README.md) |
| 工作区清单 | [`../gap-21-d03/workspace-inventory.md`](../gap-21-d03/workspace-inventory.md) |
| Security advisory | [`../gap-21-d03/security-advisories.md`](../gap-21-d03/security-advisories.md) |
| License compliance | [`../gap-21-d03/license-compliance.md`](../gap-21-d03/license-compliance.md) |
| Dependency sources | [`../gap-21-d03/dependency-sources.md`](../gap-21-d03/dependency-sources.md) |
| Build-time risks | [`../gap-21-d03/build-time-risks.md`](../gap-21-d03/build-time-risks.md) |
| Risk register | [`../gap-21-d03/risk-register.md`](../gap-21-d03/risk-register.md) |
| Evidence index | [`../gap-21-d03/evidence-index.md`](../gap-21-d03/evidence-index.md) |

## 3. EV-* 到原始文件

以下文件均位于 `../gap-21-d03/raw/`，D-03 记录其采集命令退出码均为 0（具体退出码记录在对应 `.exit` 文件）。

### EV-ROOT（12 个文件）

`root-metadata.out`、`root-metadata.err`、`root-metadata.exit`、`root-tree.out`、`root-tree.err`、`root-tree.exit`、`root-tree-duplicates.out`、`root-tree-duplicates.err`、`root-tree-duplicates.exit`、`root-tree-duplicates-all.out`、`root-tree-duplicates-all.err`、`root-tree-duplicates-all.exit`。

### EV-UI（12 个文件）

`ui-metadata.out`、`ui-metadata.err`、`ui-metadata.exit`、`ui-tree.out`、`ui-tree.err`、`ui-tree.exit`、`ui-tree-duplicates.out`、`ui-tree-duplicates.err`、`ui-tree-duplicates.exit`、`ui-tree-duplicates-all.out`、`ui-tree-duplicates-all.err`、`ui-tree-duplicates-all.exit`。

### EV-EDITOR（12 个文件）

`editor-metadata.out`、`editor-metadata.err`、`editor-metadata.exit`、`editor-tree.out`、`editor-tree.err`、`editor-tree.exit`、`editor-tree-duplicates.out`、`editor-tree-duplicates.err`、`editor-tree-duplicates.exit`、`editor-tree-duplicates-all.out`、`editor-tree-duplicates-all.err`、`editor-tree-duplicates-all.exit`。

### EV-PLUGINS（12 个文件）

`plugins-metadata.out`、`plugins-metadata.err`、`plugins-metadata.exit`、`plugins-tree.out`、`plugins-tree.err`、`plugins-tree.exit`、`plugins-tree-duplicates.out`、`plugins-tree-duplicates.err`、`plugins-tree-duplicates.exit`、`plugins-tree-duplicates-all.out`、`plugins-tree-duplicates-all.err`、`plugins-tree-duplicates-all.exit`。

### 汇总与工具（2 个文件）

- **EV-ANALYSIS**：`../gap-21-d03/raw/analysis-summary.json`
- **EV-TOOLS**：`../gap-21-d03/raw/tool-versions.txt`
- **EV-DENY**：`deny.toml` 静态配置；D-03 `risk-register.md` / `license-compliance.md` 记录并引用，未执行；不在 `raw/` 50 个文件内。

## 4. Finding 到 Evidence 的映射

| Finding ID | D-03 主要依据 | EV 引用 |
|---|---|---|
| `SEC-ROOT-01` | `security-advisories.md`、`risk-register.md` | `EV-ROOT`、`EV-ANALYSIS`、`EV-TOOLS` |
| `SEC-UI-01` | `security-advisories.md`、`risk-register.md` | `EV-UI`、`EV-ANALYSIS`、`EV-TOOLS` |
| `SEC-EDITOR-01` | `security-advisories.md`、`risk-register.md` | `EV-EDITOR`、`EV-ANALYSIS`、`EV-TOOLS` |
| `SEC-PLUGINS-01` | `security-advisories.md`、`risk-register.md` | `EV-PLUGINS`、`EV-ANALYSIS`、`EV-TOOLS` |
| `LIC-ROOT-01` | `license-compliance.md`、`risk-register.md` | `EV-ROOT`、`EV-ANALYSIS`、`EV-TOOLS`、`EV-DENY` |
| `LIC-UI-01` | `license-compliance.md`、`risk-register.md` | `EV-UI`、`EV-ANALYSIS`、`EV-TOOLS`、`EV-DENY` |
| `LIC-EDITOR-01` | `license-compliance.md`、`risk-register.md` | `EV-EDITOR`、`EV-ANALYSIS`、`EV-TOOLS`、`EV-DENY` |
| `LIC-PLUGINS-01` | `license-compliance.md`、`risk-register.md` | `EV-PLUGINS`、`EV-ANALYSIS`、`EV-TOOLS`、`EV-DENY` |
| `SRC-ROOT-01` | `dependency-sources.md`、`risk-register.md` | `EV-ROOT`、`EV-ANALYSIS` |
| `SRC-UI-01` | `dependency-sources.md`、`risk-register.md` | `EV-UI`、`EV-ANALYSIS` |
| `SRC-EDITOR-01` | `dependency-sources.md`、`risk-register.md` | `EV-EDITOR`、`EV-ANALYSIS` |
| `SRC-PLUGINS-01` | `dependency-sources.md`、`risk-register.md` | `EV-PLUGINS`、`EV-ANALYSIS` |
| `BLD-ROOT-01` | `build-time-risks.md`、`risk-register.md` | `EV-ROOT`、`EV-ANALYSIS` |
| `BLD-UI-01` | `build-time-risks.md`、`risk-register.md` | `EV-UI`、`EV-ANALYSIS` |
| `BLD-EDITOR-01` | `build-time-risks.md`、`risk-register.md` | `EV-EDITOR`、`EV-ANALYSIS` |
| `BLD-PLUGINS-01` | `build-time-risks.md`、`risk-register.md` | `EV-PLUGINS`、`EV-ANALYSIS` |
| `DUP-ROOT-01` | `risk-register.md`、`workspace-inventory.md` | `EV-ROOT`、`EV-ANALYSIS` |
| `DUP-UI-01` | `risk-register.md`、`workspace-inventory.md` | `EV-UI`、`EV-ANALYSIS` |
| `DUP-EDITOR-01` | `risk-register.md`、`workspace-inventory.md` | `EV-EDITOR`、`EV-ANALYSIS` |
| `DUP-PLUGINS-01` | `risk-register.md`、`workspace-inventory.md` | `EV-PLUGINS`、`EV-ANALYSIS` |

## 5. 跨 Finding 观察的引用

| D-04 观察 | 关联 D-03 文档 | EV 引用 |
|---|---|---|
| Root lock 多 1 个 package entry | `workspace-inventory.md` | `EV-ROOT`、`EV-ANALYSIS` |
| 12 个 Git package / revision / checksum | `dependency-sources.md` | `EV-PLUGINS`、`EV-ANALYSIS` |
| External path dependencies | `dependency-sources.md` | `EV-ROOT`、`EV-UI`、`EV-EDITOR`、`EV-PLUGINS`、`EV-ANALYSIS` |
| 重复 package name | `risk-register.md`、`workspace-inventory.md`、`analysis-summary.json` | `EV-*`、`EV-ANALYSIS` |
| 22 个插件 build-script | `build-time-risks.md` | `EV-PLUGINS`、`EV-ANALYSIS` |
| 外部 build-script / proc-macro / helper crates | `build-time-risks.md` | `EV-*`、`EV-ANALYSIS` |
| UI 3 个未使用 patch 警告 | `dependency-sources.md`、`workspace-inventory.md` | `EV-UI` |
| License 表达式与非标准 SPDX | `license-compliance.md` | `EV-*`、`EV-ANALYSIS`、`EV-DENY` |

## 6. 引用核对结论

- D-03 `risk-register.md` 中 20 个 Finding 的 EV 引用均可在上述 D-03 文档或 `raw/` 文件中定位。
- `raw/` 共 50 个文件：4 个 workspace × 12 个 metadata/tree 文件 + `analysis-summary.json` + `tool-versions.txt`。
- D-04 没有新增外部证据、没有重新运行工具、没有修改 D-03 文件。
