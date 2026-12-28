# 架构说明

本文说明 Mouseloom 的线程模型、鼠标事件如何被修改，以及为什么某些看似“更直接”的实现方式被放弃了。阅读完本文后，你应该能判断一个新功能应该写在哪一层。

## 1. 总览

Mouseloom 是单一可执行文件（`mouseloom.exe`），内部有两个无 I/O 依赖的 Rust crate：

- **`mouseloom-core`**：纯逻辑。配置模型、校验、原子持久化、应用名匹配、滚动倍率与余量计算。它不知道 Win32 和 GPUI 的存在，所以测试很快，也能在任意平台上跑。
- **`mouseloom`（编辑 `crates/mouseloom-app`）**：桌面应用。GPUI Kit 1.0 视图和状态、Windows 低级鼠标钩子、输入合成、自启动、单实例保护。

发布构建通过仓库内的 `.cargo/config.toml` 启用 `target-feature=+crt-static`，把 MSVC C 运行库静态链接进 exe。这样从 GitHub Release 下载的可执行文件在干净的 Windows 10/11 上无需额外安装 VC++ Redistributable；剩余导入依赖都是 D3D11、DXGI、DirectWrite、DWM 等 Windows 自带组件。验证用的依赖检查与干净目录运行步骤见 [verification.md](verification.md)。

```text
┌───────────────────────────── GPUI 主线程 ─────────────────────────────┐
│  MouseloomApp                                                        │
│  ├─ 页面 / 弹层 / 选中项状态                                          │
│  ├─ Config（内存中的唯一权威副本）                                     │
│  ├─ 每 480ms 查询 foreground_exe()，只用于概览的“当前生效”展示          │
│  └─ commit(): sanitize → engine.apply() → save_config()              │
└──────────────┬───────────────────────────────────┬───────────────────┘
               │ ArcSwap<Config>::store            │ 自动保存（原子重命名）
               ▼                                   ▼
     ┌─────────────────┐                  %APPDATA%\Mouseloom\config.json
     │ 配置快照（只读）  │
     └────────┬────────┘
              │ load() —— 无锁
┌─────────────▼──────────── 钩子线程（mouseloom-hook） ─────────────────┐
│ SetWindowsHookExW(WH_MOUSE_LL) + GetMessageW 消息泵                   │
│ mouse_hook_proc(): 解码事件 → 读取快照 → 计算 → 放行 / 吞掉 / 入队     │
│ 状态：pending[3]（当前按下的吞掉按键）、ScrollAccumulator（双轴余量）  │
└─────────────┬─────────────────────────────────────────────────────────┘
              │ std::sync::mpsc::Sender<Injection>
              ▼
┌──────────────────────── 输入合成线程（mouseloom-input） ───────────────┐
│ SendInput()：鼠标按键、键盘快捷键、替换滚轮事件                         │
│ 每个合成事件都带 32 位 INJECTED_TAG（“MOLM”）                         │
└───────────────────────────────────────────────────────────────────────┘
```

## 2. 线程与生命周期

### GPUI 主线程

负责创建窗口、渲染、处理点击与滚动、读写配置。`MouseloomApp::commit()` 是唯一会修改配置并触发保存/热更新的入口：

1. `Config::sanitize()` 限制速度范围、生成/修复场景 ID、规范化应用名并丢弃空场景；
2. 如果引擎在运行，调用 `EngineHandle::apply()`，把新配置 `ArcSwap::store` 进去，并清空滚动余量；
3. 调用 `mouseloom_core::save_config()` 写临时文件并原子重命名。

如果第 3 步失败，第 2 步仍然已经生效，界面顶部显示保存错误。这样用户不会因为磁盘只读/权限问题而失去本次会话的设置。

### 钩子线程

`EngineHandle::start()` 在独立线程中安装 `WH_MOUSE_LL`。安装过程是同步握手的：线程先通过 `PeekMessageW(PM_NOREMOVE)` 确保线程消息队列存在，再把线程 ID 发给主线程；如果安装失败，`EngineError::Hook` 会显示在“设置”页和横幅中，而不是静默降级。

`mouse_hook_proc()` 只做以下工作：

