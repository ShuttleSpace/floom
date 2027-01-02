# M-01-AGENT-RECOVERY-DIAG-01 / Stage 3 — Agent Discovery Diagnosis

只读检查。未移动、未复制、未覆盖任何 Agent 文件，未修改 Pi 配置。

## 1. 配置项现状

| 项 | 值 | 证据 |
| --- | --- | --- |
| `PI_CODING_AGENT_DIR` | 未设置 | 环境变量检查 |
| `--agent-dir` | 未使用 | `pi --help` 第 33 行说明其语义 |
| `settings.json` 的 `subagents` 键 | 不存在 | `~/.pi/agent/settings.json` |
| `settings.json` 的 `agentDir` | 未设置 | 同上 |
| 默认配置目录 | `~/.pi/agent` | `pi --help` 第 190 行 |

`~/.pi/agent/settings.json` 的 `packages` 同时包含 `npm:pi-subagents` 与 `npm:pi-agent-suite`（冲突来源，见 runtime-diagnosis.md §5）。

## 2. pi-subagents 0.91.0 的真实扫描路径

源码 `~/.pi/agent/npm/node_modules/pi-subagents/src/agents/agents.js`：

- 第 2502 行：`const userDirOld = path.join(getAgentDir(), "agents");`
- 第 2504 行：`const userDirNew = path.join(os.homedir(), ".agents");`
- 第 2549 行：

```js
const userDir = process.env.PI_CODING_AGENT_DIR
  ? userDirOld
  : fs.existsSync(userDirNew) ? userDirNew : userDirOld;
```

用户级加载集合（同文件 `buildAgentDiscoverySources`）为：

```js
[...extraUserAgentDirs(), ...userScanDirs.dirs, userDirOld, userDirNew]
```

由此可判定：

- `~/.pi/agent/agents`（`userDirOld`）与 `~/.agents`（`userDirNew`）**两者都会被扫描**，
  与 `PI_CODING_AGENT_DIR` 是否设置无关；该变量只影响"首选目录"的取值。
- 因为 `PI_CODING_AGENT_DIR` 未设置且 `~/.agents` 存在，首选用户目录解析为 `~/.agents`。
- 环境变量 `EXTRA_AGENT_DIRS_ENV`（`extraUserAgentDirs`，第 2316–2324 行）可追加目录，当前未使用。

文档侧一致（`~/.pi/agent/npm/node_modules/pi-subagents/docs/agents.md` 第 23–28 行）：

| 范围 | 目录 |
| --- | --- |
| User | `~/.pi/agent/agents/**/*.md` |
| Project | 项目配置 `agents/**/*.md`（标准 Pi 为 `.pi/agents/**/*.md`） |
| 兼容 | 项目级还会读 legacy `.agents/**/*.md`；同名时项目配置目录优先 |

文件匹配规则（`agents.js` 第 1869 行）：仅 `*.md`，排除 `*.chain.md`。

## 3. 五个自定义 Agent 的实际位置与有效性

位置：`/Users/humphrey/.agents/`（不是 `~/.pi/agent/agents/`；后者**不存在**）。

| Agent | 文件 | frontmatter 关键字段 |
| --- | --- | --- |
| provider-scout | `/Users/humphrey/.agents/provider-scout.md` | tools: read, grep, find, ls, bash；acceptanceRole: read-only |
| record-proposer | `/Users/humphrey/.agents/record-proposer.md` | tools: read, grep, find, ls（无 bash）；read-only |
| evidence-reviewer | `/Users/humphrey/.agents/evidence-reviewer.md` | tools: read, grep, find, ls, bash；read-only |
| matrix-auditor | `/Users/humphrey/.agents/matrix-auditor.md` | tools: read, grep, find, ls, bash；read-only |
| periodic-auditor | `/Users/humphrey/.agents/periodic-auditor.md` | tools: read, grep, find, ls, bash；read-only |

共同字段：`systemPromptMode: replace`、`inheritProjectContext: false`、`inheritSkills: false`、
`defaultContext: fresh`、`acceptanceRole: read-only`。`name` 与文件名一致。

按 §2 的规则，这五个文件**位于被扫描目录内**，因此不需要移动到 `~/.pi/agent/agents/` 才能被发现。
"标准路径"是 `~/.pi/agent/agents/`，但 `.agents` 是同一加载集合中的等价条目，且当前是首选用户目录。

## 4. 未能完成的验证（明确标记）

无法端到端确认 `subagent_agents` 是否列出这五个 Agent，因为 Subagent 运行时被
`openai@7.59.0` 悬空链接阻断（runtime-diagnosis.md §2）。
阶段结论只能到"路径规则成立 + 文件存在 + frontmatter 结构合法"，不能宣称"发现成功"。

## 5. 待恢复后确认的风险点

1. `~/.agents/AGENTS.md` 也位于被扫描目录内且以 `.md` 结尾。若被当作 Agent 定义读取，
   会因缺少 frontmatter 产生诊断噪声或一个无效条目。**未验证**，恢复后需实测确认。
2. `settings.json` 未设置 `subagents.agentScanDirs`、`agentExcludeDirs`，如有需要可在此收敛扫描范围，
   但属于配置修改，本轮不执行。

## 6. 建议（不执行）

- 保持文件在 `/Users/humphrey/.agents/`，或（若 Owner 更希望使用文档中的标准路径）
  由 Owner 授权后移动到 `~/.pi/agent/agents/`；两者都可行，**不要两处并存**以免同名重复。
- 恢复验证完成前，不把 Agent 文件位置判定为 M-01 的阻塞项——真正的阻塞是运行时依赖。
