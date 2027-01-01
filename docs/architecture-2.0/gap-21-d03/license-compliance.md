# D-03 License Compliance Evidence

## 1. 工具与规则状态

| 项目 | 结果 |
|---|---|
| 工具 | `cargo deny` |
| 安装状态 | **不可用**：`cargo deny` 子命令不存在，PATH 中没有独立的 `cargo-deny` 可执行文件 |
| 工具版本 | 无法取得（未安装） |
| 执行状态 | 未运行 `cargo deny check` |
| 配置修改 | 未修改 `deny.toml`、allow/deny 或任何例外 |

## 2. 现有 `deny.toml` 静态规则（仅 Root 图）

`deny.toml` 注释明确其范围是 root `Cargo.toml` 图（含 `examples/*`），**不覆盖** `crates/vendor/*` 与 `crates/ecosystem/*` 独立 workspace。该规则文件没有被本轮执行，也不能用来推断四个 workspace 已通过检查。

- `[licenses]`：`version = 2`，`confidence-threshold = 0.8`；允许列表为 `MIT`、`Apache-2.0`、`Apache-2.0 WITH LLVM-exception`、`BSD-2-Clause`、`BSD-3-Clause`、`CC0-1.0`、`ISC`、`MPL-2.0`、`Unicode-3.0`、`Unicode-DFS-2016`、`Zlib`。
- `[advisories]`：配置了 4 个 ignore（`RUSTSEC-2024-0436`、`RUSTSEC-2026-0192`、`RUSTSEC-2026-0194`、`RUSTSEC-2026-0195`），本轮未执行验证。
- `[bans]`：`multiple-versions = "warn"`，`wildcards = "warn"`。
- `[sources]`：`unknown-registry = "deny"`，`unknown-git = "deny"`；允许 registry `https://github.com/rust-lang/crates.io-index`，允许 git `https://github.com/lapce/winit`。
- 规则文本仅作为配置证据记录，不代表已经执行或通过；本轮没有增加 allow、修改 deny 或接受许可证例外。

## 3. Manifest 许可证声明证据

从四个 workspace 的 `cargo metadata --locked` 输出统计：

| Workspace | Package 数量 | 缺少 `license` / `license_file` 的 package | 主要声明表达式（计数示例） |
|---|---:|---:|---|
| Root | 497 | 0 | `MIT OR Apache-2.0` 197、`MIT` 136、`Apache-2.0` 38、`Apache-2.0 OR MIT` 36、`MIT/Apache-2.0` 19 等 |
| floom-ui | 133 | 0 | `MIT OR Apache-2.0` 54、`MIT` 41、`Apache-2.0 OR MIT` 12、`Unicode-3.0` 6 等 |
| floom-editor | 378 | 0 | `MIT OR Apache-2.0` 170、`MIT` 91、`Apache-2.0 OR MIT` 29、`Apache-2.0` 21 等 |
| floom-plugins | 271 | 0 | `MIT OR Apache-2.0` 109、`MIT` 82、`Apache-2.0 OR MIT` 25 等 |

观察记录：

- 所有 metadata package 均有 `license` 或 `license_file` 字段；这是声明完整性证据，不是许可证兼容性结论。
- `r-efi` 在 Root `5.3.0`、floom-editor `7.2.0`、floom-plugins `5.3.0` 与 `6.0.0` 中声明 `MIT OR Apache-2.0 OR LGPL-2.1-or-later`；该表达式为 alternatives，不能仅凭字段断言触发 LGPL 义务，也不能替代工具/法务判断。
- metadata 还包含 `MIT/Apache-2.0`、`Apache-2.0/MIT` 等非 SPDX 标准写法；未执行许可证分类器解析，记录为待工具核对项。

## 4. 分 Workspace 状态与对应风险

| Workspace | 状态 | Finding ID | 维度 | Severity | Priority |
|---|---|---|---|---|---|
| Root | **NOT VERIFIED**（`cargo deny` 不可用） | `LIC-ROOT-01` | R-03, C-01 | Unknown | PX |
| floom-ui | **NOT VERIFIED**（`cargo deny` 不可用） | `LIC-UI-01` | R-03, C-01 | Unknown | PX |
| floom-editor | **NOT VERIFIED**（`cargo deny` 不可用） | `LIC-EDITOR-01` | R-03, C-01 | Unknown | PX |
| floom-plugins | **NOT VERIFIED**（`cargo deny` 不可用） | `LIC-PLUGINS-01` | R-03, C-01 | Unknown | PX |

## 5. Evidence 与限制

- **Evidence**：`deny.toml` 当前配置文本；四个 `raw/*-metadata.out` 的 package/license 字段统计；`raw/tool-versions.txt`；`raw/analysis-summary.json`。
- **Assessment**：只能确认“没有 package 缺失 license 声明字段”，不能确认许可证兼容性、许可证义务、例外适用或未识别许可证；`cargo deny` 规则也仅声明 Root 图，不覆盖三个 satellite workspace。
- **Severity / Priority**：证据不足以判断实际 License 风险，按 D-02 为 **Unknown / PX**。
- **Recommended next action**：由 Owner 单独授权使用受控 `cargo deny`（或批准的等价工具）对四个 workspace 分别检查，结合 `deny.toml` 的适用范围与例外审查结果；许可证判断保留法务/合规意见边界。本轮不执行修复。
- **Verification status**：四个 workspace 均 `NOT VERIFIED`。

## 6. 未执行事项

- 未运行 `cargo deny` 或任何许可证分类/法律判断工具；
- 未修改 `deny.toml`、allow/deny 列表或任一许可证例外；
- 未接受任何许可证例外、风险或修复方案。
