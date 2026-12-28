# 发布验证报告 — Mouseloom v0.2.3

日期：2026-12-28

## 结论

**v0.2.3 的 Windows x64 Release exe 可以独立运行。** 把 Release zip 解压到一个新建的空目录后，直接运行其中解压出来的 `mouseloom.exe`：首次启动即为 **Mouseloom Light** 浅色主题，关闭窗口时出现“最小化到任务栏 / 退出 Mouseloom / 取消”选择框；选择最小化后进程保持运行。任务栏通知区域的 Mouseloom 图标带有“打开 Mouseloom / 最小化到任务栏 / 退出 Mouseloom”右键菜单，三个命令都能工作。

**最小化后鼠标钩子继续生效**在 v0.2.3 的 debug 构建上用真实 `WH_MOUSE_LL` 钩子验证：窗口最小化后注入垂直/水平滚轮与中键，探针仍记录 `WHEEL -180`、`HWHEEL 180` 和粘贴文本。验证时有一个旧的 v0.2.2 发布实例正在运行，单实例保护会阻止第二个真实钩子实例，因此 release 包的关闭框、最小化/恢复、任务栏菜单与退出使用 `--no-hook` 预览模式（不占用单实例锁）验证，后台真实钩子的行为使用 debug 测试实例验证。`EngineHandle`、`window.minimize_window()` 与任务栏命令代码在两种构建中使用同一份源码。

同时必须明确边界：它**不是**一个在全新 Windows 安装、Windows 11 实体机上验证过、带数字签名的商业软件。已测环境、验证方法和未覆盖范围如下。

## 产物

| 文件 | 大小 | SHA-256 |
| --- | --- | --- |
| `mouseloom.exe` | 27,589,632 bytes | `8c6043f31af981f026d7cec796e3f04fda61f1e6ac02a26a8ff2f4d19e3dfd00` |
| `mouseloom-v0.2.3-windows-x64.zip` | 见 Release 资产 | 以 Release 页面的 `SHA256SUMS.txt` 或 `mouseloom-v0.2.3` Release 说明为准 |

`SHA256SUMS.txt` 随 Release 单独发布，列出 exe 与 zip 的校验值。zip 内含 `mouseloom.exe`、README、LICENSE、CHANGELOG、`THIRD_PARTY_NOTICES.md`、`licenses/`、`docs/` 与应用图标。zip 的校验值不写进本文件——本文件也在 zip 内，写入后重新打包会改变 zip 的哈希。

核对 exe：

```powershell
(Get-FileHash .\mouseloom.exe -Algorithm SHA256).Hash.ToLower()
# 8c6043f31af981f026d7cec796e3f04fda61f1e6ac02a26a8ff2f4d19e3dfd00
```

## 测试环境

| 项目 | 值 |
| --- | --- |
| 操作系统 | Windows 10 专业版，版本 10.0.19045（22H2），x64 |
| Rust | 1.101.0（`x86_64-pc-windows-msvc`） |
| GPUI / GPUI Kit | GPUI 0.3.0 / `gpui-kit = "=1.0.0"` |
| 任务栏依赖 | `tray-icon = 0.25.1`（`muda = 0.20.0`），MIT OR Apache-2.0 |
| 配置 | 非管理员权限；Preview 与真实钩子测试使用各自的一次性配置 |
| exe 版本资源 | FileVersion / ProductVersion 均为 `0.2.3` |

验证期间机器上运行着一个旧的 v0.2.2 发布实例（保留用于复现“关闭即退出”的问题，未终止）。v0.2.3 的 debug 测试实例通过 `MOUSELOOM_TEST_INSTANCE` 使用独立单实例名，与旧实例并行。本次验证没有修改 Windows 系统鼠标速度、鼠标驱动设置或旧实例的配置；测试产生的进程与自启动项已清理。

## 自动化检查

| 检查 | 结果 |
| --- | --- |
| `cargo fmt --all --check` | 通过（exit 0） |
| `cargo clippy --workspace --all-targets -- -D warnings` | 通过（exit 0，0 warnings） |
| `cargo clippy --release -p mouseloom -- -D warnings` | 通过（exit 0，0 warnings；检查 release 专属未使用导入） |
| `cargo test --workspace` | **28 passed / 0 failed**（应用 11、核心配置 6、核心策略 11） |
| `cargo build --release -p mouseloom` | 通过，无 warnings |

