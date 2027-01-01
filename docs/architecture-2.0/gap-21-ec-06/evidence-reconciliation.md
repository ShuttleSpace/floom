# EC-06 Evidence Discrepancy Reconciliation

> 只读交叉核对；历史证据文件未被修改。机器可读记录：`raw/discrepancy-register.json`。

## 1. 分类口径

| 分类 | 定义 | 数量 |
|---|---|---:|
| `CONFIRMED_CONTRADICTION` | 同一口径下互相矛盾的事实 | 3 |
| `SCOPE_DIFFERENCE` | 统计范围/基线/图过滤不同 | 7 |
| `COUNTING_DIFFERENCE` | 去重或计数单位不同 | 4 |
| `EVIDENCE_UPDATE` | 后续证据补充或修正此前状态 | 4 |
| `UNRESOLVED` | 现有证据不能解释或无法判定 | 7 |
| `NO_DISCREPANCY` | 核对一致（含已解释的不同指标） | 5 |
| **合计** | | **30** |

未将任何 `UNRESOLVED` 以主观判断转为已解决，也未把证据更新当作 Finding 关闭、风险降级或风险接受。

## 2. 确认矛盾（3）

| ID | 事项 | 证据 A | 证据 B | 对账结论 |
|---|---|---|---|---|
| DISC-001 | D-04 状态 | `gap-21-ec-01/README.md` 列 `D-04: APPROVED` | `gap-21-d04/README.md`、`owner-decisions.md`：D-04 `COMPLETED / PENDING OWNER REVIEW`，OD-01 pending | 未找到 Owner 批准记录；采用 **PENDING OWNER REVIEW**。仅建议更正 EC-01 initial README，不改历史文件。 |
| DISC-002 | EC-04 build-dependency 标量 | `gap-21-ec-04/raw/build-script-inventory.json` 顶层 `summary.declared_build_dependency_edges = 4` | 同一文件 `declared_build_dependency_edges_by_workspace` 求和 30+3+23+36 = **92**；`build-dependency-inventory.json` `total_manifest_declared_build_dependency_edges = 92`；`build-dependency-analysis.md` 为 92 | 内部 raw 标量错误/不一致；核对采用 **92 declared / 87 resolved**。建议修正该 raw 字段，但 EC-06 不修改。 |
| DISC-003 | Vendor NOTICE/README 与实际 delta | `crates/vendor/floem-winit/NOTICE.md` 及 `gap-21-ec-03/vendor-provenance.md` 对变更范围/“其余 byte-identical”/仅重命名的陈述 | EC-03 `vendor-verification.json`、`findings.md` `EC03-F-08`：24 个 common files modified、2 个 project-added、ignored artifacts；判为 `MISMATCH` | 确认来源说明与观测内容不一致；**不证明恶意行为**，但 provenance 文档不可信，`EC03-F-08` 保持 `MISMATCH` 未关闭。 |

## 3. 范围与计数差异（11）

以下差异均已按原始证据解释，但不能混用数字或把不同口径写成同一指标：

