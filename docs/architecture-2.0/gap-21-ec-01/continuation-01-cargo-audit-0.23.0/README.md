# GAP-21 EC-01 续跑 01 — cargo-audit 0.23.0 工具安装与审计

## 1. 状态

- **EC-01:** `PARTIALLY VERIFIED`
- **Security Coverage:** 四个 workspace 均为 `PARTIALLY VERIFIED`
- **GAP-21:** `OPEN`
- **Remediation:** `NOT AUTHORIZED`
- **D-03 / D-04:** 保持不变（历史证据未修改）
- **初次阻塞报告:** 原 `docs/architecture-2.0/gap-21-ec-01/` 文件保持不变；本目录为授权续跑记录

初次 EC-01 因 `cargo-audit` 不可用而 `BLOCKED / NOT VERIFIED`。本次 Owner 授权安装固定版本 `cargo-audit 0.23.0` 并完成四个 workspace 的锁文件审计；由于 yanked 检查不完整、非 registry 依赖未覆盖及运行时/构建暴露未评估，最终标记为 `PARTIALLY VERIFIED`，而不是 `COMPLETED / VERIFIED`。

## 2. 授权基线

- Branch：`main`
- HEAD：`4bec0234eecf9409fd9121a37de61336c275375e`
- 授权前 tracked changes：无
- 授权前已有 untracked：`docs/architecture-2.0/gap-21-d03/`、`docs/architecture-2.0/gap-21-d04/`、`docs/architecture-2.0/gap-21-ec-01/`
- Cargo：`cargo 1.99.1 (5f94df478 2026-08-27)`
- Rustc：`rustc 1.99.1 (58cf8f9c3 2026-10-13)`
- 固定工具：`cargo-audit 0.23.0`
- 安装方式：`cargo install cargo-audit --version 0.23.0 --locked --root <临时目录>/install`
- 临时根目录：`/tmp/floom-ec01-cargo-audit-0.23.0/`（仓库外，证据归档后已删除）

基线核对：分支、HEAD、工作区状态与授权基线一致；未清理、覆盖或重置用户文件。

## 3. 工具安装与校验摘要

- 安装尝试：第 1 次 600s 超时（exit `124`），第 2 次 1800s 超时（exit `124`），第 3 次成功（exit `0`，build 约 10m56s）。
- Crate：crates.io `cargo-audit 0.23.0`。
- Crate archive SHA-256：`956f85aedfb64db887ec38466f982fc2b1ae55de726d4a12f2fddd5b812c6446`
- Registry index metadata checksum：`956f85aedfb64db887ec38466f982fc2b1ae55de726d4a12f2fddd5b812c6446`（一致）
- 安装后二进制 SHA-256：`d2891549ad1024b80d999616c09a4383c0b211e3a699ed90406cd38bc8a3f2e0`
- 包 VCS：`e3cf3703ed640854af152d019c976ae78211aa22`，`path_in_vcs = cargo-audit`
- 安装后验证：`cargo audit --version` → `cargo-audit-audit 0.23.0`（exit `0`）；`--help` 正常（exit `0`）；`--file` 支持已确认。
- 未使用 `--force`，未写入全局 Cargo bin，未修改现有 Rust/Cargo 工具链或仓库配置。

详见 `installation.md`、`raw/checksums.log`、`raw/install-attempt3.*`。

## 4. Advisory Database 摘要

- `cargo-audit` 自带 `update-db` 4 次尝试均因 GitHub 传输/超时失败（exit `1`）。
- 回退使用系统 `git` 从官方仓库浅克隆：`https://github.com/RustSec/advisory-db.git`。
- 实际使用 commit：`6aaad571bbeecb7ecc298d5f60e29ee591834288`
- Commit 时间：`2026-12-31T12:27:37+01:00`（author 时间 `2026-12-31T04:48:50-06:00`）
- 本地数据库更新时间：`2026-12-31T12:46:06Z`
- 数据库文件：1712 条 advisory（`crates/` 1692 + `rust/` 20）；cargo-audit 四个 JSON 报告均加载 1712 条。
- JSON 报告中 `database.last-commit` / `last-updated` 为 `null`，因此数据库 revision 以 git 元数据证据为准。
- 审计期间使用 `--db <临时路径> --no-fetch`，未在审计时再次联网更新。

详见 `database-evidence.md`、`raw/database-metadata.log`、`raw/audit-*.stdout`。

## 5. 四个 Workspace 结果

