# EC-06 Security and License Reconciliation

> 输入：EC-01 initial + `continuation-01-cargo-audit-0.23.0/`；EC-02 全部治理文档与 raw/evidence-index；D-03/D-04 security/license 章节；EC-05 duplicate inventory。只读。  
> 本文件不新增扫描、不把静态可达性当作运行时利用，也不把 SPDX 非标准写法当作许可证违规。

## 1. Security 证据（EC-01）

### 1.1 执行状态与历史更新

- EC-01 initial（`gap-21-ec-01/README.md`、`workspace-results.md`、`advisory-findings.md`）：`cargo-audit` 不可用，0/4 Workspace 扫描，全部 `SEC-*` 为 blocked / `NOT VERIFIED`。这是历史阻塞状态。
- EC-01 continuation-01（`continuation-01-cargo-audit-0.23.0/`）：使用外部固定 `cargo-audit 0.23.0`，DB 来自官方 git clone（commit `6aaad571bbeecb7ecc298d5f60e29ee591834288`，1,712 advisories：crates 1,692 + rust 20），执行四个 Workspace 的 `--no-fetch` 扫描；**EC-01 状态为 `COMPLETED / PARTIALLY VERIFIED`**，D-03/D-04 原记录不变。
- `cargo-audit --version/--help` 初始阻塞和后续 DB update 失败（4 次 update-db 失败，改用已有官方 git clone DB）均记录在 evidence-index；不得声称数据库在线更新成功。
- 4 个 Workspace 的 lock 哈希/条目数未变：498 / 133 / 378 / 271。

### 1.2 四个 Workspace 结果

| Workspace | Lock entries | Audit exit / 返回 | Vulnerabilities | Warnings | Yanked errors | 最新证据状态 | Finding |
|---|---:|---|---:|---:|---:|---|---|
| Root | 498 | `1 / 1` | 5 | 5（2 unmaintained + 2 unsound + 1 yanked） | 255 | `PARTIALLY VERIFIED` | `SEC-ROOT-01` |
| floom-ui | 133 | `0 / 0` | 0 | 3（全部 yanked） | 52 | `PARTIALLY VERIFIED` | `SEC-UI-01` |
| floom-editor | 378 | `0 / 0` | 0 | 2（2 unmaintained） | 202 | `PARTIALLY VERIFIED` | `SEC-EDITOR-01` |
| floom-plugins | 271 | `1 / 1` | 3 | 8（4 unmaintained + 4 yanked） | 121 | `PARTIALLY VERIFIED` | `SEC-PLUGINS-01` |
| **合计** | 1,280 | — | **8 条命中 / 4 个受影响 package** | 18 | **630** | 全部 partial | 4 个历史 `SEC-*` |

- yanked 检查不完整原因：630 条 `not found: No such crate in crates.io index` 错误（各 Workspace 的 errors 列）阻止完整 yanked 判定；因此即使 UI/Editor 无 vulnerability 命中，也不能称“clean”。
- Registry 之外覆盖限制：默认 registry advisory 查询不覆盖 Plugins 的 12 个 Git package，也不覆盖 Path/Vendor 来源；本地 path/vendor 的构建输入、内容与上游关系不在 advisory 数据库覆盖结论内。
- 静态依赖可达性：EC-01 记录了静态 reverse/dependency path 存在（例如 `quick-xml ← wayland-scanner ← smithay-client-toolkit ← floem-winit-wayland`；`zbus ← floom-plugin-tray`），但未进行实际运行时 exploitability、target/feature 激活或构建期执行验证；**不能把静态路径存在等同于运行时可利用**。

### 1.3 八个 RustSec Advisory 命中

来源：`continuation-01-cargo-audit-0.23.0/advisory-findings.md`、`workspace-results.md` 及 `raw/audit-{root,plugins}.json`；下表仅原样记录，不新增 Finding ID：

