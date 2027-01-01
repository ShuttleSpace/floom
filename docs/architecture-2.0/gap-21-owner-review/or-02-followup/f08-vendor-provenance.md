# OR-02-B2 — EC03-F-08 Vendor NOTICE/README Provenance Verification

> **Finding ID**：`EC03-F-08`  
> **当前状态**：**`MISMATCH`**（保持开放，不关闭）  
> **Affected packages**：`floem-winit`（12 个 path packages，位于 `crates/vendor/floem-winit/`）与 `floom-winit-ohos`（1 个，位于 `crates/vendor/floom-winit-ohos/`）  
> **本轮边界**：只读核查；未修改任何 Vendor 文件、NOTICE 或 README。

## 1. 结论摘要

1. 两份 Vendor NOTICE 对本地 delta 的描述均与观察到的文件差异不一致，因此 `EC03-F-08` 继续保持 **`MISMATCH`**。
2. **Floem-winit**：NOTICE 声称除 `set_on_open_url` / share 变更外“otherwise byte-identical to upstream `133268de`”；实际对照上游 commit 后，本地有 301 个条目（上游 298），除 `.cargo-ok` 外有 2 个本地新增条目（`NOTICE.md`、`winit-uikit/src/app_delegate.rs`）和 **24 个 modified 文件**，其中 14 个为格式类差异、10 个为实质或其他差异。
3. **Floom-winit-ohos**：NOTICE 声称 “Two renames, no logic change”，并称 `src/` 中除标识符改名外未改动；实际不仅重命名/retarget 依赖，还在 `src/ffi.rs`、`src/event_loop.rs`、`src/lib.rs` 中包含线程边界/`Send`、`Handoff<T>`/`runtime_new_take`、redraw handshake、event-loop proxy、宏与 re-export 等实质行为/API 修改。
4. 没有证据表明这些差异是恶意行为；本项结论是**文档/来源记录不准确**与**本地 delta 说明不完整**，不是恶意代码判定，也不构成来源完整性已验证或已修复。
5. `EC03-F-05`、`EC03-F-07`、`EC03-F-09` 仍保持原有状态，`EC03-F-08` 不关闭；不启动 VND-01 或任何 Vendor 修改。

## 2. Floem-winit（12 个 Vendor packages）

### 2.1 上游来源核验

| 项目 | 核验结果 |
|---|---|
| 上游仓库 | `https://github.com/lapce/winit` |
| Pinned revision | `133268de675a4fda70816d78a7a1435eb972fea1` |
| Commit tree | `a15beaea5911712d5e2bab1d9473ad84585ebc1d` |
| Commit date | `2025-10-09T10:51:23Z` |
| Commit message 首行 | `merge upstream` |
| 官方 tarball SHA-256 | `c8df8a8bc22096025071b5e1cf75337c063d0c25f30fa2f36244fa931e3d9815` |
| 本轮官方来源核对 | 与 `docs/architecture-2.0/gap-21-ec-03/raw/vendor-verification.json` 的 `floem_winit` 记录一致 |

### 2.2 文档声明与实际差异

- `crates/vendor/floem-winit/NOTICE.md` 声称：
  - 上游 `lapce/winit @ 133268de675a4fda70816d78a7a1435eb972fea1`；
  - 本地 `winit/` 添加 `set_on_open_url` C callback 以转发 open-URL share；
  - “Otherwise byte-identical to upstream `133268de`（same version 25.10.0）”。
- 本地 `crates/vendor/floem-winit/README.md` 与上游 `lapce/winit @ 133268de` 的 `README.md` **逐字节相同**（两者 SHA-256 均为 `924dbece782b468b40e181010054abbc80435876c444e183588fd3eec786c553`）；本地没有上游 `NOTICE.md`（上游该路径不存在）。因此本项的 provenance 问题集中在本地新增 `NOTICE.md` 的声明，而不是 README 被修改。
- EC-03 文件级比较（`docs/architecture-2.0/gap-21-ec-03/vendor-provenance.md` §1 与 `raw/vendor-verification.json`）显示：
  - 本地条目 301，上游 298（本地额外含 tracked `.cargo-ok`，不计入本地相对上游新增的 2 项）；
  - 本地新增 2 项：`NOTICE.md`、`winit-uikit/src/app_delegate.rs`（265 行，自定义 `UIApplicationDelegate` / `UISceneDelegate`）；
  - 共 **24 个文件被修改**；其中 14 个为格式化/导入排序类（空白、逗号、换行），10 个为实质或其它差异。

**10 个实质/其它差异**（路径与观察结果均来自 `gap-21-ec-03/raw/vendor-verification.json`）：