- 不是我们关心的事件（移动、左右键等）直接 `CallNextHookEx`；
- 忽略带有 `INJECTED_TAG` 的事件；
- 读取 `ArcSwap<Config>` 的当前快照（无锁）；
- 调用 `foreground_exe()` 获取前台进程可执行文件名；
- 解码滚轮或中键/X 键事件，做 O(1) 的查表与算术；
- 要么 `CallNextHookEx`，要么返回非零值吞掉，必要时向工作线程的 channel 发送一条 `Injection`。

回调内没有文件 I/O、没有 `SendInput`、没有日志输出（`MOUSELOOM_TRACE` 开启的 debug eprintln 是例外，只用于调试）。这一点很重要：Windows 对低级钩子有 `LowLevelHooksTimeout`（默认 300 ms，Win10 1709+ 最高 1000 ms），超时后系统可能直接静默移除钩子。

### 输入合成线程

`Injection` 是 `Copy` 的小枚举：

```rust
enum Injection {
    ActionDown(ButtonAction),            // 鼠标按键按下，或触发一次键盘快捷键/媒体键
    ActionUp(ButtonAction),              // 仅鼠标按键输出需要
    Wheel { axis: ScrollAxis, delta: i32 },
}
```

工作线程从 `mpsc::Receiver` 取事件并调用 `SendInput`。发送失败当前被忽略（界面不展示注入错误）；UIPI 限制或安全桌面等环境可能拒绝合成输入，见“限制”。

### 关闭顺序

`EngineHandle::drop()` 的顺序是刻意设计的：

1. 把配置快照的 `enabled` 置为 `false`，停止接受新的映射；
2. 向钩子线程投递 `WM_QUIT`，等它退出并卸载钩子；
3. 找出仍然处于“按下且已吞掉”状态、映射为鼠标输出的来源，补发对应的抬起事件；
4. 设置 `worker_stop` 并 join 输入线程；线程在收到停止信号前会先清空剩余的 channel 消息。

如果应用崩溃或被强制结束，系统会回收本进程的钩子与线程；但正在按住某个被映射的鼠标键时，合成的“按下”状态可能无法释放，直至重新登录或系统重置输入状态。这是低级钩子方案本身的边界，因此正常关闭路径特意做了补救。

### 窗口关闭与后台常驻

- `MouseloomApp::new` 通过 `window.on_window_should_close` 注册关闭拦截。回调始终返回 `false`，防止原生 `WM_CLOSE` 直接销毁窗口；随后用 `WeakEntity` 调用 `handle_close_request`。如果窗口已有一个活动的 GPUI Kit 对话框，就保持现状；否则打开“关闭 Mouseloom？”选择框。
- 选择“最小化到托盘”时不做普通的最小化，而是通过 `raw_window_handle` 取得主窗口的 Win32 `HWND`，调用 `ShowWindow(SW_HIDE)`。主窗口、`EngineSlot::Running(EngineHandle)` 与图形资产都还存在，因此钩子线程和输入合成线程继续运行；但窗口不再是任务栏按钮，也不会出现在 `Alt+Tab` 中。`--minimized` 启动走同样的隐藏路径。
- 左键单击/双击通知区域图标、或快捷菜单的“打开主窗口”，会先 `ShowWindow(SW_SHOW)` 再调用 `GPUI Window::activate_window()` 并刷新窗口；因此从托盘恢复后仍是原来的页面与状态。
- 选择“退出 Mouseloom”或命令面板/快捷键触发的 `Quit` 调用 `cx.quit()`，平台通过 `PostQuitMessage` 结束事件循环；进程退出时 `EngineHandle::drop()` 按上面的顺序卸载钩子并释放合成按键。`Ctrl+Q` 是显式的直接退出路径。
- `src/tray.rs` 的 `Tray::install()` 只用 `tray-icon` 创建通知区域图标与接收鼠标事件，不再向它提供 `Menu`（因此不会显示原生 Win32 菜单）。图标来自 exe 内嵌资源（`Icon::from_resource(1, ...)`）；`Tray` 存放在 `MouseloomApp._tray` 中。
- 右键菜单由 `src/tray_menu.rs` 的 `TrayMenu` 视图绘制在一个独立的 GPUI `WindowKind::PopUp` 窗口中：无标题栏、`WS_EX_TOOLWINDOW` 不占任务栏、`WS_EX_TOPMOST` 浮在上方，背景设为透明并在窗口内留出阴影边距，卡片使用主题的 `popover`、`border`、`primary`、`accent`、`danger` 等 token。菜单因此跟随当前 Mouseloom Light/Dark，而不是受系统经典菜单样式限制。
- `MouseloomApp::start_tray_monitor` 在 GPUI 前台任务里每 80 ms 检查一次 `TrayIconEvent`。左键单击/双击恢复主窗口；右键根据 `tray-icon` 提供的图标物理矩形，经 `tray_menu_bounds()` 换算为当前窗口缩放后的逻辑坐标，优先放在图标上方并限制在主显示器工作区内。`WindowKind::PopUp` 与透明背景均直接由 GPUI 实现。
- 打开后的菜单窗口由 `TrayMenu` 保留 `WindowHandle`；再次右键会先移除旧窗口再打开，实现切换。`WindowOptions` 使弹窗获得焦点，`TrayMenu` 每 70 ms 检查 `Window::is_window_active()`，失焦后 `remove_window()`，同时支持 `Esc` 与任意菜单动作关闭（`MOUSELOOM_TEST_INSTANCE` 的 debug 隔离不参与此逻辑）。失焦轮询设有约 1 秒的兜底，避免 Windows 拒绝激活时菜单无法关闭。
- 菜单中的暂停/恢复、反转、速度按钮调用 `toggle_enabled`/`set_global_reverse_*`/`set_global_scroll_speed` 等应用方法：这些方法始终写全局 `config.settings`，即使主界面当前 `edit_target` 指向某个应用场景，并且都走 `commit()` 立即保存与热更新引擎。菜单读取主 `Entity<MouseloomApp>` 的当前状态后重绘，点击快捷控制不会关闭菜单。
- 通知区域图标创建失败不会阻止主窗口和鼠标引擎运行：错误写入标准错误，关闭选择框仍可隐藏到托盘或退出。通知区域的图标始终受 Windows 的“隐藏的图标”设置影响，应用不能强制把它固定在任务栏。

