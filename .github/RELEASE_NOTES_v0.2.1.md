# Mouseloom v0.2.1 — 首次公开发布

> 让鼠标，趁手一点。  
> 用 Rust + GPUI Kit 编写的本地优先 Windows 鼠标定制工具，受 LinearMouse 与 still-gpui 启发。

![Mouseloom 深色概览](https://raw.githubusercontent.com/sorrowfeng/mouseloom/v0.2.1/docs/screenshots/overview.png)

## 下载

| 文件 | 说明 |
| --- | --- |
| `mouseloom-v0.2.1-windows-x64.zip` | 推荐。包含 `mouseloom.exe`、README、许可证、docs 与截图 |
| `mouseloom.exe` | Windows 10/11 x64 单文件可执行程序 |
| `SHA256SUMS.txt` | 发布文件 SHA-256 |

**SHA-256**

```text
2e04a6e7ddb95efd2d9e630f5d36c6676ecdd045946fadd7c6400caaadf1616e  mouseloom.exe
e57ae11e51032eb06a3a784d206c906f84cdd4e313058d3beb8ddc384c8ae1f1  mouseloom-v0.2.1-windows-x64.zip
```

## 亮点

- **全新图标**：深墨绿圆角方块、正立奶油色鼠标、青色滚轮/侧键与一颗金色星芒；`.ico` 内含 10 个尺寸（16–256px），小尺寸轮廓更清晰。见 [图标尺寸对比](https://github.com/sorrowfeng/mouseloom/blob/v0.2.1/docs/assets/icon-montage.png)。
- **GPUI Kit 1.0 界面**：参考 still-gpui 的视觉系统，包含概览、滚轮、按键、应用场景、设置页；Mouseloom Light / Dark 两套主题、可折叠侧栏、`Ctrl+K` 命令面板、GPUI Kit Root 对话框与通知。
- **真正会生效的鼠标引擎**：基于 Windows `WH_MOUSE_LL` 钩子；垂直/水平滚轮反转与 0.5×–3× 倍率、中键/后退键/前进键的 24 种动作、按应用独立设置、配置热更新。
- **更可移植的 exe**：使用静态 MSVC CRT 构建，不依赖 `VCRUNTIME140.dll` / VC++ Redistributable；其余导入均为 Windows 自带系统组件。
- **完整文档**：README、架构说明、配置参考、故障排查、发布验证报告、第三方许可与致谢。

## 本次验证摘要

以下验证使用 **从最终 Release zip 解压到新建空目录后的 exe**（不是仓库 `target/` 里的中间产物）：

- 解压后的 exe SHA-256 与预期一致；x64 PE32+、Windows GUI 子系统；导入表无 `VCRUNTIME140.dll` 或 `api-ms-win-crt-*`；
- `--no-hook` 预览模式正常启动并渲染概览页，标题栏主题切换为浅色成功；
- 真实鼠标钩子（一次性测试配置：垂直反转、水平不反转、1.5×、中键 → 粘贴）：

  ```text
  BOX WHEEL -180
  BOX HWHEEL 180
  TEXT MOUSELOOM_FINAL_ZIP_OK
  ```

  原始注入的垂直/水平滚轮均为 `+120`；中键被拦截，合成的 `Ctrl + V` 成功粘贴剪贴板文本。
- 开机自启动开关能写入指向解压目录 exe 的 `--minimized` 注册表值，再次切换后正确清理；测试完成后注册表项不存在；
- `cargo fmt --all --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`（**28 passed / 0 failed**）全部通过。

完整记录与复现步骤见 [docs/verification.md](https://github.com/sorrowfeng/mouseloom/blob/v0.2.1/docs/verification.md)。

## 需要知道的边界

- **二进制未做代码签名**：首次从网络下载后 SmartScreen 可能显示“未知发布者”。请只从本 Release 下载并核对上面的 SHA-256；如果 SmartScreen 提示，选择“更多信息 → 仍要运行”，或者从源码构建。参见 [故障排查](https://github.com/sorrowfeng/mouseloom/blob/v0.2.1/docs/troubleshooting.md)。
- 本机实测环境是 **Windows 10 22H2（19045，x64）**；Windows 11 尚未在实体机上单独验证。
- 当前没有平滑滚动、指针加速度、手势、设备级配置、系统托盘菜单或自动更新器。
- 以管理员身份运行的程序、使用 Raw Input/反作弊的游戏、安全桌面或部分远程桌面程序可能忽略/绕过合成输入；不保证兼容所有应用。
- 明暗主题的选择保留在当前会话，重启后默认深色。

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
- [Lucide](https://lucide.dev) — 图标；
- 以及所有 Rust 依赖的维护者。

本项目使用 [MIT License](LICENSE)。
