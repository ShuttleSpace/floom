<!-- SPDX-License-Identifier: MIT -->
# M-01-DECISION-03 — Unresolved Items

**基线:** HEAD `ad6eeb331931723dbe981bc1b408b7ba6139a43d`。下列各项**均未解决**，不得当作已关闭。

| ID | 未解决项 | 证据 | 解除条件 |
|---|---|---|---|
| U-01 | 除 Owner 担任的 Supported Approver 外，全部治理角色未落实到人 | `m-01-decision-02/role-assignment-status.md`；`subagent-governance.md` §1 | Owner 逐个指派并记录 |
| U-02 | 正式矩阵无数据行；首条记录未创建 | `certification-matrix.tsv` 1 行、0 数据行 | 满足 `final-record-proposal.md` §3 全部条件并获 Owner 写入授权 |
| U-03 | `nspasteboard` 仅为候选身份，未注册 | `identity-registry-proposal.md:82,103`；`or-05/raw/source-mapping.json` `real_ids_approved = []` | Implementation Owner 提交注册，Owner 批准 |
| U-04 | 无获批的 opt-in 消费者入口/API | C-03 G5/G6 NOT MET | 单独授权并定义 API 与测试范围 |
| U-05 | 驱动层 `clipboard set/get` 从未端到端执行 | `crates/app/floom-app/tests/drive.rs:261,275-276`（仅 “无剪贴板” 分支）；`raw/reviews/evidence-reviewer.md` P1-2 | 一次真实窗口运行，通过驱动端口发送 `clipboard set` / `clipboard get` 并留存日志 |
| U-06 | 通用系统剪贴板在 M-01-DECISION-02 被写入且未恢复 | `m-01-decision-02/raw/verification-results.json` `side_effects` | 无法追溯恢复；只能记录并避免重复 |
| U-07 | 本轮留下命名 pasteboard `floom-m01d03-93cbfe8bfbdbd85e68c1bf651e485765`（`changeCount=1`） | `raw/logs/pbprobe3-writer.log` | 不影响通用剪贴板；服务回收时清理，无需操作 |
| U-08 | Schema v1 生产条件未实现：`event_kind`、`evidence_sha256`、日历日期校验、证据解析均只经 PoC | `certification-matrix-schema-v1-proposal.md` §7 | 授权实现 + 验收测试 |
| U-09 | `Capability::CLIPBOARD` 位在 macOS 上由进程内 `String` 实现（`DesktopPlatform`）也声明 | `native.rs:486-491`；`lib.rs:310-316,373-382`；`tests/lifecycle.rs:16-19` | 需单独决策：或修正能力位，或在记录中永久限定措辞 |
| U-10 | 证据目录 untracked，`repo:` 引用对权威矩阵无效 | `git ls-files .../m-01-decision-03` = 0 | 纳入版本控制后改 `repo:` 或 `git:<40hex>:<path>` |
| U-11 | Schema v1 未定义 `Present` 与 `Partial` 的可判定差别 | `certification-matrix-schema-v1-proposal.md:32` 仅枚举取值 | Owner 层面补充定义，否则每次评审都会争论 |
| U-12 | headless 单元测试的私有 pasteboard 往返仍被跳过（退出码 0 ≠ 通过） | `raw/logs/cargo-clipboard-test.log`；`clipboard.rs:315` | 在带主线程 `NSApplication` 的测试宿主中运行；本轮探针已证明技术上可行 |
| U-13 | 历史证据保留的错误不被修改，只在独立文件中更正 | `consumer-identity.md` §5；`matrix-audit.md` §3 | 永久策略，不解除 |

## 不得隐藏的失败/未验证项

见 `raw/reviews/evidence-reviewer.md` Q7 的 13 项与 `gui-verification.md` §4。要点：
产品路径本轮 **NOT EXECUTED**；命名 pasteboard 探针 **不是**产品证据；`Present` 不成立，
本轮综合为 **`Partial`**；`Supported` 无任何依据。
