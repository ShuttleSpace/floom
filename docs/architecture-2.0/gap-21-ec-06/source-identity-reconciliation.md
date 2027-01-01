# EC-06 Package and Source Identity Reconciliation

> 输入：D-03 `workspace-inventory.md`/`dependency-sources.md`/`raw/analysis-summary.json`；EC-03 `findings.md`/`coverage-matrix.md`/`raw/*`；EC-05 `README.md`/`findings.md`/`coverage-matrix.md`；只读。  
> 所有数字标注口径：metadata package、lock entry、unique cross-workspace package、workspace duplicate group、record。

## 1. Metadata 与 Lockfile 数量

D-03：

| Workspace | Metadata packages | Lock entries | External packages | External sources |
|---|---:|---:|---:|---|
| Root | 497 | 498 | 446 | Registry 425 / Path 21 / Git 0 |
| floom-ui | 133 | 133 | 124 | Registry 104 / Path 20 / Git 0 |
| floom-editor | 378 | 378 | 374 | Registry 337 / Path 37 / Git 0 |
| floom-plugins | 271 | 271 | 249 | Registry 230 / Path 7 / Git 12 |
| **合计（按 Workspace 条目）** | **1,279** | **1,280** | — | — |

- `analysis-summary.json` 顶层 `duplicate_names_count` 为 35/5/26/8（重复包名计数，非跨 Workspace 去重）。
- Root metadata 497 vs lock 498：唯一额外项为 lock-only path package `floom-winit-ohos 0.4.11`，位于 `crates/vendor/floom-winit-ohos/Cargo.toml`，非 Workspace member，无 Workspace dependency；D-03 `workspace-inventory.md`、D-04 `evidence-gaps.md`、EC-03 `README.md` 均记录。
- Root metadata external path 21 = 12 vendor + 8 UI + 1 Editor；UI 20；Editor 37（含 12 vendor）；Plugins 7。D-03 文档中的 “external path” 是 Workspace 外部路径条目，vendor 在内；EC-03 把非 vendor Path 与 Vendor 分列，见下。

## 2. EC-03 来源统计与 Package 身份

`docs/architecture-2.0/gap-21-ec-03/coverage-matrix.md`、`raw/source-counts.json`：

| 来源类别 | Unique packages | Workspace lock occurrences | 身份字段 | 状态 |
|---|---:|---:|---|---|
| Registry | 688 | 1,096（Root425/UI104/Editor337/Plugins230） | name、version、Registry source、lock checksum、sparse index checksum | `VERIFIED`（F-01） |
| Git | 12 | 12（仅 Plugins） | name、version、Git URL、rev `133268de675a4fda70816d78a7a1435eb972fea1`、tree `a15beaea5911712d5e2bab1d9473ad84585ebc1d` | `VERIFIED`（F-02；本地 checkout 一致，无第二次 clone） |
| Path（非 Vendor） | 86 | 147（60/29/29/29） | local path、manifest、tracked/clean status | `VERIFIED`（F-03；tracked provenance） |
| Vendor（path） | 13 | 25（Root13/Editor12） | local path、上游 base/crate checksum/VCS | `PARTIALLY VERIFIED`（F-04～F-09） |
| **Unique 合计** | **799** | **1,280** | — | 786 verified +13 partial |

- EC-03 的 799 unique = 688 + 12 + 86 + 13；lock occurrences 1,280 = 1,096 + 12 + 147 + 25。
- 三个口径不可混用：D-03/EC-02 的 1,279 是 metadata package 计数和；1,280 是 lock entry 计数；799 是跨 Workspace 去重后的 unique source package 计数。EC-02 `workspace-inventory.md` 也说明 1,279 不是全局唯一包数。
- Package identity 核对字段各不相同：Registry 以 name/version/source/checksum 对应；Git 以 name/version/source/rev（及 tree）对应；Path/Vendor 没有 registry checksum，以目录路径、文件存在、tracked/clean 及 vendor 上游比较为基础。EC-03 校验了名称/版本/来源与对应 checksum/revision，但**不**将 checksum/revision 一致等同于安全、许可证合规或来源内容等价。
- EC-03 raw：Registry 688/688 local cache archive SHA-256 等于 lock checksum，688/688 versions 在 442 crate names 的官方 sparse index 中匹配；Git 12 个 package 的 pinned commit/tree 存在；非 Vendor path 86/86 manifest 存在/tracked/clean；99 个 path（含 vendor）也都存在/tracked/clean，但 5 个目录有 18 个 ignored artifacts 未做内容验证。

## 3. EC-05 重复包、多版本、多来源统计

`docs/architecture-2.0/gap-21-ec-05/README.md`、`findings.md`、`raw/duplicate-package-inventory.json`：

| Workspace | Duplicate groups | Duplicate records | Target-conditioned items | 来源说明 |
|---|---:|---:|---:|---|
| Root | 36 | 74 | 25 | 35 个 multiversion 名称组 + 1 个同版本多来源 `dpi` 组 |
| floom-ui | 5 | 10 | 0 | 5 个 Registry multiversion 组 |
| floom-editor | 27 | 60 | 11 | 26 个 multiversion 名称组 + 1 个 `dpi` 多来源组 |
| floom-plugins | 8 | 16 | 4 | 8 个 multiversion 组 |
| **合计（各 Workspace 相加）** | **76** | **160** | **40** | 76 = 74 multiversion + 2 different-source |

跨 Workspace 去重与身份摘要：

