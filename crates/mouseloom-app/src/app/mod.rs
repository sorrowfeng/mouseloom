//! Application state and state transitions. Rendering lives in the `views`
//! and `overlays` child modules; this file deliberately contains no layout.

mod overlays;
mod views;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use gpui::{Context, IntoElement, Render, Window};
use mouseloom_core::{
    AppProfile, ButtonAction, ButtonSource, Config, MAX_SCROLL_SPEED, MIN_SCROLL_SPEED,
    MouseSettings, save_config,
};

use crate::backend::{self, EngineHandle, RunningApp};
use crate::ui::{ICON_BUTTONS, ICON_LAYERS, ICON_OVERVIEW, ICON_SCROLL, ICON_SETTINGS};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Page {
    Overview,
    Scroll,
    Buttons,
    Profiles,
    Settings,
}

impl Page {
    pub(crate) const WORKSPACE: [Self; 3] = [Self::Overview, Self::Scroll, Self::Buttons];

    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::Overview => "概览",
            Self::Scroll => "滚轮",
            Self::Buttons => "按键",
            Self::Profiles => "应用场景",
            Self::Settings => "设置",
        }
    }

    pub(crate) fn subtitle(self) -> &'static str {
        match self {
            Self::Overview => "你的鼠标，现在如何工作",
            Self::Scroll => "方向与速度，都按你的直觉来",
            Self::Buttons => "给每一颗按键，一个更顺手的用途",
            Self::Profiles => "不同应用，不同手感",
            Self::Settings => "启动、引擎与偏好",
        }
    }

    pub(crate) fn icon(self) -> &'static [u8] {
        match self {
            Self::Overview => ICON_OVERVIEW,
            Self::Scroll => ICON_SCROLL,
            Self::Buttons => ICON_BUTTONS,
            Self::Profiles => ICON_LAYERS,
            Self::Settings => ICON_SETTINGS,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum EditTarget {
    Global,
    Profile(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Modal {
    None,
    ActionPicker(ButtonSource),
    AddApp,
    DeleteProfile { id: String, name: String },
    ResetConfig,
}

/// The ownership slot for the real mouse hook.
///
/// `Preview` is used by `--no-hook` for UI development and screenshots;
/// `Failed` keeps the window usable and shows the startup error instead of
/// silently pretending that the mouse is being managed.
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
    pub(crate) modal: Modal,
    pub(crate) running_apps: Vec<RunningApp>,
    pub(crate) autostart_enabled: bool,
    pub(crate) autostart_error: Option<String>,
    pub(crate) save_error: Option<String>,
    pub(crate) startup_notice: Option<String>,
}

impl MouseloomApp {
    pub(crate) fn new(
        config_path: PathBuf,
        config: Config,
        engine: EngineSlot,
        foreground_exe: Option<String>,
        autostart_enabled: bool,
        startup_notice: Option<String>,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut app = Self {
            page: Page::Overview,
            config,
            config_path,
            engine,
            foreground_exe,
            edit_target: EditTarget::Global,
            modal: Modal::None,
            running_apps: Vec::new(),
            autostart_enabled,
            autostart_error: None,
            save_error: None,
            startup_notice,
        };
        app.start_foreground_monitor(cx);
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

    /// Settings of the global configuration or the app profile being edited.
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

    /// Copy the current global mouse settings into the profile being edited.
    pub(crate) fn sync_current_profile_with_global(&mut self, cx: &mut Context<Self>) {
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
        }
    }

    // ------------------------------------------------------------------
    // Persistence and engine updates
    // ------------------------------------------------------------------

    /// Validate the config, hot-swap the hook snapshot, then save atomically.
    ///
    /// Even if disk persistence fails, the in-memory change still takes effect
    /// for the session and the error stays visible in the content header.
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

    pub(crate) fn toggle_enabled(&mut self, cx: &mut Context<Self>) {
        self.config.enabled = !self.config.enabled;
        self.commit(cx);
    }

    pub(crate) fn clear_banners(&mut self, cx: &mut Context<Self>) {
        self.save_error = None;
        self.startup_notice = None;
        cx.notify();
    }

    // ------------------------------------------------------------------
    // Navigation and modal lifecycle
    // ------------------------------------------------------------------

    pub(crate) fn navigate(&mut self, page: Page, cx: &mut Context<Self>) {
        self.page = page;
        self.modal = Modal::None;
        cx.notify();
    }

    pub(crate) fn close_modal(&mut self, cx: &mut Context<Self>) {
        self.modal = Modal::None;
        cx.notify();
    }

    pub(crate) fn open_action_picker(&mut self, source: ButtonSource, cx: &mut Context<Self>) {
        self.modal = Modal::ActionPicker(source);
        cx.notify();
    }

    pub(crate) fn choose_action(
        &mut self,
        source: ButtonSource,
        action: ButtonAction,
        cx: &mut Context<Self>,
    ) {
        self.current_settings_mut().buttons.set(source, action);
        self.modal = Modal::None;
        self.commit(cx);
    }

    pub(crate) fn open_app_picker(&mut self, cx: &mut Context<Self>) {
        self.running_apps = backend::list_running_apps();
        self.modal = Modal::AddApp;
        cx.notify();
    }

    pub(crate) fn add_profile_for(&mut self, running: &RunningApp, cx: &mut Context<Self>) {
        if self
            .config
            .profiles
            .iter()
            .any(|profile| profile.apps.iter().any(|app| app == &running.exe))
        {
            self.modal = Modal::None;
            cx.notify();
            return;
        }
        let profile = AppProfile::new(
            friendly_app_name(&running.exe),
            [running.exe.clone()],
            self.config.settings.clone(),
        );
        self.config.profiles.push(profile);
        self.modal = Modal::None;
        self.page = Page::Profiles;
        self.commit(cx);
    }

    pub(crate) fn request_delete_profile(&mut self, profile: &AppProfile, cx: &mut Context<Self>) {
        self.modal = Modal::DeleteProfile {
            id: profile.id.clone(),
            name: profile.name.clone(),
        };
        cx.notify();
    }

    pub(crate) fn confirm_delete_profile(&mut self, id: &str, cx: &mut Context<Self>) {
        self.config.profiles.retain(|profile| profile.id != id);
        if let EditTarget::Profile(editing_id) = &self.edit_target
            && editing_id == id
        {
            self.edit_target = EditTarget::Global;
        }
        self.modal = Modal::None;
        self.commit(cx);
    }

    pub(crate) fn request_reset_config(&mut self, cx: &mut Context<Self>) {
        self.modal = Modal::ResetConfig;
        cx.notify();
    }

    pub(crate) fn confirm_reset_config(&mut self, cx: &mut Context<Self>) {
        self.config = Config::default();
        self.edit_target = EditTarget::Global;
        self.modal = Modal::None;
        self.commit(cx);
    }

    pub(crate) fn edit_profile_scroll(&mut self, id: &str, cx: &mut Context<Self>) {
        self.edit_target = EditTarget::Profile(id.to_owned());
        self.page = Page::Scroll;
        self.modal = Modal::None;
        cx.notify();
    }

    pub(crate) fn edit_profile_buttons(&mut self, id: &str, cx: &mut Context<Self>) {
        self.edit_target = EditTarget::Profile(id.to_owned());
        self.page = Page::Buttons;
        self.modal = Modal::None;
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

    // ------------------------------------------------------------------
    // Settings actions (side effects outside the app state)
    // ------------------------------------------------------------------

    pub(crate) fn toggle_autostart(&mut self, cx: &mut Context<Self>) {
        let desired = !self.autostart_enabled;
        match backend::set_autostart(desired) {
            Ok(()) => {
                self.autostart_enabled = desired;
                self.autostart_error = None;
            }
            Err(error) => self.autostart_error = Some(error),
        }
        cx.notify();
    }

    pub(crate) fn open_config_folder(&mut self, cx: &mut Context<Self>) {
        let dir = self
            .config_path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        if let Err(error) = Command::new("explorer.exe").arg(&dir).spawn() {
            self.save_error = Some(format!("无法打开配置文件夹：{error}"));
            cx.notify();
        }
    }

    pub(crate) fn open_external_link(&mut self, url: &str, cx: &mut Context<Self>) {
        if let Err(error) = Command::new("rundll32.exe")
            .args(["url.dll,FileProtocolHandler", url])
            .spawn()
        {
            self.save_error = Some(format!("无法打开链接：{error}"));
            cx.notify();
        }
    }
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
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.render_root(cx)
    }
}
