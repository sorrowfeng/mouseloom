<div align="center">
  <img src="docs/assets/icon-256.png" width="112" alt="Mouseloom 应用图标" />
  <h1>Mouseloom</h1>
  <p><strong>让鼠标，趁手一点。</strong></p>
  <p>一个用 <strong>Rust + GPUI Kit</strong> 编写的、本地优先的 Windows 鼠标定制工具。<br />产品思路来自 <a href="https://linearmouse.app">LinearMouse</a>，界面参考 <a href="https://github.com/sorrowfeng/still-gpui">still-gpui</a>。</p>
  <p>
    <a href="https://github.com/sorrowfeng/mouseloom/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/sorrowfeng/mouseloom/actions/workflows/ci.yml/badge.svg" /></a>
    <a href="https://github.com/sorrowfeng/mouseloom/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/sorrowfeng/mouseloom?style=flat-square" /></a>
    <img alt="Rust 1.101+" src="https://img.shields.io/badge/Rust-1.101%2B-EA6A2C?style=flat-square&logo=rust&logoColor=white" />
    <img alt="GPUI Kit 1.0" src="https://img.shields.io/badge/GPUI%20Kit-1.0-173B2E?style=flat-square" />
    <img alt="Windows 10 | 11 x64" src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-3B7CC4?style=flat-square&logo=windows11&logoColor=white" />
    <img alt="MIT License" src="https://img.shields.io/badge/License-MIT-C8F16D?style=flat-square" />
  </p>
  <p>
    <a href="https://github.com/sorrowfeng/mouseloom/releases/latest"><strong>下载最新版</strong></a>
    ·
    <a href="docs/verification.md">验证报告</a>
    ·
    <a href="docs/configuration.md">配置参考</a>
    ·
    <a href="docs/architecture.md">架构说明</a>
  </p>
</div>

![Mouseloom Light 浅色概览页（默认主题）](docs/screenshots/overview.png)

> **English in one line:** Mouseloom is a local-first, open-source Windows mouse customizer built with Rust and GPUI Kit, with a calm light/dark interface inspired by still-gpui. It brings scroll inversion and speed, button remapping, and per-app profiles to Windows 10/11 without accounts, telemetry, or cloud dependencies.

## 下载