- **40 个唯一重复包名**；39 个出现在多个 Workspace；
- 38 个包名存在跨 Workspace 版本差异；
- 64 个共享的 `(name, version, source)` 身份；
- 7 个共享身份存在不同 resolved features：`getrandom@0.3.4`、`objc2-app-kit@0.3.2`、`objc2-foundation@0.3.2`、`syn@2.0.119`、`syn@3.0.9`、`windows@0.58.0`、`windows-sys@0.61.2`；
- 1 个包名存在跨来源差异：`dpi@0.1.2`；
- **多来源组统计是 Workspace 内计数**：D-03/D-04 的 `DUP-ROOT-01` 与 `DUP-EDITOR-01` 各包含 `dpi` Path+Registry 组，形成 2 个 different-source group；不是跨 Workspace 唯一的 1 个组。EC-05 明确记录 Root/Editor 范围，不要写成“全局 2 个不同包的多来源”。

### D-03 duplicate names vs EC-05 groups 的计数差异

- D-03 `duplicate_names_count`：Root 35、UI 5、Editor 26、Plugins 8。
- EC-05 duplicate groups：Root 36、UI 5、Editor 27、Plugins 8。
- 差异唯一来源是 `dpi@0.1.2`：同版本但 Root/Editor 各存在 Path 与 Registry 两条来源，D-03 按重复包名（distinct name）计数，EC-05 将同版本多来源组单独计入 group。故 `36/5/27/8` 与 `35/5/26/8` 不是矛盾；引用时必须注明“包名/version”或“source-aware group”。

## 4. `dpi@0.1.2` 重点核对

依据：D-03 `raw/{root,editor,plugins}-metadata.out`、`dependency-sources.md`；EC-05 `findings.md` `F-06`、`raw/duplicate-package-inventory.json`、`feature-context-analysis.md`；EC-03 `git-provenance.md`/`raw/git-verification.json`。

| Workspace | Path / Registry 身份 | 证据 |
|---|---|---|
| Root | **Path** `crates/vendor/floem-winit/dpi`（本仓库 vendor path）与 **Registry** `crates.io` `dpi@0.1.2` 同时出现 | D-03 Root metadata 两来源记录；EC-05 Root 多来源组；EC-03 Root vendor 12 packages 含 `dpi 0.1.2` |
| floom-editor | **Path** `crates/vendor/floem-winit/dpi` 与 **Registry** `crates.io` `dpi@0.1.2` 同时出现 | D-03 Editor metadata；EC-05 Editor 多来源组；EC-03 Editor vendor 12 packages 含 `dpi 0.1.2` |
| floom-plugins | **Git** `https://github.com/lapce/winit` rev `133268de675a4fda70816d78a7a1435eb972fea1`（12 Git package 之一 `dpi`） | D-03 Plugins metadata/Git 0 checksum；EC-03 Git 12 packages 含 `dpi`；EC-05 F-06 |
| floom-ui | 未记录为该 Workspace 的 `dpi` 多来源组 | EC-05 coverage：UI 无 `dpi` 多来源组；UI 5 个 duplicate groups 均 Registry multiversion |

对账：

1. 确实存在 **三个身份/来源形态**：Root Path、Editor Path、Root/Editor Registry、Plugins Git。Root 与 Editor 的 Path 指向同一仓库内路径，但该路径内容与 Registry/Git 内容未被证明相同。
2. Git 来源存在于 **另一个 Workspace（Plugins）**，不在 Root/Editor；Root/Editor 通过 vendor patch 解析，没有 Git lock entries（EC-03 Git 仅 Plugins 12 个 package）。
3. EC-05 的“2 个多来源组”是 **Workspace 组计数**：Root 与 Editor 各一个；不是“全局有 2 个不同多来源包”。跨 Workspace 看 `dpi` 是同一个包名的来源差异，三个来源形态并存。
4. **不得声称内容或 API 等价**：EC-05 明确 `dpi` source equivalence/impact unverified；EC-03 只证明各来源自身的可追溯性/校验范围（Registry checksum、Git rev、Path tracked），没有比较三份 `dpi` 源码内容或 API。该项保持 `UNRESOLVED`（discrepancy `DISC-027`）。
5. `dpi` 同时出现在 Build/Proc-macro 上下文记录中，但本条只对账身份与来源；不对其运行时行为/兼容性作结论。

## 5. 来源身份对账结论

- D-03 metadata 497/133/378/271 与 lock 498/133/378/271 的差异已由 Root lock-only `floom-winit-ohos` 解释；EC-03/EC-05 数据均以该事实为基础。
- **Registry**：688 unique/1,096 occurrences，checksum 与 sparse index 匹配在现有证据中成立（`VERIFIED`，非安全/许可证结论）。
- **Git**：12 个 Plugins package，同一 pinned revision；本地 Cargo checkout 与 upstream commit/tree 一致（`VERIFIED`，未做第二次 clone）。
- **Path/Vendor**：非 vendor Path 86 unique/147 occurrences tracked/clean；Vendor 13 unique/25 occurrences 中 `floom-winit` 有本地 delta，`floom-winit-ohos` exact clean VCS 未确认（F-07）。
- **Duplicate 统计**：76 groups/160 records/40 unique duplicate names 是 Workspace 内 group/record + 跨 Workspace unique name 的不同口径；74 multiversion +2 different-source 为 Workspace 组。静态分析不支持“已确认漏洞/许可证违规/来源篡改”。
