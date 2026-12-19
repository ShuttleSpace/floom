<!-- SPDX-License-Identifier: MIT -->
<!-- SPDX-FileCopyrightText: The Floem Authors -->
# Floom Phase 3 — Agent Governance Report

Date: 2026-12-19. Baseline: Phase 2 commit `59fa2d6f`.

Scope: Phase 3 of the remediation spec — absorb skill pre-read, production-path testing, Rustdoc examples and the design-system boundary into Floom's repository rules and automated gates. Phase 4–5 are not marked complete.

## 审计发现

- `.pi/skills/verification-budget/SKILL.md` 已规定测试预算，但没有要求先读仓库状态与治理规则；`AGENTS.md` 也没有链接统一入口。
- 默认依赖图与设计系统边界此前只有 `crates/app/floom/tests/feature_graph.rs` 的部分覆盖；没有一条门禁同时检查 facade 默认工具泄漏和 `floom-ui` 对后端/工具 crate 的越界依赖。
- 六份平台账本里 `ios.md` 第 7 项缺少独立 Evidence 列，`ohos.md` 第 8 项 Evidence 多了未转义 `|`；`check-gate-paths.sh` 只验路径存在，不验行完整性、状态值或证据列。
- `floom_testing` 缺 `license` 元数据；governance 脚本此前只查 repository 与包覆盖。
- 已有 `doc` gate 只跑默认 feature 的 `cargo test --doc`；facade 的 `devtools`/`mobile` feature 文档示例没有独立全 feature 检查。

## 修改文件

- 治理文档：`AGENTS.md`、`docs/agent-governance.md`、`docs/README.md`、`llms.txt`、`.pi/skills/verification-budget/SKILL.md`。
- 门禁脚本：`scripts/check-dependency-policy.py`、`scripts/check-platform-evidence.py`、`scripts/check-rustdoc-examples.sh`、`scripts/check-workspace-governance.py`。
- 门禁接入：`scripts/gate.sh`、`scripts/gate-ci-map.txt`。
- 元数据与账本修复：`crates/ecosystem/floom-ui/crates/floom-testing/Cargo.toml`、`docs/gates/ios.md`、`docs/gates/ohos.md`。

## 架构变化

- 没有 crate 合并、层级调整或依赖方向变更；没有 ADR。
- 新增三条可执行门禁：`dependencies`、`platform-evidence`、`rustdoc-examples`；`governance` 增加 MIT license 检查。
- 规则只复用现有架构门禁、snapshot/testkit 和 Rustdoc 机制。

## 新增依赖和许可证

无新增 crate/依赖，`Cargo.lock` 不变；所有工作区包统一声明 MIT，包括补齐的 `floom_testing`。

## 执行命令与验证证据

```text
python3 scripts/check-workspace-governance.py
-> ok: 85 packages across 4 workspaces ... 42 root non-example packages ... 3 satellites have MIT metadata and CI coverage

python3 scripts/check-dependency-policy.py
-> ok: default app graph has no tooling or concrete backend; design systems stay within the boundary

python3 scripts/check-platform-evidence.py
-> ok: 6 platform ledgers have items 1..8, documented statuses and non-empty evidence

./scripts/check-rustdoc-examples.sh
-> ok: 9 facade Rustdoc examples passed with --all-features

bash scripts/gate.sh fmt governance dependencies rustdoc-examples platform-evidence gates links tests-assert release parity
-> gate: 10 passed, 0 skipped, 0 failed

cargo test -p floom --test docs_parity --offline --quiet
-> 7 passed, 0 failed
```

门禁可红验证（临时变异后已恢复）：

- `default = ["devtools"]` → `check-dependency-policy.py` exit 1，报告默认 feature 必须为 `[]`。
- 删除 `macos.md` 第 8 行 → `check-platform-evidence.py` exit 1，报告 `missing item(s) [8]`。
- 把 facade 首个文档示例的 `host.frame()` 改名 → `check-rustdoc-examples.sh` exit 1，报告 doctest failed；恢复后 9 个示例通过。

## 性能与体积变化

无运行时热路径变更；仅新增 Python/shell 门禁脚本和文档，未重测应用性能或二进制体积。

## 未验证事项

- 未推送远端，也未触发 GitHub CI；本轮只运行本地门禁与文档测试。
- 没有新增 platform 实测，也没有把 Phase 4/5 的独立 DevTools 与 Gallery 能力标记为完成。

## 剩余风险

- 新门禁的依赖边界目前覆盖默认 facade 图与 `floom-ui` 普通依赖；`plugins`/`floom-editor` 的独立架构仍需各自规则或后续扩展。
- `crates/app/floom/Cargo.toml` 仍保留既有 `floom-inspector` 默认协议依赖，按现状例外记录，未在本阶段迁移。
