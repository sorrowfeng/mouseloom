//! Windows integration: the low-level mouse hook, action injection, foreground
//! process detection, the running-app picker and optional auto-start.

mod autostart;
mod hook;
mod instance;
mod processes;

pub use autostart::{is_autostart_enabled, set_autostart};
pub use hook::{EngineHandle, foreground_exe};
pub use instance::{acquire_single_instance, show_already_running};
pub use processes::{RunningApp, list_running_apps};
