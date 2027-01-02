# M-01-AGENT-RECOVERY-DIAG-01 / Stage 5 — Owner Approval Required

本任务为**只读诊断**。以下所有动作均未执行，需 Owner 逐项单独授权。

## 1. 授权项 A — 恢复 `openai@7.59.0` pnpm 链接（阻塞 Subagent 运行）

**证据**：runtime-diagnosis.md §2–§4；dependency-recovery-proposal.md §1–§2。

**待批动作**（方案 A，推荐）：

```bash
G=/Users/humphrey/Library/pnpm/global/v11/3e4f681e4af26a3bf5583e3865fa297abc1ef119a9939791bfbe1196e3748496
cd "$G" && pnpm install --offline --frozen-lockfile
```

| 影响面 | 结论 |
| --- | --- |
| 修改哪些全局目录 | 仅该 pnpm 全局安装组的 `node_modules`，以及 `store/v11/links/@/openai/7.59.0/` |
| 是否影响其他 Pi 包 | 重新链接同一 importer，解析结果不变 |
| 是否影响模型认证配置 | 否（不触碰 `~/.pi/agent/auth.json`、`settings.json`） |
| 是否改变 Pi / pi-subagents 版本 | 否（`--frozen-lockfile`，1.12.0 / 0.91.0 不变） |
| 是否需要联网 | 否（包内容已验证在 store 中完整，缺失 0） |
| 恢复成功验证 | recovery-validation-plan.md L0–L8 全部通过 |
| 回滚 | 方案 A 失败不产生部分写入；兜底为方案 B 同版本重装 |

**风险**：执行 `pnpm install` 前**绝对禁止**运行 `pnpm store prune`，否则会删除 store 中 `openai@7.59.0` 的唯一副本。

> 未核实点：pnpm 12.25.1 在 `--offline` 下是否仍要求 registry metadata。若失败，命令以离线元数据类错误退出且不改树，届时需 Owner 批准方案 B（联网同版本重装）。

## 2. 授权项 B — 解决 Extension 工具名冲突（独立缺陷）

**证据**：runtime-diagnosis.md §5。

```
Tool "subagent_steer" conflicts with .../pi-subagents/bundle/index.js
Tool "subagent_wait"  conflicts with .../pi-subagents/bundle/index.js
```

`~/.pi/agent/settings.json` 的 `packages` 同时启用 `npm:pi-subagents` 与 `npm:pi-agent-suite`，
后者的 `run-subagent` 扩展注册了与前者同名的工具，导致该扩展整块加载失败。

可选方向（**均需 Owner 决策，本轮不执行**）：

| 选项 | 内容 | 代价 |
| --- | --- | --- |
| B1 | 从 `packages` 移除 `npm:pi-agent-suite` | 失去该包其它扩展能力 |
| B2 | 从 `packages` 移除 `npm:pi-subagents` | 失去 Subagent / workflow 能力，M-01 无法进行 |
| B3 | 保留冲突，接受 `pi-agent-suite` 的 run-subagent 扩展不可用 | 每次启动打印两条错误；需确认该扩展不是必需路径 |

**推荐 B3 先行验证**：若修复 openai 后 Subagent 可用，则冲突只是噪声，不阻塞 M-01；
若 M-01 依赖 `pi-agent-suite` 的 `subagent_*` 工具，则需要 B1/B2。
建议在授权项 A 恢复后先按 L4/L5 实测，再决定 B 的方向。

> 注意：修改 `settings.json` 属于修改 Pi 全局配置，本任务明确禁止，需单独授权。

## 3. 授权项 C — Agent 文件位置（可选项，非阻塞）

**证据**：agent-discovery-diagnosis.md §2–§3。

`pi-subagents 0.91.0` 的用户级扫描集合同时包含 `~/.pi/agent/agents`（`userDirOld`）
与 `~/.agents`（`userDirNew`），因此五个自定义 Agent 现位于 `/Users/humphrey/.agents/`
**已在扫描范围内**，无需移动即可被发现。

若 Owner 更希望使用文档中的标准路径 `~/.pi/agent/agents/`，需授权一次文件移动，
并确保**不两处并存**（同名重复会导致优先级歧义）。

**当前建议：不移动。**

## 4. 待恢复后核实的事项（不需要预先授权，只读）

1. `~/.agents/AGENTS.md` 是否被误判为 Agent 定义（缺少 frontmatter）。
   若确认产生无效条目，可考虑在 `settings.json` 配置 `subagents.agentExcludeDirs`——属配置修改，需另行授权。
2. `subagent_agents` 是否列出 5 个自定义 Agent（L4）。
3. 子 Agent 的模型/认证是否能解析（L8）。**不得**为通过此项修改任何 API Key。

## 5. 本轮明确未做的事

- 未执行 npm / pnpm / bun install 或 update。
- 未修改或删除 pnpm store 内容。
- 未手工替换或重建任何 symlink。
- 未修改 Pi 全局配置（`~/.pi/agent/settings.json` 未改动）。
- 未移动或覆盖任何 Agent 文件。
- 未升级 Pi 或 pi-subagents。
- 未修改 Floom 仓库源码、矩阵或治理文件（仅新增本诊断目录）。
- 未修改任何模型认证或 API Key。
- 未执行 Git commit / push。

## 6. 请求的授权决定

1. 是否批准**授权项 A**（离线重建 `openai@7.59.0` 链接）？
2. 是否批准在 A 完成后按 L0–L8 执行验证？
3. **授权项 B** 先取 B3（暂不处理冲突）是否可接受，待 L4/L5 实测后再定？
4. **授权项 C** 是否维持现状（Agent 文件留在 `~/.agents/`）？
