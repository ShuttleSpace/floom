# Floom 仓库基线审计（2026-12-19）

本报告是 remediation spec 的 Phase 0 交付物。审计对象为当前 `main` 的 `32543598`（已于 2026-12-19 推送到 `github`）；本阶段只新增审计报告、生成脚本和依赖图 JSON，不修改运行时或产品代码。审计方法是静态读取 manifest、源码清单、CI、门禁脚本和项目文档，没有把 `cargo check`、cross-check 或单一平台测试当作跨平台运行证据。

## 证据清单

已读取/核对：

- 根 `AGENTS.md`、根 skill `.pi/skills/verification-budget/SKILL.md`、`crates/app/floom-cli/skills/floom/SKILL.md`、`crates/ecosystem/floom-ui/.agents/floom-ui/skills/SKILL.md`。
- `docs/vision.md`、`docs/roadmap.md`、`docs/ai-first.md`、`docs/architecture.md`、`docs/workspace-conventions.md`、`docs/developer-experience.md`、`docs/release-policy.md`、`docs/progress.md` 及现有 gate/CI 入口。
- 根 `Cargo.toml`、`.github/workflows/{ci-core,ci-platform,ci-plugins,docs}.yml`、`scripts/gate.sh`、`scripts/gate-ci-map.txt`、`scripts/check-gate-parity.sh`、`scripts/check-architecture-deps.sh`。
- 四个 workspace 的 `cargo metadata --format-version 1 --no-deps`：root、plugins、floom-ui、floom-editor。
- `crates/**/src` 与 `crates/**/tests` 的 Rust 文件清单；生成方法固定为 `scripts/audit-workspace-graph.py`。

依赖图 JSON：`docs/audits/2026-12-workspace-graph.json`（schema `floom-workspace-graph-v1`，532 KB）。它记录全部 85 个 workspace package、282 条本地依赖边（含 kind、optional、features、target）、层映射、跨层边、source inventory；只含 workspace 内部边，不包含 registry 依赖和许可证解析。

## 依赖图基线

| Workspace | Packages | Shipped SCC | All-deps SCC（含 dev） | 说明 |
| --- | ---: | --- | --- | --- |
| root | 50 | 空 | `floom-app/floom-devtools/floom-platform-tui/floom-testkit/floom-widgets`；`floom-renderer/renderer-software/renderer-tui/renderer-vello` | dev-dependency 造成测试期循环；非 shipped 边循环 |
| plugins | 22 | 空 | 空 | 22 个 capability plugin，独立 workspace |
| floom-ui | 9 | 空 | 空 | 设计系统卫星 workspace，root exclude |
| floom-editor | 4 | 空 | 空 | 编辑器卫星 workspace，root exclude |
| **合计** | **85** | — | — | 1097 个 `src` Rust 文件 / 253136 行；528 个 `tests` Rust 文件 |

全图 `src` 计数是 `crates/**/src/**/*.rs`（不含 `target`）；`tests` 计数是 `crates/**/tests/**/*.rs` 文件数。`shipped_cross_layer_edges = 162`，`upward_shipped_edges = 0`；该结论基于 `scripts/check-architecture-deps.sh` 的层表镜像，不替代真实编译依赖解析。

已执行且通过的基线检查：

```text
./scripts/check-architecture-deps.sh   -> PASS (no new forbidden edges)
./scripts/check-gate-parity.sh         -> ok: 29 gates, every one says where it runs; 41 packages, the same set CI lints
./scripts/gate.sh --list               -> 29 gates
```

完整 gate、GPU/设备测试和所有 cross-target 编译不在本 Phase 0 静态审计中声称已运行。

## 问题清单（按阶段归档）

### Phase 1 — Repository Governance

