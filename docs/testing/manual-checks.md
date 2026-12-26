# 人工测试清单

目的：把**机器不值当跑**的检查交给人。每一行回答一个用户能看见的问题：`目的` 是这一行
只想证明的一件事，`操作` 是照着做就能复现的步骤，`验收标准` 是什么算通过、什么算不通过，
`结果` 由实际动手的人填写（附机型、系统、提交号）。

规则（见 `.pi/skills/verification-budget/SKILL.md`）：

1. 一行一个可见行为，步骤按顺序写全，没读过代码的人也能照做。
2. `结果` 不预填。填 `通过` 时带上环境（机型 / 系统 / 提交号），填 `失败` 时带上看到的现象。
3. 谁都不会去跑的行删掉，不要“留着完整”。
4. 能在 5 分钟内用自动化回答的问题不要放进来——放进来的都是需要真机、真账号、
   真签名或人眼的。

## 1. 文本输入（原生控件，各平台）

| 目的 | 操作 | 验收标准 | 结果 |
|---|---|---|---|
| 单行输入不溢出 | 打开示例，在单行输入框里键入 60 个以上字符 | 文字始终在框内，右侧自动横向滚动，光标可见 | |
| 删除键走的是删除语义 | 同上，输入 `abc` 后按一次退格 | 框内为 `ab`；日志里是一条 `range=2..3 insert=""`，重付不是 `aababcab` | |
| 长按出系统菜单 | 长按输入框内任意位置 | 出现系统级菜单（粘贴 / 全选 / 自动填充 等）与选择手柄 | |
| 表情与符号 | 用系统键盘输入 `😀@#%&*[]{}✓→★` | 全部按彩色 / 正常字形显示，没有空框或空白 | |
| CJK 渲染 | 输入 `汉字`、`繁體字` | 正常字形，不是豆腐块；日志 `.notdef=0` | |
| 多行换行与滚动 | 在 `TextArea` 里连续输入 20 行以上 | 超出高度后向上滚动，边框高度不变，光标始终可见 | |
| 多行不被截断 | 在 `TextArea` 里粘贴一段 200 字的中文 | 自动折行，不出现横向溢出的文字 | |

## 2. 输入法入口（OHOS / Android / iOS / macOS / Web）

| 目的 | 操作 | 验收标准 | 结果 |
|---|---|---|---|
| OHOS 中文输入 | 设备：点输入框 → `uitest uiInput text '汉字abc'` | 框内出现 `汉字abc`，hilog 有一行 `ime commit "汉字abc"` | |
| OHOS 退格 | 同上后按一次退格 | 少一个字符，没有重复 | |
| OHOS 返回键 | 在可返回的页面按返回 | 事件先到应用（日志 `back`），无处理器时才退出 | |
| Android 驱动通道 | `setprop debug.floom.drive 127.0.0.1:7912` + `adb forward`，`floom drive tree` | 打印控件树；`type "hi 汉"` 后 `tree` 的值随之变化 | |
| Android 键盘输入 | 手指在输入框打字 | 汉字的输入法组合不上屏也能正常提交；无重复字符 | |
| iOS 硬件键盘 | 模拟器：点输入框，硬件键盘输入 `abc` | 输入为 `abc`（首字母不大写）；Tab 不应把 `\t` 塞进输入框 | |
| iOS 剪贴板 | 框内 Cmd+A、Cmd+C，然后 `xcrun simctl pbpaste` | 粘贴板内容与框内文字一致 | |
| 安全区 | 打开示例窗口 | 第一行内容不被刘海 / 状态栏遮挡 | |
| macOS 编辑菜单 | 在窗口内按 Cmd+V | 内容粘贴进来（说明 Edit 菜单已安装） | |
| macOS 剪贴板往返 | `floom drive clipboard set "汉字"`，再 `clipboard get` | 读回同一串；系统 `pbpaste` 相同 | |
| Web 输入框 | 浏览器里点输入框打字、删除、输入中文 | 与原生控件一致；页面不跳、光标不丢 | |

## 3. 驱动通道（`floom drive`）

| 目的 | 操作 | 验收标准 | 结果 |
|---|---|---|---|
| 找到端口 | 启动示例 | 日志打印 `floom: driving on 127.0.0.1:<port>` | |
| 点击 | `floom drive tap-label "Increment"` | 打印 `tapped=true`，界面文字变化 | |
| 按键 | `floom drive press Alpha` | 打印 `pressed=true`，应用日志出现点击回调 | |
| 空格的保真 | `floom drive type " world"` | 缓冲区为 `hello world`（前导空格保留） | |
| 截图 | `floom drive screenshot /tmp/x.bmp` | 打印 `shot=<w>x<h>`，文件能打开且不是空白 | |
| 无障碍树 | `floom drive tree` | 每行 `id|role|label|value|rect|actions`，坐标非零 | |

## 4. 桌面窗口与渲染（无自动化机器时）

| 目的 | 操作 | 验收标准 | 结果 |
|---|---|---|---|
| 窗口打开且能交互 | 打开 `floom-window` 示例，点击按钮 | 窗口出现，计数递增 | |
| 帧预算 | `FLOOM2_FRAME_BUDGET=120 bash scripts/manual/probe-frame-budget.sh` | 打印 `frame-budget: interval_median≈16.6ms` | |
| 标签不溢出窗口 | 让标签内容长于窗口宽度 | 文字在窗口内被裁掉，不画到桌面背景上 | |

## 5. 各平台安装包（需要真机 / 签名）

| 目的 | 操作 | 验收标准 | 结果 |
|---|---|---|---|
| Android APK | `bash scripts/build-apk.sh`，`adb install` 后启动 | 应用启动并绘制界面 | |
| OHOS HAP | DevEco 打包 + `sign.sh` + `hdc install -r` | 安装成功，启动后绘制界面 | |
| iOS 模拟器包 | `floom create demo --platforms ios` → `floom package demo --platform ios` → `simctl install/launch` | 启动即绘制；`floom-glyphs.txt` 为 `notdef=0` | |
