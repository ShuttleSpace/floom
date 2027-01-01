# EC-02 Compliance Results

## 1. 最终状态

| 项目 | 状态 |
|---|---|
| EC-02 | **COMPLETED / PARTIALLY VERIFIED** |
| License Compliance — Root | **NOT VERIFIED** |
| License Compliance — floom-ui | **NOT VERIFIED** |
| License Compliance — floom-editor | **NOT VERIFIED** |
| License Compliance — floom-plugins | **NOT VERIFIED** |
| GAP-21 | **OPEN** |
| Remediation | **NOT AUTHORIZED** |

**判定理由**：已按授权完成 cargo-deny 0.22.3 隔离安装、工具校验、四个 Workspace 的 8 次 list、逐包表达式/文件/来源事实整理和策略范围审查；但不存在已批准的许可证策略，Root 的 `check licenses` 仅为一次不完整诊断，卫星 Workspace 未运行策略检查，且未进行法务意见判断。因此 EC-02 证据任务部分验证完成，四个 Workspace 的许可证合规仍无法验证。

## 2. 四条 Finding 状态建议

| Finding ID | Workspace | 建议状态 | 证据摘要 | 后续需要 |
|---|---|---|---|---|
| `LIC-ROOT-01` | Root | **NOT VERIFIED**（证据增强，不关闭） | Metadata 497 packages、27 个唯一表达式；list 默认 423、all-features 424；472 valid / 25 invalid（斜杠）包；378 有包级许可证文件 / 119 无；策略未批准，Root check 诊断不完整 | Owner 批准策略与许可证检查范围；完整解析/法务复核；不把 list 或 0 missing 当合规 |
| `LIC-UI-01` | floom-ui | **NOT VERIFIED**（证据增强，不关闭） | Metadata 133、14 个唯一表达式；list 默认/all 90；132 valid / 1 invalid 包；98 有包级文件 / 35 无；无适用策略配置 | Owner 批准策略/配置；执行受控检查或批准等价证据；法务复核 |
| `LIC-EDITOR-01` | floom-editor | **NOT VERIFIED**（证据增强，不关闭） | Metadata 378、24 个唯一表达式；list 默认/all 332；364 valid / 14 invalid 包；304 有包级文件 / 74 无；无适用策略配置 | 同上 |
| `LIC-PLUGINS-01` | floom-plugins | **NOT VERIFIED**（证据增强，不关闭） | Metadata 271、21 个唯一表达式；list 默认/all 235；264 valid / 7 invalid 包；223 有包级文件 / 48 无；12 个 Git 包均有包级 LICENSE；无适用策略配置 | 同上；另需保留 Git 固定 revision 来源证据并做法务复核 |

- 未新增 Finding ID；以上沿用 D-03/D-04 的四个既有 Finding。
- 建议保留四条 Finding 为 `OPEN / NOT VERIFIED`，状态字段不因本轮证据增加而升级为 `POLICY_ALLOWED` 或关闭；严重度/优先级仍按 D-02 证据不足口径记录（D-03 原为 Unknown / PX；本任务不擅自修改历史记录）。

## 3. 分类结果矩阵

| Workspace | LICENSE_DECLARED | SPDX_VALID | SPDX_INVALID | LICENSE_FILE_PRESENT | LICENSE_FILE_MISSING | LICENSE_FILE_UNRECOGNIZED | POLICY_NOT_DEFINED | NOT_VERIFIED |
|---|---|---|---|---|---|---|---|---|
| Root | 497/497 | 472 packages | 25 packages | 378 packages | 119 packages | 未判定（NOT VERIFIED） | 是（无已批准策略） | 是 |
| floom-ui | 133/133 | 132 packages | 1 package | 98 packages | 35 packages | 未判定（NOT VERIFIED） | 是 | 是 |
| floom-editor | 378/378 | 364 packages | 14 packages | 304 packages | 74 packages | 未判定（NOT VERIFIED） | 是 | 是 |
| floom-plugins | 271/271 | 264 packages | 7 packages | 223 packages | 48 packages | 未判定（NOT VERIFIED） | 是 | 是 |

补充分类说明：

- `LICENSE_DECLARED`：四个 metadata 图中所有 package 都有非空 `license` 字段；`license_file` 声明为 0。计数不等于正确性或合规性。
- `SPDX_VALID` / `SPDX_INVALID`：结构分类；`SPDX_INVALID` 均为非标准 `/` 写法；`LICENSE_EXPRESSION_UNKNOWN` 未发现（0）；`LicenseRef` 未发现。
- `LICENSE_FILE_PRESENT` / `LICENSE_FILE_MISSING`：仅包目录文件名存在性；仓库级 LICENSE 和 satellite 无独立 LICENSE 的情况在 `license-files.md` 说明；不替代法律核验。
- `PUBLIC`/`POLICY_ALLOWED`/`POLICY_DENIED`：均不适用；没有 Owner-approved 策略，故不填 allowed/denied。Root `deny.toml` 为未批准基线，离线 check 为不完整诊断。
- `SOURCE_LICENSE_UNVERIFIED`：所有四组均保持 `NOT VERIFIED`；没有对许可证文本与 manifest 声明一致性、源码中可能产生的其它许可证义务完成核验。
- `NOT_VERIFIED`：四个 Workspace 的 License Compliance 最终状态均为 `NOT VERIFIED`。

## 4. 与 D-03 / D-04 的关系

- D-03 建立 metadata 许可证声明基线（497 / 133 / 378 / 271 包）并记录 `cargo deny` 不可用、许可证合规 NOT VERIFIED。
- D-04 记录 GAP-21 风险与 Owner 决策请求；EC-01 完成安全公告证据采集。
- EC-02 在 Owner 授权下新增工具、list 事实、文件存在性、SPDX 结构分类和策略审查；没有修改 D-03/D-04/EC-01 历史证据，也没有改变 GAP-21 仍需 Owner 后续决策的结论。

## 5. 停止条件

本任务完成后停止，提交 Owner 审核；不启动 EC-03/EC-04 或其它轨道，不执行修复、依赖变更、策略变更、commit 或 push。