### 单实例

启动真实钩子前，进程会创建命名互斥体 `Local\Mouseloom.SingleInstance`。如果它已存在，就弹出提示并退出，避免两个实例对同一个滚轮事件重复反转/缩放。`--no-hook` 预览模式不会获取这个互斥体，方便同时打开多个预览窗口做界面开发。debug 构建可额外设置 `MOUSELOOM_TEST_INSTANCE=<后缀>` 使用不同的互斥体名并行调试；release 构建忽略该变量。

## 3. 滚轮事件：为什么必须“吞掉再合成”

最直观的做法是在 `MSLLHOOKSTRUCT.mouseData` 里把高位滚轮增量改掉，然后调用 `CallNextHookEx`。Mouseloom 最初的实现也这样写，但真实事件探针显示：**目标窗口收到的仍是原始增量**。Windows 内部保存了原始排队输入，`WH_MOUSE_LL` 返回后目标窗口拿到的是原始值，而不是回调里改过的结构体。

因此当前实现对轮速/方向改写采用：

1. `mouseloom-core` 的 `ScrollAccumulator` 计算新 delta；
2. 若 `new == raw`（例如速度 1.0 且未反转），直接 `CallNextHookEx`，零额外开销；
3. 否则**吞掉物理事件**（返回 `1`），不调用 `CallNextHookEx`；
4. 如果新 delta 非零，把 `Injection::Wheel { axis, delta }` 交给工作线程；
5. 工作线程用 `MOUSEEVENTF_WHEEL`（垂直）或 `MOUSEEVENTF_HWHEEL`（水平）调用 `SendInput`，`mouseData` 写新 delta，`dwExtraInfo = INJECTED_TAG`；
6. 合成事件再次进入钩子回调，因标签匹配而原样放行，最终到达目标窗口。

如果新 delta 为零（例如 0.5× 下 15 的增量产生 7.5，截断为 7 并留下 0.5 余量；或者更小的倍率下整次数为零），物理事件会继续被吞掉且不合成事件。余量保留在 `ScrollAccumulator` 的下一个同轴事件里；切换配置时余量清零。

### 32 位注入标签：一次真实的回归修复

`INJECTED_TAG` 必须是 **32 位以内**的值。最初的实现使用 64 位 ASCII 常量，`SendInput` 的 `MOUSEINPUT.dwExtraInfo` 在 x64 上看起来是 64 位，但 Windows 在传给 `WH_MOUSE_LL` 回调前会将其截断到低 32 位。结果：