| ID | 分类 | 差异 | 统一口径 |
|---|---|---|---|
| DISC-004 | SCOPE | D-01 Phase-1 vendor `11+1` vs 当前 `12+1` | 历史阶段与当前分类计数差异；EC-03 确认当前 **13**（12 `floem-winit` + 1 `floom-winit-ohos`）；`dpi` 在 Phase-1 已存在。 |
| DISC-005 | SCOPE | D-01 `de002...`、D-02 `78b940...`、D-03/D-04/EC `4bec02...` 不同 HEAD | 不同阶段基线快照；4 个 lockfile 哈希在各阶段一致；不得把不同 HEAD 证据称为同一快照。 |
| DISC-006 | SCOPE | D-03 metadata 1,279 vs lock entries 1,280（Root 497 vs 498） | metadata 查询不包含 Root lock-only path `floom-winit-ohos 0.4.11`；lock 包含。 |
| DISC-007 | SCOPE | EC-02 metadata 1,279 vs list 默认 1,080 / all-features 1,082 | cargo-deny list 图排除了部分 dev/条件/target 包和路径；非缺包。 |
| DISC-008 | SCOPE | EC-02 metadata `SPDX_INVALID` 47 vs list 39 | 同一过滤图差异（Root 25→20、UI 1→0、Editor 14→13、Plugins 7→6）；`spdx-validation.md` 明确非修复/非合法化。 |
| DISC-009 | SCOPE | EC-02 metadata 1,279 vs EC-03 unique source 799 | occurrence vs 跨 Workspace 唯一来源：799 = 688 Registry + 12 Git + 86 non-vendor Path + 13 Vendor。 |
| DISC-010 | SCOPE | D-03 path/external 计数（Root 21 含 12 vendor +8 UI+1 Editor；Root metadata path 72 vs lock 73）vs EC-03 分类 | occurrence/unique 与 vendor 是否并入 Path 不同；72→73 由 lock-only ohos 解释。 |
| DISC-011 | COUNTING | D-03 duplicate names 35/5/26/8 vs EC-05 groups 36/5/27/8 | EC-05 增加 Root/Editor 的 `dpi@0.1.2` 同版本两来源组；D-03 按重复包名计。 |
| DISC-012 | COUNTING | D-03 duplicate name 数 vs EC-05 76 groups/160 records/40 unique names/39 multi-workspace/38 version-diff/64 shared identities/40 target items | 分别为 workspace group occurrence、package record、跨 Workspace 唯一名称、身份等；不可直接比较。 |
| DISC-013 | COUNTING | D-03 build scripts 77/20/58/40（+Plugins workspace 22）vs EC-04 142 unique/94 names，occurrences 77/20/58/62 | EC-04 加入 22 个 Plugins workspace build-script；unique 与 occurrence 去重口径不同。 |
| DISC-014 | COUNTING | D-03 proc macros 32/5/23/18 vs EC-04 52 unique/35 names | workspace occurrence vs 跨 Workspace 唯一 package；52 与 5 个 build-script 包重叠。 |

## 4. 证据更新（4）

| ID | 更新内容 | 历史记录 | 最新记录 | 对 Finding 的影响 |
|---|---|---|---|---|
| DISC-017 | EC-01 initial blocked → continuation-01 | EC-01 initial：0/4 扫描、`cargo-audit` 不可用、SEC-* blocked/NOT VERIFIED | continuation-01：4/4 扫描；8 个漏洞命中（Root 5、UI 0、Editor 0、Plugins 3）；SEC-* `PARTIALLY VERIFIED`，`Unknown/PX` 不变 | 证据更新；不关闭、不修复；historical 文件未改。 |
| DISC-018 | D-03/D-04 SEC/LIC/SRC/BLD 状态被 EC-01～EC-04 补充 | D-03：SEC/LIC/SRC/BLD `NOT VERIFIED`；D-04 20 findings `Unknown/PX`、0 confirmed risks | EC-01 SEC partial；EC-02 LIC 仍 `NOT VERIFIED`（证据增强）；EC-03 source checks overall partial；EC-04 BLD partial（Plugins native SDK NOT VERIFIED） | 仅增强证据状态；无关闭/降级/接受。 |
| DISC-019 | D-03 DUP Observed 被 EC-05 补充 | D-03/D-04 `DUP-*` `Observed（风险评估未完成）` | EC-05 `DUP-*` `PARTIALLY VERIFIED`（静态身份/target/path/feature context），`Unknown/PX`；6 个 EC05 findings | 观察状态保留，风险仍未评估。 |
| DISC-030 | D-01 术语与后续状态措辞 | D-01 recorded `Remediation: NOT STARTED` / `Technical Validation: NOT PERFORMED` | 后续统一为 `Remediation: NOT AUTHORIZED` / `Technical Coverage: NOT VERIFIED` | 术语/证据记录演进；无后续整改授权。 |

## 5. 未解决（7）

