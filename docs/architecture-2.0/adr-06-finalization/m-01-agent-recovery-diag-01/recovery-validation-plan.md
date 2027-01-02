# M-01-AGENT-RECOVERY-DIAG-01 / Stage 4 — Recovery Validation Plan

分层验证。每一层必须独立取证，**不得**把上一层通过当作下一层通过。
本阶段只定义验证步骤，全部未执行。

## L0 — 恢复前基线（执行恢复动作之前）

| 检查 | 命令 | 期望 |
| --- | --- | --- |
| 记录 lockfile 摘要 | `shasum -a 256 <global>/pnpm-lock.yaml` | 记录值 |
| 记录 settings 摘要 | `shasum -a 256 ~/.pi/agent/settings.json` | 记录值 |
| 确认 store 内容仍在 | `sqlite3 "file:.../index.db?immutable=1" "select count(*) from package_index where key like '%openai@7.59.0';"` | `1`（已实测） |
| 确认禁止动作 | 人为确认未运行 `pnpm store prune` | — |

## L1 — Node 模块解析

```bash
cd <pi-ai 实际目录>
node -e "import('openai').then(m=>console.log('OK', typeof m.default)).catch(e=>console.log('FAIL', e.code))"
```

- 期望：`OK function`
- 失败即停止，后续层无意义。

## L2 — Pi 主进程

```bash
pi --version
pi --help 2>&1 | head -5
```

- 期望：`1.12.0`；无 `ERR_MODULE_NOT_FOUND`。
- 注意：**Extension 冲突错误仍会出现**（独立缺陷，见 §5），不视为本层失败。

## L3 — pi-subagents 扩展加载

```bash
pi --help 2>&1 | grep -c 'pi-subagents'
```

- 期望：不再出现 pi-subagents 自身的加载失败信息。
- 已知残留：`pi-agent-suite` 的 `subagent_steer` / `subagent_wait` 冲突错误。

## L4 — Agent 发现

在 Pi 会话内调用 `subagent_agents`：

- 期望：列出 builtin（scout / researcher / evidence-auditor / worker / reviewer / oracle / delegate）
  与 5 个自定义 Agent：
  - `provider-scout`
  - `record-proposer`
  - `evidence-reviewer`
  - `matrix-auditor`
  - `periodic-auditor`
- 同时检查 `~/.agents/AGENTS.md` 是否被误判为 Agent 定义（agent-discovery-diagnosis.md §5 未验证项）。
- 只列出 builtin = 自定义 Agent 路径或 frontmatter 有问题，需转入文件层排查，不要先怀疑模型。

## L5 — 内置 Agent 最小只读任务

用 builtin `scout` 执行一次只读任务（例如读取
`crates/platform/floom-platform-desktop/src/clipboard.rs` 并回报函数清单）。

- 期望：产出非空结果文本，artifact 文件非 "Subagent run failed before producing output"。
- 这一层验证的是运行时链路（子进程 + 模型 + 工具），与自定义 Agent 无关。

## L6 — 自定义 Agent 独立 fresh Session

用 `provider-scout` 执行同样规模的只读任务。

- 期望：独立 Session 启动、产出结果、`acceptanceRole: read-only` 生效。
- 若 L5 通过而 L6 失败 ⇒ 问题在自定义 Agent 定义层，不在运行时。

## L7 — 并行隔离

同时启动 `evidence-reviewer` 与 `matrix-auditor`。

- 期望：两者并行完成，互不污染上下文与产物路径。
- 检查各自 `defaultContext: fresh` 是否生效（不应继承主会话上下文）。

## L8 — 模型与认证解析

- 期望：子 Agent 的模型/Provider 解析成功，无 401/403、无 "no credentials"。
- 若失败：只报告缺失项，**不得**修改 `auth.json` 或任何 API Key
  （本任务严格禁止）。

## 通过判定

