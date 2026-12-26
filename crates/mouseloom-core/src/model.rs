use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Schema version written into new configuration files.
pub const CONFIG_VERSION: u32 = 1;
/// Lowest scroll multiplier the interface can select.
pub const MIN_SCROLL_SPEED: f32 = 0.25;
/// Highest scroll multiplier the interface can select.
pub const MAX_SCROLL_SPEED: f32 = 3.0;
/// The choices shown as one-click presets in the UI.
pub const SPEED_PRESETS: [f32; 7] = [0.5, 0.75, 1.0, 1.25, 1.5, 2.0, 3.0];

/// The complete, serializable user configuration.
///
/// `settings` is the global fallback. A profile replaces the complete mouse
/// settings while its executable is in the foreground. When several profiles
/// match, the last one in `profiles` wins, mirroring LinearMouse's "later
/// schemes override earlier ones" rule.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub version: u32,
    pub enabled: bool,
    pub settings: MouseSettings,
    pub profiles: Vec<AppProfile>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: CONFIG_VERSION,
            enabled: true,
            settings: MouseSettings::default(),
            profiles: Vec::new(),
        }
    }
}

impl Config {
    /// Clamp numeric values and remove data that could never become active.
    ///
    /// This is deliberately idempotent: loading a file, saving it and loading
    /// it again produces the same configuration.
    pub fn sanitize(&mut self) {
        self.version = CONFIG_VERSION;
        self.settings.sanitize();

        let mut seen_ids = HashSet::new();
        let mut clean_profiles = Vec::with_capacity(self.profiles.len());
        for mut profile in self.profiles.drain(..) {
            profile.apps = profile
                .apps
                .iter()
                .map(|app| normalize_app_pattern(app))
                .filter(|app| !app.is_empty())
                .fold(Vec::new(), |mut apps, app| {
                    if !apps.contains(&app) {
                        apps.push(app);
                    }
                    apps
                });
            if profile.apps.is_empty() {
                continue;
            }

            profile.name = profile.name.trim().to_owned();
            if profile.name.is_empty() {
                profile.name = profile.apps[0].clone();
            }

            profile.id = profile.id.trim().to_owned();
            if profile.id.is_empty() || !seen_ids.insert(profile.id.clone()) {
                let fresh = Uuid::new_v4().to_string();
                seen_ids.insert(fresh.clone());
                profile.id = fresh;
            }

            profile.settings.sanitize();
            clean_profiles.push(profile);
        }
        self.profiles = clean_profiles;
    }

    /// The settings that are actually active for `foreground_exe`.
    pub fn settings_for(&self, foreground_exe: Option<&str>) -> &MouseSettings {
        self.profile_for(foreground_exe)
            .map(|profile| &profile.settings)
            .unwrap_or(&self.settings)
    }

    /// The last matching app profile for a foreground executable.
    pub fn profile_for(&self, foreground_exe: Option<&str>) -> Option<&AppProfile> {
        let exe = normalize_app_pattern(foreground_exe?);
        if exe.is_empty() {
            return None;
        }
        self.profiles.iter().rev().find(|profile| {
            profile
                .apps
                .iter()
                .any(|pattern| normalize_app_pattern(pattern) == exe)
        })
    }
}

/// Mouse settings that can be inherited or overridden by an app profile.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MouseSettings {
    pub scrolling: Scrolling,
    pub buttons: ButtonMappings,
}

impl MouseSettings {
    pub fn sanitize(&mut self) {
        self.scrolling.sanitize();
    }

    /// True when no scroll or button customization is enabled.
    pub fn is_neutral(&self) -> bool {
        self == &Self::default()
    }

    /// Count button sources whose action differs from "leave unchanged".
    pub fn remapped_button_count(&self) -> usize {
        ButtonSource::ALL
            .iter()
            .filter(|source| self.buttons.get(**source) != ButtonAction::Default)
            .count()
    }
}

/// Wheel behavior. A speed of `1.0` means one raw wheel delta in, one out.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Scrolling {
    pub reverse_vertical: bool,
    pub reverse_horizontal: bool,
    pub speed: f32,
}

impl Default for Scrolling {
    fn default() -> Self {
        Self {
            reverse_vertical: false,
            reverse_horizontal: false,
            speed: 1.0,
        }
    }
}

impl Scrolling {
    pub fn sanitize(&mut self) {
        if !self.speed.is_finite() {
            self.speed = 1.0;
        }
        self.speed = self.speed.clamp(MIN_SCROLL_SPEED, MAX_SCROLL_SPEED);
        // Keep files readable and avoid 1.0000001-style surprises after a
        // config is round-tripped through JSON.
        self.speed = (self.speed * 100.0).round() / 100.0;
    }
}