1. **GOV-01：仓库元数据仍有 4 个错误 source URL，README 有 1 个错误徽章链接。** 根 `Cargo.toml:115` 是 `https://gitee.com/floem/floem`；`crates/core/floom-signal/Cargo.toml:5`、`crates/ecosystem/floom-ui/Cargo.toml:44`、`crates/ecosystem/plugins/Cargo.toml:17` 是 `https://github.com/lapce/floom`；`README.md:72` 的 Lapdev 徽章链接为 `https://ws.lap.dev/#https://github.com/lapce/floom`。目标源应为 `https://github.com/ShuttleSpace/floom`。`CHANGELOG.md` 里的上游/历史 PR 链接是历史证据，不做批量替换。
2. **GOV-02：层级说明不是单一事实来源。** `AGENTS.md:18` 写 “Seven layers”，但 `docs/architecture.md` 和 `scripts/check-architecture-deps.sh` 已有 L0–L9；`docs/workspace-conventions.md` 仍使用 `foundation/runtime/scene/layout/text/framework/tooling/legacy` 等不存在的目录，并描述已不存在的 quarantine layout；`docs/architecture.md` 还把 `floom-focus` 写成 L5 crate，但该目录不存在、gate 输出为 `SKIP layer check floom_focus: not in workspace yet`。需要对齐文档和实现，不合并 crate。
3. **GOV-03：root gate 的 package 列表与 root workspace 不一致，且 parity 脚本不验证真实 CI 覆盖。** 当前 `scripts/gate-ci-map.txt` 宣称 29 gates/41 packages；root `cargo metadata` 有 50 members，差 9 个：`floom-persistence` 和 8 个 examples（`floom-android-example`, `floom-macos`, `floom-native-plugin`, `floom-ohos`, `floom-probe`, `floom-showcase`, `floom-window`, `floom-window-software`）。需要区分“lint/test 主集合”与“examples 可执行矩阵”，并让 CI 声明和实际 workflow job 名称可验证；独立 workspace 的 CI 覆盖和 gate 边界必须显式记录，而不是只比较字符串列表。
4. **GOV-04：独立 Workspace 的检查矩阵尚不完整。** `ci-core.yml` 的 fmt 遍历 `crates/ecosystem/*/Cargo.toml`，`ci-plugins.yml` 的 `ecosystem-check` 跑每个 satellite tests，但 architecture gate 只加载 plugins（第二个 workspace），设计系统/编辑器主要依靠各自 workspace 测试；文档声称的 CI job 名和真实 workflow job 名也需要一致性审计。

### Phase 2 — Architecture Audit

5. **ARCH-01：全部 shipped 边无向上依赖；含 dev-deps 的 SCC 是两个测试期组件环。** 证据为 `docs/audits/2026-12-workspace-graph.json` 的 `metrics.sccs_shipped`（空）与 `metrics.sccs_all`（两个 root SCC）。这不自动构成缺陷，但应保留为分类证据；若要改变层边界或 testkit 依赖，必须先写 ADR，不能只改层表。
6. **ARCH-02：陈旧架构陈述和重复/空声明需要逐项审计。** 包括 `workspace-conventions.md` 的目录/Legacy 描述、`docs/architecture.md` 的 `floom-focus` 声明、以及 `docs/developer-experience.md`/`docs/ai-first.md` 中对旧工具、旧协议和 CI 覆盖的描述；在没有源码证据前只登记，不删除实现或合并 crate。

### Phase 3 — Agent Governance

7. **AGENT-01：现有 skill 只覆盖 CLI 操作与验证预算，缺分层工程 skill。** 现有生产 skill 有 `crates/app/floom-cli/skills/floom/SKILL.md`、`crates/ecosystem/floom-ui/.agents/floom-ui/skills/SKILL.md`、`.pi/skills/verification-budget/SKILL.md`；没有面向架构/平台/组件/渲染/devtools 的前置读取 skill 树，也没有 Rustdoc example 的 CI 例子门禁。Phase 3 需从 Tessera 吸收规则并映射到本仓脚本，不复制一套重复的系统。

### Phase 4 — Standalone DevTools（后续阶段，当前只记录基线）

8. **DEVTOOLS-01：现有 devtools 是“应用内检查器 + 版本化 inspector DTO”路线，不是独立 web 前端。** `floom-inspector` 提供协议 DTO/校验，`floom-devtools` 是 headless 检查器和应用内面板；本基线没有发现可直接复用的独立 Host Adapter、独立 Transport 或 web UI。Phase 4 必须复用 `floom-inspector` 与现有 drive/session 通道，按可选依赖实现；当前 Phase 0 不新增任何产品依赖。

### Phase 5 — Component Gallery（后续阶段，当前只记录基线）

9. **GALLERY-01：已有 showcase `/gallery` 路由和 `floom-ui` 设计系统 gallery，但没有满足 spec 的实时预览/属性编辑/PNG 导出/Golden 回归闭环。** 现有 gallery 是 showcase 路由（`examples/floom-showcase/src/gallery/`）与卫星设计系统测试/页面；Phase 5 要基于真实组件和 Preview Host 建独立 opt-in crate，不把展示用页面误报为已完成。

## 未验证与剩余风险

- 本报告没有执行完整 `./scripts/gate.sh`，因此不是全门禁绿色声明；Phase 1 改动后将以完整 gate 和新增门禁的失败注入作为验证证据。
- 没有运行设备/GPU/Windows/Android/iOS/OHOS 真机测试；跨平台声明仍以对应 CI/cross-check 和 ledger 状态为准。
- 依赖图只解析 workspace manifest 的本地边，不能替代许可证合规或实际最终二进制依赖图。
- 上述问题已登记为后续阶段输入；本文件不把 Phase 1–5 的任何目标标成已完成。