| ID | 未解决事项 | 依据 | 未解决原因 |
|---|---|---|---|
| DISC-020 | `tgui-winit-ohos 0.4.11` 精确干净 VCS revision 未确认 | EC-03 `F-07`；published `.cargo_vcs_info.json` commit `5ade05c...` `dirty=true`；GitHub tarball 与 crate 不同；无 `0.4.11` tag | 只能是 `NOT VERIFIED`；不能声称干净上游树或等价来源。 |
| DISC-021 | Vendor local delta 与 ignored artifacts 未完全验证 | EC-03 `F-05/F-08/F-09`；24 modified（14 formatting / 10 substantive）、新增文件、5 目录 18 ignored artifacts（含 `Cargo.lock`/`target/`） | rationale/authorship、被忽略 Cargo.lock 内容、完整 delta 未证明；`F-08` MISMATCH。 |
| DISC-022 | EC-01 advisory 覆盖限制 | continuation README/workspace-results：630 yanked errors（not found）；DB 1,712 advisories；Git/Path/Vendor 不在默认 registry advisory 范围；静态路径可达性非运行时可利用性 | yanked 无法完整判定，非 Registry/运行时/feature/target 暴露未验证；保持 `SEC-* PARTIALLY VERIFIED`。 |
| DISC-023 | EC-02 策略与法务/文件内容缺口 | `deny.toml` Root SHA `7efa...` 未批准 baseline；无卫星策略；Root online check timeout600s、offline 不完整；license-file 内容/法务义务未验证；Git/Path/Vendor 12 Git 仅有 package LICENSE | `LIC-*` 保持 `NOT VERIFIED`；非空 license 不是合规证明，SPDX_INVALID 不自动等于违规。 |
| DISC-024 | EC-04 Native SDK/跨平台/完整构建/运行时缺口 | host `cargo check` exit0 但 Plugins camera/webview 被排除；native ObjC/C++/C、GStreamer、GTK/WebKit2GTK/JSC 未构建；无其他 target/链接/打包/syscall trace | host check 不是完整构建链安全通过；`BLD-PLUGINS-01` native SDK `NOT VERIFIED`。 |
| DISC-025 | EC-05 实际 target/feature 激活与来源影响 | 静态默认解析；40 target-conditioned items；7 个 shared identities 的 resolved features 不同；未执行解析/构建/运行 | `DUP-*` 保持 static partial；不得把默认 feature 解析描述为所有 target 实际激活。 |
| DISC-027 | `dpi@0.1.2` 来源等价性 | EC-05 `F-06`：Path/Registry/Git 三来源；EC-06 无新哈希/API 对比 | 未证明内容或 API 等价；保持 open。 |

## 6. 无差异及已解释（5）

| ID | 事项 | 依据 |
|---|---|---|
| DISC-015 | EC-04 declared 92 vs resolved 87 | 两个不同指标；5 条 manifest declaration 无 resolved edge（Root 2：`objc-sys->cc`、`smithay-client-toolkit->pkg-config`；Editor/Plugins 共 3）。 |
| DISC-016 | License 字段非空 vs LICENSE 文件缺失 | `LICENSE_DECLARED` 与 package-level license file 两类事实；文件缺失计数 Root119/UI35/Editor74/Plugins48；不代表违规或合规。 |
| DISC-026 | `dpi@0.1.2` 三来源身份/计数范围 | Root+Editor Path `crates/vendor/floem-winit/dpi` 与 Registry crates.io `dpi@0.1.2`；Plugins Git `lapce/winit` rev `133268...`；多来源组在 Root/Editor 各计一次。事实一致；等价性另列 DISC-027。 |
| DISC-028 | 0 confirmed risks vs EC 新 findings Unknown/PX | D-04 结论一致；EC03/04/05 新 findings 均 Unknown/PX；EC-01 未分配新 Finding ID。 |
| DISC-029 | EC-01 8 advisory hits vs 历史 Finding IDs | EC-01 未新增 Finding ID，仅更新 `SEC-*`；EC-06 以 observation 记录，不改历史等级。 |

## 7. 对账结论

- 所有确认矛盾都属于证据/文档/raw 字段一致性问题，没有据此改动历史记录；已给出更正建议，需 Owner 决定是否单独修订。
- 所有数字差异在明确口径后均有来源；统计时必须同时注明阶段、HEAD、Workspace 范围、是否去重、是否含 lock-only/vendor、是否 host/default features/target。
- 7 项未解决仍是 Technical Coverage 缺口来源；不得将 `PARTIALLY VERIFIED` 表述为完整通过。