/// Mapping of the five buttons most often customized on a mouse.
///
/// Primary and secondary buttons stay untouched by design: intercepting them
/// makes it too easy to lock yourself out of clicking the "disable" toggle.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ButtonMappings {
    pub middle: ButtonAction,
    pub back: ButtonAction,
    pub forward: ButtonAction,
}

impl Default for ButtonMappings {
    fn default() -> Self {
        Self {
            middle: ButtonAction::Default,
            back: ButtonAction::Default,
            forward: ButtonAction::Default,
        }
    }
}

impl ButtonMappings {
    pub fn get(&self, source: ButtonSource) -> ButtonAction {
        match source {
            ButtonSource::Middle => self.middle,
            ButtonSource::Back => self.back,
            ButtonSource::Forward => self.forward,
        }
    }

    pub fn set(&mut self, source: ButtonSource, action: ButtonAction) {
        match source {
            ButtonSource::Middle => self.middle = action,
            ButtonSource::Back => self.back = action,
            ButtonSource::Forward => self.forward = action,
        }
    }
}

/// Buttons that Mouseloom can intercept without risking a locked desktop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ButtonSource {
    Middle,
    Back,
    Forward,
}

impl ButtonSource {
    pub const ALL: [Self; 3] = [Self::Middle, Self::Back, Self::Forward];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Middle => "滚轮中键",
            Self::Back => "后退键",
            Self::Forward => "前进键",
        }
    }

    pub const fn short_label(self) -> &'static str {
        match self {
            Self::Middle => "中键",
            Self::Back => "后退键",
            Self::Forward => "前进键",
        }
    }

    pub const fn hint(self) -> &'static str {
        match self {
            Self::Middle => "按下滚轮",
            Self::Back => "鼠标侧键 · X1",
            Self::Forward => "鼠标侧键 · X2",
        }
    }
}

/// Everything a mouse button (or a wheel tilt mapped to a button) can do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ButtonAction {
    #[default]
    Default,
    Disabled,
    LeftClick,
    RightClick,
    MiddleClick,
    Back,
    Forward,
    Copy,
    Paste,
    Cut,
    Undo,
    Redo,
    Find,
    NewTab,
    CloseTab,
    ReopenTab,
    NextTab,
    PreviousTab,
    VolumeUp,
    VolumeDown,
    ToggleMute,
    PlayPause,
    NextTrack,
    PreviousTrack,
}

impl ButtonAction {
    /// Pickable actions, grouped in the order of [`ActionCategory::ALL`].
    pub const ALL: [Self; 24] = [
        Self::Default,
        Self::Disabled,
        Self::LeftClick,
        Self::RightClick,
        Self::MiddleClick,
        Self::Back,
        Self::Forward,
        Self::Copy,
        Self::Paste,
        Self::Cut,
        Self::Undo,
        Self::Redo,
        Self::Find,
        Self::NewTab,
        Self::CloseTab,
        Self::ReopenTab,
        Self::NextTab,
        Self::PreviousTab,
        Self::VolumeUp,
        Self::VolumeDown,
        Self::ToggleMute,
        Self::PlayPause,
        Self::NextTrack,
        Self::PreviousTrack,
    ];

    pub const fn category(self) -> ActionCategory {
        match self {
            Self::Default
            | Self::Disabled
            | Self::LeftClick
            | Self::RightClick
            | Self::MiddleClick
            | Self::Back
            | Self::Forward => ActionCategory::Mouse,
            Self::Copy | Self::Paste | Self::Cut | Self::Undo | Self::Redo | Self::Find => {
                ActionCategory::Editing
            }
            Self::NewTab | Self::CloseTab | Self::ReopenTab | Self::NextTab | Self::PreviousTab => {
                ActionCategory::Tabs
            }
            Self::VolumeUp
            | Self::VolumeDown
            | Self::ToggleMute
            | Self::PlayPause
            | Self::NextTrack
            | Self::PreviousTrack => ActionCategory::Media,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Default => "保持默认",
            Self::Disabled => "禁用此键",
            Self::LeftClick => "鼠标左键",
            Self::RightClick => "鼠标右键",
            Self::MiddleClick => "鼠标中键",
            Self::Back => "后退",
            Self::Forward => "前进",
            Self::Copy => "复制",
            Self::Paste => "粘贴",
            Self::Cut => "剪切",
            Self::Undo => "撤销",
            Self::Redo => "重做",
            Self::Find => "查找",
            Self::NewTab => "新建标签页",
            Self::CloseTab => "关闭标签页",
            Self::ReopenTab => "恢复关闭的标签页",
            Self::NextTab => "下一个标签页",
            Self::PreviousTab => "上一个标签页",
            Self::VolumeUp => "音量加",
            Self::VolumeDown => "音量减",
            Self::ToggleMute => "静音 / 取消静音",
            Self::PlayPause => "播放 / 暂停",
            Self::NextTrack => "下一曲",
            Self::PreviousTrack => "上一曲",
        }
    }

