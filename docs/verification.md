# 发布验证报告 — Mouseloom v0.2.4

日期：2026-12-28

## 结论

**v0.2.4 的 Windows x64 Release exe 可以独立运行。** 把 Release zip 解压到新建空目录后，直接运行其中解压出来的 `mouseloom.exe`：

- 首次启动为 **Mouseloom Light**；关闭窗口时出现“最小化到托盘 / 退出 Mouseloom / 取消”选择框。
- 选择“最小化到托盘”后主窗口**完全隐藏**（`IsWindowVisible=false`，没有任务栏按钮，也没有 `Alt+Tab` 项），只留下任务栏通知区域的 Mouseloom 图标；进程与鼠标引擎继续运行。
- 右键通知区域图标会打开 **GPUI 自绘的托盘快捷菜单**：可暂停/恢复鼠标规则、反转垂直/水平滚动、切换 7 档速度预设、打开主窗口、打开设置、最小化到托盘和退出。快捷操作立即写入配置并热更新引擎，菜单使用当前 Mouseloom Light/Dark 主题。
- **最终 Release exe 上验证了真实 `WH_MOUSE_LL` 钩子在主窗口隐藏到托盘后继续生效**：中键粘贴、垂直滚轮反转 `120 → -180`、水平滚轮缩放 `120 → +180` 均符合配置。

同时必须明确边界：它**不是**在全新 Windows 安装、Windows 11 实体机上验证过、带数字签名的商业软件；托盘图标受 Windows 通知区域“隐藏的图标”设置管理。已测环境和未覆盖范围如下。

## 产物

| 文件 | 大小 | SHA-256 |
| --- | --- | --- |
| `mouseloom.exe` | 27,643,904 bytes | `a28a5f28c5841ad932adb42e3fd6ce218b2ddcce2de2b3cc828b1a37fa7735fc` |
| `mouseloom-v0.2.4-windows-x64.zip` | 见 Release 资产 | 以 Release 页面的 `SHA256SUMS.txt` 或 `mouseloom-v0.2.4` Release 说明为准 |

`SHA256SUMS.txt` 随 Release 单独发布，列出 exe 与 zip 的校验值。zip 内含 `mouseloom.exe`、README、LICENSE、CHANGELOG、`THIRD_PARTY_NOTICES.md`、`licenses/`、`docs/` 与应用图标。zip 的校验值不写进本文件——本文件也在 zip 内，写入后重新打包会改变 zip 的哈希。

核对 exe：

```powershell
(Get-FileHash .\mouseloom.exe -Algorithm SHA256).Hash.ToLower()
# a28a5f28c5841ad932adb42e3fd6ce218b2ddcce2de2b3cc828b1a37fa7735fc
```

## 测试环境

| 项目 | 值 |
| --- | --- |
| 操作系统 | Windows 10 专业版，版本 10.0.19045（22H2），x64 |
| 显示器 | 单个主显示器 1920×1200，缩放 100% |
| Rust | 1.101.0（`x86_64-pc-windows-msvc`） |
| GPUI / GPUI Kit | GPUI 0.3.0 / `gpui-kit = "=1.0.0"` |
| 任务栏依赖 | `tray-icon = 0.25.1`（仅图标/事件）；`raw-window-handle = 0.6` |
| 配置 | 非管理员权限；Preview、快捷菜单和真实钩子测试均使用一次性配置副本 |
| exe 版本资源 | FileVersion / ProductVersion 均为 `0.2.4` |

本次验证没有修改 Windows 系统鼠标速度或鼠标驱动设置；测试产生的进程已清理，没有写入 `Mouseloom` 自启动项。

## 自动化检查

| 检查 | 结果 |
| --- | --- |
| `cargo fmt --all --check` | 通过（exit 0） |
| `cargo clippy --workspace --all-targets -- -D warnings` | 通过（exit 0，0 warnings） |
| `cargo clippy --release -p mouseloom -- -D warnings` | 通过（exit 0，0 warnings） |
| `cargo test --workspace` | **28 passed / 0 failed**（应用 11、核心配置 6、核心策略 11） |
| `cargo build --release -p mouseloom` | 通过，无 warnings |

