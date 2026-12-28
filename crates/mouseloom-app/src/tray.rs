//! Windows notification-area plumbing shared by the tray icon, the main
//! window visibility helpers, and the custom GPUI quick menu.

use std::ffi::c_void;

use gpui_kit::{Bounds, Window, WindowBounds, point, px, size};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN, SPI_GETWORKAREA, SW_HIDE, SW_SHOW,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, ShowWindow, SystemParametersInfoW,
};

/// The custom GPUI menu window. The extra inset around the card leaves room
/// for the shadow and keeps the rounded panel away from the window edges.
pub(crate) const MENU_WIDTH: f32 = 356.0;
pub(crate) const MENU_HEIGHT: f32 = 468.0;
pub(crate) const MENU_INSET: f32 = 8.0;

pub(crate) struct Tray {
    _icon: TrayIcon,
}

impl Tray {
    /// Create the notification-area icon. Right-click is rendered by our own
    /// GPUI window rather than a native Win32 menu, so no `with_menu` is used.
    pub(crate) fn install() -> Result<Self, String> {
        let icon = Icon::from_resource(1, Some((32, 32)))
            .map_err(|error| format!("无法加载应用图标：{error}"))?;
        let tray = TrayIconBuilder::new()
            .with_tooltip("Mouseloom — 本地鼠标工作台")
            .with_icon(icon)
            .with_menu_on_left_click(false)
            .with_menu_on_right_click(false)
            .build()
            .map_err(|error| format!("无法创建任务栏通知区域图标：{error}"))?;
        Ok(Self { _icon: tray })
    }
}

fn native_hwnd(window: &Window) -> Option<HWND> {
    let handle = HasWindowHandle::window_handle(window).ok()?;
    match handle.as_raw() {
        RawWindowHandle::Win32(raw) => Some(HWND(raw.hwnd.get() as *mut c_void)),
        _ => None,
    }
}

/// Hide the main window completely: no taskbar button and no Alt+Tab entry.
///
/// This is intentionally different from `Window::minimize_window()`: a
/// minimized window is still a taskbar button, while the tray flow should
/// leave only the notification-area icon behind.
pub(crate) fn hide_main_window(window: &Window) {
    if let Some(hwnd) = native_hwnd(window) {
        // SAFETY: `hwnd` was obtained from this live GPUI `Window`.
        unsafe {
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
    }
}

/// Reveal a tray-hidden main window and bring it back to the foreground.
pub(crate) fn show_main_window(window: &mut Window) {
    if let Some(hwnd) = native_hwnd(window) {
        // SAFETY: `hwnd` was obtained from this live GPUI `Window`.
        unsafe {
            let _ = ShowWindow(hwnd, SW_SHOW);
        }
    }
    window.activate_window();
    window.refresh();
}

fn primary_work_area() -> (f64, f64, f64, f64) {
    let mut rect = RECT::default();
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut rect as *mut RECT as *mut c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    if ok.is_ok() && rect.right > rect.left && rect.bottom > rect.top {
        return (
            rect.left as f64,
            rect.top as f64,
            rect.right as f64,
            rect.bottom as f64,
        );
    }
    (
        0.0,
        0.0,
        unsafe { GetSystemMetrics(SM_CXSCREEN) } as f64,
        unsafe { GetSystemMetrics(SM_CYSCREEN) } as f64,
    )
}

/// Place the menu above the tray icon, right-aligned to it, and clamp it into
/// the primary monitor's work area. The tray event provides physical pixels;
/// GPUI window bounds are logical pixels for the display, so divide by the
/// window scale factor.
pub(crate) fn tray_menu_bounds(
    anchor_x: f64,
    anchor_y: f64,
    anchor_width: f64,
    anchor_height: f64,
    scale_factor: f32,
) -> WindowBounds {
    let scale = if scale_factor.is_finite() && scale_factor > 0.0 {
        scale_factor as f64
    } else {
        1.0
    };
    let (work_left, work_top, work_right, work_bottom) = primary_work_area();
    let work_left = work_left / scale;
    let work_top = work_top / scale;
    let work_right = work_right / scale;
    let work_bottom = work_bottom / scale;
    let width = MENU_WIDTH as f64;
    let height = MENU_HEIGHT as f64;
    let inset = MENU_INSET as f64;

    let min_x = work_left + 4.0;
    let max_x = (work_right - width - 4.0).max(min_x);
    let anchor_right = if anchor_width > 0.0 {
        anchor_x + anchor_width
    } else {
        anchor_x
    };
    let x = (anchor_right / scale - width + inset).clamp(min_x, max_x);

    let min_y = work_top + 4.0;
    let max_y = (work_bottom - height - 4.0).max(min_y);
    let above = anchor_y / scale - height - 2.0;
    let below = (anchor_y + anchor_height) / scale + 4.0;
    let y = if above >= min_y {
        above.min(max_y)
    } else {
        below.clamp(min_y, max_y)
    };

    WindowBounds::Windowed(Bounds {
        origin: point(px(x as f32), px(y as f32)),
        size: size(px(MENU_WIDTH), px(MENU_HEIGHT)),
    })
}
