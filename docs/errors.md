# Floom CLI 错误参考

`floom errors` 会打印这份文档。CLI 成功退出码为 `0`；当前任何可解释的失败都由 `main`
统一打印为 `error: <原因>` 并以 `1` 退出（子进程的 cargo 失败同样归到这一类）。
所有失败行后都会提示 `run \`floom errors\` for causes and next steps`。

| 类别 | 你会看到的关键字 | 原因 | 下一步 |
| --- | --- | --- | --- |
| 未知命令/选项 | `unknown command`、`unknown option`、`unknown template`、`unknown style`、`unknown platform` | 命令、模板、样式或平台拼写不在当前 CLI 支持的集合里 | 看 `floom --help` 的对应段落；平台只列在 `--platforms` 说明里 |
| 缺少参数 | `requires a value`、`requires a project name`、`takes one directory argument` | 选项后没有值，或多给了位置参数 | 给选项补一个值；`doctor`/`verify`/`test` 只接收一个目录 |
| 名称无效 | `project name must not be empty`、`must start with a letter or underscore`、`contains` | 工程名不能作为 Rust crate 名或目录名 | 用字母或 `_` 开头，只含字母、数字、`_`、`-` |
| 目标已存在 | `already exists and is not empty`、`use --force to overwrite` | `create`/`init` 的目标目录已有内容 | 换名字，或明确用 `--force`（会覆盖已有项目） |
| 目录不是工程 | `has no Cargo.toml`、`takes a .tsx file or a Rust app directory`、`is not a TSX application` | 目录没有 `Cargo.toml`，或给 `run` 的文件不是 `.tsx` | 进到工程目录；脚手架用 `floom create <NAME>`；`floom run` 接 `.tsx` 或 Rust 工程目录 |
| 工具链缺失 | `cannot run \`cargo\``、`rustc not on PATH`、`cargo not on PATH` | 当前 PATH 里没有 cargo/rustc，或子进程启动失败 | 安装/激活 Rust 工具链，确认 `cargo -V` 后重试 |
| 构建/测试失败 | `cargo ... failed`、`snapshot tests failed` | 项目自己的 fmt/check/test 或快照校验失败 | 读失败行；快照失败看工件目录里的 `-actual.png`（未开启工件时在 golden 旁），再用 `floom snapshot <DIR> --update`（仅在你确认新图是期望结果时） |
| doctor 缺少 target | `not buildable here`、`missing`、`rustup target add` | 请求的平台 target 没装，行里会给出确切的 `rustup target add ...` | 执行 doctor 输出的安装命令（SDK/设备信任不归 doctor 检查） |
| verify 宿主不可用 | `--host ... is not driven from this machine`、`launches today are the desktop ones` | `verify --host` 只直接驱动当前桌面宿主（macos/linux/windows） | 用本机对应宿主；手机/模拟器按 `docs/testing/manual-checks.md` 手工记录 |
| 应用没有启动 | `did not print \`floom: driving on <addr>\``、`cannot start the app` | 应用在 45 秒内没建窗口、没带 drive 通道，或提前 panic | 在工程目录跑 `cargo run` 看错误；确认依赖的 `floom` 带 drive 能力（默认桌面构建即可） |
| verify 检查失败 | `host verification failed`、`verify-report.json` | 应用起来了，但 fresh-build/收敛/控件命名/真实交互/进程存活/截图有内容等检查至少一项失败 | 打开工件目录（默认 `<app>/target/floom-artifacts/<name>/`）下的 `verify-report.json`，每条 check 有 `ok` 和 `detail`，按失败项修应用 |
| 生命周期拒绝 | `floom check` / `verify` / `snapshot` 后出现 `stopped here` | 前面的格式/检查/测试步骤失败，后续步骤没有运行 | 先修第一条失败的命令；`check`/`verify` 故意先跑便宜步骤 |
| 错误资源本身不可用 | 没有任何输出或找不到 `docs/errors.md` | 这是安装损坏，不是使用错误 | 重新安装/重新构建 `floom`；`floom errors` 的输出应始终非空 |

## 退出码与证据

- `0`：命令完成了它声明的全部步骤。
- `1`：命令失败；stderr 的 `error:` 行是原因，`see \`floom errors\`` 是本页入口。
- 项目命令失败时先写 `command.txt`/`stdout.log`/`stderr.log` 到默认工件目录；`verify --host` 失败时先写 `verify-report.json` 再返回 `1`；报告中的 `checks[].detail`
  是唯一可引用的失败原因，不要只看屏幕上的 `error:` 行。
- 本页只描述 CLI 自己处理的错误。平台/插件运行期能力和人工真机项见
  `docs/platforms.md` 与 `docs/testing/manual-checks.md`。
