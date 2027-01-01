# EC-06 Baseline and Scope Reconciliation

> 输入：D-01、D-02、D-03/D-04、EC-01～EC-05 baseline/README/raw baseline；只读。  
> 机器可读：`raw/baseline.json`。所有路径相对仓库根目录。

## 1. 受控 Workspace 与成员范围

依据 `docs/architecture-2.0/gap-21-d01-supply-chain-coverage-baseline.md` §4.1、§4.2，及 D-03 `workspace-inventory.md`：

| 受控 Workspace | 路径 | Workspace members | Lockfile | Lock entries |
|---|---|---:|---|---:|
| Root | `.` | 51 | `Cargo.lock` | 498 |
| floom-ui | `crates/ecosystem/floom-ui` | 9 | `crates/ecosystem/floom-ui/Cargo.lock` | 133 |
| floom-editor | `crates/ecosystem/floom-editor` | 4 | `crates/ecosystem/floom-editor/Cargo.lock` | 378 |
| floom-plugins | `crates/ecosystem/plugins` | 22 | `crates/ecosystem/plugins/Cargo.lock` | 271 |
| **合计** | | **86** | **4** | **1,280** |

- **86 个第一方 Workspace member**：4 个受控 Workspace 的 member 声明之和；不含 13 个 vendor package，也不含 25 个额外 `[workspace]` 声明中的成员。
- **13 个 Vendor package**（当前口径）：`crates/vendor/floem-winit` 下 12 个（`dpi` 0.1.2 + 11 个 `floem-winit*` 25.10.0）与 `crates/vendor/floom-winit-ohos` 下 1 个（`floem-winit-ohos` 0.4.11）。D-01 Phase-1 记录为 `11+1`，当前 EC-03 为 `12+1`；D-01 §8 说明 `dpi` 在 Phase-1 已存在，这是阶段/分类计数差异，不是新增 vendor 文件。
- **22 个 Plugin build chain**：`crates/ecosystem/plugins` 下 22 个受控插件 workspace members，各含 build-script 与 build-dependency 声明（D-01 §5.2；EC-04 `build-script-inventory.json` 记录 Plugins workspace scripts = 22）。
- **额外 25 个 Workspace 声明**（排除边界）：D-01 §6/§7 汇总 25 个额外 tracked `[workspace]` 声明 = 22 个 plugin example workspaces + 1 个 vendor internal workspace + 2 个 plugin demo scaffold workspace；加上 4 个受控声明共 29 个。它们不在 86 members + 13 vendor 的当前受控计数内；示例、scaffold、内部 vendor workspace 和生成 fixture/artifact 均按 D-01 分类排除。

## 2. 四个 Lockfile 身份与稳定性

| Lockfile | SHA-256 | Lock entries | 结果 |
|---|---|---:|---|
| `Cargo.lock` | `5516705366e67feec6f71ec7e803822fa80fe3dd50d0f07a6ec182704825654d` | 498 | 各阶段未变 |
| `crates/ecosystem/floom-ui/Cargo.lock` | `4f7657087a29dc38ef0d60119cbcedd966abbad2c05eb5a68502f02fe7cafe26` | 133 | 各阶段未变 |
| `crates/ecosystem/floom-editor/Cargo.lock` | `edb0f50d21a6b6328b07350fc19584cf69f26fd5886edb65086af391d0ab0afd` | 378 | 各阶段未变 |
| `crates/ecosystem/plugins/Cargo.lock` | `1730aa9fef1943b607e01afb78c7fe105b76cf4a5ce2cc525f8ec2a9baae57e5` | 271 | 各阶段未变 |

依据：D-01 §4.2 与 historical reconciliation；D-03 `workspace-inventory.md`、`raw/analysis-summary.json`；EC-01 initial/continuation raw toolchain/baseline；EC-02 `evidence-index.md`（locks unchanged）；EC-03 `raw/repository-baseline.json`；EC-04 `raw/build-results.json`/`raw/baseline.json`；EC-05 `raw/baseline.json`。

**结论**：四个 lockfile 的内容哈希和条目数在历史记录中一致；不代表不同阶段 HEAD 相同，见下节。Root metadata 497 vs lock 498 的差异由 Root lock-only path package `floom-winit-ohos 0.4.11` 解释（`crates/vendor/floom-winit-ohos`，不在 metadata 查询成员中）。