| 文件 | 观察到的本地修改 |
|---|---|
| `.github/dependabot.yaml` | Web script 路径从上游布局改为 `crates/floom/src/platform_impl/web/script` |
| `winit-android/src/keycodes.rs` | 控制字符不再映射为 `Key::Character`；Tab/Enter/Escape/Backspace 走 named-key 映射 |
| `winit-uikit/Cargo.toml` | 添加 UIKit scene-lifecycle features（`UIScene`、`UISceneConfiguration`、`UISceneDefinitions`、`UISceneOptions`、`UISceneSession`、`UIWindowScene`） |
| `winit-uikit/src/event_loop.rs` | 通过自定义 `AppDelegate` 安装 `UIApplication::main(...)` |
| `winit-uikit/src/lib.rs` | 增加 `mod app_delegate; pub use self::app_delegate::set_on_open_url;` |
| `winit-uikit/src/window.rs` | iOS 26+ scene-lifecycle attach 与 early window registration 改动 |
| `winit-wayland/src/seat/pointer/relative_pointer.rs` | import 顺序（非实质） |
| `winit-web/src/event_loop/runner.rs` | 嵌套事件循环的 re-entrancy guard/queueing、`apply_control_flow` borrow fallback、临时 `WIT-EVENT`/`WIT-RUN` 诊断日志 |
| `winit/Cargo.toml` | description 文本 `Floem` → `Floom` |
| `winit/src/lib.rs` | iOS `set_on_open_url` 再导出 |

### 2.3 可解释性判断

- **与 NOTICE 目的有关联、但没有逐文件记录的修改**：与 iOS open-URL / scene lifecycle 相关的 `winit-uikit/src/app_delegate.rs`、`winit-uikit/src/event_loop.rs`、`winit-uikit/src/window.rs`、`winit-uikit/Cargo.toml`、`winit-uikit/src/lib.rs`、`winit/src/lib.rs` 在功能方向上可能与 NOTICE 所述 `set_on_open_url` 相关，但 NOTICE 只概括为 `winit/` 的 `set_on_open_url`，未列出具体文件、未给出作者/日期/issue/PR，也未解释全部变更。
- **明确不被 NOTICE 解释的修改**：
  - `winit-android/src/keycodes.rs` 的按键行为变化；
  - `winit-web/src/event_loop/runner.rs` 的嵌套事件循环行为与诊断日志；
  - `.github/dependabot.yaml` 的仓库路径修改；
  - `winit/Cargo.toml` 的 description 修改；
  - 14 个格式化/导入排序修改及新增 `NOTICE.md`/`.cargo-ok` 本身。
- 因此“otherwise byte-identical”声明与 24 个 modified 文件、2 个新增项目的事实直接冲突；缺失的是对每个非格式化修改的**作者、日期、目的/理由及来源依据**记录。

## 3. Floom-winit-ohos（1 个 Vendor package）

### 3.1 与发布 crate 的对照

上游发布工件为 `tgui-winit-ohos 0.4.11`（crates.io checksum 与归档 sha256 均已于 F-07 及 EC-03 核验为 `5af92abc...`）。本地 `crates/vendor/floom-winit-ohos`：

- tracked 14 个文件；发布 crate 16 个文件。
- 本地 tracked-only（3）：`NOTICE.md`、`patch/README.md`、`patch/retarget-to-floem-winit-core.patch`。
- 上游 crate-only（5）：`.cargo_vcs_info.json`、`.serena/.gitignore`、`.serena/project.yml`、`Cargo.lock`、`Cargo.toml.orig`。
- 修改的 tracked 文件（6）：`Cargo.toml`、`src/event_loop.rs`、`src/ffi.rs`、`src/keycodes.rs`、`src/lib.rs`、`src/log.rs`。
- 本地 `crates/vendor/floom-winit-ohos/README.md` 与发布 crate 的 `README.md` **逐字节相同**（两者 SHA-256 均为 `55542e066c6568f7fe689f7dfb16907939bf859b2654f1df1eaada174fee3cdf`）；因此不一致点在本地 `NOTICE.md` 及 `patch/README.md`，不在上游 README。
- 本地另有被忽略的 `Cargo.lock` 与 `target/`；本地 `Cargo.lock` 未纳入 tracked provenance 且内容未验证（`EC03-F-09`）。

### 3.2 文档声明与实际 diff

`crates/vendor/floom-winit-ohos/NOTICE.md` 声称 “Two renames, no logic change”，并称：

- retarget `winit_core` → `floem_winit_core`；
- 包名/lib 名/log tag 改为 `floom-*`；
- `Cargo.toml` 保留上游 homepage/repository/documentation 字段，`Cargo.toml.orig` 是未修改的上游 manifest 记录；
- “Nothing under `src/` other than the identifiers above was touched — this is not a port”。

`crates/vendor/floom-winit-ohos/patch/README.md` 也把 retarget 描述为依赖替换与路径编辑，并称 patch 范围有限。实际逐文件 diff 显示：