0.2.3 没有修改滚轮缩放/反转、24 个按键动作和配置格式；0.2.2 的配置与测试资产可继续使用。

## 0.2.3 的变更范围

- **关闭请求拦截**：`MouseloomApp::new` 调用 `window.on_window_should_close`，在原生 `WM_CLOSE` 到达时返回 `false` 并打开选择对话框。标题栏关闭按钮、`Alt+F4` 和任务栏按钮的“关闭窗口”都会走同一条路径。已有模态框打开时不会叠加关闭框。
- **最小化而非销毁**：“最小化到任务栏”只调用 `window.minimize_window()`；窗口和 `EngineHandle` 都存活，因此钩子线程、输入合成线程与规则继续运行。任务栏按钮保留，点击可常规恢复。
- **任务栏通知区域图标**：`src/tray.rs` 用 `tray-icon` 创建通知区域图标与原生右键菜单。图标来自 exe 内嵌资源（`Icon::from_resource(1, …)`），不新增托盘图片文件；菜单项为“打开 Mouseloom”“最小化到任务栏”“退出 Mouseloom”，分隔符后是退出项。左键单击/双击恢复窗口。
- **明确退出**：关闭对话框的“退出 Mouseloom”、任务栏菜单的“退出 Mouseloom”和 `Ctrl+Q` 都会调用 `cx.quit()`，让进程真正结束并卸载钩子。仅标题栏的常规最小化按钮或“最小化到任务栏”不会结束引擎。
- **debug 测试隔离**：`backend::instance` 在 debug 构建中读取 `MOUSELOOM_TEST_INSTANCE` 作为互斥体后缀；release 构建不读取该变量，始终使用 `Local\Mouseloom.SingleInstance`。
- **依赖与文档**：新增 `tray-icon 0.25.1` / `muda 0.20.0`；更新 `--help`、README、故障排查、架构说明与 `THIRD_PARTY_NOTICES.md`，并新增关闭选择框截图。

## 可移植性与 PE 检查

- 沿用 `.cargo/config.toml` 的 `target-feature=+crt-static`；v0.2.3 exe 的导入表**不包含** `VCRUNTIME140.dll` 或 `api-ms-win-crt-*`。
- `dumpbin /dependents` 的剩余导入均为 Windows 自带组件：`kernel32.dll`、`advapi32.dll`、`oleaut32.dll`、`uiautomationcore.dll`、`user32.dll`、`gdi32.dll`、`comctl32.dll`、`icuuc.dll`、`shell32.dll`、`api-ms-win-shcore-scaling-l1-1-1.dll`、`ntdll.dll`、`userenv.dll`、`api-ms-win-core-synch-l1-2-0.dll`、`gdiplus.dll`、`ole32.dll`、`combase.dll`、`dwmapi.dll`、`imm32.dll`、`dwrite.dll`、`winmm.dll`、`dcomp.dll`、`dxgi.dll`、`d3d11.dll`、`api-ms-win-core-winrt-l1-1-0.dll`、`api-ms-win-core-winrt-error-l1-1-0.dll`、`bcryptprimitives.dll` 等。`tray-icon` / `muda` 没有引入额外的第三方 DLL。
- PE：x64、PE32+、subsystem 2（Windows GUI）；文件不是控制台程序，双击不会弹控制台窗口（与前一版本相同的构建配置）。
- 从 exe 提取的关联图标（32×32）仍为简化后的深墨绿底、正立奶油色鼠标与青色滚轮图标；托盘使用同一个资源。
- `Get-AuthenticodeSignature`：`NotSigned`。**没有数字签名**。从网络下载后 SmartScreen 可能提示“未知发布者”；这是预期行为，请用上述 SHA-256 与来源核对。详细说明见 [troubleshooting.md](troubleshooting.md)。

## 干净目录运行

将最终 Release zip 解压到一个**新建的空目录**，其中的 exe、docs、licenses 与图标全部来自 zip；没有引用仓库里的 `target/`、源码树或开发用配置。

