# EC-06 Source Integrity, Build-time, and Duplicate Evidence Reconciliation

> 输入：EC-03、EC-04、EC-05 的 README/findings/coverage/raw baseline 与 manifest；D-03/D-04 对应维度。只读，不重新执行扫描/构建/解析。  
> 本文件覆盖任务 E（Source Integrity）、F（Build-time）、G（Duplicate Dependency）。

## 1. Source Integrity（EC-03）

### 1.1 来源校验证据

`docs/architecture-2.0/gap-21-ec-03/findings.md`、`coverage-matrix.md`：

| Finding | 类别 | 核心观测 | 状态 |
|---|---|---|---:|
| `EC03-F-01` | Registry | 688 unique packages（442 crate names）：本地 Cargo cache `.crate` SHA-256 与 lock checksum 688/688 一致；官方 sparse index 匹配所有 688 versions，0 bad/errors | `VERIFIED` |
| `EC03-F-02` | Git | Plugins 12 packages 固定 rev `133268de675a4fda70816d78a7a1435eb972fea1`；GitHub commit/tree `a15beaea5911712d5e2bab1d9473ad84585ebc1d` 存在；本地 Cargo checkout HEAD/tree 一致，仅 untracked `.cargo-ok` | `VERIFIED` |
| `EC03-F-03` | Path（非 Vendor） | 86 unique/147 occurrences：manifest 存在、tracked、目录 clean；99 个 path（含 vendor）也满足存在/tracked/clean | `VERIFIED`（tracked provenance） |
| `EC03-F-04` | Vendor | `floem-winit` 12 packages 的上游 base 指向 `lapce/winit` commit `133268...`；tarball SHA-256 `c8df8a8bc22096025071b5e1cf75337c063d0c25f30fa2f36244fa931e3d9815`；上游298 entries vs 本地301 entries；24 个 common files modified | `VERIFIED`（仅 base identity/archive） |
| `EC03-F-05` | Vendor | 本地 delta：24 modified（14 formatting-only + 10 substantive/other），2 project-added entries（`NOTICE.md`、`winit-uikit/src/app_delegate.rs`），另有 tracked `.cargo-ok`；substantive 含 Android/UIKit/Web/Cargo/diagnostic 变更 | `PARTIALLY VERIFIED` |
| `EC03-F-06` | Vendor | `tgui-winit-ohos 0.4.11` 发布 crate archive SHA-256 `5af92abcbd0be886ac0ccadcfefa3134dd2fc0d1524535b9d5e176d55426a7e7` 与官方 index 一致；upstream 16 files | `VERIFIED`（仅发布 crate identity/checksum） |
| `EC03-F-07` | Vendor | 发布 crate `.cargo_vcs_info.json` commit `5ade05c042e0139693d80d31c4d8fd823aa41674` 但 `dirty=true`；GitHub commit/tree 存在但 tarball 与 crate 不同；无 `0.4.11` tag | **`NOT VERIFIED`**（精确干净 VCS revision 未确认） |
| `EC03-F-08` | Vendor | Vendor NOTICE/README 声称与实际 24 modified/新增/ignored delta 不符 | **`MISMATCH`**（来源说明错误，不证明恶意） |
| `EC03-F-09` | Vendor | 本地 tracked 14 files vs upstream16；5 local-only、6 modified、upstream-only 文件；ignored `Cargo.lock`/`target` 未验证 | `PARTIALLY VERIFIED` |

- F-05 / F-07 / F-08 / F-09 是仍待 Owner 决策/后续授权的未解决项；EC-06 **不消除 F-07**，不将其改写为“已确认干净 VCS”。
- Registry 校验只使用现有本地 cache archives + 官方 sparse index；未重新下载 `static.crates.io` archive；cache/mirror acquisition history 未审计。
- Git 校验使用已有 Cargo checkout + GitHub API；没有做 independent second clone。
- Path 校验覆盖 tracked source；5 个 path 目录有 18 个 ignored/generated artifacts（包括 `floom-winit-ohos/Cargo.lock`、`target/`、plugin/dsl fixtures、ohos build outputs），这些未被内容验证。
- EC-03 仅做 source identity/integrity，不做安全、许可证合规或恶意代码判断；checksum/commit/tree 匹配不等于安全。

### 1.2 Unexplained/限制汇总