## 3. 阶段基线、HEAD 与证据时间

| 阶段 | 记录 HEAD | 状态 | 证据时间/记录 | 依据 |
|---|---|---|---|---|
| D-01 | `de00215663f159532108c385157f658c8869d0b0` | APPROVED — OPTION A | 2026-12-31 批准记录 | D-01 §1、§2、§11 |
| D-02 policy + owner record | `78b9407fbcdf638da7ee88efe22b317c3e9d7dcc` | APPROVED 2026-12-31 | 2026-12-31 | D-02 §2、owner-decision-record §2/§8 |
| D-03 | `4bec0234eecf9409fd9121a37de61336c275375e` | COMPLETED / PARTIALLY VERIFIED | execution 2026-12-31 CST | D-03 `README.md` |
| D-04 | `4bec0234eecf9409fd9121a37de61336c275375e` | COMPLETED / PENDING OWNER REVIEW | OD-01 pending | D-04 `README.md`、`owner-decisions.md` |
| EC-01 initial | `4bec0234eecf9409fd9121a37de61336c275375e` | BLOCKED / NOT VERIFIED | 初始阻塞记录 | EC-01 `README.md`、`workspace-results.md` |
| EC-01 continuation-01 | `4bec0234eecf9409fd9121a37de61336c275375e` | PARTIALLY VERIFIED | cargo-audit 0.23.0 运行，UTC 2026-12-31 | continuation `README.md`、`evidence-index.md` |
| EC-02 | `4bec0234eecf9409fd9121a37de61336c275375e` | COMPLETED / PARTIALLY VERIFIED | 2027-01-01 记录 | EC-02 `README.md`、`evidence-index.md` |
| EC-03 | `4bec0234eecf9409fd9121a37de61336c275375e` | COMPLETED / PARTIALLY VERIFIED | `recorded_at_utc` 2026-12-31T15:45:48Z；`evidence_recorded_at_utc` 15:49:02Z | EC-03 `raw/repository-baseline.json` |
| EC-04 | `4bec0234eecf9409fd9121a37de61336c275375e` | COMPLETED / PARTIALLY VERIFIED | `recorded_at_utc` 2027-01-01T02:58:24Z | EC-04 `raw/baseline.json` |
| EC-05 | `4bec0234eecf9409fd9121a37de61336c275375e` | COMPLETED / PARTIALLY VERIFIED | `recorded_at_utc` 2027-01-01T09:22:24Z | EC-05 `raw/baseline.json` |

**对账**：

- D-01/D-02 使用较早 HEAD；D-03 起统一在 `4bec0234...`。它们是不同时间点的基线快照，不应误读为同一 HEAD 下的同一快照。
- 四个 lockfile 哈希及条目数在各阶段记录一致（`baseline.json`）；没有证据表明历史阶段改变了 lockfile。
- D-01 `Remediation: NOT STARTED` / `Technical Validation: NOT PERFORMED` 与后续 `Remediation: NOT AUTHORIZED` / `Technical Coverage: NOT VERIFIED` 属于状态表述演进；都未授权整改。

## 4. 治理状态边界

- GAP-21：`OPEN`；Technical Coverage：`NOT VERIFIED`；Remediation：`NOT AUTHORIZED`；PoC-SUP-01：`NOT AUTHORIZED`。
- D-02 的批准仅批准分类/优先级/证据质量/风险接受规则，不授权扫描、修复或整改（D-02 `owner-decision-record.md` §3.1、§6）。
- D-04 的 20 条 Finding 保持 `Unknown / PX`；D-04 为 Owner review pending（OD-01），不是已批准风险结论。
- EC-06 不改变任何治理状态，不追加授权。

## 5. 基线核对结论

- 四个受控 Workspace、51/9/4/22 members、4 locks、13 vendor、22 plugin build chains、25 extra workspace declarations 的边界可追溯到 D-01 §4–§7、D-03 `workspace-inventory.md`、EC-03/EC-04 raw。
- 所有阶段 lock 内容一致，但 HEAD 存在阶段差异；后续引用数字时必须同时引用阶段与口径。