0.2.4 没有修改滚轮缩放/反转、24 个按键动作和配置格式；0.2.3 的配置与测试资产可继续使用。

## 0.2.4 的变更范围

- **真正隐藏到托盘**：关闭选择框的“最小化到托盘”不再调用 `Window::minimize_window()`，而是通过 `raw-window-handle` 取得 Win32 `HWND` 后调用 `ShowWindow(SW_HIDE)`。任务栏按钮与 `Alt+Tab` 项消失，窗口、`EngineSlot::Running(EngineHandle)` 和图形状态仍保留；`--minimized` 启动也改为同一隐藏路径。恢复时 `ShowWindow(SW_SHOW)` + `window.activate_window()`。
- **自绘 GPUI 托盘快捷菜单**：`src/tray_menu.rs` 在独立的 `WindowKind::PopUp`（`WS_EX_TOOLWINDOW | WS_EX_TOPMOST`）透明窗口里绘制菜单卡片，使用 `popover`、`border`、`primary`、`accent`、`danger` 等主题 token、自绘图标、柔和阴影与圆角。`tray-icon` 只负责通知区域图标和鼠标事件，不再提供原生 Win32 `Menu`。
- **快速功能**：
  - 暂停/恢复鼠标规则（主开关）；
  - 反转垂直滚动、反转水平滚动（开关状态实时显示）；
  - 7 个滚轮速度预设（0.5×、0.75×、1×、1.25×、1.5×、2×、3×）；
  - 打开主窗口、打开设置、最小化到托盘、退出 Mouseloom。
  暂停/反转/速度快捷项调用 `set_global_*` 应用方法，始终作用于全局 `config.settings`（即使主界面正在编辑某个应用场景），并走现有 `commit()` 保存与热更新。
- **交互**：左键单击/双击通知区域图标恢复并激活主窗口；右键打开菜单，再次右键或按 `Esc` 收起；菜单失焦后自动关闭；菜单操作后保持打开以便连续调整。弹窗根据托盘图标的物理矩形放在图标上方，并限制在主显示器工作区内。
- **依赖**：直接依赖 `raw-window-handle 0.6`；`tray-icon` 及其传递依赖仍在，但不再挂载 `muda` 菜单。

## 可移植性与 PE 检查

- 沿用 `.cargo/config.toml` 的 `target-feature=+crt-static`；v0.2.4 exe 的导入表**不包含** `VCRUNTIME140.dll` 或 `api-ms-win-crt-*`。
- `dumpbin /dependents` 的剩余导入均为 Windows 自带组件（`kernel32.dll`、`user32.dll`、`gdi32.dll`、`d3d11.dll`、`dxgi.dll`、`dwrite.dll`、`shell32.dll`、`dwmapi.dll`、`comctl32.dll`、`icuuc.dll` 等）；`raw-window-handle` 不引入新的 DLL，`tray-icon` 使用 Windows Shell/User32 组件。
- PE：x64、PE32+、subsystem 2（Windows GUI），与之前版本使用同一构建配置。
- `Get-AuthenticodeSignature`：`NotSigned`。**没有数字签名**。从网络下载后 SmartScreen 可能提示“未知发布者”；请用上述 SHA-256 与来源核对。详细说明见 [troubleshooting.md](troubleshooting.md)。

## 干净目录运行与最终 Release 验证