1. 解压后的 `mouseloom.exe` 的 SHA-256 与预期值 `8c6043f3…e3dfd00` 一致。
2. `mouseloom.exe --minimized --no-hook --config docs\examples\demo.json` 启动，进程存活，窗口按 `--minimized` 参数最小化。通过不激活窗口的 `ShowWindow(SW_SHOWNOACTIVATE)` 恢复后，首页为 **Mouseloom Light** 浅色，版本为 `v0.2.3`。
3. 通过 `PostMessage(WM_CLOSE)` 触发与标题栏关闭按钮相同的关闭流程：出现“关闭 Mouseloom？”选择框，含“取消”“退出 Mouseloom”“最小化到任务栏”三个按钮。点击“最小化到任务栏”后窗口变为最小化，进程仍存活，鼠标规则引擎状态仍为运行中（在 debug 构建上同时确认了侧栏仍显示“引擎运行中”）。
4. 任务栏通知区域的 `tray_icon_app` 隐藏窗口由本进程创建，内含“打开 Mouseloom / 最小化到任务栏 / 退出 Mouseloom”菜单。菜单命令触发后：
   - “打开 Mouseloom”/左键单击恢复已最小化的窗口；
   - “最小化到任务栏”再次最小化窗口，进程保持；
   - “退出 Mouseloom”结束进程，任务栏图标随进程消失。
5. **后台真实钩子**（v0.2.3 debug 构建，隔离实例名，一次性配置 `hooktest.json`：垂直反转、水平不反转、速度 1.5×、中键 → 粘贴）：向主窗口发送 `WM_CLOSE`，选择“最小化到任务栏”，确认窗口 `IsIconic=true` 且进程存活；随后启动独立 WinForms 探针并用 `mouse_event` 注入一次垂直滚轮、一次水平滚轮与一次中键。探针日志（时间戳略）：

   ```text
   READY pid=...
   BOX WHEEL -180
   BOX HWHEEL 180
   TEXT MOUSELOOM-V023-MINIMIZED-OK
   ```

   说明：注入的垂直滚轮 `+120` 经反转 ×1.5 得到 `-180`；水平 `+120` 经 ×1.5 得到 `+180`；中键被吞掉，合成的 `Ctrl + V` 把剪贴板文本粘贴进探针文本框。这些记录都发生在 Mouseloom 窗口**最小化之后**，证明关闭选择为“最小化到任务栏”时鼠标规则没有停。
6. **退出**：在 debug 构建、以及目标 `target/release` 的最终 exe 的 `--no-hook` 预览模式中，点击关闭对话框里的“退出 Mouseloom”后进程结束；任务栏菜单的退出命令同样结束进程。测试结束后没有由本次测试启动的残留 `mouseloom` 或 `MouseProbe` 进程，也没有写入 `Mouseloom` 自启动项（旧 v0.2.2 实例仍由用户保留，未终止）。

## 界面与交互

| 检查 | 验证构建 | 结果 |
| --- | --- | --- |
| 默认 Light 首页、侧栏、统计卡、颜色状态点 | Release（最终 zip clean-room） | 通过 |
| 关闭选择框（点击“取消”） | v0.2.3 调试构建 | 通过；对话框消失、窗口与进程保持 |
| 关闭选择框（点击“最小化到任务栏”） | Release（最终 zip clean-room） | 通过；窗口最小化、进程存活 |
| 关闭选择框（点击“退出 Mouseloom”） | 调试构建 + target release 预览 | 通过；进程退出 |
| 任务栏通知区域图标与右键菜单 | v0.2.3 调试构建 + target release | 通过；菜单可见，三项命令可触发 |
| 左键单击恢复最小化窗口 | v0.2.3 调试构建（隐藏窗口消息） | 通过 |
| 最小化后真实滚轮/粘贴规则 | v0.2.3 调试构建（真实 `WH_MOUSE_LL`） | 通过；见上方探针日志 |
| 通过 `--minimized` 启动后的恢复、最小化、退出 | Release（最终 zip clean-room） | 通过 |
| 侧栏导航、命令面板、动作选择器、应用选择器等旧交互 | v0.2.1 / v0.2.2 调试构建 | 未改动相关逻辑；本轮未全量重跑所有保存路径 |