- `DISC-020`：`tgui-winit-ohos` exact clean VCS revision `NOT VERIFIED`（F-07）。
- `DISC-021`：vendor local delta rationale/authority、ignored `Cargo.lock`/target 内容、18 ignored artifacts 未验证（F-05/F-08/F-09）。
- `DISC-003`：F-08 为 `CONFIRMED_CONTRADICTION`（文档说明 vs 实际 delta），保持 MISMATCH 未关闭。

## 2. Build-time（EC-04）

### 2.1 静态 inventory 与 edge 数量

`docs/architecture-2.0/gap-21-ec-04/README.md`、`build-script-inventory.md`、`build-dependency-analysis.md`、`raw/*.json`：

- **142 个 build-script packages / 94 names**（workspace occurrences：Root 77、UI 20、Editor 58、Plugins 62 = 22 workspace members + 40 external）；**52 个 proc-macro packages / 35 names**（occurrences 32/5/23/18）；5 个 package 同时属于两类；**120 个 external build-script packages**（118 Registry + 1 Git + 1 Vendor）。
- **Dependency edges**：
  - manifest-declared **92**：Root 30、UI 3、Editor 23、Plugins 36；
  - resolved **87**：Root 28、UI 3、Editor 21、Plugins 35；
  - 5 个差异为 manifest declaration 无对应 resolved edge，文档/另一 raw 中解释：Root 2（`objc-sys -> cc`、`smithay-client-toolkit -> pkg-config`）、Editor/Plugins 共 3；
  - 22 个 Plugins workspace-member build-dependency edges（每个 plugin 一个），其他 Workspace 为 0。
- Closure：packages 61/3/67/20；含 build-script packages 16/0/16/3；含 proc-macro packages 4/0/5/1。
- **Raw 内部矛盾**：`gap-21-ec-04/raw/build-script-inventory.json` 顶层 `summary.declared_build_dependency_edges = 4`，与同文件 workspace map 求和 92 / `build-dependency-inventory.json` 的 92 / 文档 92 冲突（`DISC-002`）。对账采用 92，不修原文件。

### 2.2 Build behavior 与 host cargo check

- 静态 behavior 分类（build-script）：51 cfg/link/env-only、34 rustc probes、29 native cc、8 pkg-config probes、6 OUT_DIR codegen、2 native+pkg-config、2 external git/fs、10 no action；probe flags：process 38、fs_read 25、fs_write 27、env 121、network_api 0、out_dir 27；proc-macro hits：process 3、fs 10、network 0、env 10。
- 具体观察：`wasm-bindgen-shared` git rev-parse/schema reads；`wayland-scanner` optional rustfmt；`wayland-sys`/`khronos-egl`/`x11-dl`/`yeslogic-fontconfig-sys` pkg-config gated；`psm` cc/asm；`stacker` Windows-only C；OUT_DIR codegen；regex `network_api 0` 不是网络不发生的证明。
- **host `cargo check` 结果**（四 Workspace，sandbox 无网络/无仓库写入，外部 `CARGO_HOME`/target，`--locked --offline`）：
  - Root：exit0，23.33s，compiled 70 packages，34 build output dirs；
  - UI：exit0，8.19s，compiled 14，8 dirs；
  - Editor：exit0，20.85s，compiled 42，25 dirs；
  - Plugins：exit0，10.58s，compiled 25，22 dirs，**不含 `floom-plugin-camera` 与 `floom-plugin-webview`**。
- **边界**：host `cargo check` 成功不是完整构建链安全通过。未验证：其他 target/platform branches、完整链接/打包、运行时 syscall trace、所有 build/helper script 的语义审查、camera/webview 原生 SDK 链。
- Plugin native SDK：camera 复制 header、编译 ObjC/C++/C + Linux GStreamer pkg-config；webview header + GTK3/WebKit2GTK/JSC 或平台 frameworks；这些链在 EC-04 中被排除于 host 检查，状态 `NOT VERIFIED`（F-05 / `DISC-024`）。
- 其他细节：Root `rust-objcopy` warning/SIGABRT 缺少 `@rpath/libLLVM.dylib`（环境问题）；Plugins 仅 20 个 non-excluded directives；`psm` OUT_DIR 产生 `libpsm_s.a`/object；这些都在 raw 记录，不构成成功或漏洞结论。

### 2.3 EC-04 Findings

