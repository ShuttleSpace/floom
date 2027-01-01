# EC-06 Unresolved Items and Owner Decisions

> 本文件只登记未解决证据缺口与待 Owner 决策；不提出自动修复、不授权整改、不做风险接受/豁免。  
> 差异记录见 `raw/discrepancy-register.json`（`UNRESOLVED` 7 条）；Finding 级缺口见 `raw/findings-register.json`。

## 1. 未解决差异（7）

| ID | 未解决事项 | 当前证据 | 为什么仍未解决 | 后续需要 |
|---|---|---|---|---|
| DISC-020 | `tgui-winit-ohos 0.4.11` 精确干净 VCS revision | EC-03 `F-07`：published crate checksum `5af92...` 匹配；`.cargo_vcs_info.json` commit `5ade05c...` `dirty=true`；GitHub commit/tree 存在但 tarball 与 crate 不同；无 0.4.11 tag | 无法证明发布 crate 对应哪个 clean VCS tree；`F-07` 为 `NOT VERIFIED` | Owner 决定是否单独开展 VND-01 或限定修复/记录该来源缺口；EC-06 不重跑网络/克隆 |
| DISC-021 | Vendor local delta 与 ignored artifacts | EC-03 `F-05/F-08/F-09`：24 modified（14 formatting / 10 substantive）、2 added、ignored `Cargo.lock`/target 等 18 artifacts across 5 dirs；NOTICE/README mismatch | rationale/authorship、完整有意修改清单、ignored Cargo.lock/target 内容未验证；`F-08` 为 `MISMATCH` | Owner 决定是否授权 vendor delta/provenance 复核；不改变当前 MISMATCH/partial 状态 |
| DISC-022 | EC-01 advisory 覆盖限制 | EC-01 continuation：630 yanked errors `not found: No such crate in crates.io index`；8 vuln hits；DB 1,712 advisories；Git/Path/Vendor 不在默认覆盖；静态 reachability only | yanked 不完整、非 Registry 未覆盖、运行时/feature/target exploitability 未验证 | Owner 决定后续授权范围（完整 yanked 数据、Vendor/Path/Git 审核、运行时分析）；EC-01 保持 partial |
| DISC-023 | EC-02 license policy/legal 缺口 | EC-02：1,279 metadata packages、47 `SPDX_INVALID`（slash 形式）、4 项 `NOT VERIFIED`；Root `deny.toml` 未批准；Root online check timeout、offline 不完整；license-file 内容/法务复核未做 | 无 Owner-approved policy，无法作兼容性/义务/例外判断；非空声明不等于合规 | Owner 决定是否批准 policy、是否授权法务/规则复核；当前不得把非标准写法判违规 |
| DISC-024 | EC-04 native SDK/完整构建/运行时缺口 | EC-04：host `cargo check` exit0；Plugins camera/webview 排除；native ObjC/C++/C、GStreamer、GTK/WebKit2GTK/JSC 未构建；无其他 target/完整 link/package/syscall trace | host check 不覆盖 native SDK、多平台、完整链接与运行时行为 | Owner 决定后续平台构建验证范围与授权；`BLD-PLUGINS-01` native SDK 仍 `NOT VERIFIED` |
| DISC-025 | EC-05 target/feature 激活与执行影响 | EC-05：40 target-conditioned items；7 shared identities 的 resolved features 不同；静态默认解析，无新 Cargo resolve/build/run | 默认解析不能描述所有 target 实际 activation；兼容性/运行影响未知 | Owner 决定是否授权 target/feature 矩阵验证；现仅静态 partial |
| DISC-027 | `dpi@0.1.2` 来源内容/API 等价性 | EC-05 `F-06`：Root/Editor Path+Registry、Plugins Git；无内容 hash/API 对比 | 三来源身份已确认，但源内容、行为、API 等价未证明 | Owner 决定是否需要跨来源内容/API 对账；在此之前不得声称等价 |

## 2. Finding 级未解决边界（不关闭）