- 钩子看到注入事件的 `dwExtraInfo` 是截断后的值，不等于 64 位常量；
- 注入的滚轮事件被当成新的物理输入，再次被反转/缩放并再次注入；
- 事件流形成指数级反馈循环，直到 delta 饱和到 ±32768。

当前标签为 `0x4D4F_4C4D`（ASCII “MOLM”）。单元测试 `injected_tag_round_trips_through_the_32_bit_hook_field` 会阻止它再次变成 64 位值。

**不要**改用“凡是 `LLMHF_INJECTED` 都直接放行”的捷径。远程桌面、虚拟机桥接、部分自动化工具也用 `SendInput` 注入合法输入；全部放行会让这些来源绕过规则。只放行自己的标签，既阻止了自反馈，也保留了对外部注入的定制能力。

## 4. 按键事件

可重映射来源只有三个：滚轮中键、后退键（X1）、前进键（X2）。左键和右键永远不会被吞掉，这保证用户始终可以点击右上角的暂停开关或关闭窗口。

每个来源在 `pending: [PendingPress; 3]` 中记录当前状态：

```rust
enum PendingPress {
    Pass,            // 物理按下未被拦截，抬起也应放行
    SwallowOnly,     // 按下已被吞掉，抬起仅吞掉，不再合成
    Mouse(ButtonAction), // 按下时合成了鼠标按键，抬起时需补发对应抬起
}
```

按下时：

- `Default`：记录 `Pass`，放行；
- `Disabled`：记录 `SwallowOnly`，返回 1，不入队；
- 鼠标类动作（左/右/中/后退/前进）：记录 `Mouse(action)`，入队 `ActionDown(action)`；
- 键盘快捷键/媒体动作：记录 `SwallowOnly`，入队 `ActionDown(action)`。

抬起时一律按“按下时记录的状态”处理，而不是重新读取当前配置。这意味着按下后切换前台应用、暂停规则、修改该按键的映射，都不会让抬起事件丢失或让合成按键卡住。`ActionUp` 只会为鼠标类动作发送对应的抬起事件。

快捷键动作由工作线程一次发送完整序列：依次按下修饰键、按下并抬起主键、逆序抬起修饰键。`ActionDown` 的语义是“触发一次”，不会因为物理按住而重复。媒体键使用虚拟键 `VK_VOLUME_*` 和 `VK_MEDIA_*`。

## 5. 前台应用匹配

`foreground_exe()` 的实现路径：

1. `GetForegroundWindow()`；
2. `GetWindowThreadProcessId()`；
3. `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION)`；
4. `QueryFullProcessImageNameW()`；
5. `normalize_app_pattern()` 取文件名主干并小写。

场景列表的匹配发生在 `Config::profile_for()`：在 `profiles` 中从后往前找，第一个 `apps` 里包含该 exe 的场景生效。因此后面的场景优先级更高。

正常权限下的前台程序都能查询；极高完整性级别或受保护的进程可能让 `OpenProcess` 失败。此时返回 `None`，`Config::settings_for(None)` 回退到全局设置。**这是安全降级，不是错误**；界面仍会显示当前生效的是全局设置。

添加场景时，运行应用列表通过 `EnumWindows` 枚举可见、无 owner、非 tool-window 的顶层窗口，再查询进程镜像名并按 exe 去重。`textinputhost.exe` 等系统宿主会被过滤掉；列表不联网、不读取应用商店数据。

应用场景保存完整 `MouseSettings` 快照而不是稀疏覆盖。这样做的优点是“编辑器里看到什么，钩子就应用什么”，不会出现多层继承难以推理的问题；代价是全局设置改动不会自动传播到已创建场景，需要点“同步当前全局设置”。这与 LinearMouse 的顺序合并方案不同，并在 UI、README 和配置文档里明确说明。

## 6. 配置持久化

`mouseloom-core/src/store.rs` 提供：

- `load_or_init(path)`：文件不存在时写入默认配置；
- `load_config(path)`：解析、拒绝未来版本（`version > 1`）、校验；
- `save_config(path, config)`：克隆并校验后写同目录 `<name>.tmp`，再 `rename` 替换。

