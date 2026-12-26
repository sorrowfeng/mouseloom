use std::io::ErrorKind;
use std::path::Path;

use winreg::RegKey;
use winreg::enums::{HKEY_CURRENT_USER, KEY_READ};

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE_NAME: &str = "Mouseloom";

/// Whether the current user's Run key contains our auto-start entry.
pub fn is_autostart_enabled() -> bool {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags(RUN_KEY, KEY_READ)
        .and_then(|key| key.get_value::<String, _>(VALUE_NAME))
        .is_ok()
}

/// Add or remove `HKCU\...\Run\Mouseloom` for the current executable.
///
/// The registered command starts minimized to the taskbar; the engine still
/// runs and mouse customizations apply immediately at sign-in.
pub fn set_autostart(enabled: bool) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu
        .create_subkey(RUN_KEY)
        .map_err(|error| format!("无法打开开机启动注册表项：{error}"))?;

    if enabled {
        let exe = std::env::current_exe()
            .map_err(|error| format!("无法确定 Mouseloom 可执行文件路径：{error}"))?;
        key.set_value(VALUE_NAME, &startup_command(&exe))
            .map_err(|error| format!("无法写入开机启动项：{error}"))
    } else {
        match key.delete_value(VALUE_NAME) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(error) => Err(format!("无法移除开机启动项：{error}")),
        }
    }
}

fn startup_command(exe: &Path) -> String {
    format!("\"{}\" --minimized", exe.display())
}
