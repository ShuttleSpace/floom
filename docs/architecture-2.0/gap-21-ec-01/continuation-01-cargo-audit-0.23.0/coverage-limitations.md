# EC-01 续跑 01 — Coverage Limitations

## 1. 覆盖范围总表

| 范围 | 本次覆盖 | 限制 |
|---|---|---|
| 四个 workspace 的 Cargo.lock | 已分别执行 cargo-audit 0.23.0 扫描 | 每个 workspace 均有 yanked 检查错误，见 §2 |
| 默认 crates.io registry 包的 advisory 匹配 | 已执行；使用官方 RustSec DB commit `6aaad571bbeecb7ecc298d5f60e29ee591834288` | 仅证明 lockfile 中存在匹配；不证明实际可达/启用/暴露 |
| 非默认 registry / Git 依赖 | 未由 cargo-audit 查询 | floom-plugins 的 12 个 git 包、各 workspace 的 path/vendor 包仍属未覆盖/独立维度 |
| Path / vendor 依赖 | 未由 cargo-audit 的 advisory 查询覆盖 | 不应把“无 advisory hit”理解为 path/vendor 内容安全 |
| Yanked 状态 | 部分覆盖：检测到 9 条 yanked warning | 另有 630 行无法检查的 yanked 错误；不能推断其余包未 yanked |
| Advisory DB 更新路径 | `cargo-audit update-db` 失败 4 次；回退为官方仓库 git clone | DB 成功加载 1712 条 advisory，但工具自动更新路径未成功 |
| Dependency reachability / dependency tree | 未由 cargo-audit 输出 | 默认无 `audit.toml`，`show_tree` 默认 false；静态反向路径仅为补充分析 |
| Target / feature applicability | 未评估 | 未执行 target/feature 过滤分析 |
| Runtime / build exposure | 未建立 | 未执行 build / check / test / benchmark / 插件原生构建 |
| 修复与风险接受 | 未执行 | Remediation NOT AUTHORIZED；无升级、ignore、exemption、suppress 或 `cargo audit fix` |

## 2. Yanked 检查异常（重要）

四个 workspace 的 stderr 均出现大量：

```text
error: couldn't check if the package is yanked: not found: No such crate in crates.io index: <package>
```

计数（JSON 运行与 terminal 运行分别出现相同的 stderr 内容；以下为每轮每 workspace 的 JSON stderr 行数）：

| Workspace | `couldn't check if the package is yanked` 行数 |
|---|---:|
| Root | 255 |
| floom-ui | 52 |
| floom-editor | 202 |
| floom-plugins | 121 |
| 合计 | **630** |

原因：安装/审计使用了隔离的临时 `CARGO_HOME`，其中没有项目各依赖对应的 crates.io sparse index 缓存；cargo-audit 在查询 yanked 状态时无法找到这些包的 index 条目。

后果：

- Root / Plugins 的 exit `1` 主要由 vulnerability 命中造成；
- UI / Editor 的 exit `0` **不表示 yanked 检查完整成功**；
- 不能把“报告了 9 条 yanked warning”理解为“其余包都不是 yanked”；
- 未使用 `--no-yanked` 掩盖该问题，也未添加任何 ignore/suppress。

## 3. 数据库更新路径异常

- `cargo audit update-db` 连续 4 次失败（GitHub transport / pack streaming / upload-pack timeout），均 exit `1`。
- 之后使用系统 git 对官方 `https://github.com/RustSec/advisory-db.git` 做浅克隆，commit 固定为 `6aaad571bbeecb7ecc298d5f60e29ee591834288`，cargo-audit 成功加载 1712 条 advisory。
- 该回退提供可追溯的数据库内容，但不等于 cargo-audit 的自动 `update-db` 路径验证通过；后续若需依赖自动更新，应重新验证网络与工具路径。
- 四个 JSON 报告中 `database.last-commit` / `database.last-updated` 为 `null`，数据库 revision 必须引用 `raw/database-metadata.log` 的 git 证据，不能从 JSON 报告单独获得。

## 4. 结果解释规则

1. **有命中不等于已在运行/构建中暴露**：命中的都是 lockfile presence；需进一步确认依赖路径、target/feature 和实际调用链。
2. **无 vulnerability 命中不等于完整 clean**：UI/Editor 的 0 vulnerability 仍受 yanked 检查不完整与非 registry 范围限制。
3. **非 registry 依赖需要单独覆盖**：cargo-audit 不会因 D-03 中已识别的 Git/Path 来源而自动提供内容完整性结论。
4. **严重度按证据边界记录**：带有 CVSS 的 advisory 按 cargo-audit terminal 输出记录；`serde_json` 的 3 条公告无 CVSS，保留 Unknown / PX，不凭推测升级或降级。
5. **历史状态保持可追溯**：本次是对 EC-01 初次阻塞报告的续跑，新增目录记录本次工具安装与审计事实；不覆盖、不改写原 EC-01 初次阻塞报告及 D-03/D-04 历史证据。

## 5. 对最终状态的影响

因为上述 yanked 检查不完整、非 registry 范围未覆盖、运行时/构建暴露未评估，故：

- **EC-01:** `PARTIALLY VERIFIED`
- **Security Coverage:** 四个 workspace 均为 `PARTIALLY VERIFIED`（非 `VERIFIED`）
- **GAP-21:** `OPEN`
- **Remediation:** `NOT AUTHORIZED`
- **D-03 / D-04:** 保持不变