校验规则见 [配置参考](configuration.md)。所有结构使用 `#[serde(default)]`，缺字段会继承默认值，方便未来添加字段；多于当前版本的 `version` 会报错而不是按当前语义误读。

启动时如果配置文件无法解析或版本过新，`load_config_or_recover()` 不会直接覆盖它：

1. 把原文件复制为 `config.backup-<unix秒>.json`（重名时追加序号）；
2. 把正式的 `config.json` 重置为默认配置；
3. 在界面顶部显示一条非阻塞提示，说明原因与备份路径。

若备份失败，则保留原文件不动，只是用内存里的默认配置启动。这里不存在“悄悄丢掉用户文件”的路径。

## 7. 界面状态

界面栈为 `gpui-kit = "=1.0.0"`（通过 GPUI Kit 使用 GPUI 0.3、GPUI Component 与完整 Lucide 资产）。`gpui_kit::open_window` 用 GPUI Kit 的 `Root` 包住 `MouseloomApp`，所有对话框、通知与命令面板由 Root 管理。其视觉语言和页面结构参考 still-gpui：Still 主题的语义 token 被改编为 `themes/mouseloom.json`，界面代码只使用 `theme.primary`、`theme.muted_foreground` 等 token，不写死十六进制颜色。默认主题为 Mouseloom Light（`ThemeMode::Light`，`MouseloomApp.dark = false`），深色只在当前会话中按需切换。

应用自有图标放在 `crates/mouseloom-app/assets/icons/app/`，由 `src/icons.rs` 的 `AppIcon`（实现 GPUI Kit 的 `IconNamed`）暴露。`AppAssets` 实现 `AssetSource`：先响应这 11 个自绘图标路径，其余路径全部委托给 `gpui_kit::assets::AllAssets`，所以窗口控件和标准按钮仍可使用完整的 Lucide 资产。新增或修改自有图标只需改 SVG 文件、`AppIcon` 枚举与生成预览，不需要改 GPUI Kit 组件。

`MouseloomApp` 是单一状态对象：

- `page`：概览/滚轮/按键/应用场景/设置；
- `config`：唯一权威配置；
- `edit_target`：正在编辑全局还是某个场景的 ID；
- `engine`：`Running(EngineHandle)`、`Preview` 或 `Failed(String)`；
- `foreground_exe`：仅用于展示“当前生效”；
- `dark`：当前是 Mouseloom Dark 还是 Mouseloom Light（会话内状态）；
- `sidebar_collapsed`：GPUI Kit Sidebar 的折叠状态；
- `_tray`：通知区域图标的所有者；菜单弹窗是独立的 GPUI 窗口，由 `TrayMenu` 持有主应用实体；
- `main_window`：主窗口的 `AnyWindowHandle`，供托盘快捷操作显示/隐藏主窗口。

视图在 `src/views/{overview,scroll,buttons,profiles,settings}.rs`，侧栏在 `src/views/mod.rs`，展示助手在 `src/ui.rs`。它们只做渲染与事件转发。状态迁移集中在 `src/app.rs`，例如 `set_scroll_speed`、`choose_action`、`remove_profile`。所有修改最后都经过 `commit()`。

动作选择器、应用选择器、删除确认、重置确认和关闭选择不在应用状态里保存“当前 modal”，而是通过 `window.open_dialog(cx, ...)` 挂到 Root；按钮的回调用 `WeakEntity<MouseloomApp>` 更新应用状态，再用 `window.push_notification` 反馈。原生的关闭请求通过 `on_window_should_close` 进入同一套 Root 对话框；窗口原生关闭按钮会继续发出 `WM_CLOSE`，所以标题栏关闭、`Alt+F4` 与任务栏“关闭窗口”的行为一致。命令面板复用 GPUI Kit 的 `Command` / `CommandState`，与页面切换、暂停/恢复规则、主题切换和添加场景共用同一套状态迁移。根视图维护 `FocusHandle` 与 `mouseloom_root` key context，快捷键在 `main.rs` 里通过 `cx.bind_keys` 绑定（`Ctrl+K`、`Ctrl+B`、`Ctrl+Shift+T`、`Ctrl+1..5` 等）。

### Windows 标题栏的可点击覆盖层