| Workspace / lock file | Finding | 依赖数 | Exit (json/terminal) | Vulnerability 命中 | Warning 数 | Yanked 检查错误行 | 状态建议 |
|---|---|---:|---:|---:|---:|---:|---|
| Root — `Cargo.lock` | `SEC-ROOT-01` | 498 | 1 / 1 | 5 | 5 | 255 | `PARTIALLY VERIFIED` |
| floom-ui — `crates/ecosystem/floom-ui/Cargo.lock` | `SEC-UI-01` | 133 | 0 / 0 | 0 | 3 | 52 | `PARTIALLY VERIFIED` |
| floom-editor — `crates/ecosystem/floom-editor/Cargo.lock` | `SEC-EDITOR-01` | 378 | 0 / 0 | 0 | 2 | 202 | `PARTIALLY VERIFIED` |
| floom-plugins — `crates/ecosystem/plugins/Cargo.lock` | `SEC-PLUGINS-01` | 271 | 1 / 1 | 3 | 8 | 121 | `PARTIALLY VERIFIED` |

- Root / Plugins 的 exit `1` 是漏洞命中导致的预期非零状态；不是数据库错误。
- UI / Editor 的 exit `0` 不表示完整 clean：两者 stderr 均有 yanked 检查错误。
- 四个 workspace 共 630 行 yanked 检查错误（`not found: No such crate in crates.io index`），原因与影响见 `coverage-limitations.md`。

## 6. Advisory 命中摘要

### 6.1 Vulnerability

- 命中总数：**8** 条
- 去重受影响 package：**4** 个（`quick-xml`, `serde_json`, `zbus`, `zvariant`）
- 全部来自默认 crates.io registry；无 Git/Path 来源命中（非 registry 依赖未被 cargo-audit 查询）

| Advisory | Package / 版本 | Workspace | 严重度 | 修复版本（公告） |
|---|---|---|---|---|
| `RUSTSEC-2026-0195` | `quick-xml 0.38.4` | Root | 7.5 high | `>= 0.41.0` |
| `RUSTSEC-2026-0194` | `quick-xml 0.38.4` | Root | 7.5 high | `>= 0.41.0` |
| `RUSTSEC-2026-0650` | `serde_json 1.0.149` | Root | Unknown（无 CVSS；Unknown / PX） | `>= 1.0.157` |
| `RUSTSEC-2026-0649` | `serde_json 1.0.149` | Root | Unknown（无 CVSS；Unknown / PX） | `>= 1.0.157` |
| `RUSTSEC-2026-0659` | `serde_json 1.0.149` | Root | Unknown（无 CVSS；Unknown / PX） | `>= 1.0.156` |
| `RUSTSEC-2026-0740` | `zbus 5.19.0` | Plugins | 5.5 medium | `^5.19.2` / `>= 6.10.0` |
| `RUSTSEC-2026-0724` | `zbus 5.19.0` | Plugins | 5.5 medium | `^5.19.1` / `>= 6.9.0` |
| `RUSTSEC-2026-0741` | `zvariant 5.15.1` | Plugins | 5.5 medium | `>= 5.15.2` |

### 6.2 Warning（非 vulnerability）

- Root：5（`paste`, `ttf-parser`, `memmap2` unsound, `rustix` unsound, `pin-project-lite` yanked）
- UI：3（`serde` / `serde_core` / `serde_derive` yanked）
- Editor：2（`paste`, `ttf-parser` unmaintained）
- Plugins：8（`ttf-parser`, `zbus_names`, `zvariant`, `zvariant_derive` unmaintained；`pin-project-lite`, `serde`, `serde_core`, `serde_derive` yanked）

完整公告 ID、CVSS、日期、受影响范围、URL 与依赖路径边界见 `advisory-findings.md`。

## 7. 证据边界与状态判断

1. **Lockfile Presence 已确认**：8 条 vulnerability 均来自四个 `Cargo.lock` 的 cargo-audit 匹配结果。
2. **Dependency Reachability 仅部分已知**：cargo-audit 未输出依赖树（默认 `show_tree=false`，未新增/修改 `audit.toml`）；文档中的反向路径是对 lockfile 的静态补充分析，不证明实际调用。
3. **Target / Feature Applicability 未评估**：未进行 target/filter/feature 分析。
4. **Runtime / Build Exposure 未建立**：未执行 build / check / test / benchmark / 插件原生构建；不得把锁文件命中描述为已确认的运行时可利用漏洞。
5. **Yanked 覆盖不完整**：630 行 yanked 检查错误，不能把 UI/Editor 的 exit `0` 当作完整无告警。
6. **非 registry 来源未覆盖**：Plugins 的 12 个 git 包以及 path/vendor 依赖不在默认 registry advisory 查询覆盖内；保持 D-03 来源完整性维度独立。
7. **数据库获取存在回退**：`cargo-audit update-db` 4 次失败；官方 Git clone 成功并加载 1712 条 advisory。数据库来源可追溯，但自动更新路径失败应保留记录。
8. **未做 remediation**：没有升级依赖、修改 lockfile / Cargo.toml，没有 ignore / exemption / suppress，没有 `cargo audit fix`。

## 8. 证据交付与索引

