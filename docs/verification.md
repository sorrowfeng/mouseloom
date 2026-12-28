# 发布验证报告 — Mouseloom v0.2.2

日期：2026-12-28

## 结论

**v0.2.2 的 Windows x64 Release exe 可以独立运行。** 把 Release zip 解压到一个新建的空目录后，直接运行其中解压出来的 `mouseloom.exe`：首次启动即为 **Mouseloom Light** 浅色主题，新的自绘界面图标正常渲染，标题栏可切换到深色并切回；真实低级鼠标钩子成功改变了滚轮事件并把中键动作粘贴到目标窗口；开机自启动开关能正确写入并清理注册表。

同时必须明确边界：它**不是**一个在全新 Windows 安装、Windows 11 实体机上验证过、带数字签名的商业软件。已测环境、验证方法和未覆盖范围如下。

## 产物

| 文件 | 大小 | SHA-256 |
| --- | --- | --- |
| `mouseloom.exe` | 27,322,880 bytes | `52d2448049e325739c01905d5cb1cd727c3a989e8147c5f2b798ca8d2e70a2b0` |
| `mouseloom-v0.2.2-windows-x64.zip` | 见 Release 资产 | 以 Release 页面的 `SHA256SUMS.txt` 或 `mouseloom-v0.2.2` Release 说明为准 |

`SHA256SUMS.txt` 随 Release 单独发布，列出 exe 与 zip 的校验值。zip 内含 `mouseloom.exe`、README、LICENSE、CHANGELOG、`THIRD_PARTY_NOTICES.md`、`licenses/`、`docs/` 与应用图标。zip 的校验值不写进本文件——本文件也在 zip 内，写入后重新打包会改变 zip 的哈希。

核对 exe：

```powershell
(Get-FileHash .\mouseloom.exe -Algorithm SHA256).Hash.ToLower()
# 52d2448049e325739c01905d5cb1cd727c3a989e8147c5f2b798ca8d2e70a2b0
```

## 测试环境

| 项目 | 值 |
| --- | --- |
| 操作系统 | Windows 10 专业版，版本 10.0.19045（22H2），x64 |
| Rust | 1.101.0（`x86_64-pc-windows-msvc`） |
| GPUI / GPUI Kit | GPUI 0.3.0 / `gpui-kit = "=1.0.0"` |
| 配置 | 非管理员权限；Preview 与真实钩子测试使用各自的一次性配置 |
| exe 版本资源 | FileVersion / ProductVersion 均为 `0.2.2` |

2026-12-28 的验证没有修改 Windows 系统鼠标速度或鼠标驱动设置；测试产生的开机自启动注册表项在完成后已删除。

## 自动化检查

| 检查 | 结果 |
| --- | --- |
| `cargo fmt --all --check` | 通过（exit 0） |
| `cargo clippy --workspace --all-targets -- -D warnings` | 通过（exit 0，0 warnings） |
| `cargo test --workspace` | **28 passed / 0 failed**（应用 11、核心配置 6、核心策略 11） |
| `cargo build --release -p mouseloom` | 通过，无 warnings |

鼠标引擎、配置格式与策略测试没有在 0.2.2 中改变行为；0.2.1 的配置与测试资产可继续使用。

## 0.2.2 的变更范围

- **默认浅色**：`Theme::change(ThemeMode::Light, …)` 与 `MouseloomApp.dark = false`，首次启动和重启后都是浅色；当前会话中仍可切换深色。主题选择不写入配置文件。
- **自绘界面图标**：新增 11 个极简单色 SVG（`crates/mouseloom-app/assets/icons/app/`），替换侧栏、命令面板的页面项、概览页主视觉/统计卡/隐私条，以及滚轮、按键、应用场景、设置页的导航型图标。`AppIcon` 实现 GPUI Kit 的 `IconNamed`，`AppAssets` 先响应这些图标，其余资产委托 `AllAssets`。
- **简化应用图标**：深墨绿圆角方块 + 正立奶油色鼠标 + 深色滚轮槽 + 青色滚轮 + 一个青色侧键；去掉了轨道环、弧线、星芒、金色侧键和粒子。`scripts/make_icon.py` 重新生成 ICO（16、20、24、32、40、48、64、96、128、256 共十种尺寸）、PNG 与对比图。

