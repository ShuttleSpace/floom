# EC-02 Policy Configuration Review

## 1. 搜索范围与结果

对四个受控 Workspace 及其根目录只读检查 `deny.toml`、`.deny.toml`、`.cargo/deny.toml`、`.config/deny.toml`、`deny.exceptions.toml` 等适用配置；同时发现仓库内 vendor 自带的 `crates/vendor/floem-winit/deny.toml`。

| 文件/范围 | 是否存在 | 是否适用于受控 Workspace | SHA-256 | 审批状态 |
|---|---|---|---|---|
| Root `deny.toml` | 是 | 仅 Root 图；注释明确不覆盖 `crates/vendor/*` 与 `crates/ecosystem/*` | `7efa0ce90626904baf0d52959184e9eba5426a678c13aa0495cd4f2f89476d72` | 未发现 Owner-approved 记录；标为 `UNAPPROVED BASELINE / DIAGNOSTIC ONLY` |
| `crates/vendor/floem-winit/deny.toml` | 是 | 否；属于 vendor internal workspace，不是四个受控 Workspace 的配置 | `f6a31485d3ee161215ad234708021fb50dea967a5fd7ad127adecbde6ae4fcfc` | 不适用 |
| floom-ui / floom-editor / floom-plugins 下的配置 | 否 | 无 | — | 无 |
| `.deny.toml` / `.cargo/deny.toml` / `.config/deny.toml` / `deny.exceptions.toml` 等 | 否 | 无 | — | 无 |

- Tracked 状态与版本：Root `deny.toml` 与 `crates/vendor/floem-winit/deny.toml` 均为 tracked 文件（`git ls-files` 中存在）；Root 当前 index blob 为 `9ea685897cb7c8b1bcee2ccfef082d9672c09afa`，最近一次变更提交为 `78aa667011101ca1c9745bfa40940abe900246e9`（2026-11-05）。Root 配置的 `[licenses] version = 2`、`[advisories] version = 2`。
- 相关字段检查（只读）：Root `deny.toml` 的 `[licenses] allow` 见下节；未配置 `exceptions`、`clarify`、`private`、`include-dev`、`include-build`；未发现自动忽略包/private crate/registry 的规则（仅 crates.io 与 lapce/winit 的 sources allow 列表）。vendor `deny.toml` 另有 `private = { ignore = true }`，但不适用于四个受控 Workspace，也未被执行。
- 未创建、修改、删除任何 `deny.toml` 或 allow/exception/clarify 配置。
- D-03/D-04/EC-01 文档只引用 Root `deny.toml` 为静态规则证据，或明确记录未执行、未批准；没有 Owner 批准该策略作为合规基线的记录。

## 2. Root `deny.toml` 内容摘要（仅诊断参考）

- `[graph] targets`：5 个 target triple（`x86_64-apple-darwin`、`x86_64-unknown-linux-gnu`、`x86_64-pc-windows-msvc`、`aarch64-linux-android`、`aarch64-apple-ios`）。
- `[licenses]`：`version = 2`，`confidence-threshold = 0.8`；allow 列表：`MIT`、`Apache-2.0`、`Apache-2.0 WITH LLVM-exception`、`BSD-2-Clause`、`BSD-3-Clause`、`CC0-1.0`、`ISC`、`MPL-2.0`、`Unicode-3.0`、`Unicode-DFS-2016`、`Zlib`；未发现 `exceptions`、`clarify` 或临时 allowlist。
- `[advisories]`：`ignore` 4 项（`RUSTSEC-2024-0436`、`RUSTSEC-2026-0192`、`RUSTSEC-2026-0194`、`RUSTSEC-2026-0195`）；本任务未执行 advisory 检查，不能据此判定安全合规。
- `[bans]`：`multiple-versions = "warn"`，`wildcards = "warn"`。
- `[sources]`：`unknown-registry = "deny"`、`unknown-git = "deny"`；`allow-registry` 为 crates.io index，`allow-git` 为 `https://github.com/lapce/winit`。
- 原文件归档于 `raw/config/deny.toml`；vendor 文件归档于 `raw/config/vendor-floem-winit-deny.toml`，仅用于说明其存在且不适用。

## 3. 策略检查执行结果

### 3.1 Root 诊断（不完整）

- 命令：`cargo deny --manifest-path <root>/Cargo.toml --workspace --locked --config <root>/deny.toml check licenses`
- 在线运行：阻塞至 600 秒超时，未得到退出码或完整检查结果；日志 `raw/check-root/check-root-licenses-default.log` 只记录命令行。
- 离线重试：追加 `--offline`，退出码 **0**，stdout 为 `licenses ok`，但 stderr 出现 `failed to fetch crates`，随后 `error: no matching package named web-sys found`（offline resolution failure）及 10 条 unused workspace dependency warnings。
- 结论：离线退出码 0 来自不完整诊断，不能解释为 Root 许可证检查通过；不产生 `POLICY_ALLOWED`。原始 stdout/stderr/exit 归档于 `raw/check-root/`。
- 即便诊断完整，Root `deny.toml` 也没有 Owner 批准证据；只可记录为 `UNAPPROVED BASELINE / DIAGNOSTIC ONLY`，不得声明 Owner-approved policy compliance。

### 3.2 三个卫星 Workspace

- 没有适用的已批准配置；按授权要求，**不创建** `deny.toml`，不构造临时 allow 清单，不运行会默认拒绝全部许可证的策略检查来解释为实际违规。
- 三个卫星 Workspace 仅完成 `cargo deny list` 许可证事实盘点；许可证合规保持 `NOT VERIFIED`。

## 4. 分类结论

| Workspace | 适用策略配置 | 审批状态 | Policy 分类 | 说明 |
|---|---|---|---|---|
| Root | `deny.toml` 仅 Root 图 | 未批准 | `POLICY_NOT_DEFINED`（无已批准策略）；`UNAPPROVED BASELINE / DIAGNOSTIC ONLY` | 诊断不完整；不能标 allowed/denied |
| floom-ui | 无 | — | `POLICY_NOT_DEFINED` | 未创建默认配置；仅 list 事实 |
| floom-editor | 无 | — | `POLICY_NOT_DEFINED` | 未创建默认配置；仅 list 事实 |
| floom-plugins | 无 | — | `POLICY_NOT_DEFINED` | 未创建默认配置；仅 list 事实 |

未发现可引用的 Owner-approved allow/deny 结果，因此四个 Workspace 均没有 `POLICY_ALLOWED` / `POLICY_DENIED` 结论。许可证事实采集状态与法律合规状态分离：事实盘点已完成，合规仍未验证。
