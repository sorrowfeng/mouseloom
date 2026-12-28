# Mouseloom v0.2.3 — 关闭可选最小化，后台继续生效

> 关闭窗口不再等于退出程序：最小化到任务栏后，滚轮与按键规则继续工作。  
> 用 Rust + GPUI Kit 编写的本地优先 Windows 鼠标定制工具，受 LinearMouse 与 still-gpui 启发。

![关闭 Mouseloom 时选择最小化到任务栏或退出](https://raw.githubusercontent.com/sorrowfeng/mouseloom/v0.2.3/docs/screenshots/close-prompt.png)

## 下载

| 文件 | 说明 |
| --- | --- |
| `mouseloom-v0.2.3-windows-x64.zip` | 推荐。包含 `mouseloom.exe`、README、许可证、CHANGELOG、docs 与截图 |
| `mouseloom.exe` | Windows 10/11 x64 单文件可执行程序 |
| `SHA256SUMS.txt` | 发布文件的 SHA-256 |

**SHA-256**

```text
8c6043f31af981f026d7cec796e3f04fda61f1e6ac02a26a8ff2f4d19e3dfd00  mouseloom.exe
7c9faa5309f13d915fc462f1ae6c9274ea12523b5ea56930e2ac9d1a941bf2cd  mouseloom-v0.2.3-windows-x64.zip
```

## 本次更新

- **关闭时先选择，不再直接退出**：点击标题栏关闭按钮、按 `Alt+F4` 或使用任务栏“关闭窗口”，都会出现“关闭 Mouseloom？”选择框：
  - **最小化到任务栏**：只最小化窗口，任务栏按钮保留，鼠标钩子、输入线程和当前规则继续运行。
  - **退出 Mouseloom**：真正结束进程并卸载钩子。
  - **取消**：保持窗口与当前状态。
- **任务栏通知区域图标与右键菜单**：程序运行期间，通知区域显示 Mouseloom 图标。左键单击或双击恢复窗口；右键菜单提供“打开 Mouseloom”“最小化到任务栏”“退出 Mouseloom”。图标直接使用 exe 内嵌的简化应用图标。
- **`--minimized` 可随时找回**：以最小化方式启动（包括开机自启动）后，可通过通知区域图标恢复窗口或退出，不必只依赖任务栏按钮。
- **后台行为更明确**：`Ctrl+Q`、关闭选择框的“退出 Mouseloom”和通知区域菜单的“退出”会结束程序；最小化不会。
- **文档与验证更新**：新增关闭选择框截图，补充关闭/最小化/任务栏说明、故障排查与架构说明；`--help` 同步更新。

## 本次验证摘要

- **最终 Release zip** 解压到新建空目录，解压后的 exe SHA-256 与上面一致，FileVersion 为 `0.2.3`；
- 以 `--minimized --no-hook` 启动最终 exe，恢复后首页为 Mouseloom Light、设置页关于卡片显示 `v0.2.3`；触发 `WM_CLOSE` 后出现含三个选项的关闭框；选择“最小化到任务栏”后窗口 `IsIconic=true`，进程仍存活；
- 最终 exe 上验证了通知区域图标由该进程创建、左键恢复窗口、右键菜单的“打开 Mouseloom / 最小化到任务栏 / 退出 Mouseloom”三条命令；退出后进程与图标消失；
- **真实鼠标钩子在窗口最小化后继续生效**（v0.2.3 调试构建，使用隔离的单实例名，垂直反转、水平不反转、1.5×、中键 → 粘贴）：

  ```text
  BOX WHEEL -180
  BOX HWHEEL 180
  TEXT MOUSELOOM-V023-MINIMIZED-OK
  ```

  最小化之后注入的垂直/水平滚轮均为 `+120`；中键合成 `Ctrl + V` 成功粘贴剪贴板文本。
- `cargo fmt --all --check`、`cargo clippy --workspace --all-targets -- -D warnings`、release 目标的 `cargo clippy --release -p mouseloom -- -D warnings` 与 `cargo test --workspace`（**28 passed / 0 failed**）全部通过；release 构建无 warnings；
- 导入表不包含 `VCRUNTIME140.dll` 或 `api-ms-win-crt-*`，其余均为 Windows 自带组件。

完整记录与复现步骤见 [docs/verification.md](https://github.com/sorrowfeng/mouseloom/blob/v0.2.3/docs/verification.md)。

## 需要知道的边界

- **二进制未做代码签名**：首次从网络下载后 SmartScreen 可能显示“未知发布者”。请只从本 Release 下载并核对上面的 SHA-256；如果 SmartScreen 提示，选择“更多信息 → 仍要运行”，或者从源码构建。参见 [故障排查](https://github.com/sorrowfeng/mouseloom/blob/v0.2.3/docs/troubleshooting.md)。
- 本机实测环境是 **Windows 10 22H2（19045，x64）**；Windows 11 尚未在实体机上单独验证。
- **最终 Release exe 的真实钩子路径未在本轮重跑**：验证期间一个旧的 v0.2.2 发布实例仍在运行并占用标准单实例互斥体，因此最终 Release exe 以 `--no-hook` 验证关闭选择、最小化、通知区域菜单与退出；真实钩子与“最小化后继续生效”使用 v0.2.3 调试构建验证。相关实现不依赖 debug-only 开关，release 专属编译检查也通过。
- **任务栏通知区域图标的显示位置由 Windows 控制**：Windows 10 可能把新图标先收进 `∧` 溢出区，可在那里右键，或手动把图标拖到任务栏固定。
- 点击任务栏上的程序按钮（窗口按钮）时，其原生右键菜单由 Windows 提供；本版本新增的是通知区域图标的自定义菜单与窗口关闭选择。
- 以管理员身份运行的程序、使用 Raw Input/反作弊的游戏、安全桌面或部分远程桌面程序可能忽略/绕过合成输入；不保证兼容所有应用。
- 当前没有平滑滚动、指针加速度、手势、设备级配置或自动更新器。
- 明暗主题的选择保留在当前会话，重启后默认浅色，尚不持久化。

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
- [tray-icon](https://github.com/tauri-apps/tray-icon) / [muda](https://github.com/tauri-apps/muda) — 任务栏通知区域图标与原生菜单；
- [Lucide](https://lucide.dev) — 标准功能图标；
- 以及所有 Rust 依赖的维护者。

本项目使用 [MIT License](LICENSE)。