| # | RustSec ID | Workspace | Package | Version | RustSec severity/CVSS | 建议 fixed | 备注 |
|---|---|---|---|---|---:|---|---|
| 1 | `RUSTSEC-2026-0195` | Root | `quick-xml` | 0.38.4 | 7.5 high | >=0.41.0 | Registry |
| 2 | `RUSTSEC-2026-0194` | Root | `quick-xml` | 0.38.4 | 7.5 high | >=0.41.0 | Registry |
| 3 | `RUSTSEC-2026-0650` | Root | `serde_json` | 1.0.149 | Unknown (no CVSS) | >=1.0.157 | Registry |
| 4 | `RUSTSEC-2026-0649` | Root | `serde_json` | 1.0.149 | Unknown (no CVSS) | >=1.0.157 | Registry |
| 5 | `RUSTSEC-2026-0659` | Root | `serde_json` | 1.0.149 | Unknown (no CVSS) | >=1.0.156 | Registry |
| 6 | `RUSTSEC-2026-0740` | Plugins | `zbus` | 5.19.0 | 5.5 medium | ^5.19.2 / >=6.10.0 | Registry |
| 7 | `RUSTSEC-2026-0724` | Plugins | `zbus` | 5.19.0 | 5.5 medium | ^5.19.1 / >=6.9.0 | Registry |
| 8 | `RUSTSEC-2026-0741` | Plugins | `zvariant` | 5.15.1 | 5.5 medium | >=5.15.2 | Registry |

- 4 个受影响 package：`quick-xml@0.38.4`、`serde_json@1.0.149`、`zbus@5.19.0`、`zvariant@5.15.1`；8 行是 advisory × Workspace 命中记录（Root 5、Plugins 3、UI/Editor 0）。
- EC-01 没有为这些命中分配新 Finding ID，只更新 `SEC-*` 证据状态；D-04 的 20 条仍为 `Unknown / PX`，0 confirmed risks 口径不变（证据命中≠已完成风险确认）。
- 与 EC-05 重复项交叉关系：四个受影响 package **均不在** EC-05 的 76 个重复包名组 / 40 个 duplicate-name union 中；`zbus` 仅作为 Plugins duplicate inventory 中其他包的 incoming/declared parent edge 上下文出现，不是 duplicate group。故没有证据显示本次 advisory 命中属于 EC-05 重复包组；不建立新的 Finding 合并关系。

## 2. License 证据（EC-02）

### 2.1 统计口径

依据：EC-02 `README.md`、`workspace-inventory.md`、`spdx-validation.md`、`license-expressions.md`、`compliance-results.md`、`license-files.md`、`policy-configurations.md`。

- **1,279** 是四个 Workspace metadata package 计数之和：Root 497、UI 133、Editor 378、Plugins 271；不是跨 Workspace 全局唯一包数。
- EC-03 unique source 799 与 EC-02 metadata 1,279 口径不同（见 `source-identity-reconciliation.md`）；不要混用。
- `cargo-deny 0.22.3` 外部安装后执行 8 次 list（4 Workspace × default/all-features）；`cargo deny list` 的 lax 解析列表**不等于** SPDX 合规结论。
- Root license expression 唯一值 27（valid 24 / invalid 3）；UI 14（13/1）；Editor 24（22/2）；Plugins 21（18/3）。所有 metadata package 均有非空 `license` 声明，但这只是字段覆盖，不是合规证明。
- **47 个 `SPDX_INVALID`**：Root 25、UI 1、Editor 14、Plugins 7；1,232 `SPDX_VALID`。分类依据是 `/` 非 SPDX 2.x 操作符（如 `MIT/Apache-2.0`、`Apache-2.0/MIT`、`Unlicense/MIT`），按结构分类，不自行改写为 `OR`，也不判定为违规。
- list 图 `SPDX_INVALID` 合计 39（20/0/13/6）低于 metadata 47，因为 list 图过滤了部分 dev/target-conditioned 包，不是表达式被修复或合法化（`spdx-validation.md:40`）。
- `LICENSE_EXPRESSION_UNKNOWN = 0`；未发现 `LicenseRef` 或未知 SPDX ID。`LICENSE_FILE_UNRECOGNIZED` 仍未判定（`NOT VERIFIED`），不能作为完整 legal review。

