//! Mouseloom application state, state transitions, dialogs, keyboard actions
//! and the window shell. Visual composition lives in `views/*` and `ui.rs`.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::component::*;
use gpui_kit::component::{
    button::{Button, ButtonVariants},
    command::{Command, CommandItem, CommandState},
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{actions, *};
use mouseloom_core::{
    ActionCategory, AppProfile, ButtonAction, ButtonSource, Config, MAX_SCROLL_SPEED,
    MIN_SCROLL_SPEED, MouseSettings, save_config,
};
use tray_icon::{MouseButton, MouseButtonState, TrayIconEvent};

use crate::backend::{self, EngineHandle, RunningApp};
use crate::icons::AppIcon;
use crate::tray_menu::TrayMenu;
use crate::ui;
use crate::views;

pub const APP_CONTEXT: &str = "mouseloom_root";

actions!(
    mouseloom,
    [
        Quit,
        ToggleTheme,
        ToggleSidebar,
        OpenPalette,
        GoOverview,
        GoScroll,
        GoButtons,
        GoProfiles,
        GoSettings,
        AddProfile,
        CloseTrayMenu
    ]
);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Overview,
    Scroll,
    Buttons,
    Profiles,
    Settings,
}

impl Page {
    pub(crate) fn nav_title(self) -> &'static str {
        match self {
            Self::Overview => "概览",
            Self::Scroll => "滚轮",
            Self::Buttons => "按键",
            Self::Profiles => "应用场景",
            Self::Settings => "设置",
        }
    }

    pub(crate) fn eyebrow(self) -> &'static str {
        match self {
            Self::Overview => "OVERVIEW · 鼠标工作台",
            Self::Scroll => "SCROLL · 方向与速度",
            Self::Buttons => "BUTTONS · 少即是多",
            Self::Profiles => "PROFILES · 按应用定制",
            Self::Settings => "SETTINGS · LOCAL WORKSPACE",
        }
    }

    pub(crate) fn headline(self) -> &'static str {
        match self {
            Self::Overview => "让鼠标，趁手一点。",
            Self::Scroll => "把滚动，调成你的直觉。",
            Self::Buttons => "让每颗按键，更顺手一些。",
            Self::Profiles => "不同应用，不同手感。",
            Self::Settings => "让 Mouseloom 更像你的。",
        }
    }

    pub(crate) fn description(self) -> &'static str {
        match self {
            Self::Overview => {
                "一个安静、可靠的本地鼠标工作台。滚轮、按键和应用场景，都在这里即时生效。"
            }
            Self::Scroll => {
                "垂直与水平方向独立反转；速度倍率作用于每个滚轮增量，小数余量会累计到下一个事件。"
            }
            Self::Buttons => "自定义滚轮中键与两个侧键。点击动作即可更换用途，左键和右键永远保留。",
            Self::Profiles => "为常用应用保存一套独立的滚轮与按键设置。切换应用时，规则自动跟随。",
            Self::Settings => {
                "外观、启动、引擎与配置，都集中在这里。所有更改即时生效并保存在本机。"
            }
        }
    }

    pub(crate) fn titlebar_subtitle(self) -> &'static str {
        match self {
            Self::Overview => "本地鼠标工作台",
            Self::Scroll => "滚轮 · 方向与速度",
            Self::Buttons => "按键 · 按你的直觉",
            Self::Profiles => "应用场景 · 自动跟随",
            Self::Settings => "设置 · 本地工作台",
        }
    }

    pub(crate) fn icon(self) -> AppIcon {
        match self {
            Self::Overview => AppIcon::Overview,
            Self::Scroll => AppIcon::Mouse,
            Self::Buttons => AppIcon::Pointer,
            Self::Profiles => AppIcon::Layers,
            Self::Settings => AppIcon::Sliders,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum EditTarget {
    Global,
    Profile(String),
}

/// Ownership slot for the real mouse hook. `Preview` is used by `--no-hook`;
/// `Failed` keeps the window usable and surfaces the startup error.
pub(crate) enum EngineSlot {
    Running(EngineHandle),
    Preview,
    Failed(String),
}

pub struct MouseloomApp {
    pub(crate) page: Page,
    pub(crate) config: Config,
    pub(crate) config_path: PathBuf,
    pub(crate) engine: EngineSlot,
    pub(crate) foreground_exe: Option<String>,
    pub(crate) edit_target: EditTarget,
    pub(crate) autostart_enabled: bool,
    pub(crate) autostart_error: Option<String>,
    pub(crate) save_error: Option<String>,
    pub(crate) startup_notice: Option<String>,
    pub(crate) dark: bool,
    pub(crate) sidebar_collapsed: bool,
    /// Owns the notification-area icon.
    _tray: Option<crate::tray::Tray>,
    /// Handle used by tray quick actions to hide or reveal the main window.
    main_window: AnyWindowHandle,
    root_focus: FocusHandle,
}

impl MouseloomApp {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        window: &mut Window,
        config_path: PathBuf,
        config: Config,
        engine: EngineSlot,
        foreground_exe: Option<String>,
        autostart_enabled: bool,
        startup_notice: Option<String>,
        cx: &mut Context<Self>,
    ) -> Self {
        let tray = match crate::tray::Tray::install() {
            Ok(tray) => Some(tray),
            Err(error) => {
                eprintln!("Mouseloom：{error}");
                None
            }
        };
        let has_tray = tray.is_some();
        let root_focus = cx.focus_handle();
        window.focus(&root_focus, cx);
        let mut app = Self {
            page: Page::Overview,
            config,
            config_path,
            engine,
            foreground_exe,
            edit_target: EditTarget::Global,
            autostart_enabled,
            autostart_error: None,
            save_error: None,
            startup_notice,
            dark: false,
            sidebar_collapsed: false,
            _tray: tray,
            main_window: window.window_handle(),
            root_focus,
        };
        app.start_foreground_monitor(cx);
        if has_tray {
            app.start_tray_monitor(window, cx);
        }
        let weak = cx.entity().downgrade();
        window.on_window_should_close(&*cx, move |window, cx| {
            // Never let the native close button destroy the window outright:
            // the user gets an explicit choice between hiding to the tray
            // with the mouse engine running, or quitting for real.
            let _ = weak.update(cx, |app, cx| app.handle_close_request(window, cx));
            false
        });
        app
    }

    fn start_foreground_monitor(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(480))
                    .await;
                let exe = backend::foreground_exe();
                let alive = this.update(cx, |app, cx| {
                    if app.foreground_exe != exe {
                        app.foreground_exe = exe;
                        cx.notify();
                    }
                });
                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    fn start_tray_monitor(&mut self, window: &Window, cx: &mut Context<Self>) {
        let window_handle = window.window_handle();
        let menu_open = Rc::new(Cell::new(false));
        cx.spawn(async move |this, cx| {
            let mut menu_handle: Option<WindowHandle<TrayMenu>> = None;
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(80))
                    .await;
                let mut show_requested = false;
                let mut menu_anchor = None;

                while let Ok(event) = TrayIconEvent::receiver().try_recv() {
                    match event {
                        TrayIconEvent::Click {
                            button: MouseButton::Left,
                            button_state: MouseButtonState::Up,
                            ..
                        }
                        | TrayIconEvent::DoubleClick {
                            button: MouseButton::Left,
                            ..
                        } => show_requested = true,
                        TrayIconEvent::Click {
                            button: MouseButton::Right,
                            button_state: MouseButtonState::Up,
                            rect,
                            position,
                            ..
                        } => {
                            if rect.size.width > 0 && rect.size.height > 0 {
                                menu_anchor = Some((
                                    rect.position.x,
                                    rect.position.y,
                                    rect.size.width as f64,
                                    rect.size.height as f64,
                                ));
                            } else {
                                menu_anchor = Some((position.x, position.y, 0.0, 0.0));
                            }
                        }
                        _ => {}
                    }
                }

                if show_requested {
                    if menu_open.get() {
                        if let Some(handle) = menu_handle.take() {
                            let _ = handle.update(cx, |_, window, _| window.remove_window());
                        }
                        menu_open.set(false);
                    }
                    let _ = window_handle
                        .update(cx, |_, window, _| crate::tray::show_main_window(window));
                    continue;
                }

                let Some((anchor_x, anchor_y, anchor_width, anchor_height)) = menu_anchor else {
                    continue;
                };

                if menu_open.get() {
                    // Right-clicking the tray icon again toggles the popup
                    // closed, just like a conventional context menu.
                    if let Some(handle) = menu_handle.take() {
                        let _ = handle.update(cx, |_, window, _| window.remove_window());
                    }
                    menu_open.set(false);
                    continue;
                }

                let Some(app) = this.upgrade() else {
                    break;
                };
                let scale_factor = window_handle
                    .update(cx, |_, window, _| window.scale_factor())
                    .unwrap_or(1.0);
                let window_options = WindowOptions {
                    window_bounds: Some(crate::tray::tray_menu_bounds(
                        anchor_x,
                        anchor_y,
                        anchor_width,
                        anchor_height,
                        scale_factor,
                    )),
                    titlebar: None,
                    focus: true,
                    show: true,
                    kind: WindowKind::PopUp,
                    is_movable: false,
                    is_resizable: false,
                    is_minimizable: false,
                    window_background: WindowBackgroundAppearance::Transparent,
                    ..WindowOptions::default()
                };
                let flag = menu_open.clone();
                let app_for_menu = app.clone();
                let opened = cx
                    .open_window(window_options, move |window, cx| {
                        window.set_window_title("Mouseloom 托盘菜单");
                        cx.new(|cx| TrayMenu::new(app_for_menu, flag, window, cx))
                    })
                    .await;
                match opened {
                    Ok(handle) => {
                        menu_open.set(true);
                        let _ = handle.update(cx, |_, window, _| window.activate_window());
                        menu_handle = Some(handle);
                    }
                    Err(error) => {
                        menu_open.set(false);
                        eprintln!("Mouseloom：无法打开托盘菜单：{error}");
                    }
                }
            }
        })
        .detach();
    }

    fn handle_close_request(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // A native close request can still arrive while a modal is open. Keep
        // the existing modal instead of stacking our close-choice dialog.
        if window.has_active_dialog(cx) {
            return;
        }
        self.open_close_choice_dialog(window, cx);
    }

    fn open_close_choice_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let theme = cx.theme().clone();
        window.open_dialog(cx, move |dialog, _, _| {
            dialog
                .title("关闭 Mouseloom？")
                .w(px(550.))
                .child(
                    v_flex()
                        .gap_2()
                        .child(div().text_sm().text_color(theme.muted_foreground).child(
                            "最小化到托盘后，主窗口会隐藏，鼠标规则会在后台继续生效。",
                        ))
                        .child(div().text_sm().text_color(theme.muted_foreground).child(
                            "需要重新打开或彻底退出时，可以点击或右键任务栏通知区域的 Mouseloom 图标。",
                        )),
                )
                .footer(
                    h_flex()
                        .justify_end()
                        .gap_2()
                        .child(
                            Button::new("mouseloom-close-cancel")
                                .outline()
                                .label("取消")
                                .on_click(|_, window, cx| window.close_dialog(cx)),
                        )
                        .child(
                            Button::new("mouseloom-close-quit")
                                .outline()
                                .label("退出 Mouseloom")
                                .on_click(|_, window, cx| {
                                    window.close_dialog(cx);
                                    cx.quit();
                                }),
                        )
                        .child(
                            Button::new("mouseloom-close-minimize")
                                .primary()
                                .label("最小化到托盘")
                                .on_click(|_, window, cx| {
                                    window.close_dialog(cx);
                                    crate::tray::hide_main_window(window);
                                }),
                        ),
                )
        });
    }

    // ------------------------------------------------------------------
    // Editing context
    // ------------------------------------------------------------------

    pub(crate) fn editing_profile(&self) -> Option<&AppProfile> {
        match &self.edit_target {
            EditTarget::Profile(id) => self
                .config
                .profiles
                .iter()
                .find(|profile| &profile.id == id),
            EditTarget::Global => None,
        }
    }

    pub(crate) fn editing_name(&self) -> String {
        self.editing_profile()
            .map(|profile| profile.name.clone())
            .unwrap_or_else(|| "全局".to_owned())
    }

    pub(crate) fn editing_is_profile(&self) -> bool {
        self.editing_profile().is_some()
    }

    pub(crate) fn current_settings(&self) -> &MouseSettings {
        self.editing_profile()
            .map(|profile| &profile.settings)
            .unwrap_or(&self.config.settings)
    }

    pub(crate) fn current_settings_mut(&mut self) -> &mut MouseSettings {
        let editing_id = self.editing_profile().map(|profile| profile.id.clone());
        if let Some(id) = editing_id
            && let Some(index) = self
                .config
                .profiles
                .iter()
                .position(|profile| profile.id == id)
        {
            return &mut self.config.profiles[index].settings;
        }
        self.edit_target = EditTarget::Global;
        &mut self.config.settings
    }

    pub(crate) fn set_edit_target(&mut self, target: EditTarget, cx: &mut Context<Self>) {
        self.edit_target = target;
        cx.notify();
    }

    pub(crate) fn sync_current_profile_with_global(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let global = self.config.settings.clone();
        let editing_id = self.editing_profile().map(|profile| profile.id.clone());
        if let Some(id) = editing_id
            && let Some(profile) = self
                .config
                .profiles
                .iter_mut()
                .find(|profile| profile.id == id)
        {
            profile.settings = global;
            self.commit(cx);
            window.push_notification("已把当前全局设置同步到这个场景。", cx);
        }
    }

    // ------------------------------------------------------------------
    // Persistence and engine updates
    // ------------------------------------------------------------------

    pub(crate) fn commit(&mut self, cx: &mut Context<Self>) {
        self.config.sanitize();
        if let EngineSlot::Running(engine) = &self.engine {
            engine.apply(self.config.clone());
        }
        self.save_error = match save_config(&self.config_path, &self.config) {
            Ok(()) => None,
            Err(error) => Some(format!("配置保存失败：{error}")),
        };
        cx.notify();
    }

    pub(crate) fn set_enabled(&mut self, enabled: bool, cx: &mut Context<Self>) {
        if self.config.enabled != enabled {
            self.config.enabled = enabled;
            self.commit(cx);
        }
    }

    pub(crate) fn toggle_enabled(&mut self, cx: &mut Context<Self>) {
        let enabled = !self.config.enabled;
        self.set_enabled(enabled, cx);
    }

    pub(crate) fn clear_banners(&mut self, cx: &mut Context<Self>) {
        self.save_error = None;
        self.startup_notice = None;
        cx.notify();
    }

    // ------------------------------------------------------------------
    // Navigation, theme and sidebar
    // ------------------------------------------------------------------

    pub(crate) fn navigate(&mut self, page: Page, cx: &mut Context<Self>) {
        self.page = page;
        cx.notify();
    }

    pub(crate) fn set_dark(&mut self, dark: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.dark == dark {
            return;
        }
        self.dark = dark;
        Theme::change(
            if dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            },
            Some(window),
            cx,
        );
        cx.notify();
    }

    pub(crate) fn toggle_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dark = !self.dark;
        self.set_dark(dark, window, cx);
    }

    pub(crate) fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.sidebar_collapsed = !self.sidebar_collapsed;
        cx.notify();
    }

    // ------------------------------------------------------------------
    // Scrolling controls
    // ------------------------------------------------------------------

    pub(crate) fn set_reverse_vertical(&mut self, value: bool, cx: &mut Context<Self>) {
        self.current_settings_mut().scrolling.reverse_vertical = value;
        self.commit(cx);
    }

    pub(crate) fn set_reverse_horizontal(&mut self, value: bool, cx: &mut Context<Self>) {
        self.current_settings_mut().scrolling.reverse_horizontal = value;
        self.commit(cx);
    }

    pub(crate) fn set_scroll_speed(&mut self, speed: f32, cx: &mut Context<Self>) {
        self.current_settings_mut().scrolling.speed = speed;
        self.commit(cx);
    }

    pub(crate) fn nudge_scroll_speed(&mut self, steps: i32, cx: &mut Context<Self>) {
        let current = self.current_settings().scrolling.speed;
        let next = ((current + steps as f32 * 0.05).clamp(MIN_SCROLL_SPEED, MAX_SCROLL_SPEED)
            * 100.0)
            .round()
            / 100.0;
        self.set_scroll_speed(next, cx);
    }

    // Tray quick controls deliberately target the global settings even while
    // the visible editor is pointed at a per-app profile.
    pub(crate) fn set_global_reverse_vertical(&mut self, value: bool, cx: &mut Context<Self>) {
        self.config.settings.scrolling.reverse_vertical = value;
        self.commit(cx);
    }

    pub(crate) fn set_global_reverse_horizontal(&mut self, value: bool, cx: &mut Context<Self>) {
        self.config.settings.scrolling.reverse_horizontal = value;
        self.commit(cx);
    }

    pub(crate) fn set_global_scroll_speed(&mut self, speed: f32, cx: &mut Context<Self>) {
        self.config.settings.scrolling.speed = speed;
        self.commit(cx);
    }

    pub(crate) fn show_main_window(&mut self, page: Option<Page>, cx: &mut Context<Self>) {
        if let Some(page) = page {
            self.page = page;
        }
        let _ = self
            .main_window
            .update(cx, |_, window, _| crate::tray::show_main_window(window));
        cx.notify();
    }

    pub(crate) fn hide_main_window(&mut self, cx: &mut Context<Self>) {
        let _ = self
            .main_window
            .update(cx, |_, window, _| crate::tray::hide_main_window(window));
    }

    pub(crate) fn choose_action(
        &mut self,
        source: ButtonSource,
        action: ButtonAction,
        cx: &mut Context<Self>,
    ) {
        self.current_settings_mut().buttons.set(source, action);
        self.commit(cx);
    }

    // ------------------------------------------------------------------
    // Profiles
    // ------------------------------------------------------------------

    pub(crate) fn add_profile_for(&mut self, running: &RunningApp, cx: &mut Context<Self>) {
        if self
            .config
            .profiles
            .iter()
            .any(|profile| profile.apps.iter().any(|app| app == &running.exe))
        {
            return;
        }
        let profile = AppProfile::new(
            friendly_app_name(&running.exe),
            [running.exe.clone()],
            self.config.settings.clone(),
        );
        self.config.profiles.push(profile);
        self.page = Page::Profiles;
        self.commit(cx);
    }

    pub(crate) fn remove_profile(&mut self, id: &str, cx: &mut Context<Self>) {
        self.config.profiles.retain(|profile| profile.id != id);
        if let EditTarget::Profile(editing_id) = &self.edit_target
            && editing_id == id
        {
            self.edit_target = EditTarget::Global;
        }
        self.commit(cx);
    }

    pub(crate) fn edit_profile_scroll(&mut self, id: &str, cx: &mut Context<Self>) {
        self.edit_target = EditTarget::Profile(id.to_owned());
        self.page = Page::Scroll;
        cx.notify();
    }

    pub(crate) fn edit_profile_buttons(&mut self, id: &str, cx: &mut Context<Self>) {
        self.edit_target = EditTarget::Profile(id.to_owned());
        self.page = Page::Buttons;
        cx.notify();
    }

    pub(crate) fn confirm_reset_config(&mut self, cx: &mut Context<Self>) {
        self.config = Config::default();
        self.edit_target = EditTarget::Global;
        self.commit(cx);
    }

    // ------------------------------------------------------------------
    // Settings side effects
    // ------------------------------------------------------------------

    pub(crate) fn toggle_autostart(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let desired = !self.autostart_enabled;
        match backend::set_autostart(desired) {
            Ok(()) => {
                self.autostart_enabled = desired;
                self.autostart_error = None;
                window.push_notification(
                    if desired {
                        "已开启随 Windows 启动。登录后会隐藏到任务栏通知区域就绪。"
                    } else {
                        "已关闭随 Windows 启动。"
                    },
                    cx,
                );
            }
            Err(error) => {
                self.autostart_error = Some(error.clone());
                window.push_notification(error, cx);
            }
        }
        cx.notify();
    }

    pub(crate) fn open_config_folder(&mut self, cx: &mut Context<Self>) {
        let dir = self
            .config_path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        if let Err(error) = std::process::Command::new("explorer.exe").arg(&dir).spawn() {
            self.save_error = Some(format!("无法打开配置文件夹：{error}"));
            cx.notify();
        }
    }

    pub(crate) fn open_external_link(
        &mut self,
        url: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Err(error) = std::process::Command::new("rundll32.exe")
            .args(["url.dll,FileProtocolHandler", url])
            .spawn()
        {
            window.push_notification(format!("无法打开链接：{error}"), cx);
        }
    }

    // ------------------------------------------------------------------
    // Dialogs — all overlays are mounted and managed by GPUI Kit's Root
    // ------------------------------------------------------------------

    pub(crate) fn open_action_picker(
        &mut self,
        source: ButtonSource,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let current_action = self.current_settings().buttons.get(source);
        let target_name = self.editing_name();
        let theme = cx.theme().clone();
        let weak = cx.entity().downgrade();
        window.open_dialog(cx, move |dialog, _, _| {
            let mut groups: Vec<AnyElement> = Vec::new();
            for category in ActionCategory::ALL {
                let actions: Vec<ButtonAction> = ButtonAction::ALL
                    .into_iter()
                    .filter(|action| action.category() == category)
                    .collect();
                let mut rows = v_flex().gap_2();
                for chunk in actions.chunks(4) {
                    let mut row = h_flex().gap_2().items_center();
                    for action in chunk {
                        row = row.child(action_choice(
                            &theme,
                            &weak,
                            source,
                            *action,
                            current_action,
                        ));
                    }
                    rows = rows.child(row);
                }
                groups.push(
                    v_flex()
                        .gap_2()
                        .child(
                            div()
                                .text_xs()
                                .font_semibold()
                                .text_color(theme.muted_foreground)
                                .child(category.label()),
                        )
                        .child(rows)
                        .into_any_element(),
                );
            }

            dialog
                .title(format!("为「{}」选择动作", source.label()))
                .w(px(900.))
                .child(
                    v_flex()
                        .gap_3()
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child(format!(
                                    "正在配置：{target_name} · 点击动作立即应用，按 Esc 取消。"
                                )),
                        )
                        .children(groups),
                )
        });
    }

    pub(crate) fn open_app_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let available: Vec<RunningApp> = backend::list_running_apps()
            .into_iter()
            .filter(|running| {
                !self
                    .config
                    .profiles
                    .iter()
                    .any(|profile| profile.apps.iter().any(|app| app == &running.exe))
            })
            .collect();
        let theme = cx.theme().clone();
        let weak = cx.entity().downgrade();

        window.open_dialog(cx, move |dialog, _, _| {
            let theme = theme.clone();
            let weak = weak.clone();
            let content: AnyElement = if available.is_empty() {
                v_flex()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .py(px(28.))
                    .child(
                        div()
                            .size(px(54.))
                            .rounded(px(17.))
                            .bg(theme.primary.opacity(0.12))
                            .text_color(theme.primary)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(Icon::new(AppIcon::Layers).size(px(26.))),
                    )
                    .child(
                        div()
                            .text_sm()
                            .font_medium()
                            .child("没有其他可添加的应用"),
                    )
                    .child(
                        div()
                            .max_w(px(380.))
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child("先打开想定制的应用，再回到这里。已经添加过的应用不会重复出现。"),
                    )
                    .into_any_element()
            } else {
                let mut list = v_flex()
                    .id("mouseloom-app-picker-list")
                    .gap_2()
                    .max_h(px(390.))
                    .overflow_y_scroll();
                for (index, running) in available.iter().enumerate() {
                    let weak = weak.clone();
                    let theme = theme.clone();
                    let running = running.clone();
                    let selected = running.clone();
                    let notification = format!("已为 {} 创建应用场景。", friendly_app_name(&running.exe));
                    let colors = [theme.primary, theme.chart_2, theme.chart_3, theme.chart_4];
                    let color = colors[index % colors.len()];
                    let hover_bg = theme.accent;
                    list = list.child(
                        h_flex()
                            .id(("mouseloom-pick-app", index))
                            .gap_3()
                            .items_center()
                            .rounded(theme.radius)
                            .border_1()
                            .border_color(theme.border)
                            .bg(theme.background)
                            .px(px(11.))
                            .py(px(9.))
                            .cursor_pointer()
                            .hover(move |style| style.bg(hover_bg).border_color(color.opacity(0.5)))
                            .on_click(move |_, window, cx| {
                                window.close_dialog(cx);
                                let added = weak.update(cx, |this, cx| {
                                    this.add_profile_for(&selected, cx);
                                });
                                if added.is_ok() {
                                    window.push_notification(notification.clone(), cx);
                                }
                            })
                            .child(ui::icon_tile(IconName::AppWindow, color, px(36.)))
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .gap(px(1.))
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_medium()
                                            .child(friendly_app_name(&running.exe)),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(theme.muted_foreground)
                                            .child(format!("{} · {}", running.exe, running.title)),
                                    ),
                            )
                            .child(
                                Icon::new(IconName::Plus)
                                    .size(px(16.))
                                    .text_color(theme.muted_foreground),
                            ),
                    );
                }
                list.into_any_element()
            };

            dialog
                .title("选择要定制的应用")
                .w(px(620.))
                .child(
                    v_flex()
                        .gap_3()
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child(
                                    "为它复制一份当前全局设置，之后可以独立调整滚轮与按键。不会联网查询应用信息。",
                                ),
                        )
                        .child(content),
                )
                .footer(
                    h_flex().justify_end().child(
                        Button::new("mouseloom-app-picker-cancel")
                            .outline()
                            .label("取消")
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    ),
                )
        });
    }

    pub(crate) fn open_delete_profile_dialog(
        &mut self,
        id: String,
        name: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let weak = cx.entity().downgrade();
        let theme = cx.theme().clone();
        window.open_dialog(cx, move |dialog, _, _| {
            let weak = weak.clone();
            let id = id.clone();
            let name = name.clone();
            let notice = format!("已移除 {name} 场景。");
            dialog
                .title(format!("移除「{name}」场景？"))
                .w(px(460.))
                .child(
                    v_flex()
                        .gap_2()
                        .child(
                            div()
                                .text_sm()
                                .text_color(theme.muted_foreground)
                                .child("这会删除该应用独立的滚轮与按键设置，之后它将使用全局设置。这个操作无法撤销。"),
                        ),
                )
                .footer(
                    h_flex()
                        .justify_end()
                        .gap_2()
                        .child(
                            Button::new("mouseloom-delete-cancel")
                                .outline()
                                .label("保留场景")
                                .on_click(move |_, window, cx| window.close_dialog(cx)),
                        )
                        .child(
                            Button::new("mouseloom-delete-confirm")
                                .danger()
                                .label("移除场景")
                                .on_click(move |_, window, cx| {
                                    window.close_dialog(cx);
                                    let removed = weak.update(cx, |this, cx| {
                                        this.remove_profile(&id, cx);
                                    });
                                    if removed.is_ok() {
                                        window.push_notification(notice.clone(), cx);
                                    }
                                }),
                        ),
                )
        });
    }

    pub(crate) fn open_reset_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let weak = cx.entity().downgrade();
        let theme = cx.theme().clone();
        window.open_dialog(cx, move |dialog, _, _| {
            let weak = weak.clone();
            dialog
                .title("恢复默认设置？")
                .w(px(470.))
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.muted_foreground)
                        .child("所有应用场景将被清空，全局的滚轮方向、速度和按键映射将恢复默认。这个操作无法撤销。"),
                )
                .footer(
                    h_flex()
                        .justify_end()
                        .gap_2()
                        .child(
                            Button::new("mouseloom-reset-cancel")
                                .outline()
                                .label("暂不重置")
                                .on_click(|_, window, cx| window.close_dialog(cx)),
                        )
                        .child(
                            Button::new("mouseloom-reset-confirm")
                                .danger()
                                .icon(IconName::RotateCw)
                                .label("清空并恢复默认")
                                .on_click(move |_, window, cx| {
                                    window.close_dialog(cx);
                                    if weak
                                        .update(cx, |this, cx| this.confirm_reset_config(cx))
                                        .is_ok()
                                    {
                                        window.push_notification("已恢复默认设置。", cx);
                                    }
                                }),
                        ),
                )
        });
    }

    // ------------------------------------------------------------------
    // Command palette
    // ------------------------------------------------------------------

    pub(crate) fn open_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let state = cx.new(|cx| CommandState::new(window, cx));
        let weak = cx.entity().downgrade();
        let enabled = self.config.enabled;
        let dark = self.dark;
        window.open_dialog(cx, move |dialog, _, _| {
            let state = state.clone();
            let weak = weak.clone();
            dialog
                .close_button(false)
                .p_0()
                .w(px(620.))
                .content(move |content, _, _| {
                    let confirm_weak = weak.clone();
                    content.child(
                        Command::new(&state)
                            .large()
                            .bordered(false)
                            .w_full()
                            .placeholder("搜索 Mouseloom…")
                            .items([
                                CommandItem::new()
                                    .label("打开概览")
                                    .icon(Page::Overview.icon()),
                                CommandItem::new()
                                    .label("调整滚轮")
                                    .icon(Page::Scroll.icon()),
                                CommandItem::new()
                                    .label("配置按键")
                                    .icon(Page::Buttons.icon()),
                                CommandItem::new()
                                    .label("管理应用场景")
                                    .icon(Page::Profiles.icon()),
                                CommandItem::new()
                                    .label("打开设置")
                                    .icon(Page::Settings.icon()),
                                CommandItem::new()
                                    .label(if enabled {
                                        "暂停鼠标规则"
                                    } else {
                                        "恢复鼠标规则"
                                    })
                                    .icon(if enabled {
                                        IconName::Pause
                                    } else {
                                        IconName::Play
                                    }),
                                CommandItem::new()
                                    .label(if dark {
                                        "切换到浅色模式"
                                    } else {
                                        "切换到深色模式"
                                    })
                                    .icon(if dark { IconName::Sun } else { IconName::Moon }),
                                CommandItem::new()
                                    .label("添加应用场景")
                                    .icon(IconName::Plus),
                            ])
                            .on_confirm(move |index, window, cx| {
                                window.close_dialog(cx);
                                let _ = confirm_weak.update(cx, |this, cx| {
                                    this.run_palette_command(index.row, window, cx)
                                });
                            })
                            .footer(|_, _, cx| {
                                h_flex()
                                    .gap_4()
                                    .px_4()
                                    .py_2()
                                    .border_t_1()
                                    .border_color(cx.theme().border)
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child("↑↓  选择")
                                    .child("Enter  运行")
                                    .child("Esc  关闭")
                            }),
                    )
                })
        });
    }

    fn run_palette_command(&mut self, row: usize, window: &mut Window, cx: &mut Context<Self>) {
        match row {
            0 => self.navigate(Page::Overview, cx),
            1 => self.navigate(Page::Scroll, cx),
            2 => self.navigate(Page::Buttons, cx),
            3 => self.navigate(Page::Profiles, cx),
            4 => self.navigate(Page::Settings, cx),
            5 => self.toggle_enabled(cx),
            6 => self.toggle_theme(window, cx),
            7 => self.open_app_picker(window, cx),
            _ => {}
        }
    }

    fn on_quit(&mut self, _: &Quit, _window: &mut Window, cx: &mut Context<Self>) {
        cx.quit();
    }

    fn on_toggle_theme(&mut self, _: &ToggleTheme, window: &mut Window, cx: &mut Context<Self>) {
        self.toggle_theme(window, cx);
    }

    fn on_toggle_sidebar(
        &mut self,
        _: &ToggleSidebar,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.toggle_sidebar(cx);
    }

    fn on_open_palette(&mut self, _: &OpenPalette, window: &mut Window, cx: &mut Context<Self>) {
        self.open_palette(window, cx);
    }

    fn on_go_overview(&mut self, _: &GoOverview, _window: &mut Window, cx: &mut Context<Self>) {
        self.navigate(Page::Overview, cx);
    }

    fn on_go_scroll(&mut self, _: &GoScroll, _window: &mut Window, cx: &mut Context<Self>) {
        self.navigate(Page::Scroll, cx);
    }

    fn on_go_buttons(&mut self, _: &GoButtons, _window: &mut Window, cx: &mut Context<Self>) {
        self.navigate(Page::Buttons, cx);
    }

    fn on_go_profiles(&mut self, _: &GoProfiles, _window: &mut Window, cx: &mut Context<Self>) {
        self.navigate(Page::Profiles, cx);
    }

    fn on_go_settings(&mut self, _: &GoSettings, _window: &mut Window, cx: &mut Context<Self>) {
        self.navigate(Page::Settings, cx);
    }

    fn on_add_profile(&mut self, _: &AddProfile, window: &mut Window, cx: &mut Context<Self>) {
        self.open_app_picker(window, cx);
    }

    // ------------------------------------------------------------------
    // Window shell
    // ------------------------------------------------------------------

    /// The kit TitleBar supplies the drag region and the native Windows
    /// minimize / maximize / close buttons. Its child buttons sit inside the
    /// bar's `HTCAPTION` hitbox, so on Windows interactive content is layered
    /// above it as separate occluding hitboxes. Non-button areas still fall
    /// through to the kit bar and drag the window.
    fn render_title_bar(&self, _window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        TitleBar::new()
            .h(px(50.))
            .bg(theme.background)
            .border_b_0()
            .into_any_element()
    }

    fn render_title_bar_overlay(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        TitleBarOverlay::new(theme, self.page, self.dark).render(self, cx)
    }
}

