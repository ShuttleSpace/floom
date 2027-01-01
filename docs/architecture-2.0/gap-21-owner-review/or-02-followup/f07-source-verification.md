# OR-02-B1 — EC03-F-07 `tgui-winit-ohos 0.4.11` Source Verification

> **Finding ID**：`EC03-F-07`  
> **当前状态**：**`NOT VERIFIED`**（保持开放，未降级、未关闭）  
> **Severity / Priority**：`Unknown / PX`（沿用既有 Finding 记录）  
> **核验日期（UTC）**：`2027-01-01`  
> **上游来源**：仅使用官方公开来源（crates.io index/archive、GitHub API/codeload），未运行 `git fetch` 或其他 Git 写操作。

## 1. 结论

**无法确定 `floom-winit-ohos 0.4.11` 的“精确、干净、可复现”的上游 VCS revision。因此 `EC03-F-07` 继续保持 `NOT VERIFIED`。**

- `tgui-winit-ohos 0.4.11` 的发布 crate 是当前可核实的最强精确上游工件：其归档与 official index checksum 一致。
- 发布 crate 内 `.cargo_vcs_info.json` 指向 commit `5ade05c042e0139693d80d31c4d8fd823aa41674`，但同时标记 `"dirty": true`。
- 该 commit 在 `taoyuan11/tgui-winit-ohos` 中存在，但其 tree 与发布 crate 有 8 个文件不同（4 个 crate-only 文件，0 个 git-only 文件）。
- 官方仓库没有 `0.4.11` tag；唯一分支 `main` 的 HEAD 为 `e48a2d9ef838c69e726bfaae465c7dae2c747388`。该 HEAD 的包源文件与发布 crate 在排除打包产物、示例与换行/规范化差异后高度接近，但发布 crate 元数据并未指向它，且仓库整体 tree 仍包含额外示例，故不能据此宣称找到干净且精确的发布 revision。
- 不修改 EC-03 原始证据或 `EC03-F-07` 状态；不以前述近似匹配替代精确 VCS 证明。

## 2. 官方公开上游核对

### 2.1 crates.io 官方索引与归档

| 项目 | 核验结果 |
|---|---|
| Index URL | `https://index.crates.io/tg/ui/tgui-winit-ohos` |
| Version | `0.4.11` |
| Index checksum | `5af92abcbd0be886ac0ccadcfefa3134dd2fc0d1524535b9d5e176d55426a7e7` |
| Index yanked | `false` |
| Crate archive URL | `https://static.crates.io/crates/tgui-winit-ohos/tgui-winit-ohos-0.4.11.crate` |
| 下载归档 SHA-256 | `5af92abcbd0be886ac0ccadcfefa3134dd2fc0d1524535b9d5e176d55426a7e7` |
| 归档文件数 | 16 |
| 与 EC-03 记录一致性 | 与 `docs/architecture-2.0/gap-21-ec-03/raw/vendor-verification.json` 的 `upstream_crate_sha256`、`upstream_index_checksum` 一致 |
| 归档 VCS metadata | `.cargo_vcs_info.json`：`{"git":{"sha1":"5ade05c042e0139693d80d31c4d8fd823aa41674","dirty":true},"path_in_vcs":""}` |

### 2.2 GitHub 官方仓库与 commit 5ade05c

来源：`https://api.github.com/repos/taoyuan11/tgui-winit-ohos` 及 `/commits/5ade05c042e0139693d80d31c4d8fd823aa41674`；commit tarball `https://codeload.github.com/taoyuan11/tgui-winit-ohos/tar.gz/5ade05c042e0139693d80d31c4d8fd823aa41674`。

| 项目 | 核验结果 |
|---|---|
| 仓库默认分支 | `main` |
| 分支列表结果 | 仅 `refs/heads/main` |
| Tag 列表结果 | 0 个（无 `0.4.11` 或其他 tag） |
| Commit 数量（公开历史） | 6（初始 commit 至 HEAD） |
| `5ade05c` 存在 | 是 |
| Commit date | `2026-04-22T15:18:15Z` |
| Commit tree | `c156212d4c9a2f0dbe57251bbe1c91d37d6a0432` |
| Commit message 首行 | `feat(ohos): 添加 OpenHarmony ArkUI 后端支持` |
| Parent commit | `3ef98c439cb66daeaae75cd1f423969318a99dbe` |
| Commit tarball SHA-256 | `3307545bfb6e64b4b2a3eba0668168c0a2ad7e302b4b158a2bdbb8910924222b` |

**发布 crate 与 `5ade05c` commit tree 差异**（对文件集合和 SHA-256 逐项比较）：