| 维度 / Finding | 未解决证据边界 | 当前状态 | Owner 决策 |
|---|---|---|---|
| `SEC-ROOT/UI/EDITOR/PLUGINS-01` | yanked 不完整、非 Registry 来源未覆盖、运行时可利用/feature/target 未验证；无 0 命中不等于 clean | `PARTIALLY VERIFIED`；`Unknown/PX` | 需要 Owner 决定完整安全验证/后续整改授权；当前无 remediation |
| `LIC-ROOT/UI/EDITOR/PLUGINS-01` | 无批准策略、法务/文件内容/来源许可证内容未验证；SPDX_INVALID 仅为结构分类 | `NOT VERIFIED`（证据增强）；`Unknown/PX` | 需要 Owner 决定 policy/legal review；不得关闭 |
| `SRC-ROOT/UI/EDITOR/PLUGINS-01` | Vendor clean VCS (`F-07`)、local delta/ignored artifacts (`F-05/F-08/F-09`)、无 fresh download/第二次 clone；source security/legal 未做 | EC-03 static partial overall；`Unknown/PX` | 需要 Owner 决定 VND-01/来源治理边界；不启动 VND-01 |
| `BLD-ROOT/UI/EDITOR/PLUGINS-01` | 其他 target/platform、完整 link/package、运行时 syscall、全部 script 语义；Plugins camera/webview native SDK `NOT VERIFIED` | `PARTIALLY VERIFIED`；`Unknown/PX` | 需要 Owner 决定平台构建验证授权；host check 不作完整通过 |
| `DUP-ROOT/UI/EDITOR/PLUGINS-01` | actual target/feature activation、执行/构建、兼容性、`dpi` 来源等价、安全/许可证影响未验证 | `PARTIALLY VERIFIED` static；`Unknown/PX` | 需要 Owner 决定是否进入 DEP-03/去重/矩阵验证；当前不启动 DEP-03 |
| `EC03-F-05/F-07/F-08/F-09` | delta 完整性/rationale、clean VCS、NOTICE mismatch、ignored Cargo.lock/target 未验证 | 2 partial / 1 NOT VERIFIED / 1 MISMATCH | 同 SRC / DISC-020/021 |
| `EC04-F-03/F-04/F-05` | static behavior 不完整、host check 仅 host、native SDK 未验证 | PARTIAL / PARTIAL / NOT VERIFIED | 同 BLD / DISC-024 |
| `EC05-F-01..F-06` | 静态 identity/target/path/feature 上下文，不等于实际 activation 或等价性 | 全部 PARTIAL | 同 DUP / DISC-025/027 |
| `EC01-ADV-01..08` | 8 个 RustSec 命中仅有静态审计结果；无运行时利用、修复或风险接受 | 无新 Finding ID；未分配 D-02 等级 | Owner 决定评估/整改范围；当前禁止修复 |

## 3. Owner 决策登记（来源 D-04，EC-06 不改变）

依据 `docs/architecture-2.0/gap-21-d04/owner-decisions.md`：

- `OD-01`：D-04 验收/状态 — **pending**。
- `OD-02`：EC-01 工具/数据授权 — pending/unauthorized（原 D-04 记录；EC-01 后续另行执行，但当前不得据此启动修复）。
- `OD-03`：EC-02 规则/许可证策略 — pending；Root `deny.toml` 未批准。
- `OD-04`：RM-01 临时控制 — pending/未授权。
- `OD-05`：EC-03 来源/VND 边界 — pending；不启动 VND-01。
- `OD-06`：EC-04 构建验证范围 — pending；不启动新构建。
- `OD-07`：EC-05/DEP-03 范围 — pending；不启动 DEP-03。

EC-06 只提供对账基线，不构成上述任一决策的批准。

## 4. 当前禁止事项（严格限制）

- 禁止新执行 Cargo audit、deny 或其他扫描；禁止安装工具/联网获取数据；禁止依赖重新解析、下载、更新。
- 禁止 build、test、benchmark、PoC。
- 禁止修改源码、manifest、lockfile、配置、CI、脚本；禁止修改 D-01～D-04、EC-01～EC-05 历史证据。
- 禁止修复、关闭 Finding、风险接受/豁免、重新分类。
- 禁止启动 VND-01、DEP-03 或其他后续工作；禁止任何 Git commit/push/fetch/pull/merge/rebase。
- 历史证据错误仅提出更正建议，须由 Owner 另行决定是否修订；EC-06 不直接修改。

## 5. 未授权/需 Owner 后续决定清单

1. 是否修订 EC-01 initial README 的 D-04 `APPROVED` 错误记录，以及 EC-04 raw `declared_build_dependency_edges=4` 字段（均仅建议）。
2. 是否接受 D-04/EC-06 对账结论并进入下一阶段；不得自动关闭 GAP-21。
3. 是否批准 license policy、后续安全/来源/构建/重复依赖验证范围；是否授权任何整改/风险接受。
4. 是否授权 VND-01、DEP-03、跨平台原生构建验证、运行时 exploitability/syscall 分析。
5. 在授权前，所有 `Unknown/PX`、`PARTIALLY VERIFIED`、`NOT VERIFIED`、`MISMATCH`、`Observed` 历史状态按上述 Register 保留。
