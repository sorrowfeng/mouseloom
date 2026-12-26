use std::ffi::OsString;

use mouseloom_core::normalize_app_pattern;
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GW_OWNER, GWL_EXSTYLE, GetWindow, GetWindowLongPtrW, GetWindowTextLengthW,
    GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible, WS_EX_TOOLWINDOW,
};
use windows::core::{BOOL, PWSTR};

/// A windowed application offered in the "add app scenario" picker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunningApp {
    /// Normalized executable basename, e.g. `chrome.exe`.
    pub exe: String,
    /// A representative visible-window title, e.g. `New Tab - Google Chrome`.
    pub title: String,
}

/// Enumerate distinct, visible applications that currently own a top-level window.
///
/// The list is intentionally best-effort: a process that cannot be queried
/// (elevated or protected) is skipped rather than failing the whole picker.
pub fn list_running_apps() -> Vec<RunningApp> {
    let mut apps: Vec<RunningApp> = Vec::new();
    let lparam = LPARAM((&mut apps as *mut Vec<RunningApp>) as isize);
    // SAFETY: `enum_window` only dereferences the pointer for the duration of
    // this synchronous EnumWindows call, and never unwinds across the ABI.
    unsafe {
        let _ = EnumWindows(Some(enum_window), lparam);
    }

    let own_exe = std::env::current_exe()
        .ok()
        .and_then(|path| {
            path.file_name()
                .map(|name| OsString::from(name).to_string_lossy().to_ascii_lowercase())
        })
        .unwrap_or_else(|| "mouseloom.exe".to_owned());
    apps.retain(|app| app.exe != own_exe && app.exe != "mouseloom.exe");
    // Windows' text-input and shell-host processes own visible top-level
    // windows but are not applications a person would choose to customize.
    const HIDDEN_HOSTS: &[&str] = &[
        "textinputhost.exe",
        "searchhost.exe",
        "startmenuexperiencehost.exe",
        "shellexperiencehost.exe",
        "applicationframehost.exe",
        "systemsettings.exe",
    ];
    apps.retain(|app| !HIDDEN_HOSTS.contains(&app.exe.as_str()));
    apps.sort_by(|left, right| left.exe.cmp(&right.exe));
    apps
}

unsafe extern "system" fn enum_window(hwnd: HWND, lparam: LPARAM) -> BOOL {
    // Continuing the enumeration is signalled by returning TRUE.
    let keep_going = BOOL(1);
    if hwnd.0.is_null() || !unsafe { IsWindowVisible(hwnd) }.as_bool() {
        return keep_going;
    }
    // Owned windows and tool windows are usually dialogs, palettes or
    // invisible framework hosts. They are poor targets for an app scenario.
    if unsafe { GetWindow(hwnd, GW_OWNER) }.is_ok() {
        return keep_going;
    }
    let style = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) } as u32;
    if style & WS_EX_TOOLWINDOW.0 != 0 {
        return keep_going;
    }

    let title_len = unsafe { GetWindowTextLengthW(hwnd) };
    if title_len <= 0 {
        return keep_going;
    }
    let mut title_buffer = vec![0u16; title_len as usize + 1];
    let copied = unsafe { GetWindowTextW(hwnd, &mut title_buffer) };
    if copied <= 0 {
        return keep_going;
    }
    let title = String::from_utf16_lossy(&title_buffer[..copied as usize]);
    if title == "Program Manager" {
        return keep_going;
    }

    let Some(exe) = (unsafe { process_exe_for_window(hwnd) }) else {
        return keep_going;
    };
    let list = unsafe { &mut *(lparam.0 as *mut Vec<RunningApp>) };
    if !list.iter().any(|app| app.exe == exe) {
        list.push(RunningApp { exe, title });
    }
    keep_going
}

/// Resolve the foreground window's executable basename (normalized, lower-case).
pub(crate) fn normalized_exe_for_window(hwnd: HWND) -> Option<String> {
    // SAFETY: `hwnd` is supplied by Win32 or the foreground-window getter.
    unsafe { process_exe_for_window(hwnd) }
}

unsafe fn process_exe_for_window(hwnd: HWND) -> Option<String> {
    let mut pid = 0u32;
    unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
    }
    if pid == 0 {
        return None;
    }

    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?;
    let path = unsafe { process_path(process) };
    unsafe {
        let _ = CloseHandle(process);
    }
    let path = path?;
    let exe = normalize_app_pattern(&path);
    (!exe.is_empty()).then_some(exe)
}

unsafe fn process_path(process: HANDLE) -> Option<String> {
    let mut buffer = [0u16; 1024];
    let mut len = buffer.len() as u32;
    let result = unsafe {
        QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &mut len,
        )
    };
    result.ok()?;
    Some(String::from_utf16_lossy(&buffer[..len as usize]))
}
