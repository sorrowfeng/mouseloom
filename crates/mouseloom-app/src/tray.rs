//! The notification-area icon that keeps Mouseloom reachable while its
//! window is minimized or closed to the taskbar.
//!
//! `tray-icon` owns a hidden Win32 window for the Shell notification icon and
//! forwards menu selections through its global menu-event receiver. The
//! owning `Tray` keeps the popup menu and its items alive for the whole app
//! lifetime.

use tray_icon::menu::{Menu, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

pub(crate) const MENU_SHOW: &str = "mouseloom.tray.show";
pub(crate) const MENU_MINIMIZE: &str = "mouseloom.tray.minimize";
pub(crate) const MENU_QUIT: &str = "mouseloom.tray.quit";

pub(crate) struct Tray {
    _icon: TrayIcon,
    _show: MenuItem,
    _minimize: MenuItem,
    _separator: PredefinedMenuItem,
    _quit: MenuItem,
}

impl Tray {
    /// Create the notification-area icon and its right-click menu.
    ///
    /// The icon is the same embedded Windows resource as the exe and window,
    /// so it follows the current simplified Mouseloom mark automatically.
    pub(crate) fn install() -> Result<Self, String> {
        let menu = Menu::new();
        let show = MenuItem::with_id(MENU_SHOW, "打开 Mouseloom", true, None);
        let minimize = MenuItem::with_id(MENU_MINIMIZE, "最小化到任务栏", true, None);
        let separator = PredefinedMenuItem::separator();
        let quit = MenuItem::with_id(MENU_QUIT, "退出 Mouseloom", true, None);
        menu.append_items(&[&show, &minimize, &separator, &quit])
            .map_err(|error| format!("无法创建任务栏右键菜单：{error}"))?;

        let icon = Icon::from_resource(1, Some((32, 32)))
            .map_err(|error| format!("无法加载应用图标：{error}"))?;
        let tray = TrayIconBuilder::new()
            .with_tooltip("Mouseloom — 本地鼠标工作台")
            .with_icon(icon)
            .with_menu(Box::new(menu))
            // Left click restores the window; the menu belongs to right click.
            .with_menu_on_left_click(false)
            .with_menu_on_right_click(true)
            .build()
            .map_err(|error| format!("无法创建任务栏通知区域图标：{error}"))?;

        Ok(Self {
            _icon: tray,
            _show: show,
            _minimize: minimize,
            _separator: separator,
            _quit: quit,
        })
    }
}