| 文件 | 实际差异 | 分类 |
|---|---|---|
| `Cargo.toml` | 包名/lib 改 `floom-*`；retarget 到 Git pinned `floem-winit-core`；`dpi` 改为指向同一上游 Git revision 的依赖（并加说明）；新增 FROZEN description/注释 | retarget/rename + 额外打包/依赖改动 |
| `src/keycodes.rs` | 仅 `floem-winit-core` import 路径与 import 顺序 | 非实质性/重命名相关 |
| `src/log.rs` | `DEFAULT_LOG_TAG` 改为 `floom-winit-ohos` | 标识符重命名相关 |
| `src/ffi.rs` | `RuntimeApplication` 移除 `Send` bound；新增 `Handoff<T>` + unsafe Send 说明；新增 `runtime_new_take(FnOnce)`；重构工作线程创建/错误处理；设置 runtime event-loop proxy；新增日志 | **实质 API/线程/运行时逻辑修改** |
| `src/event_loop.rs` | import 路径/顺序变化；`take_redraw_ready` 状态变更结构重排；`RedrawRequested` 直接将 `frame_ready = true`；新增 first-redraw 与 lifecycle 日志 | **实质 logic 修改** |
| `src/lib.rs` | 增加 FROZEN 文档注释；新增 `RUNTIME_EVENT_LOOP_PROXY` 静态变量与 `runtime_event_loop_proxy`/setter；扩展 re-exports；`export_ohos_winit_app!` 从 path 改为 expression、转调 `runtime_new_take` | **实质 API/集成逻辑修改** |

### 3.3 可解释性判断

- **可由既有说明解释的部分**：
  - 包名/lib 名/log tag 重命名；
  - `winit_core` → `floem_winit_core` 的依赖/导入路径与 `dpi` source 统一（retarget；`patch/README.md` 与 NOTICE 有目的说明）；
  - `src/keycodes.rs` 的 import 顺序调整（trivial）。
- **超出“Two renames, no logic change”声明、且缺少正式 provenance 记录的部分**：
  - `src/ffi.rs` 的 `Send` bound 移除、`Handoff<T>` unsafe 包装、`runtime_new_take` 及 worker 重构；
  - `src/event_loop.rs` 的 redraw readiness / `frame_ready` 语义与日志；
  - `src/lib.rs` 的 runtime event-loop proxy、扩展 re-exports、宏改为 expression 与 `runtime_new_take` 接入；
  - `Cargo.toml` 的 FROZEN description、额外依赖注释等。
- 上述部分在源码注释中能读到局部技术理由（例如为何不要求 `Send`、为何要处理 OHOS redraw），但 **NOTICE/patch/README 没有逐一登记这些修改，也未记录作者、日期、修改依据或审阅记录**；`patch/retarget-to-floem-winit-core.patch` 也只能覆盖 retarget 相关变更，无法复现这些额外 fork 逻辑。因此来源/理由证据仍不完整。

## 4. 处置结论

| 项目 | 结论 |
|---|---|
| `EC03-F-08` | **`MISMATCH` 保持开放** |
| 是否构成恶意证据 | 否；仅证明文档声明与本地文件差异不一致，不能推断恶意或意图 |
| 是否修改 Vendor/NOTICE/README | 否 |
| 是否关闭 F-05/F-07/F-09 | 否；F-05/F-07/F-09 保持原状态 |
| 是否需要后续动作 | Owner 可决定是否授权独立的 Vendor provenance follow-up；本包不启动 VND-01，不修改任何 Vendor 文件 |

## 5. 证据引用

- `docs/architecture-2.0/gap-21-ec-03/vendor-provenance.md` §1–§3（文件级本地 delta、声明与实际差异、F-05/F-07/F-08/F-09 状态）
- `docs/architecture-2.0/gap-21-ec-03/raw/vendor-verification.json`（`floem_winit` 与 `floom_winit_ohos` 的文件清单、哈希、modified 列表、tarball/crate 哈希）
- `docs/architecture-2.0/gap-21-ec-03/findings.md` §`EC03-F-08`
- `crates/vendor/floem-winit/NOTICE.md`；`crates/vendor/floom-winit-ohos/NOTICE.md`；`crates/vendor/floom-winit-ohos/patch/README.md`
- 本地 Vendor 实际文件：`crates/vendor/floem-winit/**`、`crates/vendor/floom-winit-ohos/**`
- 官方上游：`https://api.github.com/repos/lapce/winit/commits/133268de675a4fda70816d78a7a1435eb972fea1` 与 codeload tarball；`https://static.crates.io/crates/tgui-winit-ohos/tgui-winit-ohos-0.4.11.crate`
- 本轮汇总哈希与对照记录见 [raw/verification-results.json](raw/verification-results.json) `f08`
- EC-06 登记：`docs/architecture-2.0/gap-21-ec-06/raw/discrepancy-register.json` → `DISC-003`
