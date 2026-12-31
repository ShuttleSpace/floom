# BLD-01 Stage 4 Residual Verification and Owner Evidence Acceptance

| 项 | 值 |
|---|---|
| 文档 | BLD-01 Stage 4 Residual Verification & Owner Evidence Acceptance |
| 日期 | 2026-12-31 |
| 记录基线 HEAD | `6d8e736f5690676fe8f35d00fcf933bba10eb815` |
| 分支 | `main` |
| 记录性质 | 新建立的 Stage 4 仓库治理记录；不伪造历史文件或历史提交 |
| V1 状态 | **VERIFIED / ACCEPTED / CLOSED**（仅限 UI Offline Resolution） |
| V2 状态 | **VERIFIED / ACCEPTED / CLOSED**（仅限 manifest 生成、checker 调用、成功路径与失败阻断路径） |
| 未验证事项 | Generated App Full Build / Generated App Runtime / Full CI：**NOT VERIFIED** |
| BLD-01 Overall | **OPEN**（本记录不代表 Final Closeout Approval） |
| 关联记录 | [ADR-02](adr/ADR-02-build-workspace-and-lock-governance.md)、[BLD-01 Scope & Owner Decision](bld-01-scope-and-owner-decision.md)、[BLD-01 Final Closeout Review](bld-01-final-closeout-review.md) |

> 本记录用于解决 [BLD-01 Final Closeout Review](bld-01-final-closeout-review.md) 中的 C-01 记录缺口：将本次对话中提供的 Stage 4 执行报告与 Owner 验收决定正式落档，同时保留“此前仓库中并不存在该历史文件/提交”的事实。本记录不构成 Product Implementation Approval，也不构成 BLD-01 Final Closeout Approval。

## 1. 证据来源与记录边界

| 证据层 | 来源 | 仓库历史状态 |
|---|---|---|
| Residual Verification 执行报告 | 2026-12-31 本次会话中的 Stage 4 Residual Verification 执行报告 | 此前仓库中不存在对应的历史报告文件或提交 |
| Owner Evidence Acceptance | 2026-12-31 本次会话中 Owner 对 V1、V2 验收范围与决定的确认 | 此前仓库中不存在对应的历史验收文件或提交 |
| 本治理记录 | 本次新增的 `docs/architecture-2.0/bld-01-stage-4-residual-verification-and-owner-acceptance.md` | 新记录；不作为既有历史证据引用 |

上述执行报告在隔离临时 worktree、独立临时 `CARGO_HOME`、独立临时 target 目录和临时生成应用目录中完成，验证后已清理临时目录；未修改主仓库源码、Cargo 配置、Cargo.lock、CI、gate 或脚本。

## 2. V1 — UI Offline Resolution

### 2.1 验证条件

- 在独立临时 `CARGO_HOME` 中执行，不依赖或覆盖主仓库现有 lock；
- 使用 Cargo `1.99.1`；
- 使用包含已提交 Editor lock 变化的基线：`6d8e736f5690676fe8f35d00fcf933bba10eb815`；
- 验证对象为 UI workspace 的离线依赖解析与 lock 一致性。

### 2.2 执行结果

1. `cargo fetch --locked`：在独立临时缓存中成功（此前一次 120 秒 index 超时后重试成功）。
2. `cargo metadata --offline --locked`：成功，返回 **133 packages / 9 workspace members**。
3. UI `Cargo.lock`：验证前后保持 133 packages，未发生需要修改 lock 的变化。
4. 原始 `crates/ecosystem/floom-ui/Cargo.toml` 与 `crates/ecosystem/floom-ui/Cargo.lock`：未改变；未提交或覆盖任何 UI 配置、lock 或源码。
5. 仅出现未使用的 vendor patch 警告，不影响离线解析成功。

### 2.3 结论

**V1 UI Offline Resolution：VERIFIED / ACCEPTED / CLOSED。**

验收范围仅限 UI workspace 的离线依赖解析与 `--locked` 一致性；不表示执行了完整 UI 构建、测试或运行时验证。

## 3. V2 — Real TSX Manifest Generation and Patch Parity

