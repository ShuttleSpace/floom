# OR-01 — Discrepancy Disposition

本文件只对 EC-06 已确认的三项矛盾（`DISC-001`、`DISC-002`、`DISC-003`）给出处置建议。原始证据均未被修改；所有更正建议都是后续可审阅的记录，不构成本轮执行授权。

权威来源：
- `docs/architecture-2.0/gap-21-ec-06/raw/discrepancy-register.json`（EC-06 差异登记，含 3 项 `CONFIRMED_CONTRADICTION`）
- `docs/architecture-2.0/gap-21-ec-06/README.md` §1
- `docs/architecture-2.0/gap-21-ec-06/evidence-reconciliation.md`

---

<a id="disc-001"></a>
## 1. DISC-001 — D-04 审批状态矛盾

### 1.1 原始记录与矛盾

| 项 | 内容 | 证据 |
|---|---|---|
| 错误记录 | EC-01 initial README 列出 `D-04: APPROVED` 与 `EC-01: AUTHORIZED` | `docs/architecture-2.0/gap-21-ec-01/README.md:27-28` |
| 权威记录 | D-04 文档状态为 `COMPLETED / PENDING OWNER REVIEW` | `docs/architecture-2.0/gap-21-d04/README.md` §1（`文档状态: COMPLETED / PENDING OWNER REVIEW`） |
| Owner 决策记录 | OD-01 是否验收 D-04 评估结果：**待决定**；OD-02～OD-07 均为建议/待决或未授权 | `docs/architecture-2.0/gap-21-d04/owner-decisions.md` §OD-01–OD-07、§决策汇总 |
| 批准证据 | 未发现独立 Owner Decision Record 或其他正式批准 D-04 的记录 | EC-06 `DISC-001` 核对结论；`gap-21-ec-06/README.md` §1 |

EC-01 initial README 同时声明“授权仅覆盖 EC-01”（`docs/architecture-2.0/gap-21-ec-01/README.md:31`），这与其上一行将 D-04 写成 `APPROVED` 相矛盾，进一步说明不能把该行当作 D-04 的授权或验收证据。

### 1.2 有证据支持的唯一当前状态

- **D-04 当前状态：`COMPLETED / PENDING OWNER REVIEW`。**
- **OD-01 当前状态：待决定。**
- 不能仅凭 EC-01 initial README 推定 D-04 已获批准；也不能把 D-04 的评估工作完成（`COMPLETED`）解释为 Owner 已验收（acceptance）。
- D-03 保持 `COMPLETED / PARTIALLY VERIFIED`；GAP-21 保持 `OPEN`；Technical Coverage 保持 `NOT VERIFIED`；Remediation 保持 `NOT AUTHORIZED`。

### 1.3 处置建议