GPUI Kit 的 `TitleBar` 在 Windows 上通过 `window_control_area(WindowControlArea::Drag)` 把整条标题栏声明为 `HTCAPTION`。TitleBar 的直接子按钮因此仍可能被 `WM_NCHITTEST` 判为拖拽区域，点击不会到达 GPUI。Mouseloom 的处理方式是：

1. `TitleBar::new()` 只负责背景、拖拽区域以及自带的最小化/最大化/关闭按钮；
2. 侧栏开关、品牌文字、跳转按钮和主题按钮放在一个绝对定位、覆盖在 TitleBar 之上的 `TitleBarOverlay` 中；
3. 每个可点击按钮包在 `.occlude()` 容器里。按钮的命中框会遮挡下方 TitleBar 的拖拽命中框，于是 `NCHITTEST` 返回 `HTCLIENT`，按钮收到点击；按钮以外的空白区域仍落回 TitleBar，可以拖拽窗口。

这段覆盖逻辑是 Windows 专属的补充，不改变 GPUI Kit 的组件 API，也不依赖 GPUI 的内部实现。

`--no-hook` 会跳过单实例、不创建 `EngineHandle`，并让概览/设置显示“预览模式 · 未安装钩子”。它和真实引擎使用同一套 UI 状态，方便在没有真实输入风险的情况下截图、调试和做界面审查。

## 8. 失败模式与已知边界

| 场景 | 行为 |
| --- | --- |
| 钩子安装失败 | 不冒充已接管；`EngineSlot::Failed` 显示失败原因，界面仍可用于查看/修改配置。 |
| 前台进程查询失败 | 回退全局设置。 |
| 配置保存失败 | 本次会话仍应用内存中的新配置；顶部横幅显示错误。 |
| 配置文件损坏 | 备份后恢复默认；横幅提示。 |
| `SendInput` 被拒绝 | 当前静默忽略；目标程序收不到合成事件。安全桌面/更高完整性目标可能触发。 |
| 钩子回调超时 | 系统可能移除钩子；本版本没有自动健康检查/重新安装。保持回调短小是贡献约定。 |
| 程序被强制结束 | 正常关闭路径无法运行；OS 回收钩子，但合成按键的抬起可能丢失。 |
| 同一时间运行两个实例 | 通过单实例互斥体阻止（`--no-hook` 除外）。 |

## 9. 测试策略

- `mouseloom-core` 的测试覆盖：默认值、嵌套缺省、校验与幂等、场景匹配与优先级、24 个动作的唯一性、倍率、反转、正负方向、小数余量、轴隔离、速度范围与 NaN/Inf、配置原地保存两次、非法 JSON、未来版本、损坏配置备份等。
- `mouseloom-app` 的单元/集成测试覆盖：参数解析、配置恢复与备份、前台/滚轮/X 键解码、动作到鼠标/键盘输出的映射、修饰键释放顺序、32 位注入标签不变量。
- 真实事件流验证（手动）：用带 `WS_EX_TOPMOST` 的 WinForms 文本框探针 + `mouse_event` 注入，验证 `120 → -180`（垂直反转 ×1.5）、`120 → +180`（水平不反转 ×1.5）、中键→`Ctrl+V` 剪贴板粘贴、XBUTTON1→Forward（探针记录 `XDOWN 2`/`XUP 2`），并观察日志确认所有合成事件都因标签而放行，没有反馈循环。
- GPUI Kit 界面验证（手动，Windows 10 22H2）：深/浅主题切换、可折叠侧栏、标题栏“跳转到…”与主题按钮、`Ctrl+K` 命令面板的打开与运行、动作选择器（24 个动作）、应用选择器（添加场景）、移除确认对话框、关闭选择框，以及添加/移除后的通知与配置写回。
- 后台常驻验证（手动）：在窗口上触发 `WM_CLOSE` 后确认选择框出现；选择“最小化到托盘”后主窗口 `IsWindowVisible=false`（无任务栏按钮、无 `Alt+Tab` 项）而进程存活，鼠标探针仍观察到滚轮反转/缩放与中键粘贴；通过隐藏的 `tray_icon_app` 窗口触发左键恢复、右键自定义菜单的快捷控制与“退出”，并确认退出会终止进程。

还没有自动化的 GUI 截图/点击回归测试；欢迎贡献不依赖真实用户桌面的 GPUI headless 测试方案（GPUI Kit 提供 `test-support` 和 `driver` 特性可供借鉴）。
