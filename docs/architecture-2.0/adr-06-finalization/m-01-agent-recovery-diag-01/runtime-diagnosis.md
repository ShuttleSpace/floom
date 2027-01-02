# M-01-AGENT-RECOVERY-DIAG-01 / Stage 1 — Pi Subagent Runtime Diagnosis

只读诊断。未安装、未更新、未修改 store、未重建链接。
诊断时间：2027-01-02 16:36–16:43 (Asia/Shanghai)。

## 1. 运行环境

| 项 | 值 | 证据 |
| --- | --- | --- |
| Pi 版本 | 1.12.0 | `pi --version`（Extension 错误不影响版本输出） |
| Pi 可执行 | `/Users/humphrey/Library/pnpm/bin/pi`（pnpm shim） | `which pi` |
| Node.js | v24.22.0 | `node -v` |
| npm | 11.19.1 | `npm -v` |
| pnpm | 12.25.1 | `pnpm -v` |
| pnpm 全局根 | `/Users/humphrey/Library/pnpm/global/v11` | `pnpm root -g` |
| pnpm store | `/Users/humphrey/Library/pnpm/store/v11`（`files/` 约 3.4G + `index.db`） | 目录检查 |

全局安装组：

```
/Users/humphrey/Library/pnpm/global/v11/3e4f681e4af26a3bf5583e3865fa297abc1ef119a9939791bfbe1196e3748496
  -> 9836-18f565540ce913e8-0
```

其 `package.json`：

```json
{ "dependencies": { "@earendil-works/pi-coding-agent": "^1.12.0" } }
```

`pnpm-lock.yaml` importer 解析为 `1.12.0(@smithy/signature-v4@5.7.6)(google-auth-library@10.9.1)(ws@8.23.4)`。

## 2. 失败点定位

pi-ai 实际安装目录：

```
/Users/humphrey/Library/pnpm/store/v11/links/@earendil-works/pi-ai/1.12.0/
  6d0e49067112196d30c320db68222ce5f8659fb712cd50786c13b993e56ab608/node_modules/@earendil-works/pi-ai
```

`@earendil-works/pi-ai/package.json` 声明 `dependencies.openai = "7.59.0"`；
全局 `pnpm-lock.yaml` 第 391 行 `openai@7.59.0:` 解析为
`integrity: sha512-wPYKJkLPFEdNJ2tThSg4jE1Ptsv4X3u8g8LIvu0Qz/UIhsKeCzl73rl48PtQsDVrJL/ku0liXOsbyd2TsRsPJw==`。

实际存在两个**悬空符号链接**，指向同一缺失目标：

```
pi-ai/node_modules/openai
  -> ../../../../../@/openai/7.59.0/ce2a44c17006c54b403184842839762f4f6f066eb46370eb31b92cde6c4b96bf/node_modules/openai
global/v11/3e4f.../node_modules/.pnpm/node_modules/openai
  -> ../../../../../../store/v11/links/@/openai/7.59.0/ce2a44c17006c54b403184842839762f4f6f066eb46370eb31b92cde6c4b96bf/node_modules/openai
```

目标目录 `store/v11/links/@/openai/7.59.0/` **不存在**；
`store/v11/links/@/openai/` 下当前只有 `7.82.1`（不同版本）。

运行时证据（在 pi-ai 实际目录内执行模块解析）：

```
IMPORT_FAIL ERR_MODULE_NOT_FOUND
Cannot find package 'openai' imported from
.../pi-ai/dist/api/openai-completions.js
```

这是 Subagent 启动失败的**直接原因**：subagent runner 需要加载 pi-ai，
pi-ai 在加载 API 实现时立即 import `openai`，解析失败即抛错，
子进程在任何 Agent 逻辑执行前退出
（artifacts: `.../subagent-artifacts/7e613314-..._provider-scout_0_output.md` = "Subagent run failed before producing output"）。

## 3. 五层事实必须区分

| 层次 | 值 / 状态 | 依据 |
| --- | --- | --- |
| package.json 声明版本 | `openai 7.59.0` | pi-ai/package.json |
| lockfile 解析版本 | `7.59.0` | 全局 pnpm-lock.yaml 第 391 行 |
| 实际安装版本 | **无**（链接悬空） | 悬空 symlink 检查 |
| symlink 指向 | `.../@/openai/7.59.0/ce2a44.../node_modules/openai`（TARGET_MISSING） | `readlink` + `ls -d` |
| Node.js import 结果 | 失败 `ERR_MODULE_NOT_FOUND` | 实地 import 测试 |

**结论**：损坏的是 pnpm 的 `links/` 索引条目，**不是**包内容。
不能因为 store 中另有 `7.82.1` 就认为可替代 `7.59.0`——版本不同，替换会改变 Pi 运行时依赖图。

## 4. 包内容仍在 store（离线恢复可行性证据）

`store/v11/index.db` 表 `package_index(key TEXT PRIMARY KEY, data BLOB, WITHOUT ROWID)` 中存在键：

```
sha512-wPYKJkLPFEdNJ2tThSg4jE1Ptsv4X3u8g8LIvu0Qz/UIhsKeCzl73rl48PtQsDVrJL/ku0liXOsbyd2TsRsPJw==<TAB>openai@7.59.0
```

导出该键的 blob（1,507,061 字节的 hex），提取其中全部 128 位内容摘要并逐个检查
`store/v11/files/<first2>/<rest>`：

```
digests_found 4069
missing 0
```

即 `openai@7.59.0` 的**每一个文件**都仍在 `store/v11/files` 中。
恢复只需重建 `links/` 条目，不需要联网。

风险提示：该内容可被 `pnpm store prune` / GC 清除；在恢复动作执行前不得运行 prune 类命令。

## 5. 第二个独立缺陷：Extension 工具名冲突

`pi --help` 与 `pi --version` 均先输出两条错误（可重复、与 openai 无关）：

```
Error: Failed to load extension
  "/Users/humphrey/.pi/agent/npm/node_modules/pi-agent-suite/extensions/run-subagent/index.ts":
  Tool "subagent_steer" conflicts with
  /Users/humphrey/.pi/agent/npm/node_modules/pi-subagents/bundle/index.js
Error: ... Tool "subagent_wait" conflicts with ... pi-subagents/bundle/index.js
```

- `pi-agent-suite` 的 `run-subagent` 扩展注册 `subagent_start / subagent_query / subagent_steer / subagent_wait`。
- `pi-subagents`（0.91.0）注册同名工具。
- 二者同时出现在 `~/.pi/agent/settings.json` 的 `packages` 列表中。
- 影响：该扩展**整块加载失败**（不会只丢两个工具）；pi 主进程仍可启动。
- 与 openai 悬空链接是**两个独立缺陷**，仅修 openai 不会消除此错误，反之亦然。

## 6. 阶段结论

1. Subagent 启动失败的可判定根因：`openai@7.59.0` 的 pnpm `links/` 条目被清除 → 悬空 symlink → `ERR_MODULE_NOT_FOUND`。
2. 包内容完整保留在 store，存在**离线**恢复路径（见 dependency-recovery-proposal.md）。
3. 另有一个独立的 Extension 工具名冲突，需单独决策（见 owner-approval-required.md）。
4. 本阶段全部命令只读；未安装、未更新、未改动 store、未重建 symlink、未修改 Pi 配置。
