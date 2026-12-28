//! A named kernel mutex keeps two GUI instances from fighting over the mouse.

use std::sync::OnceLock;

use windows::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::WindowsAndMessaging::{MB_ICONINFORMATION, MB_OK, MessageBoxW};
use windows::core::w;

/// Keep the mutex handle open for the whole process lifetime.
static INSTANCE_MUTEX: OnceLock<usize> = OnceLock::new();

/// Returns `false` when another Mouseloom instance already owns the mutex.
///
/// Failure to create the mutex fails open: a missing single-instance guard is
/// preferable to refusing to launch on a restricted desktop.
pub fn acquire_single_instance() -> bool {
    // SAFETY: the name is a static, NUL-terminated UTF-16 string and the
    // security descriptor is deliberately left as the default.
    let Ok(handle) = create_mutex() else {
        return true;
    };

    // SAFETY: CreateMutexW sets the last error before returning.
    let already_exists = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    if already_exists {
        unsafe {
            let _ = CloseHandle(handle);
        }
        return false;
    }

    // The raw handle is intentionally never closed separately: storing it in a
    // process-lifetime OnceLock keeps the mutex alive until process teardown,
    // at which point the kernel closes it.
    let _ = INSTANCE_MUTEX.set(handle.0 as usize);
    true
}

fn create_mutex() -> windows::core::Result<HANDLE> {
    // Debug builds can run beside an installed release while a developer is
    // testing the hook. The suffix is deliberately debug-only: shipped
    // binaries always share the canonical single-instance mutex.
    #[cfg(debug_assertions)]
    if let Some(suffix) = std::env::var("MOUSELOOM_TEST_INSTANCE")
        .ok()
        .filter(|suffix| !suffix.trim().is_empty())
    {
        let name = format!("Local\\Mouseloom.SingleInstance.{suffix}");
        let mut wide: Vec<u16> = name.encode_utf16().collect();
        wide.push(0);
        // SAFETY: `wide` is a NUL-terminated UTF-16 buffer that outlives the call.
        return unsafe { CreateMutexW(None, false, windows::core::PCWSTR(wide.as_ptr())) };
    }

    // SAFETY: the name is a static, NUL-terminated UTF-16 literal.
    unsafe { CreateMutexW(None, false, w!("Local\\Mouseloom.SingleInstance")) }
}

/// Explain why a second launch exited instead of opening a duplicate window.
pub fn show_already_running() {
    // SAFETY: both strings are static NUL-terminated UTF-16 literals.
    unsafe {
        let _ = MessageBoxW(
            None,
            w!(
                "Mouseloom 已经在运行。\n\n请点击任务栏通知区域的 Mouseloom 图标恢复主窗口，或先完全退出它再重新启动。"
            ),
            w!("Mouseloom"),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}
