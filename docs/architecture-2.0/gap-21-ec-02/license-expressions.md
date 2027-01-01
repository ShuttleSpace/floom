# EC-02 License Expressions

## 1. 口径

- **Metadata 表达式**：D-03 `cargo metadata --locked` 中每个 package 的 `license` 字段（按 package 逐条保留；同包不同版本分别保留）。数据与 D-03 原始 metadata 一致。
- **cargo-deny list 图表达式**：`cargo deny list --format json --layout crate` 的当前主机/默认 feature 图（及 `--all-features`）匹配结果；其包数小于 metadata 完整图，两者不可混用。
- 计数单位：`Packages` 表示具有该表达式的 package 条目数（含同包多版本）；元数据中 1,279 个 package 非空 `license` 声明为 100%。
- 逐包名称、版本、来源、表达式、是否在两个 list 图中出现，完整记录于 `raw/analysis/ec02-packages.json`。

## 2. Metadata 表达式完整分布

### Root

- 唯一表达式：**27**；package 声明总数：**497**。
- 组合形态（按 package 计数）：OR/斜杠 `294`，AND/分组 `4`，WITH `5`。

| Expression | Packages |
|---|---:|
| `MIT OR Apache-2.0` | 197 |
| `MIT` | 136 |
| `Apache-2.0` | 38 |
| `Apache-2.0 OR MIT` | 36 |
| `MIT/Apache-2.0` | 19 |
| `Unicode-3.0` | 18 |
| `Zlib OR Apache-2.0 OR MIT` | 9 |
| `MIT OR Apache-2.0 OR Zlib` | 6 |
| `Unlicense OR MIT` | 5 |
| `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | 4 |
| `Apache-2.0/MIT` | 4 |
| `Zlib` | 3 |
| `(MIT OR Apache-2.0) AND Unicode-3.0` | 2 |
| `Apache-2.0 AND MIT` | 2 |
| `BSD-2-Clause OR Apache-2.0 OR MIT` | 2 |
| `BSD-3-Clause` | 2 |
| `BSD-3-Clause OR Apache-2.0` | 2 |
| `BSD-3-Clause OR MIT OR Apache-2.0` | 2 |
| `Unlicense/MIT` | 2 |
| `0BSD OR MIT OR Apache-2.0` | 1 |
| `Apache-2.0 OR BSL-1.0` | 1 |
| `Apache-2.0 WITH LLVM-exception` | 1 |
| `BSD-2-Clause` | 1 |
| `CC0-1.0` | 1 |
| `ISC` | 1 |
| `MIT OR Apache-2.0 OR LGPL-2.1-or-later` | 1 |
| `MIT OR Zlib OR Apache-2.0` | 1 |

### floom-ui

- 唯一表达式：**14**；package 声明总数：**133**。
- 组合形态（按 package 计数）：OR/斜杠 `82`，AND/分组 `1`，WITH `0`。

| Expression | Packages |
|---|---:|
| `MIT OR Apache-2.0` | 54 |
| `MIT` | 41 |
| `Apache-2.0 OR MIT` | 12 |
| `Unicode-3.0` | 6 |
| `Zlib OR Apache-2.0 OR MIT` | 4 |
| `MIT OR Apache-2.0 OR Zlib` | 3 |
| `Zlib` | 3 |
| `BSD-3-Clause OR Apache-2.0` | 2 |
| `MIT OR Zlib OR Apache-2.0` | 2 |
| `Unlicense OR MIT` | 2 |
| `(MIT OR Apache-2.0) AND Unicode-3.0` | 1 |
| `0BSD OR MIT OR Apache-2.0` | 1 |
| `ISC` | 1 |
| `MIT/Apache-2.0` | 1 |

### floom-editor

- 唯一表达式：**24**；package 声明总数：**378**。
- 组合形态（按 package 计数）：OR/斜杠 `246`，AND/分组 `3`，WITH `2`。

| Expression | Packages |
|---|---:|
| `MIT OR Apache-2.0` | 170 |
| `MIT` | 91 |
| `Apache-2.0 OR MIT` | 29 |
| `Apache-2.0` | 21 |
| `MIT/Apache-2.0` | 11 |
| `Unicode-3.0` | 9 |
| `Zlib OR Apache-2.0 OR MIT` | 9 |
| `MIT OR Apache-2.0 OR Zlib` | 6 |
| `Unlicense OR MIT` | 5 |
| `Zlib` | 4 |
| `Apache-2.0/MIT` | 3 |
| `Apache-2.0 AND MIT` | 2 |
| `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | 2 |
| `BSD-2-Clause OR Apache-2.0 OR MIT` | 2 |
| `BSD-3-Clause` | 2 |
| `BSD-3-Clause OR Apache-2.0` | 2 |
| `BSD-3-Clause OR MIT OR Apache-2.0` | 2 |
| `MIT OR Zlib OR Apache-2.0` | 2 |
| `(MIT OR Apache-2.0) AND Unicode-3.0` | 1 |
| `0BSD OR MIT OR Apache-2.0` | 1 |
| `BSD-2-Clause` | 1 |
| `CC0-1.0` | 1 |
| `ISC` | 1 |
| `MIT OR Apache-2.0 OR LGPL-2.1-or-later` | 1 |

