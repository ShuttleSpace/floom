# EC-02 Coverage and Limitations

## 1. 范围限制

- 仅覆盖 D-01 的四个受控 Workspace：Root、floom-ui、floom-editor、floom-plugins。
- 其余 25 个 tracked `[workspace]` 声明（22 个插件 example workspace、1 个 vendor internal workspace、2 个 demo scaffold workspace）不独立纳入；它们若作为四个受控 Workspace 的 path/git 依赖进入图，仅按依赖条目记录。
- 插件 example workspace 不单独建立 lock；vendor internal workspace 不作为第五个受控 Workspace；demo scaffold 不作为受控对象。
- 四个 Workspace 各自图相加的 1,279 个 metadata package 不是全局唯一包数；跨 Workspace 共享包按各自条目保留，未作去重合并。

## 2. 工具与图覆盖限制

1. `cargo deny list` 默认图使用当前主机/target 和默认 feature，默认不包含 dev-dependencies；因此 list 包数（423 / 90 / 332 / 235）低于 D-03 metadata 完整图（497 / 133 / 378 / 271）。这不是缺失或删除，不能相加或相减解释。
2. `--all-features` 仅改变 feature 选择，不等于覆盖 `deny.toml` 的 5 个 target triples；Root all-features 只新增 `floom-winit-ohos 0.4.11`。
3. 目标条件包可能不出现在主机 list 图：例如 `r-efi` 在 Root / Editor / Plugins 的 metadata 中存在，但未进入这四个 list 图。其表达式已记录，但未在 list 图中得到解析结果。
4. 8 次 list 的原始 JSON 和退出码已保存；它们只提供许可证事实枚举，不提供许可证兼容性、义务或策略批准结论。
5. `cargo-deny 0.22.3` 的版本/帮助命令已验证；安装元数据记录构建 rustc 为 `1.100.1`，仓库 precheck 记录为 `1.99.1`；均满足其 `rust-version = 1.95.0`，但该元数据差异作为环境事实保留在 `raw/install/`，不隐藏。

## 3. 策略限制

- 未发现 Owner 批准的许可证策略。Root `deny.toml` 虽存在且被版本控制，但注释限定 Root 图、且没有 Owner 审批证据；只作 `UNAPPROVED BASELINE / DIAGNOSTIC ONLY`。
- Root 在线 `check licenses` 超时；离线重试虽退出 0，但 stderr 有 `failed to fetch crates` 与 `no matching package named web-sys found`，属于不完整诊断，不能作为通过证据。
- 三个 satellite Workspace 没有适用策略配置，未创建 `deny.toml`、未建立临时 allowlist、未运行默认拒绝全部许可证的检查；因此没有 satellite `check licenses` 结果。
- 无法给出 `POLICY_ALLOWED` 或 `POLICY_DENIED`；四个 Workspace 均为 `POLICY_NOT_DEFINED` / `NOT VERIFIED`。
- 未修改 `deny.toml`、allow/deny 列表、exceptions 或 clarifications；未接受任何许可证例外。

## 4. 许可证事实与内容限制

- `LICENSE_DECLARED` 只表示 manifest 有非空 `license` 字段；`SPDX_VALID` 仅表示表达式字符串结构与已知 SPDX ID/操作符相容；两者都不是法律合规结论。
- `SPDX_INVALID` 按 `/` 非 SPDX 语法识别；未调用独立完整 SPDX parser，未进行法律兼容性、notice 义务、源代码注释/其他文件、专利或商标分析。
- 许可证文件扫描只检查包目录下文件是否存在；未识别文件内容，`LICENSE_FILE_UNRECOGNIZED` 未判定。`license-file` 声明为 0；包目录没有 LICENSE 文件不等于无许可证。
- Root 有仓库级 `LICENSE` 和 `LICENSES/MIT.txt`；三个 satellite Workspace 根目录没有独立 `LICENSE`；其 workspace 声明为 MIT，但 satellite 的包级文件/义务仍需独立复核。
- floom-plugins 的 12 个 Git 包均检查到包级 LICENSE（固定 revision `133268de675a4fda70816d78a7a1435eb972fea1`）；其它 registry/path 来源的许可证文本与声明一致性未做法律核验。
- `SOURCE_LICENSE_UNVERIFIED` 适用所有未完成源许可证法律核验的包；所有 Workspace 仍为 `NOT VERIFIED`。
- cargo-deny 无法穷尽源代码中所有可能产生法律义务的许可证信息；本报告明确不提供法务意见。

## 5. 执行限制与未执行事项

- 未修改 Cargo.toml / Cargo.lock；四份 lock SHA-256 前后一致。
- 未修改 deny.toml 或任何策略文件；未新增 allowlist / exceptions / clarification。
- 未运行 build / check / test / benchmark；未执行插件原生构建；未修改 CI、Gate、脚本或产品代码。
- 未修改 D-03 / D-04 / EC-01 历史证据；未 commit、push、fetch 或 pull。
- 未启动 EC-03 / EC-04 或其它轨道；未执行任何修复/升级/替换/删除依赖。
- 临时目录、独立 CARGO_HOME、缓存和中间产物在归档校验后清理；清理前已归档所有需要保留的原始证据。

## 6. 仍需 Owner 决策的事项

1. 是否为四个 Workspace 制定并正式批准许可证策略（包括 satellite 适用范围、allow/exception/clarification 是否有意变更）。
2. 是否另行授权完整联网/受控 `cargo deny check licenses`，或批准等价许可证检查证据来源；并解决网络/registry 解析不完整问题。
3. 是否委托法务/合规复核非标准表达式、复合表达式、`r-efi` 及 `LICENSE` 文件缺失/内容识别问题。
4. 是否需要为卫星 Workspace 建立独立 `deny.toml` 与审批记录；本任务未创建。