/// Interactive content layered above the kit TitleBar. Kept in its own helper
/// type so the root render tree stays easy to read.
struct TitleBarOverlay {
    theme: Theme,
    page: Page,
    dark: bool,
}

impl TitleBarOverlay {
    fn new(theme: Theme, page: Page, dark: bool) -> Self {
        Self { theme, page, dark }
    }

    fn render(self, _app: &MouseloomApp, cx: &mut Context<MouseloomApp>) -> AnyElement {
        let theme = self.theme;
        let page = self.page;
        let dark = self.dark;
        h_flex()
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .right(px(0.))
            .h(px(50.))
            .px(px(10.))
            .items_center()
            .justify_between()
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        div().occlude().child(
                            Button::new("mouseloom-toggle-sidebar")
                                .ghost()
                                .small()
                                .icon(IconName::PanelLeft)
                                .tooltip("收起或展开侧栏 (Ctrl+B)")
                                .on_click(cx.listener(|this, _, _, cx| this.toggle_sidebar(cx))),
                        ),
                    )
                    .child(div().text_sm().font_semibold().child("Mouseloom"))
                    .child(div().w(px(1.)).h_4().bg(theme.border))
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child(page.titlebar_subtitle()),
                    ),
            )
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .pr(px(130.))
                    .child(
                        div().occlude().child(
                            Button::new("mouseloom-open-palette")
                                .ghost()
                                .small()
                                .icon(IconName::Search)
                                .label("跳转到…")
                                .tooltip("命令面板 (Ctrl+K)")
                                .on_click(
                                    cx.listener(|this, _, window, cx| {
                                        this.open_palette(window, cx)
                                    }),
                                ),
                        ),
                    )
                    .child(
                        div().occlude().child(
                            Button::new("mouseloom-toggle-theme")
                                .ghost()
                                .small()
                                .icon(if dark { IconName::Sun } else { IconName::Moon })
                                .tooltip(if dark {
                                    "切换到浅色模式 (Ctrl+Shift+T)"
                                } else {
                                    "切换到深色模式 (Ctrl+Shift+T)"
                                })
                                .on_click(
                                    cx.listener(|this, _, window, cx| {
                                        this.toggle_theme(window, cx)
                                    }),
                                ),
                        ),
                    ),
            )
            .into_any_element()
    }
}