本目录交付：

- `README.md`（本文件）
- `installation.md`
- `workspace-results.md`
- `advisory-findings.md`
- `database-evidence.md`
- `coverage-limitations.md`
- `evidence-index.md`
- `raw/`（67 个原始日志与状态文件）

四个 workspace 映射：

- Root ↔ `SEC-ROOT-01` ↔ `raw/audit-root.*`
- floom-ui ↔ `SEC-UI-01` ↔ `raw/audit-ui.*`
- floom-editor ↔ `SEC-EDITOR-01` ↔ `raw/audit-editor.*`
- floom-plugins ↔ `SEC-PLUGINS-01` ↔ `raw/audit-plugins.*`

详细逐文件索引见 `evidence-index.md`。

## 9. 清理与收尾

- 必要日志和证据已复制到本续跑目录 `raw/`；共 67 个原始文件。
- 仓库外临时目录 `/tmp/floom-ec01-cargo-audit-0.23.0/` 已删除，包括临时 `CARGO_HOME`、临时 `install/`、`work/` 和中间文件。
- 已归档原始证据保留在仓库内，不删除。
- 仓库内未留下临时测试产物。
- 审计前后四份 `Cargo.lock` SHA-256 完全一致；HEAD、branch 与 tracked 状态一致。
- `git diff --check` 通过（exit `0`）。

### Cargo.lock SHA-256 前后对比

| Lock file | 审计前 | 审计后 | 结果 |
|---|---|---|---|
| `Cargo.lock` | `5516705366e67feec6f71ec7e803822fa80fe3dd50d0f07a6ec182704825654d` | `5516705366e67feec6f71ec7e803822fa80fe3dd50d0f07a6ec182704825654d` | 一致 |
| `crates/ecosystem/floom-ui/Cargo.lock` | `4f7657087a29dc38ef0d60119cbcedd966abbad2c05eb5a68502f02fe7cafe26` | `4f7657087a29dc38ef0d60119cbcedd966abbad2c05eb5a68502f02fe7cafe26` | 一致 |
| `crates/ecosystem/floom-editor/Cargo.lock` | `edb0f50d21a6b6328b07350fc19584cf69f26fd5886edb65086af391d0ab0afd` | `edb0f50d21a6b6328b07350fc19584cf69f26fd5886edb65086af391d0ab0afd` | 一致 |
| `crates/ecosystem/plugins/Cargo.lock` | `1730aa9fef1943b607e01afb78c7fe105b76cf4a5ce2cc525f8ec2a9baae57e5` | `1730aa9fef1943b607e01afb78c7fe105b76cf4a5ce2cc525f8ec2a9baae57e5` | 一致 |

### Git / 工作区状态

- Branch：`main`
- HEAD：`4bec0234eecf9409fd9121a37de61336c275375e`
- Tracked changes：无
- 新增内容仅为本续跑目录（位于已 untracked 的 `docs/architecture-2.0/gap-21-ec-01/` 下）；原 D-03 / D-04 / EC-01 历史文件未修改
- Temp env removed：`YES`

完整清理证据见 `raw/cleanup-verification.log`、`raw/final-state.log`。

## 10. 验收状态

| 项目 | 状态 |
|---|---|
| 工具安装版本、来源、校验 | 完成：0.23.0，crates.io，SHA-256/checksum/VCS 已记录 |
| 四个 workspace 独立审计 | 完成：四个 lockfile 均有 json + terminal 输出 |
| Advisory Database 证据 | 完成：官方仓库 clone，commit / 时间 / 1712 条已记录；自动更新失败路径已保留 |
| Advisory ID、严重度、范围、修复版本 | 已记录 8 条 vulnerability 及 warning 明细 |
| 四种暴露层次区分 | 已区分 lockfile presence / reachability / target-feature / runtime-build；后三者未完整评估 |
| 四条 SEC Finding 状态建议 | 均为 `PARTIALLY VERIFIED`（未宣称完整 clean/verified） |
| 不修改锁/配置/历史证据 | 已验证：四份 lock SHA-256 一致，无 tracked changes |
| 临时环境清理 | 已验证：临时目录已删除 |
| `git diff --check` | 通过（exit `0`） |

## 11. 结论

本次已解除 EC-01 的工具阻塞，完成固定版本 `cargo-audit 0.23.0` 的隔离安装，并取得四个 workspace 的可追溯审计结果：Root 命中 5 条、floom-plugins 命中 3 条 vulnerability，floom-ui 与 floom-editor 无 vulnerability 命中但存在 warning/yanked 检查限制。由于覆盖限制仍存在，EC-01 与 Security Coverage 保持 `PARTIALLY VERIFIED`；`GAP-21` 保持 `OPEN`，`Remediation` 保持 `NOT AUTHORIZED`。请 Owner 审核本续跑记录及后续处置方向。