1. 保留 D-04 的 `PENDING OWNER REVIEW` 状态作为唯一有证据支持的当前状态。
2. 在 OR-01 内登记一条**文档更正建议**（不修改历史文件）：EC-01 initial README 的 `D-04: APPROVED` 应视为错误记录；建议后续由 Owner 批准发布独立 errata，注明原文、正确状态与依据 `gap-21-d04/README.md` §1 和 `owner-decisions.md` §OD-01。
3. 不要求在 OR-01 修改 `gap-21-ec-01/README.md`、D-04 文档或任何历史证据；历史文件保留原貌以保留审计链。
4. 如果 Owner 之后要正式验收 D-04 评估结果，必须另行留下明确决定（例如更新后的 Owner Decision Record）；**验收 D-04 评估不等于风险接受、Finding 关闭或修复授权**。
5. 关联决策：**OR-D01**（见 [owner-decision-matrix.md](owner-decision-matrix.md#or-d01)）。

### 1.4 是否需要后续文档更正

- **是，但仅是独立更正记录/errata，不是历史文件改写。**
- 建议更正文本（供 Owner 审阅，不自动生效）：

> EC-01 initial README 中的 `D-04: APPROVED` 为记录错误。D-04 当前状态为 `COMPLETED / PENDING OWNER REVIEW`；OD-01 尚未决定，未发现正式批准记录。EC-01 的授权仅覆盖 EC-01。

---

<a id="disc-002"></a>
## 2. DISC-002 — EC-04 Build-dependency edge 统计矛盾

### 2.1 原始记录与数值

| 位置 | 值 | 证据 |
|---|---:|---|
| `gap-21-ec-04/raw/build-script-inventory.json` `summary.declared_build_dependency_edges` | **4** | 顶层 summary scalar |
| 同一文件 `summary.declared_build_dependency_edges_by_workspace` | root=30、floom-ui=3、floom-editor=23、floom-plugins=36，合计 **92** | 同文件 map |
| `gap-21-ec-04/raw/build-dependency-inventory.json` `total_manifest_declared_build_dependency_edges` | **92** | 顶层汇总 |
| `gap-21-ec-04/raw/build-dependency-inventory.json` 各 workspace `manifest_declared_build_dependency_edge_count` / `manifest_declared_build_dependency_edges` 数组 | 30/30、3/3、23/23、36/36 | 直接计数与数组长度一致 |
| `gap-21-ec-04/raw/build-dependency-inventory.json` `total_resolved_build_edges` | **87** | 数组计数 28+3+21+35 |
| `gap-21-ec-04/build-dependency-analysis.md` §2 与 `README` 统计 | 92 declared / 87 resolved | 文档一致采用 92/87 |
| `gap-21-ec-04/build-script-inventory.md` §4 | 与 92/87 及 manifest 数组一致 | 无另一合法 4-edge 口径 |

补充核对：
- `build-script-inventory.json` 的 workspace member build edges：Root 0、UI 0、Editor 0、Plugins 22，合计 22；其他计数为 resolver unique targets 13/3/11/8、closure packages 61/3/67/20。这些均不产生 `4`。
- `build-dependency-inventory.json` 的 92 条 declared 数组中，类目可复核：Root 30（含 manifest-only `objc-sys -> cc`、`smithay-client-toolkit -> pkg-config` 等声明），UI 3，Editor 23，Plugins 36（含 22 条 workspace member build edges）；resolved 为 28/3/21/35。声明与 resolved 的差异可由定义与过滤器解释（`build-dependency-analysis.md` §1、§4）。

### 2.2 数值 4 的确切含义

- **现有证据无法为 `4` 建立合法的统计维度。**
- `4` 不可能是四个 workspace 的 declared edge 总数（各 workspace 合计 92）；也不可能是 resolved 总数（87）或 workspace 数量字段（没有证据把该字段标为 workspace count，虽然数值恰好等于 workspace 数，但不能据此推定）。
- 在 `build-script-inventory.json` 中，能由原始数组直接复核的字段全部支持 `92`；`build-dependency-inventory.json` 同时存有 `total_manifest_declared_build_dependency_edges = 92` 和 92 条数组记录。
- 因此，`4` 最符合**生成/录入/聚合错误**的特征；其技术成因（脚本标量赋值错误或生成器遗漏）未在本轮执行或重建，保持未验证。该缺陷不影响其他字段的数组证据，但必须在审核记录中显式保留。

### 2.3 处置建议

1. 将 **92 declared / 87 resolved** 作为可复核的 canonical 统计，并注明依据是 manifest 数组和 `build-dependency-inventory.json` 的数组长度（30+3+23+36；28+3+21+35）。
2. 不修改 `raw/build-script-inventory.json` 或其他历史 raw 文件。
3. 建议后续发布独立更正记录，包含：原始错误字段与值（`summary.declared_build_dependency_edges = 4`）、正确值（92）、计算方法、证据路径、生成时间（`2027-01-01T02:58:24Z`）以及对 `build-dependency-analysis.md` / `build-script-inventory.md` 的影响范围。更正记录由 Owner 决定是否接受。
4. 不把该统计矛盾解释为构建行为、恶意行为或依赖风险已关闭；EC04-F-01/F-02 的事实性验证不等于风险接受。
5. 关联决策：**OR-D02**（见 [owner-decision-matrix.md](owner-decision-matrix.md#or-d02)）。

### 2.4 是否需要后续文档更正

- **是，建议独立更正记录；原始 JSON 与历史文档不直接改写。**
- 若 Owner 接受更正，建议在后续文档中写：

> `build-script-inventory.json` 的 `summary.declared_build_dependency_edges = 4` 为记录错误。可复核的 manifest declared build-dependency edge 总数为 92（Root 30 + UI 3 + Editor 23 + Plugins 36）；resolved build-dependency edge 总数为 87（Root 28 + UI 3 + Editor 21 + Plugins 35）。原始错误值保留于原始文件及更正记录中。

---

<a id="disc-003"></a>
## 3. DISC-003 — Vendor NOTICE/README 与本地差异不符

### 3.1 原始声明与观察事实

#### 3.1.1 `crates/vendor/floem-winit`（12 packages）

- **文档声明**：`crates/vendor/floem-winit/NOTICE.md` 声称本地变更限于 `set_on_open_url` / share cold-start，且“Otherwise byte-identical to upstream 133268de”。
- **观察事实**（`gap-21-ec-03/vendor-provenance.md` §1、`gap-21-ec-03/findings.md` F-04–F-05/F-08）：
  - 上游身份已核验：`lapce/winit` commit `133268de675a4fda70816d78a7a1435eb972fea1` 与 tarball 对应当前 vendor 基线；局部树是 fork，并非 byte-identical。
  - 24 个共同文件被修改，其中 14 个 formatting-only，10 个 substantive/other（含 Android keycodes、UIKit scene/app-delegate、Web re-entrancy + diagnostic logs、Cargo metadata/features 等）。
  - 本地新增 `winit-uikit/src/app_delegate.rs`、`NOTICE.md`，并有 tracked `.cargo-ok`（另见 F-05）。
  - 缺少对每项额外 substantive 变更的完整 rationale/authorship、上游来源或变更依据记录；F-05 保持 `PARTIALLY VERIFIED`。
- **结论**：`EC03-F-08 = MISMATCH`，即文档声明与观察到的文件差异不符。该事实**不证明**本地源码恶意、来源被篡改或供应链攻击；但它也不构成完整的来源完整性验证，且 F-05 仍未完成。

#### 3.1.2 `crates/vendor/floom-winit-ohos`（1 package）

- **文档声明**：`crates/vendor/floom-winit-ohos/NOTICE.md` 声称“Two renames, no logic change”（仅从 `tgui` 改名为 `floom`）。
- **观察事实**（`gap-21-ec-03/vendor-provenance.md` §2、`findings.md` F-06–F-09）：
  - 已核验 published crate `tgui-winit-ohos 0.4.11` 的 archive checksum 与官方 index 一致；但这只证明 `0.4.11` 发布物完整，不等于 F-07 的 clean VCS 已确认。
  - 6 个 tracked 文件被修改：`Cargo.toml`、`src/ffi.rs`、`src/event_loop.rs`、`src/keycodes.rs`、`src/lib.rs`、`src/log.rs`；其中 `Cargo.toml`（重命名与 `floem-winit-core`/Git-pinned `dpi` 依赖）、`src/ffi.rs`（`Handoff<T>` unsafe `Send` wrapper、`runtime_new_take`、非 `Send` runtime 等）、`src/event_loop.rs`（redraw-readiness/extra logging）、`src/lib.rs`（`RUNTIME_EVENT_LOOP_PROXY`、额外 re-exports、macro）为 substantive；`src/keycodes.rs` 为 import 重排，`src/log.rs` 为 log tag 重命名（非 substantive）。
  - `.cargo_vcs_info.json` 记录 commit `5ade05c042e0139693d80d31c4d8fd823aa41674`，但 `dirty=true`；该 commit 存在于 GitHub（tree `c156212d4c9a2f0dbe57251bbe1c91d37d6a0432`），其 tarball 与 published crate 有 4 个 crate-only、8 个 modified、0 个 git-only 文件差异；未找到 `0.4.11` clean tag。**`EC03-F-07` 保持 `NOT VERIFIED`。**
  - 本地 ignored `Cargo.lock` 与 `target/` 未被 provenance 验证；本地与上游文件清单有差异（本地-only NOTICE/patch README/retarget-to-floem-winit-core.patch，upstream-only `.cargo_vcs_info.json`、`.serena/*`、`Cargo.lock`、`Cargo.toml.orig`）；F-09 保持 `PARTIALLY VERIFIED`。
- **结论**：`EC03-F-08 = MISMATCH`，文档声明低估了实质本地差异及未验证的 ignored 文件；这是文档/来源记录不准确，不是恶意性结论。

### 3.2 处置建议

1. **保留 `EC03-F-08 = MISMATCH`**。不得把 README/NOTICE 中的声明当作完成的文件完整性证明，也不得把 mismatch 降格为“已解释”或“无风险”。
2. 建议 Owner 批准**单独的、范围受限的 Vendor provenance follow-up**（仅在另行授权后执行，不在 OR-01 本轮执行），至少覆盖：
   - `floem-winit` 额外 substantive 变更的作者、来源、rationale 与上游对应关系；
   - `floom-winit-ohos` 6 个修改文件及 ignored `Cargo.lock`/generated artifacts 的来源、完整性和可复现性；
   - `EC03-F-07` 的 clean VCS revision 证据需求（与 OR-D04 关联）；
   - 对 NOTICE/README 的后续文档更正方案。
3. **不修改** Vendor 文件、NOTICE、README、patch，也不执行 vendor sync、依赖升级或去重；这些需要单独授权。
4. 不将 `MISMATCH` 自动转换为 `UNRESOLVED` 风险接受或关闭；当前保持开放 Finding。
5. 关联决策：**OR-D03**（F-08 与 vendor provenance 方向）、**OR-D04**（F-07 clean VCS）、**OR-D06**（下一轮 scoped verification）、**OR-D08**（Vendor 风险接受边界）。

### 3.3 是否需要后续文档更正

- **是，但必须与来源调查/证据补全分开：**在 Owner 授权并完成相应 provenance 检查之前，不应改写 Vendor NOTICE/README 来替观察事实“对齐”；任何后续文档更正应保留原始声明、观察差异、证据引用与批准记录。
- 本轮只记录建议，不修改 Vendor 文件或历史证据。

---

## 4. 三项矛盾的统一分类与边界

| ID | EC-06 分类 | OR-01 处置 | 是否真实技术缺口 | 当前是否解决 |
|---|---|---|---|---|
| DISC-001 | `CONFIRMED_CONTRADICTION`（文档/状态） | 保留 `PENDING OWNER REVIEW`；errata 建议；OR-D01 | 否（治理记录矛盾） | 否；待 Owner 决定是否发更正记录 |
| DISC-002 | `CONFIRMED_CONTRADICTION`（统计/记录） | canonical 92/87；独立更正记录；OR-D02 | 否（证据记录错误，不是构建行为结果） | 否；待 Owner 接受更正记录 |
| DISC-003 | `CONFIRMED_CONTRADICTION`（来源文档 vs 文件） | 保留 F-08 MISMATCH；OR-D03；不改 Vendor | 是；并连接 F-05/F-07/F-09 技术缺口 | 否；仍未验证且 Finding 开放 |

本文件不将任何已确认矛盾标记为已解决；`status_after_ec06` 的三个记录（`UNRESOLVED_DOCUMENTATION_CONFLICT` ×2、`UNRESOLVED_FINDING_F08`）保持有效。