fn action_choice(
    theme: &Theme,
    weak: &WeakEntity<MouseloomApp>,
    source: ButtonSource,
    action: ButtonAction,
    current: ButtonAction,
) -> Stateful<Div> {
    let selected = action == current;
    let weak = weak.clone();
    let theme = theme.clone();
    let notice = format!("{} 已映射为 {}", source.short_label(), action.label());
    let border = if selected {
        theme.primary.opacity(0.55)
    } else {
        theme.border
    };
    let background = if selected {
        theme.primary.opacity(0.12)
    } else {
        theme.background
    };
    let hover_background = theme.accent;
    let hover_border = theme.primary.opacity(0.45);
    let hint_color = theme.muted_foreground;

    h_flex()
        .id(("mouseloom-action-choice", action_rank(action)))
        .gap_2()
        .items_center()
        .w(px(196.))
        .h(px(56.))
        .flex_shrink_0()
        .px(px(11.))
        .rounded(theme.radius)
        .border_1()
        .border_color(border)
        .bg(background)
        .cursor_pointer()
        .hover(move |style| style.bg(hover_background).border_color(hover_border))
        .on_click(move |_, window, cx| {
            window.close_dialog(cx);
            let changed = weak.update(cx, |this, cx| this.choose_action(source, action, cx));
            if changed.is_ok() {
                window.push_notification(notice.clone(), cx);
            }
        })
        .child(
            v_flex()
                .flex_1()
                .min_w(px(0.))
                .gap(px(2.))
                .child(
                    div()
                        .whitespace_nowrap()
                        .text_size(px(13.))
                        .font_weight(if selected {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::MEDIUM
                        })
                        .child(action.label()),
                )
                .child(
                    div()
                        .truncate()
                        .text_xs()
                        .text_color(hint_color)
                        .child(action.hint()),
                ),
        )
        .when(selected, |this| {
            this.child(
                Icon::new(IconName::Check)
                    .size(px(15.))
                    .text_color(theme.primary),
            )
        })
}

