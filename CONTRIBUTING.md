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
```

调试真实钩子时，推荐先使用一份一次性配置，避免在日常配置上调试：

```powershell
New-Item -ItemType Directory -Force .dev | Out-Null
Copy-Item docs\examples\demo.json .dev\hooktest.json
$env:MOUSELOOM_TRACE = "1"
cargo run -p mouseloom -- --config .dev\hooktest.json
```

`MOUSELOOM_TRACE` 只在 debug 构建中生效，会把消息、轮速计算结果和动作注入打印到标准错误。release 构建不包含该逐事件日志。

## 代码地图

| 路径 | 职责 |
| --- | --- |
| `crates/mouseloom-core/src/model.rs` | `Config`、`MouseSettings`、动作枚举、校验、应用名规范化 |
| `crates/mouseloom-core/src/policy.rs` | 与平台无关的滚轮缩放与余量累计、场景匹配 |
| `crates/mouseloom-core/src/store.rs` | 配置读取、原子保存、错误类型 |
| `crates/mouseloom-app/src/app/` | 界面状态与状态迁移；视图和弹层在子模块中 |
| `crates/mouseloom-app/src/backend/` | 钩子、输入合成、前台进程与运行应用枚举、自启动、单实例 |
| `crates/mouseloom-app/src/ui.rs`、`theme.rs` | 小型通用控件、嵌入资源、设计令牌 |

## 设计约定

- **策略留在 core**：滚轮如何缩放、场景如何匹配、配置如何校验都应能在不启动 Windows 的情况下测试。
- **钩子回调要短**：绝不在 `mouse_hook_proc` 里等待工作线程或做写入；复杂工作放进输入合成线程。
- **不要无条件放行所有注入事件**：只放行带有我们 32 位 `dwExtraInfo` 标签的事件。直接用 `LLMHF_INJECTED` 判断会误伤远程桌面、自动化与某些虚拟机桥接输入。
- **输入标签必须 ≤ 32 位**：Windows 在 `WH_MOUSE_LL` 回调中会把 `MOUSEINPUT.dwExtraInfo` 截断到低 32 位；这是真实事件流中验证过的约束，已有测试防止回归。
- **不要接管左键/右键**：新增可重映射来源必须保证用户总能点击“暂停”。
- **界面修改走状态迁移**：视图只负责渲染，修改配置统一调用 `app/mod.rs` 里的方法，以便统一校验、热更新与保存。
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

5. 开 PR 时说明：改了什么、为什么、如何手动验证，以及是否有已知限制。

## 优先欢迎的贡献

- 真实应用兼容性测试（浏览器、IDE、媒体播放器、游戏等）。
- 新动作：复制为纯文本、截图、窗口切换、截图工具等；需同步更新核心枚举、Windows 合成映射、选择器与文档。
- 更完整的图形界面自动化测试或可复现的截屏脚本。
- macOS / Linux 后端的探索。core 已经是平台无关的；需要一个与 Windows 后端同构的 `backend` 实现。
- 文档翻译与可访问性改进。