## 可移植性与 PE 检查

- 使用 `.cargo/config.toml` 的 `target-feature=+crt-static` 构建；v0.2.2 exe 的导入表**不包含** `VCRUNTIME140.dll` 或 `api-ms-win-crt-*`。
- `dumpbin /dependents` 的剩余导入为 Windows 组件：`kernel32.dll`、`user32.dll`、`gdi32.dll`、`gdiplus.dll`、`dwmapi.dll`、`d3d11.dll`、`dxgi.dll`、`dcomp.dll`、`dwrite.dll`、`uiautomationcore.dll`、`comctl32.dll`、`ole32.dll`、`shell32.dll`、`icuuc.dll` 等。
- PE：machine `0x8664`（x64），PE32+，subsystem 2（Windows GUI）；文件不是控制台程序，双击不会弹控制台窗口。
- 从 exe 提取的关联图标（32×32）显示为简化后的新图标：深墨绿底、正立奶油色鼠标、青色滚轮，没有星芒或金色侧键。
- `Get-AuthenticodeSignature`：`NotSigned`。**没有数字签名**。从网络下载后 SmartScreen 可能提示“未知发布者”；这是预期行为，请用上述 SHA-256 与来源核对。详细说明见 [troubleshooting.md](troubleshooting.md)。

## 干净目录运行

将 Release zip 解压到一个**新建的空目录**，其中的 exe、docs、licenses 与图标全部来自 zip；没有引用仓库里的 `target/`、源码树或开发用配置。

1. 解压后的 `mouseloom.exe` 的 SHA-256 与预期值 `52d24480…e70a2b0` 一致。
2. `mouseloom.exe --no-hook --config docs\examples\demo.json` 启动，进程存活，窗口标题为 `Mouseloom`。**未切换主题时首页直接显示 Mouseloom Light 浅色**：左侧导航、概览主卡、统计卡、隐私条、页头与底部状态均为新图标/色点，右侧生效规则使用色点。设置页显示版本 `v0.2.2` 与“GPUI Kit 1.0”。
3. 在同一份干净目录 exe 上点击标题栏主题按钮：浅色切换为深色（设置页卡片、文字与新图标都正确适配），再次点击切回浅色。
4. 真实钩子模式：`mouseloom.exe --config hooktest.json`（一次性配置：垂直反转、水平不反转、速度 1.5×、中键 → 粘贴）。用独立的 WinForms 探针窗口取得键盘焦点，再通过 `mouse_event` 注入一次垂直滚轮、一次水平滚轮与一次中键，剪贴板预先写入标记文本。

   探针日志（本次实际输出，时间戳略）：

   ```text
   READY pid=12940
   BOX WHEEL -180
   BOX HWHEEL 180
   TEXT MOUSELOOM-V022-MIDDLE-PASTE
   ```

   解释：原始垂直滚轮 `+120` 经反转 ×1.5 后得到 `-180`；水平滚轮 `+120` 经 ×1.5 得到 `+180`；中键被吞掉，合成的 `Ctrl + V` 把剪贴板文本粘贴进探针文本框。日志中没有出现 `MDOWN`，与中键被拦截的行为一致。