- crate-only（4）：`.cargo_vcs_info.json`、`Cargo.lock`、`Cargo.toml.orig`、`publish.bat`
- git-only（0）：无
- 修改（8）：`.serena/.gitignore`、`.serena/project.yml`、`Cargo.toml`、`README.md`、`src/app.rs`、`src/event_loop.rs`、`src/ffi.rs`、`src/lib.rs`

这与 EC-03 `raw/vendor-verification.json` 中 `crate_vs_git_tree_differences` 一致。`dirty: true` 与“该 commit tree 不能逐字节复现发布 crate”的情况相互印证；仓库又没有 `0.4.11` tag。

### 2.3 仓库 HEAD 补充核对（不改写 Finding 状态）

来源：`https://api.github.com/repos/taoyuan11/tgui-winit-ohos/commits/e48a2d9ef838c69e726bfaae465c7dae2c747388`；HEAD tarball `https://codeload.github.com/taoyuan11/tgui-winit-ohos/tar.gz/e48a2d9ef838c69e726bfaae465c7dae2c747388`。

| 项目 | 核验结果 |
|---|---|
| Branch | `main` |
| HEAD commit | `e48a2d9ef838c69e726bfaae465c7dae2c747388` |
| Commit date | `2026-04-23T02:09:17Z` |
| Commit tree | `34657196fed0f0f73ba489b2abf8bf6cd8e25528` |
| Parent | `5ade05c042e0139693d80d31c4d8fd823aa41674` |
| HEAD tarball SHA-256 | `3ebf13adda9cebf21b4f9126aa4dfcb8fcc120a09d81592251e7de9541581c8c` |
| HEAD 文件数 | 14 |

**发布 crate 与 HEAD `e48a2d9` 的下一层比较**：

- crate-only（4）：`.cargo_vcs_info.json`、`Cargo.lock`、`Cargo.toml.orig`、`publish.bat`（均为打包相关文件）
- HEAD-only（2）：`examples/ohos-app-demo/Cargo.toml`、`examples/ohos-app-demo/src/lib.rs`
- 共同文件差异（3）：
  - `.serena/.gitignore`：规范化 CRLF/LF 后内容相等；
  - `.serena/project.yml`：规范化 CRLF/LF 后内容相等；
  - `Cargo.toml`：发布包中的 `Cargo.toml` 是 Cargo 规范化清单；HEAD 的 `Cargo.toml` 与发布包 `Cargo.toml.orig` 逐字节一致。
- 其余共同包源文件（`README.md`、`src/*.rs`、`LICENSE`、`.gitignore` 等）内容一致。

这说明 HEAD `e48a2d9` 是一个**内容接近的候选**，但：

1. 发布 crate 的 `.cargo_vcs_info.json` 明确写的是 `5ade05c` + `dirty: true`，不是 `e48a2d9`；
2. HEAD tree 比发布包多出两个示例文件；发布包本身是打包裁剪结果（且 Cargo.toml 经过规范化）；
3. 仓库无 `0.4.11` tag，也没有在发布元数据中声明 HEAD 为发布源；
4. “内容相似/规范化后相等”不能证明发布工件来自一个干净、可复现且被发布的提交。

## 3. 对 Finding 与后续工作的结论

| 项目 | 结论 |
|---|---|
| `EC03-F-07` 状态 | 保持 **`NOT VERIFIED`** |
| 是否可确认精确干净 VCS revision | 否 |
| 可确认的最强上游工件 | crates.io `tgui-winit-ohos 0.4.11` 归档（checksum 已核验） |
| 是否发现恶意证据 | 否；本项只处理来源身份，不作安全/恶意判断 |
| 是否修改原始证据或 Finding | 否 |
| 是否建议启动后续调查 | 建议由 Owner 决定是否另行授权（不是本包的授权，也不是 VND-01 启动） |

## 4. 证据引用

- 既有 Finding：`docs/architecture-2.0/gap-21-ec-03/findings.md` §`EC03-F-07`
- 既有供应商核验：`docs/architecture-2.0/gap-21-ec-03/raw/vendor-verification.json` → `floom_winit_ohos`
- 既有叙述：`docs/architecture-2.0/gap-21-ec-03/vendor-provenance.md` §2 “VCS and Git repository inspection”
- 本轮官方来源与哈希：见 [raw/verification-results.json](raw/verification-results.json) 的 `f07` 对象
- EC-06 登记：`docs/architecture-2.0/gap-21-ec-06/raw/discrepancy-register.json` → `DISC-003`（关联 F-08）及 Finding register 中 `EC03-F-07`
