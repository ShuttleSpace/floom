# GAP-21 EC-02 — License Evidence Completion

## 1. 任务与授权

- 授权基线：Branch `main`，Expected HEAD `4bec0234eecf9409fd9121a37de61336c275375e`。
- 范围：D-01 确定的四个受控 Workspace：Root、floom-ui、floom-editor、floom-plugins。
- 固定工具：`cargo-deny 0.22.3`，安装于仓库外独立临时 `CARGO_HOME` / install root。
- 本任务只读检查四个受控 Workspace；未修改 Cargo manifest/lock、策略文件、CI、Gate、脚本或产品代码；未 commit、push、fetch 或 pull。

## 2. 执行结论

| 项目 | 结论 |
|---|---|
| cargo-deny | 已安装并验证 `0.22.3`；安装在仓库外临时目录，归档后清理 |
| 四个 Workspace list | 默认模式与 `--all-features` 模式各执行 4 个 Workspace；8 次 list 均返回 0 |
| 许可证事实盘点 | **已完成**：包、来源、表达式、SPDX 结构分类、许可证文件存在性、策略范围均已记录 |
| 已批准许可证策略 | **不存在**：Root `deny.toml` 为未获 Owner 批准的基线配置，仅作诊断；卫星 Workspace 无适用配置 |
| `check licenses` | Root 仅进行一次不完整诊断（在线超时；离线因 registry 解析失败而未形成完整检查结果）；卫星 Workspace 未运行 |
| License Compliance | **四个 Workspace 均为 `NOT VERIFIED`**；声明存在、SPDX 结构分类和文件存在性均不等于法律合规 |
| EC-02 状态 | **COMPLETED / PARTIALLY VERIFIED** |
| GAP-21 | **OPEN** |
| Remediation | **NOT AUTHORIZED** |

## 3. 四个受控 Workspace 一览

`Metadata` 为 D-03 `cargo metadata --locked` 的完整锁定图计数；`cargo-deny list` 采用该命令的主机/默认 feature 图（默认不纳入 dev-dependencies），因此两者不是同一口径，不能相加或替代。

| Workspace | Finding ID | Members | Metadata packages | Metadata 来源 | Metadata 唯一表达式 | 默认 list packages | All-features list packages | 默认 list 来源 |
|---|---|---:|---:|---|---:|---:|---:|---|
| Root | `LIC-ROOT-01` | 51 | 497 | registry 425, path 72 | 27 | 423 | 424 | registry 353, path 70 |
| floom-ui | `LIC-UI-01` | 9 | 133 | registry 104, path 29 | 14 | 90 | 90 | registry 72, path 18 |
| floom-editor | `LIC-EDITOR-01` | 4 | 378 | registry 337, path 41 | 24 | 332 | 332 | registry 293, path 39 |
| floom-plugins | `LIC-PLUGINS-01` | 22 | 271 | registry 230, path 29, git 12 | 21 | 235 | 235 | registry 196, path 29, git 10 |

Default / All-features 的差异：

- Root：默认 423 → all-features 424，仅新增 path package `floom-winit-ohos 0.4.11`（Apache-2.0，自带 `LICENSE`、`NOTICE.md`）。
- floom-ui / floom-editor / floom-plugins：默认与 all-features 包计数相同（90 / 332 / 235）。
- 两种模式分别记录，未将包数量简单相加。

## 4. 警示与解释边界

1. **License Compliance 仍未验证。** 1,279 个 metadata package 均有非空 `license` 字段，仅证明声明字段覆盖；不能推出许可证兼容、义务履行或例外有效。
2. **没有已批准的许可证策略。** Root `deny.toml` 的 SHA-256 为 `7efa0ce90626904baf0d52959184e9eba5426a678c13aa0495cd4f2f89476d72`，但 D-03/D-04/EC-01 中没有 Owner 批准记录；本任务不把它当作 `POLICY_ALLOWED`，也不新增 allow/exception。
3. **Root `check licenses` 不完整。** 在线运行阻塞超时；离线重试返回 0 但 stderr 报 `failed to fetch crates` / `no matching package named web-sys found`，只有不完整的诊断输出，不能标为通过或合规。
4. **卫星 Workspace 未执行 `check licenses`。** 没有适用的已批准配置，也不得创建默认拒绝全部许可证的策略并把它误读为违规。
5. **SPDX 分类是结构分类。** `/` 写法按非标准 SPDX 标为 `SPDX_INVALID`；已知 SPDX ID/操作符表达式标为 `SPDX_VALID`；未发现 `LicenseRef` 或未知 ID；该分类不是完整 SPDX parser 或法务意见。
6. **工具链记录。** 仓库 precheck 使用 `cargo/rustc 1.99.1`；临时安装元数据 `.crates2.json` 记录构建 cargo-deny 的 `rustc 1.100.1`。两者均高于 cargo-deny 0.22.3 的 `rust-version = 1.95.0`；本任务未修改工具链或 Cargo 配置。
7. **范围边界。** D-01 记录的另外 25 个 tracked `[workspace]` 声明（22 个插件 example、1 个 vendor internal、2 个 demo scaffold）不独立纳入；其 package 若作为四个受控 Workspace 的依赖进入图，则按依赖出现记录。

## 5. 文档导航

- [workspace-inventory.md](workspace-inventory.md)：四个 Workspace、锁文件、成员、包计数、默认/all-features 差异。
- [license-expressions.md](license-expressions.md)：逐 Workspace license 表达式清单、非标准写法、`r-efi`、复合表达式。
- [license-files.md](license-files.md)：仓库级/包级 LICENSE 文件存在性、Git/Path 覆盖、文件缺失示例。
- [spdx-validation.md](spdx-validation.md)：SPDX 结构分类、有效/无效/未知统计、`AND`/`OR`/`WITH` 语义。
- [policy-configurations.md](policy-configurations.md)：现有 `deny.toml` 范围、审批状态、诊断运行结果。
- [compliance-results.md](compliance-results.md)：四条 LIC Finding 状态建议与最终状态。
- [coverage-limitations.md](coverage-limitations.md)：范围、工具、策略、法律解释与数据覆盖限制。
- [evidence-index.md](evidence-index.md)：原始证据索引、命令、退出码、SHA-256、清理结果。
- [raw/](raw/)：安装日志、工具校验、8 份 list JSON、Root 诊断输出、配置快照、分析脚本和逐包 JSON。

## 6. 变更与清理声明

- 仅新增 `docs/architecture-2.0/gap-21-ec-02/` 下的证据文档和 `raw/` 归档。
- 未修改 tracked 项目文件；四份 `Cargo.lock` SHA-256 前后一致。
- 未运行 build / check / test / benchmark，未执行插件原生构建。
- 临时安装目录、独立 `CARGO_HOME`、下载缓存和中间产物在证据归档校验后删除；详见 [evidence-index.md](evidence-index.md)。