### 2.2 四个 Workspace 的 license 审查状态

| Workspace | Finding | Metadata packages | SPDX valid / invalid | 默认/all-features list packages | LICENSE present/missing | 当前状态 |
|---|---|---:|---|---:|---|---|
| Root | `LIC-ROOT-01` | 497 | 472 / 25 | 423 / 424 | 378 / 119 | **NOT VERIFIED**（证据增强，不关闭） |
| floom-ui | `LIC-UI-01` | 133 | 132 / 1 | 90 / 90 | 98 / 35 | **NOT VERIFIED** |
| floom-editor | `LIC-EDITOR-01` | 378 | 364 / 14 | 332 / 332 | 304 / 74 | **NOT VERIFIED** |
| floom-plugins | `LIC-PLUGINS-01` | 271 | 264 / 7 | 235 / 235 | 223 / 48 | **NOT VERIFIED** |

- EC-02 的结论是 `COMPLETED / PARTIALLY VERIFIED`；License Compliance 四项均 `NOT VERIFIED`，不关闭任何 `LIC-*`。
- `r-efi` 出现复合表达式 `MIT OR Apache-2.0 OR LGPL-2.1-or-later`（Root 5.3.0、Editor 7.2.0、Plugins 5.3.0/6.0.0）；不能仅凭表达式推断 LGPL 义务已触发，也不能把 `OR` 简化为单一许可证。
- `license-file` 声明缺口：metadata 未记录 `license-file` declarations；部分包没有 package-level LICENSE 文件，Git 12 个 package 有 package LICENSE 记录；文件存在不等于内容/义务已验证，文件缺失也不自动等于许可证违规。

### 2.3 Root deny.toml 与策略缺口

- Root `deny.toml` SHA-256：`7efa0ce90626904baf0d52959184e9eba5426a678c13aa0495cd4f2f89476d72`；为 tracked 文件，仅覆盖 Root 图，状态 **UNAPPROVED BASELINE / DIAGNOSTIC ONLY**。D-03/D-04/EC-01 无 Owner 批准记录。
- vendor `crates/vendor/floem-winit/deny.toml` SHA：`f6a31485d3ee161215ad234708021fb50dea967a5fd7ad127adecbde6ae4fcfc`；不适用为已批准政策；satellites 无 policy 配置。
- Root online check：600s timeout；offline check exit0 但 stderr 显示 `failed to fetch crates` 和 `error: no matching package named web-sys found`，只作不完整诊断，不能当合规通过。卫星 check 未运行。
- 工具链：repo 预检 cargo/rustc 1.99.1；cargo-deny 安装记录 rustc 1.100.1（均满足 `rust-version 1.95.0`）。这是构建工具元数据，不是许可证结论。
- 未验证边界：Git/Path/Vendor 的 license 内容与来源等价、license-file 内容、notice 义务、专利/商标、完整 SPDX legal review、许可证兼容性与例外；无 Owner 批准策略/allow/exception。保持 `DISC-023` unresolved。

## 3. 结论

- Security：4 个 `SEC-*` 仍 `Unknown / PX`，最新证据维持 `PARTIALLY VERIFIED`；8 个 advisory 命中是观察事实，不是运行时利用结论；yanked 不完整、非 Registry 未覆盖、运行时/feature/target 未验证。
- License：4 个 `LIC-*` 仍 `Unknown / PX` + `NOT VERIFIED`；1,279 非空声明、47 个斜杠写法分类、license file 状态均不足以认定合规或违规；策略未获 Owner 批准，法务复核未执行。
- 现有证据**不足以**关闭 SEC、LIC 任一 Risk Dimension；不得授权修复、豁免或风险接受。
