# M-01-AGENT-RECOVERY-DIAG-01 / Stage 2 — Minimal Dependency Recovery Proposal

本文件只提出方案，**未执行任何安装、更新、链接重建**。
执行需 Owner 单独授权。

## 1. 损坏性质判定

诊断证据（runtime-diagnosis.md §2–§4）指向单一结论：

| 事实 | 状态 |
| --- | --- |
| `openai@7.59.0` 包内容仍在 `store/v11/files` | 是（4069 个内容摘要，缺失 0） |
| `store/v11/links/@/openai/7.59.0/` 目录 | **不存在** |
| `pi-ai/node_modules/openai` 符号链接 | 悬空（TARGET_MISSING） |
| `global/v11/3e4f.../node_modules/.pnpm/node_modules/openai` 符号链接 | 悬空 |
| `pi` / `pi-ai` / `pi-subagents` 版本 | 均正确（1.12.0 / 1.12.0 / 0.91.0） |
| `pnpm-lock.yaml` 解析 | `openai 7.59.0`（与 pi-ai 声明一致） |

⇒ 属于**第 2 类：独立损坏的 pnpm 包链接**。
不是 Pi 安装不完整，不需要换版本，也不需要替换依赖。

旁证：`store/v11/links/@/openai/` 目录 mtime 为 2026-12-31 16:16，
`store/v11/files/00`、`files/01` 分片 mtime 为 2026-12-28 18:54 之后。
与「执行过 store prune 类清理，清掉了若干 `links/` 索引条目，但保留 `files/` 内容」一致。
（推断，非直接日志证据。）

## 2. 方案比较

### 方案 A（推荐）— 在既有全局安装组内离线重建链接

作用范围：仅 pnpm 全局安装组的 `node_modules` 与 `store/v11/links/@/openai/7.59.0`。

```bash
G=/Users/humphrey/Library/pnpm/global/v11/3e4f681e4af26a3bf5583e3865fa297abc1ef119a9939791bfbe1196e3748496
cd "$G"
pnpm install --offline --frozen-lockfile
```

- 版本变化：无。`pnpm-lock.yaml` 中 `openai@7.59.0`、`@earendil-works/pi-coding-agent@1.12.0` 已固定，
  `--frozen-lockfile` 禁止改写 lockfile。
- 联网：不需要（`--offline`；包内容已在 store 中验证完整）。
- 影响其他 Pi 包：理论上重新链接整个 importer，但解析结果不变，等于重建同一棵树。
- 影响模型认证：不触碰 `~/.pi/agent/auth.json`、`~/.pi/agent/settings.json`。
- 影响 pi-subagents：不触碰 `~/.pi/agent/npm/node_modules/pi-subagents`（属于 Pi extension 目录，不在该安装组内）。
- 未验证点：pnpm 12.25.1 在 `--offline` 下是否仍要求解析 registry metadata。
  **执行前无法确认**；若失败会以 `ERR_PNPM_NO_OFFLINE_META` 类错误退出且不改动树。

### 方案 B — 同版本重装（回退方案）

```bash
pnpm add -g @earendil-works/pi-coding-agent@1.12.0
```

- 精确版本 1.12.0，不引入升级。
- 可能需要联网（registry metadata / 若 store 内容被清理）。
- 会重建该全局安装组，影响面大于方案 A。
- 仅在方案 A 失败时使用。

### 方案 C（不推荐）— 用 `openai@7.82.1` 顶替

`store/v11/links/@/openai/` 下现存的 `7.82.1` 是**不同版本**。
用它替换会改变 pi-ai 的运行时依赖图，违反「不得自行选择不同版本替代原有精确依赖」。
**排除。**

### 方案 D（不推荐）— 手工重建 symlink

诊断阶段已确认可以算出正确目标路径，但手工创建 symlink 会绕过 pnpm 的链接索引一致性，
下次 `pnpm install` 可能再次失效，且无法自证 store 内容与 lockfile 的对应关系。
**排除**，除非 Owner 明确只求临时可用。

## 3. 执行前必须确认的保护措施

1. **禁止**运行 `pnpm store prune`（会真正删除 `files/` 中 `openai@7.59.0` 的唯一副本）。
2. 执行前记录 `pnpm-lock.yaml` 与 `~/.pi/agent/settings.json` 的 SHA-256，执行后比对，证明未被改写。
3. 执行后确认 `pi --version` 仍为 `1.12.0`，`pi-subagents` 仍为 `0.91.0`。

## 4. 回滚

方案 A 失败时无需回滚（`--offline --frozen-lockfile` 失败不产生部分写入；
若产生，删除 `$G/node_modules` 后按方案 B 重装即可恢复）。
方案 B 的回滚为再次执行 `pnpm add -g @earendil-works/pi-coding-agent@1.12.0`。
`~/.pi/agent` 配置目录全程不被触碰，因此认证与设置无需回滚。

## 5. 与 Extension 冲突的关系

恢复 `openai` 链接**不会**消除以下错误（独立缺陷）：

```
Tool "subagent_steer" conflicts with .../pi-subagents/bundle/index.js
Tool "subagent_wait"  conflicts with .../pi-subagents/bundle/index.js
```

该冲突需另行决策，见 owner-approval-required.md §2。