### 3.1 验证条件

- 在隔离临时 worktree、临时缓存和临时生成目录中执行；
- 从基线 `6d8e736f5690676fe8f35d00fcf933bba10eb815` 离线构建 `floom-cli` 的 `floom` binary，构建成功（记录耗时约 1.53 秒）；
- 真实执行 TSX 应用的 manifest 生成入口，而非仅调用静态 checker。

### 3.2 执行结果

1. 构建 `floom-cli`，获得可执行的 `floom` binary。
2. 创建最小 TSX 输入应用，并实际执行：

   `floom run <临时应用目录>/app.tsx --build-only --no-artifacts --floom-path <临时 worktree>`

3. 实际生成以下文件：
   - `Cargo.toml`
   - `build.rs`
   - `src/main.rs`
   - `tsconfig.json`
   - 生成型 manifest：`.floom/run/Cargo.toml`
4. 生成完成后实际调用正式 parity 检查器；隔离环境中的 Cargo shim 记录了调用：

   `python3 <临时 worktree>/scripts/check-patch-parity.py --root-manifest <临时 worktree>/Cargo.toml --generated-manifest <临时应用目录>/.floom/run/Cargo.toml --skip-workspaces`

   直接执行同一检查器返回成功，输出包含：

   `ok: patch parity matches root across root, generated`（并报告 `3 declaration(s)`）

5. **成功路径**：真实生成流程完成，生成 manifest 与 root 的 patch 声明 parity 检查通过。
6. **失败路径**：将生成 manifest 的 patch 目标路径指向不存在的路径后重新执行生成，CLI 返回退出码 `1`，错误以 `error: generated TSX manifest failed patch parity check` 开头，并包含 `FAIL patch-parity: root: identity`；随后未调用 Cargo，生成/后续构建被阻断。

### 3.3 结论

**V2 Real TSX Manifest Generation and Patch Parity：VERIFIED / ACCEPTED / CLOSED。**

验收范围仅限：

- 实际 manifest 生成；
- checker 的实际调用；
- 成功路径；
- 失败阻断路径。

验证过程中使用临时 Cargo shim 拦截了生成应用的 Cargo 构建（退出码 `42`），因此未执行生成应用的完整编译或运行。

## 4. 未验证事项

以下事项明确保持未验证状态，不得从 V1/V2 验收推断为已通过：

| 事项 | 状态 |
|---|---|
| Generated App Full Build | **NOT VERIFIED** |
| Generated App Runtime | **NOT VERIFIED** |
| Full CI | **NOT VERIFIED** |

## 5. Owner Evidence Acceptance

Owner 于 2026-12-31 本次会话中接受 Stage 4 Residual Verification 证据，验收范围与决定如下：

- 接受 V1 UI Offline Resolution：**VERIFIED / ACCEPTED / CLOSED**，范围限于 UI Offline Resolution；
- 接受 V2 Real TSX Manifest Generation and Patch Parity：**VERIFIED / ACCEPTED / CLOSED**，范围仅限实际 manifest 生成、checker 调用、成功路径和失败阻断路径；
- 明确保留 Generated App Full Build、Generated App Runtime、Full CI 为 **NOT VERIFIED**；
- 本验收仅属于 **Evidence Acceptance**，不构成 Product Implementation Approval，也不构成 BLD-01 Final Closeout Approval；
- BLD-01 Overall 保持 **OPEN**，等待 Owner Final Closeout Review 与明确关闭决定。

## 6. 与历史记录的关系

- [ADR-02](adr/ADR-02-build-workspace-and-lock-governance.md) 的既有审批结论保持不变；
- [BLD-01 Scope & Owner Decision](bld-01-scope-and-owner-decision.md) 中 Stage 3 **PARTIALLY COMPLETED** 与当时 V1/V2 **NOT VERIFIED** 的历史记录保持不变；
- 本记录作为后续 Stage 4 记录说明上述限制的最终验收结果，不修改历史文档；
- [BLD-01 Final Closeout Review](bld-01-final-closeout-review.md) 的 C-01 通过引用本记录得到解决，但最终关闭仍由 Owner 决定。
