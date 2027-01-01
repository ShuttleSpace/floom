# D-03 Security Advisories Evidence

## 1. 工具与数据状态

| 项目 | 结果 |
|---|---|
| 工具 | `cargo audit` |
| 安装状态 | **不可用**：`cargo audit` 子命令不存在，PATH 中没有独立的 `cargo-audit` 可执行文件 |
| 工具版本 | 无法取得（未安装） |
| Advisory 数据库版本 / 更新时间 | 无法取得（工具不可用） |
| 网络请求 | 未执行 |
| 配置修改 | 未执行；未安装或升级工具 |

没有运行漏洞扫描，因此本文件**没有 advisory ID、受影响 package、修复版本、yanked 状态或扫描结果**。这些空项表示“未取得证据”，不表示“没有漏洞”。

## 2. 分 Workspace 状态

| Workspace | Lockfile | 检查状态 | 说明 |
|---|---|---|---|
| Root | `Cargo.lock` | **NOT VERIFIED** | `cargo audit` 不可用 |
| floom-ui | `crates/ecosystem/floom-ui/Cargo.lock` | **NOT VERIFIED** | `cargo audit` 不可用 |
| floom-editor | `crates/ecosystem/floom-editor/Cargo.lock` | **NOT VERIFIED** | `cargo audit` 不可用 |
| floom-plugins | `crates/ecosystem/plugins/Cargo.lock` | **NOT VERIFIED** | `cargo audit` 不可用 |

## 3. 对应风险记录

| Finding ID | Workspace | 维度 | Severity | Priority | 状态 |
|---|---|---|---|---|---|
| `SEC-ROOT-01` | Root | R-01, C-01 | Unknown | PX | Evidence gap / NOT VERIFIED |
| `SEC-UI-01` | floom-ui | R-01, C-01 | Unknown | PX | Evidence gap / NOT VERIFIED |
| `SEC-EDITOR-01` | floom-editor | R-01, C-01 | Unknown | PX | Evidence gap / NOT VERIFIED |
| `SEC-PLUGINS-01` | floom-plugins | R-01, C-01 | Unknown | PX | Evidence gap / NOT VERIFIED |

## 4. Evidence 与限制

- **Evidence**：`raw/tool-versions.txt` 记录了工具版本检查；`cargo audit` 不可用。Cargo 解析基线见 [workspace-inventory.md](workspace-inventory.md)，但解析成功不提供漏洞信息。
- **Assessment**：无法判断任何 package 是否存在已知 advisory，也无法区分直接依赖与传递依赖的受影响路径；不能据此得出“无漏洞”的结论。
- **Severity / Priority**：按 D-02，证据缺失统一为 **Unknown / PX**，不降级为 Low。
- **Affected path**：无法确定具体依赖路径；给定锁文件本身属于待补证范围。
- **Recommended next action**：由 Owner 单独授权受控工具/数据库使用（例如 `cargo audit` 或批准的替代证据来源）后，分别扫描四个 lockfile，记录原始输出、工具版本、数据库版本/更新时间和所有警告。本轮不启动 D-04。
- **Verification status**：`NOT VERIFIED`（四个 workspace 均未完成 advisory 检查）。

## 5. 未执行事项

- 未执行漏洞扫描或 advisory 数据查询；
- 未修改 lockfile、manifest、`deny.toml` 或任何依赖；
- 未安装、升级或配置扫描工具；
- 未对任何发现执行修复、风险接受或关闭动作。
