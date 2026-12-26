# 发布验证报告 — Mouseloom v0.2.1

日期：2026-12-26

## 结论

**v0.2.1 的 Windows x64 Release exe 是真实可用、可独立运行的程序。** 把 GitHub Release 的 zip 解压到一个新建的空目录后，直接运行其中解压出来的 `mouseloom.exe`：预览界面正常渲染、主题切换有效，真实低级鼠标钩子成功改变了滚轮事件并把中键动作粘贴到目标窗口，开机自启动开关能正确写入并清理注册表。

同时必须明确边界：它**不是**一个在全新 Windows 虚拟机、Windows 11 实体机上验证过、带数字签名的商业软件。已测环境、验证方法和未覆盖范围如下。

## 产物

| 文件 | 大小 | SHA-256 |
| --- | --- | --- |
| `mouseloom.exe` | 27,360,768 bytes | `2e04a6e7ddb95efd2d9e630f5d36c6676ecdd045946fadd7c6400caaadf1616e` |
| `mouseloom-v0.2.1-windows-x64.zip` | 见 Release 资产 | 以 Release 页面的 `SHA256SUMS.txt` 或 `mouseloom-v0.2.1` Release 说明为准 |

`SHA256SUMS.txt` 随 Release 单独发布，列出 zip 的校验值。zip 内含 `mouseloom.exe`、README、LICENSE、CHANGELOG、`THIRD_PARTY_NOTICES.md`、`licenses/`、`docs/` 与应用图标。

核对 exe：

```powershell
(Get-FileHash .\mouseloom.exe -Algorithm SHA256).Hash.ToLower()
# 2e04a6e7ddb95efd2d9e630f5d36c6676ecdd045946fadd7c6400caaadf1616e
```

## 测试环境

| 项目 | 值 |
| --- | --- |
| 操作系统 | Windows 10 专业版，版本 10.0.19045（22H2），x64 |
| Rust | 1.101.0（`x86_64-pc-windows-msvc`） |
| GPUI / GPUI Kit | GPUI 0.3.0 / `gpui-kit = "=1.0.0"` |
| 配置 | 非管理员权限；Preview 与真实钩子测试使用各自的一次性配置 |
| 代码状态 | `main` 上的发布提交；构建后 exe 与 `dist/`、Release 资产使用同一 SHA-256 |

2026-12-26 的验证没有修改 Windows 系统鼠标速度或鼠标驱动设置；测试产生的开机自启动注册表项在完成后已删除。

## 自动化检查

| 检查 | 结果 |
| --- | --- |
| `cargo fmt --all --check` | 通过（exit 0） |
| `cargo clippy --workspace --all-targets -- -D warnings` | 通过（exit 0，0 warnings） |
| `cargo test --workspace` | **28 passed / 0 failed**（应用 11、核心配置 6、核心策略 11） |
| `cargo build --release -p mouseloom` | 通过，约 4 分 36 秒（首次全量静态 CRT 构建） |

## 可移植性与 PE 检查

- 使用 `.cargo/config.toml` 的 `target-feature=+crt-static` 构建；exe 的导入表**不包含** `VCRUNTIME140.dll` 或 `api-ms-win-crt-*`。旧 0.2.0 构建曾依赖 `VCRUNTIME140.dll`，因此 v0.2.1 对此做了修正。
- `dumpbin /dependents` 的剩余导入为 Windows 组件：`kernel32.dll`、`user32.dll`、`gdi32.dll`、`gdiplus.dll`、`dwmapi.dll`、`d3d11.dll`、`dxgi.dll`、`dcomp.dll`、`dwrite.dll`、`uiautomationcore.dll`、`comctl32.dll`、`ole32.dll`、`shell32.dll`、`icuuc.dll` 等。
- PE：machine `0x8664`（x64），PE32+，subsystem 2（Windows GUI）。文件不是控制台程序，双击不会弹控制台窗口。
- 从 exe 提取的关联图标（32×32）显示为 v0.2.1 新图标（正立奶油色鼠标、青色滚轮、金色侧键/星芒）。
- `Get-AuthenticodeSignature`：`NotSigned`。**没有数字签名**。从网络下载后 SmartScreen 可能提示“未知发布者”；这是预期行为，请用上述 SHA-256 与来源核对。详细说明见 [troubleshooting.md](troubleshooting.md)。

## 干净目录运行

将 Release zip 解压到一个**新建的空目录**，其中的 exe、docs、licenses 与图标全部来自 zip；没有引用仓库里的 `target/`、源码树或开发用配置。

1. 解压后的 `mouseloom.exe` 的 SHA-256 与预期值 `2e04a6…f1616e` 一致。
2. `mouseloom.exe --no-hook --config docs\examples\demo.json` 启动，进程存活，窗口标题为 `Mouseloom`。概览页实际渲染出侧栏、渐变主卡、生效规则卡片、统计卡与中文文本；点击标题栏主题按钮后切换为浅色主题（截图与开发预览的布局一致）。
3. 真实钩子模式：`mouseloom.exe --config hooktest.json`（一次性配置：垂直反转、水平不反转、速度 1.5×、中键 → 粘贴）。用独立的 WinForms 探针窗口取得键盘焦点，再通过 `mouse_event` 注入一次垂直滚轮、一次水平滚轮与一次中键。