1. 将最终 `mouseloom-v0.2.4-windows-x64.zip` 解压到新建的空目录，核对解压出的 `mouseloom.exe` SHA-256 与上表一致；文件版本为 `0.2.4`。
2. **启动即仅托盘**：以 `--minimized --no-hook` 启动后，主窗口 `IsWindowVisible=false`，进程存活，通知区域 `tray_icon_app` 窗口由该进程创建。没有主窗口的 `MainWindowHandle`，也不出现任务栏按钮。
3. **自绘快捷菜单**（在最终 Release exe 上执行）：
   - 向托盘窗口发送与真实右键相同的 `TrayIconEvent` 后，进程创建可见的 `Mouseloom 托盘菜单` 窗口（GPUI `WindowKind::PopUp`），窗口获得前台焦点，位置在托盘图标上方并落在主显示器工作区内。
   - 点击菜单中的快捷控制：全局 `reverse_vertical` 由 `true → false`、`reverse_horizontal` 由 `false → true`、速度变为 `1.5`、`enabled` 变为 `false`；再次点击主开关后 `enabled` 恢复 `true`。配置副本在每次点击后立即更新，菜单保持打开并重新渲染开关/速度状态。
   - 点击“打开主窗口”：隐藏的主窗口变为可见并获得焦点，菜单窗口关闭。
   - 再次打开菜单并使其失去激活（`WM_ACTIVATE` → inactive）：菜单自动关闭。再次打开并按 `Esc`：菜单关闭。
   - 快捷菜单的“打开设置”路径在 v0.2.4 调试构建上额外确认为 `Page::Settings`（图标/标题一致）。
4. **关闭选择框 → 隐藏到托盘**：对最终 Release exe 的主窗口发送 `WM_CLOSE`，出现关闭选择框；点击“最小化到托盘”后主窗口 `IsWindowVisible=false`，没有任务栏按钮/`MainWindowHandle`，进程仍存活。左键点击通知区域图标后主窗口恢复；右键菜单的“最小化到托盘”再次隐藏主窗口；右键菜单的“退出 Mouseloom”结束进程。
5. **真实钩子在隐藏后继续生效**（最终 Release exe，一次性配置：垂直反转、水平不反转、速度 1.5×、中键 → 粘贴）：
   - 正常启动最终 exe 后向主窗口发送 `WM_CLOSE`，选择“最小化到托盘”，确认主窗口隐藏、进程存活；
   - 启动独立 WinForms 探针，取得键盘焦点，注入中键、垂直滚轮和水平滚轮；
   - 探针日志（最终 Release exe，时间戳略）：

   ```text
   READY pid=15632
   TEXT MOUSELOOM-V024-RELEASE-TRAY-OK
   BOX WHEEL -180
   BOX HWHEEL 180
   ```

   中键被吞掉并合成 `Ctrl + V`，成功把剪贴板标记粘贴进探针文本框；垂直滚轮 `+120` 经反转 ×1.5 得到 `-180`；水平滚轮 `+120` 经 ×1.5 得到 `+180`。这些结果都发生在主窗口**完全隐藏**之后，证明“仅托盘图标”状态不会停止鼠标规则。
6. 测试结束后没有由本次测试启动的 `mouseloom` / `MouseProbe` 进程残留；`Mouseloom` 自启动注册表值不存在。

## 界面与交互

| 检查 | 验证构建 | 结果 |
| --- | --- | --- |
| `--minimized` 启动只有托盘图标、无主窗口/任务栏按钮 | Release | 通过 |
| 首次启动为 Mouseloom Light、新图标 | 调试/Release 目视 | 通过 |
| 托盘右键打开 GPUI 自绘菜单并获得焦点 | Release | 通过 |
| 快捷控制：暂停/恢复、垂直反转、水平反转、速度预设、配置保存 | Release | 通过 |
| 菜单再次右键/Esc/失焦关闭 | Release | 通过（失焦用 `WM_ACTIVATE` 模拟） |
| “打开主窗口”显示隐藏窗口并关闭菜单 | Release | 通过 |
| “打开设置”跳转设置页 | 调试构建 | 通过 |
| 关闭选择框“最小化到托盘”隐藏主窗口 | Release | 通过 |
| 左键单击托盘图标恢复主窗口 | Release | 通过 |
| 托盘菜单“最小化到托盘”隐藏主窗口 | Release | 通过 |
| 托盘菜单“退出 Mouseloom”结束进程 | Release | 通过 |
| 主窗口隐藏后真实鼠标钩子继续生效 | Release（最终 exe） | 通过 |
| 侧栏导航、动作选择器、应用选择器、命令面板等旧交互 | 旧版本调试构建 | 相关逻辑未改动；本轮未全量重跑所有保存路径 |

