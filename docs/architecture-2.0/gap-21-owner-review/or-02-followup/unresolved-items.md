# OR-02 — Unresolved Items

> 本清单只记录 OR-02 结束时仍开放或仍需 Owner 决定的事项；不关闭任何历史 Finding，不改变任何风险状态。

## 1. 治理与记录事项

| ID | 状态 | 未解决内容 | 已有证据 | 需要的后续动作 |
|---|---|---|---|---|
| `OR02-U-01`（DISC-001） | **OPEN / PENDING OWNER RECORD** | GAP-21 没有正式 D-04 / OD-01 批准记录；EC-01 initial README 的 `D-04: APPROVED` 与 D-04/OD-01 pending 记录冲突。当前权威状态只能保持 `COMPLETED / PENDING OWNER REVIEW`。 | `gap-21-ec-01/README.md:27`；`gap-21-d04/README.md:5`；`gap-21-d04/owner-decisions.md:3-11`；`gap-21-ec-06/raw/discrepancy-register.json` DISC-001；`governance-reconciliation.md` §1 | Owner 确认当前状态并通过独立 errata 处置原 README 记录；若曾作出决定，补记正式 Owner Decision Record（日期、范围、事项）。不得修改原 README。 |
| `OR02-U-02`（DISC-002） | **CANONICAL 值已确认；生成器根因 OPEN** | EC-04 `summary.declared_build_dependency_edges = 4` 与 map 合计 92 / 另一 raw 92/87 冲突。canonical `92 declared / 87 resolved` 已由数组和字段核对；`/tmp/ec04/analyze.py` 已不存在，无法直接证明 bug 具体代码行。 | `gap-21-ec-04/raw/build-script-inventory.json`；`raw/build-dependency-inventory.json`；`build-dependency-analysis.md:23`；`README.md:40`；`governance-reconciliation.md` §2 | Owner 接受独立 errata（保留 raw 原值，记录 92/87 与错误字段）；如要修复生成器，另行授权复盘/重生成。不得覆盖历史 raw JSON。 |

## 2. 定向来源核验事项

| ID | 状态 | 未解决内容 | 已有证据 | 需要的后续动作 |
|---|---|---|---|---|
| `OR02-U-03`（EC03-F-07） | **`NOT VERIFIED` / OPEN** | 无法确认 `tgui-winit-ohos 0.4.11` 的精确、干净 VCS revision。发布 crate checksum 已确认；`.cargo_vcs_info.json` 指向 `5ade05c` 且 `dirty=true`；该 commit tree 与发布 crate 有 8 个文件不同；无 0.4.11 tag；HEAD `e48a2d9` 只是内容接近候选。 | `gap-21-ec-03/findings.md` F-07；`gap-21-ec-03/raw/vendor-verification.json`；`f07-source-verification.md`；`raw/verification-results.json` → `f07` | 保持 `NOT VERIFIED`。是否进一步调查由 Owner 单独授权；不得用 checksum 或近似 HEAD 代替 VCS 证明，不得启动 VND-01。 |
| `OR02-U-04`（EC03-F-08） | **`MISMATCH` / OPEN** | `floem-winit` NOTICE 的“otherwise byte-identical”与 24 个 modified + 新增文件冲突；`floom-winit-ohos` NOTICE/patch README 的“two renames, no logic change”与 `ffi.rs`/`event_loop.rs`/`lib.rs` 实质修改冲突。若干修改与 iOS open-URL 目的或 retarget 相关，但缺少逐文件作者、日期、理由和来源依据；不证明恶意。 | `crates/vendor/floem-winit/NOTICE.md`；`crates/vendor/floom-winit-ohos/NOTICE.md`；`gap-21-ec-03/vendor-provenance.md`；`gap-21-ec-03/findings.md` F-08；`f08-vendor-provenance.md`；`raw/verification-results.json` → `f08` | 保持 F-08 `MISMATCH`。由 Owner 决定是否单独授权 Vendor provenance follow-up；不修改 Vendor/NOTICE/README，不启动 VND-01。 |

## 3. 既有技术证据缺口（未因 OR-02 关闭）

以下为 OR-01 已登记、OR-02 未改变的开放风险/缺口类别；完整 40 条 Finding + 8 条 Advisory 见 `docs/architecture-2.0/gap-21-owner-review/findings-final-register.md` 与 `raw/findings-register.json`。

| 风险维度 | 仍开放的关键事项 | 当前状态 |
|---|---|---|
| Security | EC-01 yanked 检查不完整；Registry 外 Git/Path/Vendor 未覆盖；advisory 实际 target/feature/runtime 可利用性未证明；8 个 RustSec advisory 保持独立观察 | 全部相关 Finding `Unknown / PX`；Security 未达关闭条件 |
| License | 无 Owner 批准的 Root `deny.toml` 政策；`license-file` 内容、Git/Path/Vendor 来源与法律兼容性未验证；47 个 `SPDX_INVALID` 仅作结构分类，不等同违规 | `LIC-* Unknown / PX`；License Compliance `NOT VERIFIED` |
| Source Integrity | F-07 clean VCS 未确认（`OR02-U-03`）；F-05/F-09 Vendor 本地 delta 与 ignored `Cargo.lock` 未完全验证；F-08 文档 mismatch（`OR02-U-04`） | 相关 Finding 保持原状态 |
| Build-time | 仅 host `cargo check` 成功证据；camera/webview native SDK、其他 target/platform、完整 link/package、运行时 syscall 未验证；DISC-002 原始统计字段错误需 errata | `BLD-* Unknown / PX`；EC-04 部分验证 |
| Duplicate Dependency | 实际 target/feature 激活、build/runtime 影响、`dpi@0.1.2` 三来源内容/API 等价性未验证；不得自行启动 DEP-03 | `DUP-* Unknown / PX`；EC-05 部分验证 |

## 4. 待 Owner 决定事项

1. 是否接受本包结论并进入 **Final Coding Gate**；是否批准本文件建议的条件性 Coding 范围。
2. 是否接受 `OR02-ERR-01` / `OR02-ERR-02` 作为独立更正记录（不修改历史原文）。
3. 是否决定后续 F-07/F-08、License、native SDK、yanked/non-Registry、重复依赖激活等专项验证的授权顺序；当前均未授权。
4. 是否继续保持 Remediation `NOT AUTHORIZED`、VND-01 未启动、DEP-03 未启动、PoC-SUP-01 未授权。
5. 是否存在 Owner 已作出但未进入正式记录的 D-04 OD-01 决定；若有，需补充可核验的正式记录后才能变更状态。

## 5. 明确未解决状态

- OR-02 **未关闭**任何 Finding；**未接受**任何风险；**未授权**任何修复、依赖变更或 Vendor 修改。
- `GAP-21` 保持 `OPEN`；Technical Coverage 保持 `NOT VERIFIED`；Remediation 保持 `NOT AUTHORIZED`；PoC-SUP-01 保持 `NOT AUTHORIZED`。
- 所有未解决项需在 Owner Review / Final Coding Gate 中逐项决定，不能由本包自行转为已关闭。