5. 开机自启动：从解压后的 exe 打开设置并切换“随 Windows 启动”，注册表 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` 的 `Mouseloom` 值写入了 `"<clean-dir>\mouseloom.exe" --minimized`，指向**干净目录中**那份 exe；再次点击开关后该值被删除。
6. 验证结束后，所有测试进程结束，`Mouseloom` 自启动注册表值不存在。

## 界面与交互

| 检查 | 验证构建 | 结果 |
| --- | --- | --- |
| 默认 Light 首页、侧栏、统计卡、颜色状态点 | Release（干净目录） | 通过；界面截图与仓库 `docs/screenshots/` 一致 |
| 标题栏主题切换 浅色 → 深色 → 浅色 | Release（干净目录） | 通过 |
| 设置页版本、引擎状态与自启动开关 | Release（干净目录） | 通过；见上方 |
| 侧栏导航：概览 / 滚轮 / 按键 / 应用场景 / 设置 | 调试构建 | 通过；每页标题与内容的新图标渲染正常 |
| 命令面板 / `Ctrl+K` | 调试构建 | 通过；前五项页面命令使用新的自绘图标，面板文字与搜索正常 |
| 动作选择器 24 个动作、保存与通知 | 调试构建（0.2.1） | 通过；0.2.2 只换图标，未改状态逻辑，本轮未重跑选择保存流程 |
| 应用选择器、移除确认、侧栏折叠 | 调试构建（0.2.1） | 通过；本轮未重跑，也未修改对应逻辑 |

`MOUSELOOM_TRACE=1` 的逐事件日志只在 debug 构建中输出；release 不包含逐事件日志。0.2.2 的界面检查通过实际窗口的 `PrintWindow` 截图完成，导航/主题切换部分使用后台窗口消息，不依赖无障碍树。

## 本次没有证明的事情

- **不是全新 Windows 安装测试**：验证机装有 Visual Studio 和开发工具；我们通过静态 CRT 与导入表检查确认 exe 不依赖 VC++ Redistributable，但没有在没有任何开发工具的空白 Windows 虚拟机里重装测试。
- **Windows 11 没有在实体机上单独验证**；当前实测为 Windows 10 22H2 build 19045。GPUI/GPUI Kit 对较新系统有支持，但请以你机器上的实际反馈为准。
- **不是代码签名发布**：没有证书，SmartScreen 信誉不会自动建立。
- **不保证控制所有程序的输入**：以管理员身份运行的程序、使用 Raw Input/反作弊的游戏、远程桌面或安全桌面可能忽略合成输入；`WH_MOUSE_LL` 无法可靠区分具体鼠标硬件，因此没有每设备配置。
- 没有在物理鼠标硬件滚轮上做人工手感评测；事件探针验证的是 hook 逻辑与系统输入输出。滚轮方向、倍率、中键粘贴是在探针窗口中实测的。
- 没有自动化 GUI 回归测试；界面截图与交互检查是驱动真实窗口完成的。动作选择器、应用选择器、移除确认和侧栏折叠的最近一次完整交互复测在 v0.2.1。
- **主题不持久化是已知行为**：浅色为每次启动的默认值，当前会话可切到深色但不会写进配置。详见 [troubleshooting.md](troubleshooting.md)。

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
#    确认未切换时即为浅色主题、新图标渲染正常；再切到深色并切回。

# 4. 真实钩子探针测试（使用独立的 WinForms 文本框探针）：
#    - 准备一次性 hooktest.json：垂直反转=true，水平反转=false，speed=1.5，middle="paste"
#    - 启动 .\mouseloom.exe --config .\hooktest.json
#    - 给探针窗口键盘焦点，注入 mouse_event：垂直 +120、水平 +120、中键按下/抬起
#    - 断言探针记录 WHEEL -180、HWHEEL 180、文本框中出现剪贴板标记

# 5. 切换设置里的“随 Windows 启动”开关，确认 Run 值写入/删除指向解压目录 exe；
#    测试后确认 HKCU Run 中不再有 Mouseloom，且没有残留进程。
```

如有与上述记录不一致的复现结果，请附上 Windows 版本（`winver`）、exe 的 SHA-256 和完整步骤提交 issue。
