# EC-02 SPDX Validation

## 1. 方法与边界

本任务对四个 Workspace 的 metadata `license` 字符串做**结构分类**：

- 含 `/` 的表达式（如 `MIT/Apache-2.0`、`Apache-2.0/MIT`、`Unlicense/MIT`）不符合 SPDX 2.x 表达式语法，标为 `SPDX_INVALID`。
- 由已知 SPDX ID 及 `AND` / `OR` / `WITH` 组成的表达式标为 `SPDX_VALID`。
- 检查字符串中的 ID 与 `LicenseRef`：未发现未知许可证 ID 或 `LicenseRef-*`；因此 `LICENSE_EXPRESSION_UNKNOWN` 计数为 **0**（仍保留工具/法律核验限制）。
- 未调用独立 SPDX parser 库，也未进行法务意见判断；`SPDX_VALID` 仅表示字符串结构与已知 ID/操作符相容，不表示许可证合规或兼容。
- `LICENSE_FILE_UNRECOGNIZED`：本任务只检查文件存在性，未执行许可证文件内容识别，故该分类**未判定（NOT VERIFIED）**，不能记作 0 个未知文件。

## 2. Metadata 结构分类统计

| Workspace | Packages | SPDX_VALID packages | SPDX_INVALID packages | 唯一表达式 | SPDX_VALID 唯一表达式 | SPDX_INVALID 唯一表达式 |
|---|---:|---:|---:|---:|---:|---:|
| Root | 497 | 472 | 25 | 27 | 24 | 3 |
| floom-ui | 133 | 132 | 1 | 14 | 13 | 1 |
| floom-editor | 378 | 364 | 14 | 24 | 22 | 2 |
| floom-plugins | 271 | 264 | 7 | 21 | 18 | 3 |

- 四个 Workspace 合计（逐 Workspace 求和，非全局去重）：metadata packages 1,279 = 1,232 `SPDX_VALID` + 47 `SPDX_INVALID`。
- `SPDX_INVALID` 包全部来自斜杠写法，见 `license-expressions.md` 第 3.1 节；没有发现 `LicenseRef` 自定义标识或未知 SPDX ID。
- 语法分类不改变包仍然需要 Owner 批准策略与法务复核的结论。

## 3. List 图结构分类统计

| Workspace | 模式 | Packages | SPDX_VALID | SPDX_INVALID | 唯一表达式 |
|---|---|---:|---:|---:|---:|
| Root | 默认 | 423 | 403 | 20 | 26 |
| Root | all-features | 424 | 404 | 20 | 26 |
| floom-ui | 默认 | 90 | 90 | 0 | 9 |
| floom-ui | all-features | 90 | 90 | 0 | 9 |
| floom-editor | 默认 | 332 | 319 | 13 | 23 |
| floom-editor | all-features | 332 | 319 | 13 | 23 |
| floom-plugins | 默认 | 235 | 229 | 6 | 20 |
| floom-plugins | all-features | 235 | 229 | 6 | 20 |

- `--all-features` 仅 Root 新增 `floom-winit-ohos 0.4.11`（`Apache-2.0`，`SPDX_VALID`），包数 423→424、valid 403→404；其余 Workspace 不变。
- list 图中 `SPDX_INVALID` 数量低于 metadata，是因为 list 图排除了部分包（尤其 dev/目标条件包），不是失效表达式被修复或合法化。
- 8 次 list 均返回 0 且 stderr 0 字节；但 `list` 是许可证事实枚举，不是策略合规检查。

## 4. 表达式语义重点

| 形态 | 示例 | 语义记录 | 本任务判断 |
|---|---|---|---|
| `OR` | `MIT OR Apache-2.0` | 可择一适用 | 结构有效；义务选择需法务/合规判断 |
| 组合 `OR` + `AND` | `(MIT OR Apache-2.0) AND Unicode-3.0` | AND 两侧 obligations 均适用；括号不可省略 | 结构有效；需复核 |
| 纯 `AND` | `Apache-2.0 AND MIT` | 两许可证同时适用 | 结构有效；需复核 |
| `WITH` | `Apache-2.0 WITH LLVM-exception` | Apache-2.0 附 LLVM exception | 结构有效；例外适用范围需复核 |
| `/` | `MIT/Apache-2.0` | 非 SPDX 2.x 操作符写法 | `SPDX_INVALID`；保留原写法，未改写 |
| `r-efi` | `MIT OR Apache-2.0 OR LGPL-2.1-or-later` | 三个 alternatives | 结构有效；不得推断 LGPL 义务触发或免除 |

### 4.1 SPDX ID 覆盖

- 已见 ID：`0BSD`、`Apache-2.0`、`BSD-2-Clause`、`BSD-3-Clause`、`BSL-1.0`、`CC0-1.0`、`ISC`、`LGPL-2.1-or-later`、`LLVM-exception`（作为 `WITH` exception）、`MIT`、`MPL-2.0`、`Unicode-3.0`、`Unlicense`、`Zlib`。
- 未发现 `LicenseRef-*` 或无法识别的新 ID；`LICENSE_EXPRESSION_UNKNOWN` 记为 0（结构检查范围）。
- 原表达式逐条保留；未合并大小写/顺序差异（如 `MIT OR Apache-2.0` 与 `Apache-2.0 OR MIT` 分开统计）。

## 5. 结论边界

SPDX 结构分类是 EC-02 的事实盘点产物，不是 `POLICY_ALLOWED` 或 `License Compliance` 通过结论。Root 没有已批准策略，卫星 Workspace 没有适用策略；四个 Workspace 的最终许可证合规仍为 `NOT VERIFIED`。参见 `policy-configurations.md` 和 `compliance-results.md`。
