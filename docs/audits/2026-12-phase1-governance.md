# Floom Phase 1 — Repository Governance Report

Date: 2026-12-19. Baseline: `a8f9438f` (`docs(audit): capture remediation Phase 0 baseline`).
Scope: Phase 1 of remediation spec; no Phase 2–5 implementation is marked done.

## 修改文件（按类别）

- 仓库元数据：`Cargo.toml`、`crates/core/floom-signal/Cargo.toml`、`crates/ecosystem/floom-ui/Cargo.toml`、`crates/ecosystem/plugins/Cargo.toml`、`crates/ecosystem/floom-editor/Cargo.toml` 及其成员 `Cargo.toml`、`crates/frontend/floom-tsx/Cargo.toml`、`examples/*/Cargo.toml`、`README.md`、`crates/app/floom-cli/src/native_project.rs`。85 个 workspace package 现在统一声明 `https://github.com/ShuttleSpace/floom`；生成 iOS podspec 的 URL 及回归测试同步修正。
- 架构文档与门禁事实：`AGENTS.md`、`docs/architecture.md`、`docs/workspace-conventions.md`、`scripts/audit-workspace-graph.py`、`scripts/check-architecture-deps.sh`。移除不存在的 `floom-focus` 声明，统一为 L0–L9、十个层目录和四个 workspace 布局。
- CI 与门禁覆盖：`.github/workflows/ci-core.yml`、`.github/workflows/ci-plugins.yml`、`scripts/gate.sh`、`scripts/gate-ci-map.txt`、新增 `scripts/check-workspace-governance.py`。`floom-persistence` 进入 root 2.0 包集合；satellite workspace 增加 clippy；governance 成为第 30 个门禁并接入 CI core。
- 独立 workspace 的既有 clippy 清理：`crates/ecosystem/floom-editor`、`crates/ecosystem/floom-ui` 及 `floom-ui-composites`（以 lint 修复为主，行为由现有测试覆盖；`md_progress_linear` 与 `cupertino_progress_linear` 的 `assert!(true)` 占位测试改为真实 adapter 断言）。共 343 个文件，`827 insertions(+), 1296 deletions(-)`。

## 架构变化

无 crate 合并、无层边界重设计、无 ADR 触发项。Phase 1 只把文档、manifest 元数据、package coverage 和现有 CI/gate 声明对齐到已有十层架构。`docs/architecture.md` 删除错误的 separate `floom`/focus 描述；`docs/workspace-conventions.md` 描述当前真实目录。

## 新增依赖和许可证

无新增运行时或开发依赖；`Cargo.lock` 未变化。所有新增检查使用已有 `cargo`/`python3` 标准库。许可证仍为 MIT，无新许可证。

## 执行命令与结果

```text
cargo test --workspace --all-features   (crates/ecosystem/floom-ui)   -> 368 test binaries, 3581 passed, 0 failed
cargo clippy --workspace --all-targets --all-features -- -D warnings (floom-ui) -> PASS
./scripts/check-gate-parity.sh          -> ok: 30 gates, 42 packages, same set CI lints
./scripts/check-workspace-governance.py -> ok: 85 packages, 4 workspaces, 3 satellites CI covered
export PATH=/Users/humphrey/.rustup/toolchains/1.99.1-aarch64-apple-darwin/bin:$PATH; unset RUSTC RUSTDOC
./scripts/gate.sh fmt ecosystem clippy  -> 3 passed, 0 skipped, 0 failed
./scripts/gate.sh governance arch parity -> 3 passed, 0 skipped, 0 failed
```

Failure injection（治理脚本不是恒真）：临时把 root `Cargo.toml` 的 repository 改为旧 `lapce` URL，脚本退出 1 并列出所有受影响 package；恢复后退出 0。该临时修改未进入提交。

## 性能与体积变化

无运行时路径性能改动；无新增默认依赖或 shipped crate。改动以 metadata、文档、CI 和测试/lint 清理为主；未重新测量 release 二进制体积和 GPU/内存基线的百分比变化（Phase 1 不改变 runtime 代码路径）。

## 未验证事项

- 未运行完整 30-gate 矩阵（GPU、设备、cross-target、size/resources、golden 等留到全局收口验证）。
- 未运行真机/模拟器测试；未宣称平台设备行为改变。
- 独立 workspace 的 clippy 清理未改变 API/功能的声明依据是 3581 个现有 floom-ui 测试及 editor test suite；未对每个纯 lint 清理逐文件做运行时差分。

## 剩余风险

- `ci-plugins.yml` 的 satellite lint 与本地 `gate.sh ecosystem` 使用相同命令，但 GitHub Actions 真正远程运行尚未在本机观察（未推送）。
- Phase 2（架构重复实现审计）、Phase 3（Agent Governance）、Phase 4（Standalone DevTools）和 Phase 5（Component Gallery）尚未开始，不得视为完成。
