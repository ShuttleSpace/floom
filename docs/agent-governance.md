<!-- SPDX-License-Identifier: MIT -->
<!-- SPDX-FileCopyrightText: The Floem Authors -->
# Agent governance

这份约定把“Agent 能可靠维护”落成可执行的流程与门禁，而不是只写在提示词里。

## 1. 动手前读取

任何任务开始前按顺序读取：

1. [`AGENTS.md`](../AGENTS.md) 的约束与门禁。
2. [`docs/vision.md`](vision.md) 与 [`docs/progress.md`](progress.md) 的当前状态。
3. 与任务相关的系统文档：架构看 [`architecture.md`](architecture.md)，平台看 [`platforms.md`](platforms.md) 与 [`gates/`](gates/) ，测试预算看 `.pi/skills/verification-budget/SKILL.md`。
4. 不重复造第二份规范；发现文档冲突时以可执行脚本和现有证据为准，并修掉过时的一方。

## 2. 真实生产路径测试

测试必须经过用户会走的生产入口，而不是测试专用的影子实现：

- 宿主路径走 `WidgetHost` / `AppRunner` / `floom` facade，例如 `crates/app/floom-app/tests/` 与 `crates/app/floom/tests/`。
- 驱动路径走 `floom drive` 协议或 `floom verify --host`，不要只测内部 helper。
- 像素与语义基准复用 `floom-testkit`、`floom-snapshot` 的现有入口；发现重复实现先记录，不直接删除。

## 3. Rustdoc Examples

公开入口至少有一个可编译的 Rustdoc example；`scripts/check-rustdoc-examples.sh` 用 `--all-features` 编译 facade 的全部文档测试，防止被 feature 门挡住的示例腐烂。文档门 `doc` 仍运行默认 feature 的 `cargo test --doc`。

## 4. 设计系统边界

`crates/ecosystem/floom-ui` 是独立 workspace。设计系统 crate 的普通/构建依赖只能落在公开的 core、scene、style、text、widgets、design、composites 与同层主题 crate；不得依赖渲染后端、平台适配器、`floom-app`、snapshot/testkit/devtools/accuracy 工具。测试依赖不受此限制。

`scripts/check-dependency-policy.py` 同时检查：

- `floom` facade 的 `default = []`；
- 默认依赖图里没有 devtools、hot-reload、snapshot、testkit、accuracy、mcp、cli 或具体渲染/平台后端；`floom-inspector` 作为既有公开协议保留例外；
- 三个设计系统 kit 仍建立在 `floom-design` 与 `floom-ui-composites` 之上。

## 5. 自动门禁

| gate | 脚本 | 检查什么 |
| --- | --- | --- |
| `governance` | `scripts/check-workspace-governance.py` | 四个 workspace 的 repository、MIT license、包覆盖和卫星 CI |
| `dependencies` | `scripts/check-dependency-policy.py` | 默认应用依赖与设计系统边界 |
| `rustdoc-examples` | `scripts/check-rustdoc-examples.sh` | facade 全 feature 的 Rustdoc 示例编译 |
| `platform-evidence` | `scripts/check-platform-evidence.py` | 六份平台账本的 1..8 项、状态取值、非空证据 |
| `tests-assert` | `scripts/check-test-assertions.sh` | 每个集成测试有断言或声明 compile-only |

每条新门禁都必须能变红：在提交证据里记录一次针对性的失败变异与恢复后的通过。