### floom-plugins

- 唯一表达式：**21**；package 声明总数：**271**。
- 组合形态（按 package 计数）：OR/斜杠 `168`，AND/分组 `2`，WITH `5`。

| Expression | Packages |
|---|---:|
| `MIT OR Apache-2.0` | 109 |
| `MIT` | 82 |
| `Apache-2.0 OR MIT` | 25 |
| `Apache-2.0` | 15 |
| `Zlib OR Apache-2.0 OR MIT` | 8 |
| `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | 5 |
| `MIT/Apache-2.0` | 4 |
| `MIT OR Apache-2.0 OR Zlib` | 3 |
| `Unlicense OR MIT` | 3 |
| `BSD-2-Clause OR Apache-2.0 OR MIT` | 2 |
| `BSD-3-Clause` | 2 |
| `BSD-3-Clause OR MIT OR Apache-2.0` | 2 |
| `MIT OR Apache-2.0 OR LGPL-2.1-or-later` | 2 |
| `Unlicense/MIT` | 2 |
| `(MIT OR Apache-2.0) AND Unicode-3.0` | 1 |
| `Apache-2.0 AND MIT` | 1 |
| `Apache-2.0/MIT` | 1 |
| `BSD-2-Clause` | 1 |
| `ISC` | 1 |
| `MIT OR BSD-3-Clause` | 1 |
| `MPL-2.0` | 1 |

## 3. 非标准表达式与重点复核

### 3.1 斜杠（`/`）写法

`/` 不是 SPDX 2.x 表达式合法操作符，本任务按结构分类标为 `SPDX_INVALID`；未自行把它们改写成 `OR` 或作出兼容性判断。`cargo deny list` 在 lax 解析下仍可列出这些包，但其列表结果不等于 SPDX 合规结论。

| Workspace | 表达式 | 包数 | 包示例（完整见 `raw/analysis/ec02-packages.json`） |
|---|---|---:|---|
| Root | `Apache-2.0/MIT` | 4 | `bytecount 0.6.9`, `cesu8 1.1.0`, `pollster 0.4.0`, `rustc-hash 1.1.0` |
| Root | `MIT/Apache-2.0` | 19 | `android_system_properties 0.1.5`, `bitflags 1.3.2`, `downcast-rs 1.2.1`, `foreign-types 0.5.0`, `foreign-types-macros 0.2.3` 等 19 个 |
| Root | `Unlicense/MIT` | 2 | `same-file 1.0.6`, `walkdir 2.5.0` |
| floom-ui | `MIT/Apache-2.0` | 1 | `version_check 0.9.5` |
| floom-editor | `Apache-2.0/MIT` | 3 | `bytecount 0.6.9`, `pollster 0.4.0`, `rustc-hash 1.1.0` |
| floom-editor | `MIT/Apache-2.0` | 11 | `bitflags 1.3.2`, `downcast-rs 1.2.1`, `foreign-types 0.5.0`, `foreign-types-macros 0.2.4`, `foreign-types-shared 0.3.1` 等 11 个 |
| floom-plugins | `Apache-2.0/MIT` | 1 | `flume 0.12.0` |
| floom-plugins | `MIT/Apache-2.0` | 4 | `downcast-rs 1.2.1`, `plain 0.2.3`, `scoped-tls 1.0.1`, `version_check 0.9.5` |
| floom-plugins | `Unlicense/MIT` | 2 | `same-file 1.0.6`, `walkdir 2.5.0` |

### 3.2 `r-efi`

D-03 重点记录的 `r-efi` 在 metadata 中的表达式均为 `MIT OR Apache-2.0 OR LGPL-2.1-or-later`：

| Workspace | Version | 来源 | 表达式 | 默认 list 图 | all-features list 图 |
|---|---:|---|---|---|---|
| Root | 5.3.0 | registry | `MIT OR Apache-2.0 OR LGPL-2.1-or-later` | False | False |
| floom-editor | 7.2.0 | registry | `MIT OR Apache-2.0 OR LGPL-2.1-or-later` | False | False |
| floom-plugins | 5.3.0 | registry | `MIT OR Apache-2.0 OR LGPL-2.1-or-later` | False | False |
| floom-plugins | 6.0.0 | registry | `MIT OR Apache-2.0 OR LGPL-2.1-or-later` | False | False |

- 该表达式是三个 alternatives（OR），不能仅凭 LICENSE 字段断言必须触发 LGPL-2.1-or-later 义务，也不能反过来断言没有义务；需法务/合规判断。
- 这些 `r-efi` 条目在其所在 list 图中未出现（目标/feature 覆盖限制），但作为 metadata 锁定包仍保留在事实清单中。

### 3.3 复合表达式

- `AND`：同时适用两个许可证义务；例如 `(MIT OR Apache-2.0) AND Unicode-3.0`、`Apache-2.0 AND MIT`。
- `OR`：选择其一；例如 `MIT OR Apache-2.0`、`BSD-3-Clause OR MIT OR Apache-2.0`。多数包为 `MIT OR Apache-2.0` 或等价写法。
- `WITH`：许可证例外；例如 `Apache-2.0 WITH LLVM-exception`（见 `linux-raw-sys`、`rustix` 等组合），不是独立的许可证 ID。
- `MIT OR Apache-2.0 OR Zlib`、`MIT OR Zlib OR Apache-2.0`、`Zlib OR Apache-2.0 OR MIT` 等为不同排列/组合，按原字符串分别统计，未在事实清单中合并。
- 四个 Workspace 的逐 Workspace 唯一表达式计数之和为 **86**（27 + 14 + 24 + 21；未做跨 Workspace 去重）；完整分布见上表和 `raw/analysis/ec02-summary.json`。

## 4. cargo-deny list 图表达式

| Workspace | 默认唯一表达式 | all-features 唯一表达式 | 默认 Packages | all-features Packages | 默认来源 |
|---|---:|---:|---:|---:|---|
| Root | 26 | 26 | 423 | 424 | registry 353, path 70 |
| floom-ui | 9 | 9 | 90 | 90 | registry 72, path 18 |
| floom-editor | 23 | 23 | 332 | 332 | registry 293, path 39 |
| floom-plugins | 20 | 20 | 235 | 235 | registry 196, path 29, git 10 |

- list 图的逐表达式计数（含每个表达式的 package 数）保存在 `raw/analysis/ec02-summary.json` 的 `*.list_default.expression_counts` / `*.list_all.expression_counts`；逐 package 匹配情况保存在 `raw/analysis/ec02-packages.json`。
- Root all-features 仅新增 `floom-winit-ohos 0.4.11`（`Apache-2.0`，path），不改变唯一表达式集合数量（26）。
- list 图表达式数低于 metadata 的原因是包图范围不同（当前主机/feature、无 dev-dependencies 等），不是许可证声明丢失；详见 `workspace-inventory.md`。
