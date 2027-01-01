# EC-02 Workspace Inventory

## 1. 受控 Workspace

仅 D-01 确定的四个 Workspace 纳入。依据：`docs/architecture-2.0/gap-21-d01-supply-chain-coverage-baseline.md` 第 4、6 节；候选清单与 D-01 一致。

| Workspace | Manifest | Lock | Workspace members | Metadata packages | Metadata sources |
|---|---|---|---:|---:|---|
| Root | `./Cargo.toml` | `Cargo.lock` | 51 | 497 | registry 425, path 72 |
| floom-ui | `crates/ecosystem/floom-ui/Cargo.toml` | `crates/ecosystem/floom-ui/Cargo.lock` | 9 | 133 | registry 104, path 29 |
| floom-editor | `crates/ecosystem/floom-editor/Cargo.toml` | `crates/ecosystem/floom-editor/Cargo.lock` | 4 | 378 | registry 337, path 41 |
| floom-plugins | `crates/ecosystem/plugins/Cargo.toml` | `crates/ecosystem/plugins/Cargo.lock` | 22 | 271 | registry 230, path 29, git 12 |

- 四份锁文件 SHA-256（执行前 = 执行后）：

| Lock | SHA-256 |
|---|---|
| `Cargo.lock` | `5516705366e67feec6f71ec7e803822fa80fe3dd50d0f07a6ec182704825654d` |
| `crates/ecosystem/floom-ui/Cargo.lock` | `4f7657087a29dc38ef0d60119cbcedd966abbad2c05eb5a68502f02fe7cafe26` |
| `crates/ecosystem/floom-editor/Cargo.lock` | `edb0f50d21a6b6328b07350fc19584cf69f26fd5886edb65086af391d0ab0afd` |
| `crates/ecosystem/plugins/Cargo.lock` | `1730aa9fef1943b607e01afb78c7fe105b76cf4a5ce2cc525f8ec2a9baae57e5` |

- 四个 Workspace 的 `[workspace.package] license` 字段均为 `MIT`。Root 根目录存在 `LICENSE` 与 `LICENSES/MIT.txt`；三个 satellite Workspace 根目录没有独立 `LICENSE` 文件。
- 成员数量来自 D-03 `cargo metadata --locked` 的 `workspace_members`，不是静态文本手工计数。Root 51 个 member 包含 `examples/*` 等实际解析成员。

## 2. 两种包计数口径

### 2.1 D-03 metadata 完整锁定图

D-03 `cargo metadata --locked` 结果（原始输出见 `../gap-21-d03/raw/*-metadata.out`）：

| Workspace | Packages | Members | Registry | Path | Git |
|---|---:|---:|---:|---:|---:|
| Root | 497 | 51 | 425 | 72 | 0 |
| floom-ui | 133 | 9 | 104 | 29 | 0 |
| floom-editor | 378 | 4 | 337 | 41 | 0 |
| floom-plugins | 271 | 22 | 230 | 29 | 12 |
| **合计（仅作分项列出，不代表去重图）** | **1,279** | **86** | **1,096** | **171** | **12** |

说明：1,279 是四个 Workspace 各自 metadata 计数之和；不同 Workspace 共享同一 registry 包的不同/相同版本，不能当作全局唯一包数。

### 2.2 cargo-deny list 图

`cargo deny --manifest-path <manifest> --workspace --locked [--all-features] list --format json --layout crate` 的结果：

| Workspace | 模式 | Packages | Registry | Path | Git | 匹配 metadata 的 package | 未匹配项 |
|---|---|---:|---:|---:|---:|---:|---:|
| Root | 默认 | 423 | 353 | 70 | 0 | 423 | 0 |
| Root | all-features | 424 | 353 | 71 | 0 | 424 | 1 |
| floom-ui | 默认 | 90 | 72 | 18 | 0 | 90 | 0 |
| floom-ui | all-features | 90 | 72 | 18 | 0 | 90 | 0 |
| floom-editor | 默认 | 332 | 293 | 39 | 0 | 332 | 0 |
| floom-editor | all-features | 332 | 293 | 39 | 0 | 332 | 0 |
| floom-plugins | 默认 | 235 | 196 | 29 | 10 | 235 | 0 |
| floom-plugins | all-features | 235 | 196 | 29 | 10 | 235 | 0 |

- list 图默认按当前主机/架构和默认 feature 解析，且默认排除 dev-dependencies；因此 list 包数低于 metadata 完整图。不能用 423 替代 497，也不能推断 74 个包“缺失”。
- Root `--all-features` 相对默认增加 **1** 个包：`floom-winit-ohos 0.4.11`，来源为 path，表达式 `Apache-2.0`，包目录有 `LICENSE` 与 `NOTICE.md`。该包在 metadata 默认图中不在，是 all-features 路径引入的额外证据，未将默认与 all-features 数量相加。
- 三个 satellite Workspace 的默认图与 all-features 图包数相同；字符串表达式集合也未因 all-features 变化。
- 8 次 list 均退出码 0、stderr 0 字节，原始 JSON 位于 `raw/list/`。

## 3. 明确排除的辅助 Workspace

D-01 第 6 节记录：除四个受控 Workspace 外，当前仓库有 25 个 tracked `[workspace]` 声明：

- 22 个插件 example workspace；
- 1 个 `crates/vendor/floem-winit` internal workspace；
- 2 个 plugin demo scaffold workspace。

这些不作为独立受控 Workspace 纳入本轮检查；如果它们的 package 作为四个受控 Workspace 的 path/git 依赖出现在图中，则其包、表达式和许可证文件证据按依赖条目记录（例如插件图中的 12 个 Git 包，Root/Editor 图通过 path 引入的 vendor crate）。`crates/vendor/floem-winit/deny.toml` 也不作为受控 Workspace 的策略配置使用；详见 `policy-configurations.md`。

## 4. 执行前检查

- Branch：`main`
- HEAD：`4bec0234eecf9409fd9121a37de61336c275375e`
- 执行前 tracked changes：无（`git status --short` 仅有 D-03/D-04/EC-01 原有 untracked 目录）
- 执行前工具链（仓库内 precheck）：`cargo 1.99.1`、`rustc 1.99.1`；详见 `raw/tool/precheck.log`
- 锁文件 SHA-256 前后一致；未修改 `Cargo.toml` / `Cargo.lock`。