界面截图使用 `PrintWindow` 与桌面截图；托盘窗口通过隐藏的 `tray_icon_app` 窗口投递与真实鼠标一致的窗口消息，以及向 GPUI 弹窗投递鼠标/键盘消息完成点击与快捷键验证。菜单显示位置、快捷控制写入、隐藏/恢复、退出与真实钩子均经过实际进程验证。

## 本次没有证明的事情

- **不是全新 Windows 安装测试**：验证机装有 Visual Studio 和开发工具；通过静态 CRT 与导入表检查确认 exe 不依赖 VC++ Redistributable，但没有在没有任何开发工具的空白 Windows 虚拟机里重装测试。
- **Windows 11 没有在实体机上单独验证**；当前实测为 Windows 10 22H2 build 19045。
- **混合 DPI / 多显示器下的弹窗定位未单独实测**：当前显示器为单主屏 1920×1200、100% 缩放；`tray_menu_bounds()` 使用主显示器工作区与主窗口缩放因子，并做了工作区钳制。多显示器和 125%/150% 缩放下的精确位置欢迎反馈。
- **任务栏通知区域图标的可见性由 Windows 控制**：Windows 10 可能把新图标放进 `∧` 溢出区，应用无法强制固定；用户可手动把图标拖到任务栏。任务栏按钮的原生菜单由 Windows 提供（隐藏后没有任务栏按钮）。
- **不是代码签名发布**：没有证书，SmartScreen 信誉不会自动建立。
- **不保证控制所有程序的输入**：以管理员身份运行的程序、使用 Raw Input/反作弊的游戏、远程桌面或安全桌面可能忽略合成输入；`WH_MOUSE_LL` 无法可靠区分具体鼠标硬件，因此没有每设备配置。
- 没有在物理鼠标硬件滚轮上做人工手感评测；事件探针验证的是 hook 逻辑与系统输入输出。
- 没有自动化 GUI 回归测试套件。本次关闭/托盘/菜单验证由发布前手动脚本驱动真实窗口消息完成，不是 CI 中的自动 UI 测试。
- **主题不持久化是已知行为**：浅色为每次启动的默认值，当前会话可切到深色但不会写进配置。详见 [troubleshooting.md](troubleshooting.md)。

## 维护者复现清单

```powershell
# 1. 自动化检查
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy --release -p mouseloom -- -D warnings
cargo test --workspace
cargo build --release -p mouseloom

# 2. 检查 exe 的架构、子系统、静态 CRT 与哈希
dumpbin /nologo /headers target\release\mouseloom.exe
dumpbin /nologo /dependents target\release\mouseloom.exe
Get-FileHash target\release\mouseloom.exe -Algorithm SHA256

# 3. 解压 Release zip 到空目录，运行解压出的 exe：
#    .\mouseloom.exe --minimized --no-hook --config .\docs\examples\demo.json
#    确认主窗口不可见、进程存活，并只出现通知区域图标（Win10 可能在 ∧ 溢出区）。
#    左键点击图标：主窗口应恢复；右键：应出现 GPUI 自绘菜单。
#    在菜单里依次点击反转/速度/暂停/恢复，确认配置副本更新且菜单保持打开；
#    点击“打开主窗口”，确认主窗口恢复且菜单关闭；再次打开菜单验证 Esc/失焦关闭；
#    点击“最小化到托盘”应隐藏主窗口，点击“退出 Mouseloom”应结束进程。

# 4. 关闭选择框 → 最小化到托盘：
#    .\mouseloom.exe --config .\hooktest.json   # 一次性 hooktest：反转、1.5×、中键粘贴
#    发送 WM_CLOSE，点击“最小化到托盘”，确认主窗口 IsWindowVisible=false 且进程存活；
#    用 WinForms 探针取得焦点，注入中键、垂直 +120、水平 +120；
#    断言探针记录 TEXT、WHEEL -180、HWHEEL 180。

# 5. 退出后确认没有测试用 mouseloom/MouseProbe 进程，HKCU Run 中无本次写入的 Mouseloom 值。
```

如有与上述记录不一致的复现结果，请附上 Windows 版本（`winver`）、exe 的 SHA-256 和完整步骤提交 issue。
