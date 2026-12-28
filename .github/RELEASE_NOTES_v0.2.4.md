# Mouseloom v0.2.4 — 真正隐藏到托盘与自绘快捷菜单

> “最小化到托盘”现在会隐藏主窗口和任务栏按钮，只保留通知区域图标；右键菜单改为跟随 Mouseloom 主题的 GPUI 自绘快捷面板。  
> 用 Rust + GPUI Kit 编写的本地优先 Windows 鼠标定制工具，受 LinearMouse 与 still-gpui 启发。

![Mouseloom v0.2.4 自绘托盘快捷菜单](https://raw.githubusercontent.com/sorrowfeng/mouseloom/v0.2.4/docs/screenshots/tray-menu.png)

## 下载

| 文件 | 说明 |
| --- | --- |
| `mouseloom-v0.2.4-windows-x64.zip` | 推荐。包含 `mouseloom.exe`、README、许可证、CHANGELOG、docs 与截图 |
| `mouseloom.exe` | Windows 10/11 x64 单文件可执行程序 |
| `SHA256SUMS.txt` | 发布文件的 SHA-256 |

**SHA-256**

```text
a28a5f28c5841ad932adb42e3fd6ce218b2ddcce2de2b3cc828b1a37fa7735fc  mouseloom.exe
a1e68344205fdf0c783af0196dd7fec208a7876960ad5936521ce21fdbc8995a  mouseloom-v0.2.4-windows-x64.zip
```

## 本次更新

- **修复“最小化后主界面还在”**：关闭选择框的“最小化到托盘”现在通过 `ShowWindow(SW_HIDE)` 真正隐藏主窗口，任务栏按钮和 `Alt+Tab` 项都会消失，只留下任务栏通知区域的 Mouseloom 图标。`--minimized`（含开机自启动）采用同一隐藏路径。
- **自绘 GPUI 托盘快捷菜单**：右键通知区域图标打开无边框 GPUI `WindowKind::PopUp` 弹窗，使用当前 Mouseloom Light/Dark 的 `popover`、`border`、`primary`、`accent`、`danger` 等主题 token 与自绘图标，带圆角、柔和阴影和状态开关；不再使用系统经典 Win32 菜单。
- **右键即可快速操作**：
  - 暂停 / 恢复鼠标规则（并显示“运行中/已暂停”）；
  - 反转垂直滚动、反转水平滚动（开关状态实时显示）；
  - 7 档滚轮速度预设：0.5×、0.75×、1×、1.25×、1.5×、2×、3×；
  - 打开主窗口、打开设置、最小化到托盘、退出 Mouseloom。
- **始终作用于全局设置**：即使主界面正在编辑某个应用场景，菜单里的快捷控制也会修改全局规则并立即保存、热更新引擎；菜单保持打开，便于连续调整。
- **行为细节**：左键单击/双击通知区域图标恢复主窗口；再次右键或按 `Esc` 收起菜单；点击菜单外部自动关闭；弹窗放在托盘图标上方并限制在主显示器工作区内。
- **调整 Windows 快捷菜单的研究结论**：常见的 GPUI 托盘方案（`gpui-tray`、Zed 的 Tray 草案）在 Windows 上仍使用 `tray-icon`/Win32 原生菜单，样式由系统决定、难以匹配应用主题；本版保留 `tray-icon` 只做图标与事件，把右键菜单改为 GPUI 自绘弹窗。

## 本次验证摘要

以下验证使用 **从最终 Release zip 解压到新建空目录后的 `mouseloom.exe`**（SHA-256 与上面一致，版本 `0.2.4`）：

- `--minimized --no-hook` 启动后主窗口 `IsWindowVisible=false`，进程存活，只创建通知区域图标窗口；没有主窗口 `MainWindowHandle` 或任务栏按钮；
- 右键托盘图标打开 GPUI 弹窗并获得焦点；依次点击垂直反转、水平反转、1.5× 速度预设、主开关后，配置副本即时变为 `reverse_vertical=false`、`reverse_horizontal=true`、`speed=1.5`、`enabled=false`，再次点击主开关恢复 `enabled=true`，菜单全程保持打开；
- 点击“打开主窗口”会显示隐藏窗口并关闭菜单；失焦与 `Esc` 都能关闭菜单；
- 关闭选择框选择“最小化到托盘”后主窗口隐藏、进程存活；左键点击托盘图标恢复主窗口；菜单“最小化到托盘”隐藏窗口，菜单“退出 Mouseloom”结束进程；
- **真实鼠标钩子在主窗口隐藏后仍生效**（最终 Release exe，垂直反转、水平不反转、1.5×、中键 → 粘贴）：

  ```text
  READY pid=15632
  TEXT MOUSELOOM-V024-RELEASE-TRAY-OK
  BOX WHEEL -180
  BOX HWHEEL 180
  ```

  中键合成 `Ctrl + V` 成功粘贴剪贴板文本；最小化后注入的垂直/水平滚轮均为 `+120`，分别得到 `-180` 与 `+180`。最终 zip 的干净目录验证中也再次复现（标记 `MOUSELOOM-V024-FINAL-ZIP-OK`）。
- `cargo fmt --all --check`、`cargo clippy --workspace --all-targets -- -D warnings`、release 目标的 `cargo clippy --release -p mouseloom -- -D warnings` 与 `cargo test --workspace`（**28 passed / 0 failed**）全部通过；release 构建无 warnings；
- 导入表不包含 `VCRUNTIME140.dll` 或 `api-ms-win-crt-*`，其余均为 Windows 自带组件。

完整记录与复现步骤见 [docs/verification.md](https://github.com/sorrowfeng/mouseloom/blob/v0.2.4/docs/verification.md)。

## 需要知道的边界

- **二进制未做代码签名**：首次从网络下载后 SmartScreen 可能显示“未知发布者”。请只从本 Release 下载并核对上面的 SHA-256；如果 SmartScreen 提示，选择“更多信息 → 仍要运行”，或者从源码构建。参见 [故障排查](https://github.com/sorrowfeng/mouseloom/blob/v0.2.4/docs/troubleshooting.md)。
- 本机实测环境是 **Windows 10 22H2（19045，x64）**；Windows 11 尚未在实体机上单独验证。
- 托盘菜单的位置与自动关闭在单个 1920×1200 主显示器、100% 缩放下验证；**多显示器与混合 DPI 下的精确位置尚未单独测试**，欢迎反馈。
- **通知区域图标的显示位置由 Windows 控制**：Windows 10 可能把新图标先收进 `∧` 溢出区，可在那里右键或手动拖到任务栏固定。主窗口隐藏后没有任务栏按钮；任务栏按钮的右键菜单属于 Windows 原生行为。
- 以管理员身份运行的程序、使用 Raw Input/反作弊的游戏、安全桌面或部分远程桌面程序可能忽略/绕过合成输入；不保证兼容所有应用。
- 当前没有平滑滚动、指针加速度、手势、设备级配置或自动更新器；明暗主题的选择保留在当前会话，重启后默认浅色。

## 从源码构建

需要 Rust 1.101.0 与 MSVC Build Tools：

```powershell
git clone https://github.com/sorrowfeng/mouseloom.git
cd mouseloom
cargo run -p mouseloom
# 或
cargo build --release -p mouseloom
```

详细说明、截图与配置参考见 [README](https://github.com/sorrowfeng/mouseloom#readme)。

## 致谢

- [LinearMouse](https://github.com/linearmouse/linearmouse) — 产品思路；
- [still-gpui](https://github.com/sorrowfeng/still-gpui) — 界面架构与 Still 主题参考；
- [GPUI](https://gpui.rs) / [GPUI Kit](https://gpui-kit.com) — Rust 原生界面与组件；
- [tray-icon](https://github.com/tauri-apps/tray-icon) — Windows 任务栏通知区域图标与鼠标事件；
- [gpui-tray](https://github.com/domenkozar/gpui-tray) — GPUI 托盘接入方案的参考；
- [Lucide](https://lucide.dev) — 标准功能图标；
- 以及所有 Rust 依赖的维护者。

本项目使用 [MIT License](LICENSE)。
