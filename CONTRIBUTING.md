# 参与贡献

感谢你愿意改进 Mouseloom！这是一个小型、注重可读性的 Rust 桌面项目，欢迎问题报告、文档改进和代码贡献。

## 开始之前

- 先搜索现有 issue，避免重复。
- 较大的功能或架构调整建议先开一个 issue 描述使用场景与设计取舍，再开始实现。
- 本项目遵守 [行为准则](CODE_OF_CONDUCT.md)。参与讨论即表示你同意遵守它。
- 安全问题请**不要**公开开 issue，按 [SECURITY.md](SECURITY.md) 处理。

## 本地开发

```powershell
rustup show            # 应识别 rust-toolchain.toml 并选用 1.101.0
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
cargo run -p mouseloom -- --no-hook --config docs\examples\demo.json

# 改了图标生成脚本后，重新生成图标与尺寸对比图
python scripts/make_icon.py
```

调试真实钩子时，推荐先使用一份一次性配置，避免在日常配置上调试：

```powershell
New-Item -ItemType Directory -Force .dev | Out-Null
Copy-Item docs\examples\demo.json .dev\hooktest.json
$env:MOUSELOOM_TRACE = "1"
cargo run -p mouseloom -- --config .dev\hooktest.json
```

`MOUSELOOM_TRACE` 只在 debug 构建中生效，会把消息、轮速计算结果和动作注入打印到标准错误。release 构建不包含该逐事件日志。

如果已有发布版或其他实例占用单实例互斥量，debug 构建可用一个独立的测试实例名与它并行运行（仅用于开发调试，release 构建忽略此变量）：

```powershell
$env:MOUSELOOM_TEST_INSTANCE = "dev"
cargo run -p mouseloom -- --config .dev\hooktest.json
```

## 代码地图

| 路径 | 职责 |
| --- | --- |
| `crates/mouseloom-core/src/model.rs` | `Config`、`MouseSettings`、动作枚举、校验、应用名规范化 |
| `crates/mouseloom-core/src/policy.rs` | 与平台无关的滚轮缩放与余量累计、场景匹配 |
| `crates/mouseloom-core/src/store.rs` | 配置读取、原子保存、错误类型 |
| `crates/mouseloom-app/src/app.rs` | 界面状态、状态迁移、GPUI Kit Root 对话框、命令面板、标题栏 |
| `crates/mouseloom-app/src/views/` | 侧栏与概览 / 滚轮 / 按键 / 应用场景 / 设置页面 |
| `crates/mouseloom-app/src/backend/` | 钩子、输入合成、前台进程与运行应用枚举、自启动、单实例 |
| `crates/mouseloom-app/src/tray.rs` | 任务栏通知区域图标、主窗口隐藏/恢复与弹窗定位 |
| `crates/mouseloom-app/src/tray_menu.rs` | 自绘 GPUI 托盘快捷菜单与全局快捷操作 |
| `crates/mouseloom-app/src/ui.rs`、`theme.rs` | GPUI Kit 上的展示助手、主题注册与明暗切换 |
| `themes/mouseloom.json` | Mouseloom Light / Dark 的语义 token（改编自 still-gpui 的 Still 主题） |
| `.cargo/config.toml` | 固定 MSVC 静态 CRT，避免发布 exe 依赖 VC++ Redistributable |
| `scripts/make_icon.py` | 生成应用 ICO、PNG 与 `docs/assets/icon-montage.png` |
| `docs/verification.md` | 发布前的干净目录验证记录与校验值 |

## 设计约定

- **策略留在 core**：滚轮如何缩放、场景如何匹配、配置如何校验都应能在不启动 Windows 的情况下测试。
- **钩子回调要短**：绝不在 `mouse_hook_proc` 里等待工作线程或做写入；复杂工作放进输入合成线程。
- **不要无条件放行所有注入事件**：只放行带有我们 32 位 `dwExtraInfo` 标签的事件。直接用 `LLMHF_INJECTED` 判断会误伤远程桌面、自动化与某些虚拟机桥接输入。
- **输入标签必须 ≤ 32 位**：Windows 在 `WH_MOUSE_LL` 回调中会把 `MOUSEINPUT.dwExtraInfo` 截断到低 32 位；这是真实事件流中验证过的约束，已有测试防止回归。
- **不要接管左键/右键**：新增可重映射来源必须保证用户总能点击“暂停”。
- **界面修改走状态迁移**：视图只负责渲染，修改配置统一调用 `app.rs` 里的方法，以便统一校验、热更新与保存。
- **优先使用 GPUI Kit**：优先用 `Button`、`Switch`、`Dialog`、`Command`、`Sidebar` 等组件和 `Root` 的 `open_dialog` / `push_notification`；不要再手写绝对定位的弹层状态机。界面颜色全部从 `cx.theme()` 取，不写死十六进制颜色；新颜色先加入 `themes/mouseloom.json` 的两套主题。
- **Windows 标题栏不要直接塞可交互子元素**：GPUI Kit `TitleBar` 的子按钮位于原生拖拽命中框里，可能收不到点击。可交互内容放到 `TitleBarOverlay` 里并包在 `.occlude()` 容器中，保留 `TitleBar` 负责拖拽和窗口按钮。
- **主题与图标资产有归属**：修改 `themes/mouseloom.json` 或引入其它 still-gpui 资产时，同步更新 `THIRD_PARTY_NOTICES.md` 与 `licenses/`。
- **保持 exe 可移植**：不要移除 `.cargo/config.toml` 中的 `+crt-static`；否则 exe 会重新依赖 `VCRUNTIME140.dll`，在未装 VC++ Redistributable 的干净 Windows 上无法启动。改完构建配置后，至少核对 `dumpbin /dependents`。
- **发布前先看验证报告**：按 [docs/verification.md](docs/verification.md) 的清单在干净目录跑一次解压后的 exe，而不是只证明 `target/release` 能运行。
- **不引入网络依赖**：核心功能必须离线可用；不收集遥测。
- **不假称已完成**：路线图与限制在 README 中明确列出；新增功能请同步更新 README 和配置参考。

## 提交清单

1. 从最新主分支创建主题分支（例如 `feat/media-actions`、`fix/hook-tag`）。
2. 保持提交聚焦；行为改动请附带测试。
3. 更新相关文档：`README.md`、`docs/configuration.md`、`docs/architecture.md` 或 `CHANGELOG.md`。
4. 在本地运行：

   ```powershell
   cargo fmt --all --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   ```

5. 改了发布相关内容时，更新 `CHANGELOG.md`、`docs/verification.md` 与对应版本的发布说明。
6. 开 PR 时说明：改了什么、为什么、如何手动验证，以及是否有已知限制。

## 优先欢迎的贡献

- 真实应用兼容性测试（浏览器、IDE、媒体播放器、游戏等）。
- 新动作：复制为纯文本、截图、窗口切换、截图工具等；需同步更新核心枚举、Windows 合成映射、选择器与文档。
- 更完整的图形界面自动化测试或可复现的截屏脚本。
- macOS / Linux 后端的探索。core 已经是平台无关的；需要一个与 Windows 后端同构的 `backend` 实现。
- 文档翻译与可访问性改进。