探针日志（本次实际输出，时间戳略）：

```text
READY pid=...
BOX WHEEL -180
BOX HWHEEL 180
TEXT MOUSELOOM_0_2_1_CLEAN_OK
```

解释：原始垂直滚轮 `+120` 经反转 ×1.5 后应得到 `-180`；水平滚轮 `+120` 经 ×1.5 应为 `+180`；中键被吞掉，合成的 `Ctrl + V` 把剪贴板文本粘贴进探针文本框。结果全部符合预期。探针的 Form 级 WndProc **没有**收到 `MDOWN`，说明中键确实被拦截而不是双重发送。

4. 开机自启动：从解压后的 exe 打开设置并切换“随 Windows 启动”，注册表 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` 的 `Mouseloom` 值写入了指向**干净目录中**那份 `mouseloom.exe` 的 `"<clean-dir>\mouseloom.exe" --minimized`；再次点击开关后该值被删除。
5. 验证结束后，测试进程全部结束，`Mouseloom` 自启动注册表值不存在。

## 界面与交互（发布版本上执行）

| 操作 | 结果 |
| --- | --- |
| 启动预览模式，查看概览页 | 正常；见上方干净目录测试 |
| 点击标题栏主题按钮 | 深色 → 浅色切换成功，文字、卡片与渐变主卡均正确适配 |
| 标题栏“跳转到…”按钮 / `Ctrl+K` | 打开 GPUI Kit 命令面板（在开发调试构建上验证了按钮点击与命令运行） |
| 动作选择器 | 24 个动作完整显示，选择“查找”后 Actions 行立即更新、JSON 写入、出现通知（开发调试构建上验证） |
| 应用选择器与通知 | 从运行应用列表添加 `Arke` 场景成功，出现 GPUI Kit 通知；应用列表已过滤 `ApplicationFrameHost` 与 `SystemSettings`（开发调试构建上验证） |
| 移除场景确认 | GPUI Kit Dialog 显示，确认后场景从 JSON 中消失（开发调试构建上验证） |
| 侧栏折叠按钮 | 可折叠到图标栏并保留页面切换；再次点击恢复（开发调试构建上验证） |
| Release 版主题切换 | 干净目录 exe 上验证通过 |

`MOUSELOOM_TRACE=1` 的逐事件日志只在 debug 构建中输出；release 不包含逐事件日志。

## 本次没有证明的事情

- **不是全新 Windows 安装测试**：验证机装有 Visual Studio 和开发工具；我们通过静态 CRT 与导入表检查确认 exe 不依赖 VC++ Redistributable，但没有在没有任何开发工具的空白 Windows 虚拟机里重装测试。
- **Windows 11 没有在实体机上单独验证**；当前实测为 Windows 10 22H2 build 19045。GPUI/GPUI Kit 对较新系统有支持，但请以你机器上的实际反馈为准。
- **不是代码签名发布**：没有证书，SmartScreen 信誉不会自动建立。
- **不保证控制所有程序的输入**：以管理员身份运行的程序、使用 Raw Input/反作弊的游戏、远程桌面或安全桌面可能忽略合成输入；`WH_MOUSE_LL` 无法可靠区分具体鼠标硬件，因此没有每设备配置。
- 没有在物理鼠标硬件滚轮上做人工手感评测；事件探针验证的是 hook 逻辑与系统输入输出。滚轮方向、倍率、中键粘贴是在探针窗口中实测的。
- 没有自动化 GUI 回归测试。界面截图和交互检查是人工驱动真实窗口完成的。

## 维护者复现清单

```powershell
# 1. 自动化检查
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release -p mouseloom

# 2. 检查 exe 的架构、子系统、静态 CRT 与哈希
dumpbin /nologo /headers target\release\mouseloom.exe
dumpbin /nologo /dependents target\release\mouseloom.exe
Get-FileHash target\release\mouseloom.exe -Algorithm SHA256

# 3. 解压 Release zip 到一个空目录，只运行解压出的 exe：
#    .\mouseloom.exe --no-hook --config .\docs\examples\demo.json
#    再按 docs/troubleshooting.md 的说明检查界面、主题与设置。

# 4. 真实钩子探针测试（使用独立的 WinForms 文本框探针）：
#    - 准备一次性 hooktest.json：垂直反转=true，水平反转=false，speed=1.5，middle="paste"
#    - 启动 .\mouseloom.exe --config .\hooktest.json
#    - 给探针窗口键盘焦点，注入 mouse_event：垂直 +120、水平 +120、中键按下/抬起
#    - 断言探针记录 WHEEL -180、HWHEEL 180、文本框中出现剪贴板标记

# 5. 切换设置里的“随 Windows 启动”开关，确认 Run 值写入/删除指向解压目录 exe
```

如有与上述记录不一致的复现结果，请附上 Windows 版本（`winver`）、exe 的 SHA-256 和完整步骤提交 issue。