fn action_rank(action: ButtonAction) -> usize {
    ButtonAction::ALL
        .iter()
        .position(|candidate| *candidate == action)
        .unwrap_or(0)
}

/// Friendly scenario names for common desktop executables.
pub(crate) fn friendly_app_name(exe: &str) -> String {
    let known = match exe {
        "chrome.exe" => Some("Chrome"),
        "msedge.exe" => Some("Microsoft Edge"),
        "firefox.exe" => Some("Firefox"),
        "brave.exe" => Some("Brave"),
        "opera.exe" => Some("Opera"),
        "code.exe" => Some("VS Code"),
        "cursor.exe" => Some("Cursor"),
        "wezterm-gui.exe" => Some("WezTerm"),
        "windowsterminal.exe" => Some("Windows Terminal"),
        "powershell.exe" | "pwsh.exe" => Some("PowerShell"),
        "explorer.exe" => Some("文件资源管理器"),
        "notepad.exe" => Some("记事本"),
        "steam.exe" => Some("Steam"),
        "discord.exe" => Some("Discord"),
        "spotify.exe" => Some("Spotify"),
        "idea64.exe" => Some("IntelliJ IDEA"),
        "pycharm64.exe" => Some("PyCharm"),
        "devenv.exe" => Some("Visual Studio"),
        "deepseek harness.exe" => Some("DeepSeek Harness"),
        "telegram.exe" => Some("Telegram"),
        "wechat.exe" | "weixin.exe" => Some("微信"),
        "qq.exe" => Some("QQ"),
        _ => None,
    };
    if let Some(name) = known {
        return name.to_owned();
    }
    let stem = exe.strip_suffix(".exe").unwrap_or(exe);
    let mut chars = stem.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => "未命名场景".to_owned(),
    }
}