前往 **[GitHub Releases](https://github.com/sorrowfeng/mouseloom/releases/latest)** 下载最新版本：

| 文件 | 内容 |
| --- | --- |
| `mouseloom-v0.2.4-windows-x64.zip` | `mouseloom.exe`、README、LICENSE、CHANGELOG、第三方许可、docs 与截图 |
| `mouseloom.exe` | 单独的 Windows x64 可执行文件 |
| `SHA256SUMS.txt` | 发布文件的 SHA-256 校验值 |

**运行要求：** Windows 10（建议 22H2 或更新）或 Windows 11，x64。v0.2.4 使用静态 MSVC C 运行库构建，**不需要**单独安装 VC++ Redistributable；其余依赖是 D3D11、DXGI、DirectWrite、DWM 等 Windows 自带组件。

**关于 SmartScreen 与数字签名：** 当前 release **没有购买代码签名证书，是未签名程序**。首次从浏览器下载运行时，Windows SmartScreen 可能提示“未知发布者”，这是未签名程序的正常表现，不代表文件一定损坏。请只从本仓库的 Release 下载，并用校验值核对：

```powershell
Get-FileHash .\mouseloom.exe -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

如果你不希望信任预编译二进制，可以从源码构建，整个过程只使用 crates.io 的公开依赖：

```powershell
git clone https://github.com/sorrowfeng/mouseloom.git
cd mouseloom
cargo build --release -p mouseloom
```

本次发布实际验证过的场景、校验值和限制见 **[验证报告](docs/verification.md)**。

## 为什么是 Mouseloom？

LinearMouse 把“按自己的直觉使用鼠标”做得很好，但它只面向 macOS。Windows 上想要类似体验，往往要安装驱动套件、注册账号，或者同时开好几个工具。

Mouseloom 是一次更轻的尝试：

- **原生桌面应用**：界面使用 [GPUI](https://gpui.rs) 直接渲染，组件与覆盖层来自 [GPUI Kit 1.0](https://gpui-kit.com)，设计参考 [still-gpui](https://github.com/sorrowfeng/still-gpui)。没有 WebView、Electron 或浏览器运行时。
- **规则真的会生效**：通过 Windows `WH_MOUSE_LL` 低级鼠标钩子拦截输入，再由独立工作线程合成修改后的事件。
- **本地优先**：配置是一份可读的 JSON；没有账号、遥测和联网请求，也没有自动更新器。
- **可读、可改、可贡献**：核心策略是与平台无关的 Rust crate，界面、钩子、配置持久化分层清楚，并配有测试、验证记录和架构说明。
- **在 Windows 上打磨过**：处理了低级钩子的 32 位重入标签与 Windows 标题栏命中测试问题，release 构建使用静态 CRT，并从干净目录做过端到端验证。

## 功能

| 模块 | 现在可以做什么 |
| --- | --- |
| **滚轮** | 垂直、水平方向独立反转；0.5×、0.75×、1×、1.25×、1.5×、2×、3× 预设，以及 0.05× 微调；速度支持小数余量累计，不会丢掉高精度滚轮的零头。 |
| **按键** | 重映射滚轮中键、后退键（X1）和前进键（X2），共 **24 个动作**：保持默认、禁用、5 种鼠标按键、6 种编辑快捷键、5 种标签页动作、6 种媒体键。 |
| **应用场景** | 从当前打开的应用窗口里选一个，立即保存一套独立的滚轮与按键设置；目前按前台进程的可执行文件名进行不区分大小写的匹配。 |
| **即时生效** | 每次修改都会自动保存为 JSON，同时热更新给鼠标引擎；右上角总开关可随时暂停全部规则。 |
| **界面与主题** | 参考 still-gpui 的暖纸/墨色/青绿视觉系统；Mouseloom Light / Dark 两套完整主题、可折叠侧栏、`Ctrl+K` 命令面板、GPUI Kit 的 Button / Switch / Dialog / Notification。 |
| **桌面细节** | 关闭时可选择**最小化到托盘**（主窗口隐藏、只保留通知区域图标，鼠标规则继续生效）或退出；任务栏通知区域图标有主题一致的自绘快捷菜单与左键恢复；支持开机自启动（登录后仅托盘图标并保持引擎运行）、单实例保护和损坏配置的自动备份与恢复。 |

<p align="center">
  <img src="docs/screenshots/picker.png" width="49%" alt="动作选择器，展示全部 24 个动作" />
  <img src="docs/screenshots/profiles.png" width="49%" alt="应用场景管理页" />
</p>

<p align="center">
  <img src="docs/screenshots/settings.png" width="49%" alt="GPUI Kit 风格的设置页" />
  <img src="docs/screenshots/overview-dark.png" width="49%" alt="可选的 Mouseloom Dark 深色主题概览" />
</p>

主页与主要页面使用默认的 **Mouseloom Light** 浅色主题，右下是同一版界面的可选 **Mouseloom Dark** 深色主题。右上角按钮或 `Ctrl+Shift+T` 可随时切换，重启后仍默认回到浅色。

更多界面截图：[滚轮](docs/screenshots/scroll.png) · [按键](docs/screenshots/buttons.png) · [命令面板](docs/screenshots/palette.png) · [深色概览](docs/screenshots/overview-dark.png)

## 关闭、托盘与快捷菜单

![关闭 Mouseloom 时选择最小化到托盘或退出](docs/screenshots/close-prompt.png)

点击标题栏关闭按钮或按 `Alt+F4` 不会直接退出，而是先让你选择：

- **最小化到托盘**：主窗口**完全隐藏**，不再占用任务栏按钮或 `Alt+Tab`；鼠标钩子、后台线程和当前规则继续运行。任务栏通知区域只留下 Mouseloom 图标。
- **退出 Mouseloom**：真正停止程序，卸载鼠标钩子并移除任务栏通知区域图标。`Ctrl+Q` 也会直接退出。
- **取消**：保持当前窗口与规则不变。

程序运行时，任务栏通知区域（系统托盘）会有 Mouseloom 图标：

- **左键单击或双击**：恢复并激活主窗口。Windows 10 可能把新出现的通知区域图标先放进 `∧` 溢出区，将它拖到任务栏即可固定显示。
- **右键**：在图标旁打开 GPUI 自绘的快捷菜单（跟随当前 Light/Dark 主题，不使用系统经典菜单）：

<p align="center">
  <img src="docs/screenshots/tray-menu.png" width="340" alt="Mouseloom 托盘快捷菜单" />
</p>

  菜单内可以直接：**暂停/恢复鼠标规则**、**反转垂直滚动**、**反转水平滚动**、选择 7 个**滚轮速度预设**之一、**打开主窗口**、**打开设置**、**最小化到托盘**、**退出 Mouseloom**。这些快捷控制始终作用于**全局设置**并立即保存与生效，即使主界面当时正在编辑某个应用场景。点击菜单外部或按 `Esc` 关闭菜单；再次右键通知区域图标也可以收起。

## 界面设计：参考 still-gpui，使用 GPUI Kit

[still-gpui](https://github.com/sorrowfeng/still-gpui) 不是一个可安装的组件库，而是一个用 Rust + [GPUI Kit](https://gpui-kit.com) 写成的开源示例应用。Mouseloom 0.2.0 起采用与它相同的做法：

- **一个入口依赖**：应用只直接依赖 `gpui-kit = "=1.0.0"`，通过 GPUI Kit 使用 GPUI 0.3；GPUI Kit 再提供 `gpui-component`、主题、Lucide 图标与 Root 覆盖层。
- **Root 统一管理覆盖层**：动作选择器、应用选择器、移除/重置确认、通知和命令面板都通过 `window.open_dialog` / `window.push_notification` 挂载，不再手写绝对定位的遮罩。
- **组件化界面**：`Sidebar`、`TitleBar`、`Button`、`Switch`、`Dialog`、`Command` 等 GPUI Kit 组件负责交互；配色全部来自主题 token，自定义卡片与图标气泡由语义 token 组合而成，不写死十六进制颜色。
- **两套完整主题**：`themes/mouseloom.json` 提供 “Mouseloom Light / Dark”；**默认使用 Mouseloom Light 浅色主题**，可通过标题栏按钮或 `Ctrl+Shift+T` 切换到深色，切换后同一套布局立即适配。主题色板和 token 结构改编自 still-gpui 的 Still 主题（MIT），详见 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。
- **自绘的简洁图标**：v0.2.2 起，侧栏、命令面板页面项、主页主视觉、统计卡与页面标题使用 `crates/mouseloom-app/assets/icons/app/` 中的 11 个自绘单色线性图标：单个圆角概览卡、短轮标鼠标、无光芒指针、双卡片、双滑杆、单弧仪表、无勾盾牌和简单箭头。图标只由一两种几何形组成；标准窗口控件（搜索、明暗主题、关闭等）仍使用 GPUI Kit 的 Lucide 图标。
- **布局节奏**：暖色近黑背景、低对比度卡片、青绿主色与少量图表色；概览页的渐变主卡 + 右侧“此刻的生效规则”卡片、三列统计卡、底部隐私条，沿用 Still Today 页的信息层级。
- **Windows 细节**：GPUI Kit `TitleBar` 的自定义拖拽区域在 Windows 上会作为原生 `HTCAPTION`；Mouseloom 把可点击的标题栏控件作为独立、可遮挡的图层画在 `TitleBar` 之上，同时保留原生拖拽与最小化/最大化/关闭按钮。关闭请求由 `WM_CLOSE` 拦截并转为选择对话框；`src/tray.rs` 用 `ShowWindow(SW_HIDE)` 真正隐藏主窗口并管理通知区域图标；右键菜单由 `src/tray_menu.rs` 的 GPUI `WindowKind::PopUp` 窗口绘制，因此能复用主题 token，而不是使用不可定制的原生 Win32 菜单。

界面源码位于 `crates/mouseloom-app/src/views/`（各页面与侧栏）、`app.rs`（状态、对话框、命令面板、标题栏）、`tray_menu.rs`（托盘快捷菜单）、`ui.rs`（小型展示助手）与 `themes/mouseloom.json`。

### 图标

![Mouseloom 图标在 16–256px 尺寸下的实际渲染](docs/assets/icon-montage.png)

v0.2.2 进一步简化了应用图标：深墨绿圆角方块上只保留一只**正立奶油色鼠标**，配深色滚轮槽、一个青色滚轮和一个青色侧键。去掉了轨道环、弧线、星芒、金色侧键和底部粒子，让轮廓在 16px / 24px / 32px 的任务栏与标题栏尺寸下依然清晰。图标用 `scripts/make_icon.py` 生成，`.ico` 内含 16、20、24、32、40、48、64、96、128、256 十种尺寸；生成脚本只依赖 Pillow，不是应用构建依赖。

## 快速开始

### 环境要求（从源码构建）

- Windows 10 或 Windows 11（x64）
- [Rust](https://rustup.rs) `1.101.0`（项目里的 `rust-toolchain.toml` 会自动选择）
- MSVC Build Tools（Visual Studio 2022 的“使用 C++ 的桌面开发”工作负载即可）

不需要管理员权限。首次构建需要联网获取 crates.io 依赖；`.cargo/config.toml` 已启用静态 CRT。

### 构建与运行

```powershell
git clone https://github.com/sorrowfeng/mouseloom.git
cd mouseloom

# 开发构建
cargo run -p mouseloom

# 发布构建。产物是一个自包含的 Windows x64 单文件：
# target\release\mouseloom.exe
cargo build --release -p mouseloom
```

首次启动时，Mouseloom 会创建 `%APPDATA%\Mouseloom\config.json` 并立即启用鼠标引擎。右上角的开关可以在不退出程序的情况下暂停/恢复接管。

只想先看看界面、不想让程序接触真实鼠标输入时，使用预览模式：

```powershell
cargo run -p mouseloom -- --no-hook --config docs\examples\demo.json
```

`docs\examples\demo.json` 是一份带两个应用场景的演示配置。预览模式中的修改仍会写回你用 `--config` 指定的文件，所以想随便试改时请先复制一份。

### 命令行选项

| 选项 | 作用 |
| --- | --- |
| `--config <路径>` | 使用指定的 JSON 配置，而不是 `%APPDATA%\Mouseloom\config.json`。 |
| `--no-hook` | 只打开界面；不安装鼠标钩子、不拦截输入，也不占用单实例锁。 |
| `--minimized` | 启动后隐藏到任务栏通知区域，只保留托盘图标；开机自启动项使用它。 |
| `-h`, `--help` | 打印帮助。 |
| `-V`, `--version` | 打印版本。 |

## 使用方式

1. **滚轮**：选择“垂直滚动”或“水平滚动”的标准/反转；在速度卡片点预设，或用 `−` / `+` 以 0.05× 微调。“正在配置”里的按钮用于切换全局设置或某个应用场景。
2. **按键**：点击某一行的动作按钮，打开动作选择器。选择“粘贴”后，选中文字再按鼠标中键会发送一次 `Ctrl + V`；选择鼠标按键类动作时，按下与抬起会成对发送，不会卡键。
3. **应用场景**：在“应用场景”页点“添加应用场景”，从当前有可见窗口的应用里选一个。新场景会复制当前全局设置，之后可独立调整。当该应用在前台时，使用它的设置；其余时间继续使用全局设置。
4. **暂停**：右上角总开关关闭后，钩子立即放行全部滚轮和按键事件，但不会丢失你的规则；再次打开即可继续。
5. **关闭**：点右上角关闭按钮时选择“最小化到托盘”，主窗口会完全隐藏，程序只留通知区域图标并继续工作；点击该图标可恢复主窗口，右键快捷菜单可以暂停规则、切换反转/速度、打开设置或退出。

> 鼠标左键和右键不会被接管。这是有意为之：只允许重映射中键和两个侧键，以免把自己锁在无法点击“暂停”的状态里。

### 快捷键

| 快捷键 | 动作 |
| --- | --- |
| `Ctrl + K` | 打开命令面板：搜索并跳转页面、暂停/恢复规则、切换主题、添加场景。 |
| `Ctrl + B` | 折叠或展开侧栏。 |
| `Ctrl + Shift + T` | 在 Mouseloom Light / Dark 之间切换。 |
| `Ctrl + 1` … `Ctrl + 5` | 概览 / 滚轮 / 按键 / 应用场景 / 设置。 |
| `Ctrl + N` | 打开“添加应用场景”。 |
| `Ctrl + ,` | 打开设置。 |
| `Ctrl + Q` | 退出 Mouseloom。 |

## 配置

配置是可读、可备份的 JSON，保存位置为 `%APPDATA%\Mouseloom\config.json`（可用 `--config` 覆盖）。例如，把全局滚轮设为垂直反转、速度 1.25×，并让鼠标中键发送粘贴：

```json
{
  "version": 1,
  "enabled": true,
  "settings": {
    "scrolling": {
      "reverse_vertical": true,
      "reverse_horizontal": false,
      "speed": 1.25
    },
    "buttons": {
      "middle": "paste",
      "back": "default",
      "forward": "default"
    }
  },
  "profiles": [
    {
      "id": "chrome-demo",
      "name": "Chrome",
      "apps": ["chrome.exe"],
      "settings": {
        "scrolling": {
          "reverse_vertical": true,
          "reverse_horizontal": false,
          "speed": 1.0
        },
        "buttons": {
          "middle": "paste",
          "back": "default",
          "forward": "default"
        }
      }
    }
  ]
}
```

- 完整的字段列表、所有动作值与匹配规则见 **[配置参考](docs/configuration.md)**。
- 场景保存的是**完整设置**而非稀疏补丁：它创建时复制全局设置，之后修改全局不会回溯已创建的场景；可以在滚轮/按键页的“正在配置”里点“同步当前全局设置”。
- 同时匹配多个场景时，配置文件里靠后的场景优先；界面里新添加的重复应用会被过滤。
- 推荐通过界面修改；如果手动编辑 JSON，请重启 Mouseloom。配置文件损坏或版本过新时，启动过程会把原文件备份为 `config.backup-<时间戳>.json` 再恢复默认值，并在界面中提示。
- 每次保存都会先写入同目录的临时文件，再用原子重命名替换正式文件。

## 工作原理

```text
┌──────────────────────────────┐       ┌─────────────────────────────┐
│ GPUI 主线程                   │       │ 鼠标钩子线程                 │
│ GPUI Kit 视图 / 状态 / 自动保存 │       │ WH_MOUSE_LL + 消息泵         │
└──────────────┬───────────────┘       └──────────────┬──────────────┘
               │ ArcSwap 热更新配置                    │ 读取配置 + 前台 exe
               ▼                                      ▼
        ┌──────────────────────┐     事件队列   ┌──────────────────────┐
        │ mouseloom-core       │◀─────────────│ 输入合成工作线程       │
        │ 滚动缩放 / 匹配 / 校验 │              │ SendInput            │
        └──────────────────────┘              └──────────────────────┘
```

滚轮事件在钩子里计算新增量，然后**吞掉原始事件并由工作线程合成替换事件**。这比在原位修改 `MSLLHOOKSTRUCT` 更可靠：Windows 仍会把原始输入投递给目标窗口。合成事件用专属 `dwExtraInfo` 标签避免被自己再次处理；该标签刻意保持 32 位以内，因为 64 位值在 `WH_MOUSE_LL` 回调中会被截断（这正是端到端测试中发现并修复的问题）。

详细线程模型、失败路径和安全考虑见 **[架构说明](docs/architecture.md)**。

## 验证：这个 exe 真的能用吗？

**简短回答：v0.2.4 的最终 Release exe 在 Windows 10 22H2（19045，x64）上通过了从干净目录解压启动、仅托盘启动、关闭选择框、自绘快捷菜单、全局快捷控制、隐藏/恢复、真实鼠标钩子在隐藏后继续生效以及退出流程的验证。** 验证覆盖了最终 Release zip 解压出的 exe，而不只是编译通过。

发布前会检查：

- 从空的临时目录解压 Release zip，只运行解压出来的 `mouseloom.exe`，不依赖开发目录、DLL 或 VC++ Redistributable；
- PE 头为 x64 GUI 子系统，导入表不再包含 `VCRUNTIME140.dll` 或 `api-ms-win-crt-*`（静态 CRT）；
- `--minimized --no-hook` 启动后主窗口 `IsWindowVisible=false`、进程存活，只留下任务栏通知区域图标（没有任务栏按钮和 `Alt+Tab` 项）；
- 右键通知区域图标会出现 **GPUI 自绘快捷菜单**并获得焦点；点击暂停/恢复、垂直/水平反转、速度预设后，配置副本即时更新且菜单保持打开；点击“打开主窗口”会恢复隐藏窗口并关闭菜单；失焦与 `Esc` 都会关闭菜单；
- 关闭选择框选择“最小化到托盘”后主窗口完全隐藏，进程仍存活；左键单击托盘图标可恢复窗口；菜单“最小化到托盘”隐藏窗口，菜单“退出 Mouseloom”结束进程；
- 主窗口隐藏后，最终 Release exe 的真实 `WH_MOUSE_LL` 钩子仍记录 `WHEEL -180`、`HWHEEL 180`、`TEXT MOUSELOOM-V024-RELEASE-TRAY-OK`（中键粘贴）；
- 28 项自动化测试通过，`cargo fmt --all --check`、`cargo clippy --workspace --all-targets -- -D warnings` 与 release 目标的 `cargo clippy --release -p mouseloom -- -D warnings` 均通过。

添加/删除场景、动作选择器、命令面板与 `Ctrl+K`、侧栏折叠等交互已经在旧版本的调试构建上验证；0.2.4 没有改动这些状态逻辑，本轮也没有重跑所有保存路径。完整说明见验证报告。

**边界与诚实说明：** 本机实测环境是 Windows 10 22H2；Windows 11 尚未在实体机上单独验证。exe 未做代码签名，SmartScreen 可能提示“未知发布者”。以管理员身份运行的程序、使用 Raw Input/反作弊的游戏可能忽略合成输入；这属于低级钩子方案的已知限制。完整记录、校验值和复现步骤见 **[验证报告](docs/verification.md)**。

## 开发

```powershell
# 全部测试
cargo test --workspace

# 格式与 lint
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings

# 带调试跟踪的钩子日志（仅 debug 构建；先准备一份一次性配置）
New-Item -ItemType Directory -Force .dev | Out-Null
Copy-Item docs\examples\demo.json .dev\hooktest.json
$env:MOUSELOOM_TRACE = "1"
cargo run -p mouseloom -- --config .dev\hooktest.json

# 已有发布版占用单实例互斥量时，可用仅 debug 生效的独立测试实例名
$env:MOUSELOOM_TEST_INSTANCE = "dev"
cargo run -p mouseloom -- --config .dev\hooktest.json

# 重新生成图标（需要 Pillow；不需要它也能构建应用）
python scripts/make_icon.py
```

工作区结构：

```text
crates/
  mouseloom-core/     与平台无关的配置模型、校验、持久化、滚动缩放数学
  mouseloom-app/      GPUI Kit 界面、Windows 鼠标钩子、输入合成、自启动
    src/views/        侧栏与概览 / 滚轮 / 按键 / 应用场景 / 设置页
    src/app.rs        状态迁移、Root 对话框、命令面板、标题栏
    src/theme.rs      GPUI Kit 主题注册与明暗切换
    src/icons.rs      自绘界面图标的注册与资产委托
    src/tray.rs       通知区域图标、隐藏/恢复主窗口的 Win32 包装与定位
    src/tray_menu.rs  自绘托盘快捷菜单（GPUI PopUp、主题 token、快捷操作）
    assets/           应用图标（.ico / .png）与 assets/icons/app/ 下的 11 个自绘 SVG
themes/
  mouseloom.json      Mouseloom Light / Dark 语义 token（改编自 still-gpui）
docs/
  architecture.md     线程、事件流、注入与重入保护、UI 结构
  configuration.md    配置字段与所有动作值
  verification.md     发布验证记录与复现步骤
  troubleshooting.md  常见问题（SmartScreen、钩子、高权限程序等）
  screenshots/        README 使用的界面截图
  examples/demo.json  可直接用于 --no-hook 的演示配置
licenses/             第三方许可文本
scripts/make_icon.py  生成应用图标（需要 Pillow）
```

贡献前请阅读 [CONTRIBUTING.md](CONTRIBUTING.md)。发现安全问题请按 [SECURITY.md](SECURITY.md) 私下报告；使用中遇到问题可先看 [故障排查](docs/troubleshooting.md)。

## 已知限制与路线图

Mouseloom 0.2.4 是一个**可用的 MVP**，不是 LinearMouse 的完整移植。当前明确不做或尚未支持：

- 目标平台是 Windows 10/11；本机实测为 Windows 10 22H2，macOS 和 Linux 后端仍欢迎社区贡献。
- 没有平滑滚动/惯性滚动、指针加速度、系统指针速度或 DPI 调节；这些是路线图项目，不是隐藏功能。
- 仅支持中键、后退键和前进键三个按键来源；不做左/右键重映射。尚不支持按键组合、长按、滑动手势或每个设备独立配置（`WH_MOUSE_LL` 本身不提供稳定的物理设备标识）。
- 以更高完整性级别运行的前台程序可能无法被普通权限进程读取，此时会安全地回退到全局设置。
- 使用 Raw Input 或反作弊保护的程序可能忽略合成输入；这类程序不保证兼容。
- 发布二进制**未签名**；暂时没有自动更新器。开机启动以隐藏到任务栏通知区域的方式工作，通知区域图标提供自绘快捷菜单（暂停规则、反转、速度预设、打开设置/窗口、最小化和退出）。
- 明暗主题的选择保留在当前会话，不写入配置文件；重新启动后默认使用浅色主题。
- 所有界面与文档目前以中文为主；欢迎补充翻译。

如果你愿意帮忙，欢迎从文档、翻译、更多动作、真实程序兼容性测试或改进架构开始。

## 致谢与许可

- [LinearMouse](https://github.com/linearmouse/linearmouse) — 产品理念和交互方式的灵感来源。Mouseloom 是独立项目，与 LinearMouse 官方无关。
- [GPUI](https://gpui.rs) 与 [Zed](https://zed.dev) — GPU 加速的 Rust 原生界面框架。
- [GPUI Kit](https://gpui-kit.com) 与 [Longbridge](https://longbridge.github.io/gpui-kit/) — 主题、组件、Root 覆盖层、命令面板与图标资产。
- [still-gpui](https://github.com/sorrowfeng/still-gpui) — 界面架构与视觉语言的直接参考；其 Still 主题（MIT）被改编为 Mouseloom Light / Dark。
- [Lucide](https://lucide.dev) — GPUI Kit 默认图标来源。
- [Flexoki](https://github.com/kepano/flexoki) — still-gpui 主题的配色灵感来源。
- Windows 输入机制的公开文档，以及在真实事件流中验证过的合成输入重入保护方式。

本项目使用 [MIT License](LICENSE) 开源。应用图标为本项目原创，可由 `scripts/make_icon.py` 重新生成；界面图标来自 GPUI Kit 的 Lucide 资产。第三方致谢与许可见 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。