| 层 | 通过条件 | 实测结果（2027-01-02 16:55–17:19） |
| --- | --- | --- |
| L0 | 基线已记录 | **通过** — lockfile `2cda8e21…`、settings `a6d4e0f1…`、auth `44c2f94a…`；store 计数 = 1。三项摘要修复后逐一比对，均未变化 |
| L1 | `import openai` 成功 | **通过** — 全局组 bundle 目录与 `store/v11/links` pi-ai 目录两处均 `openai OK function` |
| L2 | `pi --version` 无模块错误 | **通过** — `1.12.0`，无 `ERR_MODULE_NOT_FOUND`（Extension 冲突错误仍在，属独立缺陷） |
| L3 | pi-subagents 加载无自身错误 | **通过** — 其工具实际可用（`subagent` fan-out 成功）。`pi-agent-suite` 的 `subagent_steer`/`subagent_wait` 冲突仍在，见下文备注 |
| L4 | 5 个自定义 Agent 可见 | **部分验证** — 按名启动 `provider-scout` / `evidence-reviewer` / `matrix-auditor` 三个全部成功；`record-proposer`、`periodic-auditor` 未实测启动 |
| L5 | builtin scout 出结果 | **通过** — 产出「Files Retrieved / Key Code / Architecture」结构化结果，非 "failed before producing output" |
| L6 | provider-scout 出结果 | **通过** — 22.5 KB 级产出，正确报出 `system_read_text`/`system_write_text` 与 `NSPasteboard` |
| L7 | 两个 Agent 并行成功 | **通过** — `evidence-reviewer`（21.2 s）与 `matrix-auditor`（110.7 s）并行完成，产出互不污染 |
| L8 | 子 Agent 模型解析成功 | **通过** — 三个子 Agent 均实际调用模型并返回，无 401/403、无 no-credentials |

**结论：L1–L3、L5–L8 通过，L4 部分验证。Subagent 运行时恢复完成**（L4 剩余两项只是未实测，不是失败）。
主进程启动成功（L2）**不等于** Subagent 验收通过——本次判定依据是 L5/L6/L7 的真实子 Agent 产出。

## 执行记录（授权后）

Owner 授权后实际执行的动作与结果：

1. 第一次 `pnpm install --offline --frozen-lockfile` 建的是**局部** `.pnpm`（`virtualStoreDir: .pnpm`），
   Pi 主进程可用，但子进程经 `NODE_PATH` 走 `store/v11/links`（**全局** virtual store）仍旧悬空 → L1 从该路径 import 失败。
2. 改用配置键 `PNPM_CONFIG_ENABLE_GLOBAL_VIRTUAL_STORE=true pnpm install --offline --frozen-lockfile`，
   `virtualStoreDir` 变为 `../../../../store/v11/links`，`store/v11/links/@/openai/7.59.0` 出现，原悬空链接转为 RESOLVES。
   注意：`--enable-global-virtual-store` **不是** CLI flag（`unexpected argument`），只能用配置键/环境变量。
3. 两次 install 均以 `ERR_PNPM_IGNORED_BUILDS: protobufjs@7.6.6` 结尾（退出码 1），
   但链接已正确建立；该错误属 build-script 审批策略，不影响本次恢复目标。
4. `pi --version` 全程 `1.12.0`；`pi-subagents` `0.91.0`；`pi-ai` `1.12.0`；`openai` `7.59.0`——无版本漂移。

### 残留与已知边界

- `pi-coding-agent` 的 store-links 哈希由 `d3f8ee26…` 变为 `d2d09f6e…`（同版本、重新链接后的新虚拟目录名）。
- 组目录下遗留一个 96 KB 的本地 `.pnpm`（第一次 install 的残留），未被当前布局引用，无功能影响。
- `store/v11/links` 下仍有 5 条与本安装组无关的悬空链接（`@openai/agents-core@0.20.0`、`pi-ai@1.11.0`、`pi-ai@1.10.0`×2、另一 `pi-ai@1.12.0` 变体）。
  它们不在当前活动链路上，**未修复**，属其他项目/历史版本遗留。
- Extension 工具名冲突（授权项 B）按 B3 暂不处理；本轮已证明它不阻塞 Subagent 运行。