- `EC04-F-01` inventory `VERIFIED`；`EC04-F-02` declared/resolved inventory + closure `VERIFIED` static；`EC04-F-03` behavior `PARTIALLY VERIFIED`；`EC04-F-04` host check `PARTIALLY VERIFIED`；`EC04-F-05` plugin native SDK `NOT VERIFIED`。全部 `Unknown / PX`。
- 历史 `BLD-*`：Root/UI/Editor `PARTIALLY VERIFIED`（库存 + host check + static behavior）；Plugins `PARTIALLY VERIFIED overall` 但 camera/webview native SDK `NOT VERIFIED`。没有关闭或修复授权。

## 3. Duplicate Dependency（EC-05）

### 3.1 数字与口径

`docs/architecture-2.0/gap-21-ec-05/README.md`、`findings.md`、`raw/duplicate-package-inventory.json`、`raw/target-feature-context.json`：

| 指标 | 数值 | 口径 |
|---|---:|---|
| Duplicate groups（Workspace 相加） | 76 | Root 36 + UI 5 + Editor 27 + Plugins 8 |
| Duplicate records（Workspace 相加） | 160 | Root 74 + UI 10 + Editor 60 + Plugins 16 |
| 唯一重复包名 | 40 | 跨 Workspace union |
| 多版本组 | 74 | Workspace group：除 2 个 different-source 外 |
| 多来源组 | 2 | Root/Editor 的 `dpi` Path+Registry，各 Workspace 计一次 |
| Target 条件项 | 40 | Root 25 + UI 0 + Editor 11 + Plugins 4 |
| 出现在多个 Workspace 的重复包名 | 39 | 40 个 union 中 |
| 跨 Workspace 版本差异包名 | 38 | 跨 Workspace |
| 共享 `(name, version, source)` 身份 | 64 | 跨 Workspace |
| 共享身份但 resolved features 不同 | 7 | 列于下 |

- 7 个 feature-different shared identities：`getrandom@0.3.4`、`objc2-app-kit@0.3.2`、`objc2-foundation@0.3.2`、`syn@2.0.119`、`syn@3.0.9`、`windows@0.58.0`、`windows-sys@0.61.2`。
- 2 个不同来源组：Root 与 Editor 的 `dpi@0.1.2` Path+Registry；跨 Workspace union 中 `dpi` 是 1 个 name，但 group 口径为 2（见 `source-identity-reconciliation.md`）。
- D-03 `duplicate_names_count` 35/5/26/8 vs EC-05 groups 36/5/27/8：差 1 为 Root/Editor 各增加 `dpi` same-version multi-source group；不是矛盾。
- 所有 160 条记录可追溯到 4 个 lock/metadata；但这是 **静态默认 feature 解析 + 依赖路径分析**，并非所有 target 的实际 feature activation。EC-05 明确没有新 Cargo resolve/build/install；target/feature/path 结果只能是静态 contextual evidence。

### 3.2 Findings 与限制

- `EC05-F-01` Root、`F-02` UI、`F-03` Editor、`F-04` Plugins：static duplicate context `PARTIALLY VERIFIED`；`F-05` cross-workspace identity/feature divergence `PARTIALLY VERIFIED`；`F-06` `dpi` multiple sources `PARTIALLY VERIFIED`。全部 `Unknown / PX`。
- 历史 `DUP-*` 由 `Observed（风险评估未完成）` 更新为 `PARTIALLY VERIFIED`（static identity/target/path/feature context），等级仍 `Unknown / PX`，观察状态保留。
- 未验证：实际 target/feature activation、执行/构建、兼容性、`dpi` 来源内容/API 等价、安全/许可证影响、是否可合并或去重；EC-06 不启动 DEP-03。

## 4. 对账结论

- Source Integrity：Registry/Git/Path 静态校验有明确证据；Vendor `F-07` clean VCS 未确认、`F-08` 文档 MISMATCH、`F-05/F-09` local delta/ignored artifacts 缺口保持。
- Build-time：142/52/92/87/四 Workspace host check/camera-webview 与跨平台链路缺口均已对账；host check 不作完整构建链安全通过，raw scalar 4 vs 92 属于确认矛盾。
- Duplicate：76/160/40/74/2/40 计数在明确 Workspace/unique/group/record 口径下可对账；静态解析不描述所有 target 的 feature activation。
