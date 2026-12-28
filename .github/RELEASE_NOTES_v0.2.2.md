# Mouseloom v0.2.2 — 默认浅色与极简图标

> 默认使用更轻盈的 Mouseloom Light；界面图标和应用图标都更简洁。  
> 用 Rust + GPUI Kit 编写的本地优先 Windows 鼠标定制工具，受 LinearMouse 与 still-gpui 启发。

![Mouseloom v0.2.2 默认浅色概览页](https://raw.githubusercontent.com/sorrowfeng/mouseloom/v0.2.2/docs/screenshots/overview.png)

## 下载

| 文件 | 说明 |
| --- | --- |
| `mouseloom-v0.2.2-windows-x64.zip` | 推荐。包含 `mouseloom.exe`、README、许可证、CHANGELOG、docs 与截图 |
| `mouseloom.exe` | Windows 10/11 x64 单文件可执行程序 |
| `SHA256SUMS.txt` | 发布文件的 SHA-256 |

**SHA-256**

```text
52d2448049e325739c01905d5cb1cd727c3a989e8147c5f2b798ca8d2e70a2b0  mouseloom.exe
0aa6070eb850abc69b82216ced6b4e773fb83ba94064ec36035ca8bbd28e76fc  mouseloom-v0.2.2-windows-x64.zip
```

## 本次更新

- **默认主题改为 Mouseloom Light**：启动就是浅色；仍可在当前会话中通过标题栏按钮或 `Ctrl+Shift+T` 切换到深色。明暗选择暂不写入配置文件，重启后仍默认回到浅色。
- **11 个自绘极简界面图标**：由一两种几何形和单一描边组成，替换侧栏、命令面板的页面项、概览页主视觉/统计卡/隐私条，以及滚轮、按键、应用场景、设置页的导航型图标。包括单个圆角概览卡、带短轮槽的鼠标、无光芒指针、双卡片、双滑杆、单弧仪表、无勾盾牌与简单箭头；不再使用原先的 Lucide 通用图标组合。
- **界面细节一并收敛**：概览页“此刻的生效规则”和侧栏底部状态改用简单色点，应用场景卡片改用首字母色块，按键页“常用配方”去掉装饰星芒。窗口控件、搜索、明暗主题、关闭、加号、垃圾桶等功能性图标仍使用 GPUI Kit 的 Lucide 资产。
- **应用图标进一步简化**：深墨绿圆角方块 + 正立奶油色鼠标 + 深色滚轮槽 + 青色滚轮 + 一个青色侧键。去掉了轨道环、弧线、星芒、金色侧键与底部粒子；重新生成含 10 种尺寸（16–256px）的 ICO、PNG 与尺寸对比图。见 [图标尺寸对比](https://github.com/sorrowfeng/mouseloom/blob/v0.2.2/docs/assets/icon-montage.png)。
- **README 与截图更新**：主截图改为默认浅色界面，深色概览作为可选主题保留；补充新图标和验证说明。

## 本次验证摘要

以下验证使用 **从最终 Release zip 解压到新建空目录后的 `mouseloom.exe`**：

- 解压后的 exe SHA-256 与上面的值一致；最终 zip 再次解压后核对哈希并确认预览正常启动；
- `--no-hook` 预览模式默认显示 Mouseloom Light，新的自绘图标和设置页 `v0.2.2` 正常渲染；标题栏主题切换为浅色 → 深色 → 浅色（同一份干净目录 exe）；
- 真实鼠标钩子（一次性测试配置：垂直反转、水平不反转、1.5×、中键 → 粘贴）：

  ```text
  BOX WHEEL -180
  BOX HWHEEL 180
  TEXT MOUSELOOM-V022-MIDDLE-PASTE
  ```

  原始注入的垂直/水平滚轮均为 `+120`；中键被拦截，合成的 `Ctrl + V` 成功粘贴剪贴板文本。
- 开机自启动开关写入指向解压目录 exe 的 `--minimized` 注册表值，再次切换后正确删除；测试完成后 `Mouseloom` 自启动项不存在，且没有残留进程；
- 导入表不包含 `VCRUNTIME140.dll` 或 `api-ms-win-crt-*`，其余为 Windows 自带组件；
- `cargo fmt --all --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`（**28 passed / 0 failed**）全部通过。

完整记录与复现步骤见 [docs/verification.md](https://github.com/sorrowfeng/mouseloom/blob/v0.2.2/docs/verification.md)。

## 需要知道的边界

- **二进制未做代码签名**：首次从网络下载后 SmartScreen 可能显示“未知发布者”。请只从本 Release 下载并核对上面的 SHA-256；如果 SmartScreen 提示，选择“更多信息 → 仍要运行”，或者从源码构建。参见 [故障排查](https://github.com/sorrowfeng/mouseloom/blob/v0.2.2/docs/troubleshooting.md)。
- 本机实测环境是 **Windows 10 22H2（19045，x64）**；Windows 11 尚未在实体机上单独验证。
- 明暗主题的选择保留在当前会话，**重启后默认浅色**，尚不持久化。
- 添加/删除场景、动作选择器保存、命令面板与 `Ctrl+K`、侧栏折叠等交互在 0.2.1 或 0.2.2 调试构建上验证过；0.2.2 未改这些状态逻辑，本轮没有重跑所有保存路径，也没有自动化 GUI 回归测试。
- 当前没有平滑滚动、指针加速度、手势、设备级配置、系统托盘菜单或自动更新器。
- 以管理员身份运行的程序、使用 Raw Input/反作弊的游戏、安全桌面或部分远程桌面程序可能忽略/绕过合成输入；不保证兼容所有应用。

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
- [Lucide](https://lucide.dev) — 标准功能图标；
- 以及所有 Rust 依赖的维护者。

本项目使用 [MIT License](LICENSE)。