    /// A short keyboard hint shown under an action's name.
    pub const fn hint(self) -> &'static str {
        match self {
            Self::Default => "不拦截，保留鼠标原始功能",
            Self::Disabled => "拦截并丢弃这个按键的按下与抬起",
            Self::LeftClick => "发送鼠标左键事件",
            Self::RightClick => "发送鼠标右键事件",
            Self::MiddleClick => "发送鼠标中键事件",
            Self::Back => "发送鼠标后退键事件（X1）",
            Self::Forward => "发送鼠标前进键事件（X2）",
            Self::Copy => "Ctrl + C",
            Self::Paste => "Ctrl + V",
            Self::Cut => "Ctrl + X",
            Self::Undo => "Ctrl + Z",
            Self::Redo => "Ctrl + Y",
            Self::Find => "Ctrl + F",
            Self::NewTab => "Ctrl + T",
            Self::CloseTab => "Ctrl + W",
            Self::ReopenTab => "Ctrl + Shift + T",
            Self::NextTab => "Ctrl + Tab",
            Self::PreviousTab => "Ctrl + Shift + Tab",
            Self::VolumeUp => "媒体键 · Volume Up",
            Self::VolumeDown => "媒体键 · Volume Down",
            Self::ToggleMute => "媒体键 · Mute",
            Self::PlayPause => "媒体键 · Play / Pause",
            Self::NextTrack => "媒体键 · Next Track",
            Self::PreviousTrack => "媒体键 · Previous Track",
        }
    }
}

/// Groups used by the action picker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionCategory {
    Mouse,
    Editing,
    Tabs,
    Media,
}

impl ActionCategory {
    pub const ALL: [Self; 4] = [Self::Mouse, Self::Editing, Self::Tabs, Self::Media];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Mouse => "鼠标按键",
            Self::Editing => "编辑",
            Self::Tabs => "标签页",
            Self::Media => "媒体",
        }
    }
}

/// A complete configuration for one foreground application.
///
/// Profiles hold a full copy of [`MouseSettings`] rather than sparse patches.
/// This makes the UI predictable: what you see while editing a profile is
/// exactly what the hook applies, independent of later changes to global
/// settings. New profiles are created from a snapshot of the global settings.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AppProfile {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub apps: Vec<String>,
    #[serde(default)]
    pub settings: MouseSettings,
}

impl AppProfile {
    /// Create a profile with a fresh ID. `apps` are normalized immediately.
    pub fn new(
        name: impl Into<String>,
        apps: impl IntoIterator<Item = impl AsRef<str>>,
        settings: MouseSettings,
    ) -> Self {
        let mut apps = apps
            .into_iter()
            .map(|app| normalize_app_pattern(app.as_ref()))
            .filter(|app| !app.is_empty())
            .fold(Vec::new(), |mut apps, app| {
                if !apps.contains(&app) {
                    apps.push(app);
                }
                apps
            });
        let name = name.into();
        let mut profile = Self {
            id: Uuid::new_v4().to_string(),
            name: name.trim().to_owned(),
            apps: std::mem::take(&mut apps),
            settings,
        };
        if profile.name.is_empty() {
            profile.name = profile
                .apps
                .first()
                .cloned()
                .unwrap_or_else(|| "未命名场景".to_owned());
        }
        profile.settings.sanitize();
        profile
    }
}

/// Reduce a user-entered executable name or path to a comparable form.
///
/// Matching is intentionally exact (apart from case and path) rather than
/// substring-based: `code.exe` must never accidentally match `code_helper.exe`.
pub fn normalize_app_pattern(input: &str) -> String {
    input
        .trim()
        .trim_matches('"')
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase()
}

/// Human-friendly multiplier such as `"1×"`, `"1.25×"` or `"0.75×"`.
pub fn format_speed(speed: f32) -> String {
    let mut text = format!("{speed:.2}");
    while text.ends_with('0') {
        text.pop();
    }
    if text.ends_with('.') {
        text.pop();
    }
    format!("{text}×")
}