`MOUSELOOM_TRACE=1` 的逐事件日志只在 debug 构建中输出；release 不包含逐事件日志。界面截图通过真实窗口的 `PrintWindow` 获取；对标题栏/关闭请求使用窗口消息，对任务栏通知区域菜单使用 `tray-icon` 的真实菜单子类与 `WM_COMMAND` 路径，对菜单项至少有一次真实鼠标点击验证（`最小化到任务栏`）。

## 本次没有证明的事情

- **不是全新 Windows 安装测试**：验证机装有 Visual Studio 和开发工具；通过静态 CRT 与导入表检查确认 exe 不依赖 VC++ Redistributable，但没有在没有任何开发工具的空白 Windows 虚拟机里重装测试。
- **Windows 11 没有在实体机上单独验证**；当前实测为 Windows 10 22H2 build 19045。
- **不是代码签名发布**：没有证书，SmartScreen 信誉不会自动建立。
- **最终 Release exe 的真实钩子路径未在本轮重跑**：由于旧 v0.2.2 实例仍占用标准单实例互斥体，最终 Release exe 以 `--no-hook` 验证 UI、关闭选择、最小化、通知区域菜单和退出；真实钩子与“最小化后继续生效”使用 v0.2.3 debug 构建验证。关闭拦截、tray 轮询、引擎生命周期与退出路径不依赖 debug-only 开关；release-only clippy 也通过。
- **任务栏通知区域图标的可见性由 Windows 控制**：Windows 10 可能把新图标放进 `∧` 溢出区，应用无法强制固定；右键菜单在图标上可用，用户可手动固定。任务栏按钮的 Windows 原生右键菜单不受应用控制。
- **不保证控制所有程序的输入**：以管理员身份运行的程序、使用 Raw Input/反作弊的游戏、远程桌面或安全桌面可能忽略合成输入；`WH_MOUSE_LL` 无法可靠区分具体鼠标硬件，因此没有每设备配置。
- 没有在物理鼠标硬件滚轮上做人工手感评测；事件探针验证的是 hook 逻辑与系统输入输出。
- 没有自动化 GUI 回归测试；关闭选择/任务栏菜单通过真实窗口消息与一次实际菜单点击完成验证。旧交互的最近一次完整复测在 v0.2.1，本轮未全量重跑。
- **主题不持久化是已知行为**：浅色为每次启动的默认值，当前会话可切到深色但不会写进配置。详见 [troubleshooting.md](troubleshooting.md)。

## 维护者复现清单

```powershell
# 1. 自动化检查（debug 与 release 的 cfg 都要检查）
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy --release -p mouseloom -- -D warnings
cargo test --workspace
cargo build --release -p mouseloom

# 2. 检查 exe 的架构、子系统、静态 CRT 与哈希
dumpbin /nologo /headers target\release\mouseloom.exe
dumpbin /nologo /dependents target\release\mouseloom.exe
Get-FileHash target\release\mouseloom.exe -Algorithm SHA256

# 3. 解压 Release zip 到一个空目录，只运行解压出的 exe：
#    .\mouseloom.exe --minimized --no-hook --config .\docs\examples\demo.json
#    恢复窗口后发送 WM_CLOSE：应出现关闭选择框；
#    点击“最小化到任务栏”：窗口最小化、进程仍存活；
#    在通知区域图标上左键应恢复窗口，右键菜单应含三个命令；
#    用“退出 Mouseloom”结束进程并确认任务栏图标消失。

# 4. 后台真实钩子测试（在已有实例运行时，debug 构建可隔离单实例）：
#    $env:MOUSELOOM_TEST_INSTANCE = "dev"
#    cargo run -p mouseloom -- --config .dev\hooktest.json
#    - 对窗口发送 WM_CLOSE，选择“最小化到任务栏”
#    - 启动 WinForms 文本框探针，取得键盘焦点，注入 mouse_event：
#      垂直 +120、水平 +120、中键按下/抬起；中键前尽快写入剪贴板标记
#    - 断言探针记录 WHEEL -180、HWHEEL 180、文本框中出现剪贴板标记

# 5. 退出后确认没有测试用 mouseloom/MouseProbe 进程；
#    确认 HKCU Run 中没有由本次测试写入的 Mouseloom 自启动值。
```

如有与上述记录不一致的复现结果，请附上 Windows 版本（`winver`）、exe 的 SHA-256 和完整步骤提交 issue。