impl Render for MouseloomApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        v_flex()
            .relative()
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .font_family(theme.font_family.clone())
            .track_focus(&self.root_focus)
            .key_context(APP_CONTEXT)
            .on_action(cx.listener(Self::on_quit))
            .on_action(cx.listener(Self::on_toggle_theme))
            .on_action(cx.listener(Self::on_toggle_sidebar))
            .on_action(cx.listener(Self::on_open_palette))
            .on_action(cx.listener(Self::on_go_overview))
            .on_action(cx.listener(Self::on_go_scroll))
            .on_action(cx.listener(Self::on_go_buttons))
            .on_action(cx.listener(Self::on_go_profiles))
            .on_action(cx.listener(Self::on_go_settings))
            .on_action(cx.listener(Self::on_add_profile))
            .child(self.render_title_bar(window, cx))
            .child(self.render_title_bar_overlay(cx))
            .child(
                h_flex()
                    .flex_1()
                    .min_h(px(0.))
                    .min_w(px(0.))
                    .child(views::render_sidebar(self, window, cx))
                    .child(div().flex_1().min_w(px(0.)).min_h(px(0.)).h_full().child(
                        match self.page {
                            Page::Overview => self.render_overview(window, cx),
                            Page::Scroll => self.render_scroll(window, cx),
                            Page::Buttons => self.render_buttons(window, cx),
                            Page::Profiles => self.render_profiles(window, cx),
                            Page::Settings => self.render_settings(window, cx),
                        },
                    )),
            )
    }
}
