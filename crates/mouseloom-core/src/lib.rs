//! Mouseloom's platform-independent configuration and pointer policy engine.
//!
//! The core crate knows nothing about Win32 hooks or GPUI. It owns the data
//! model, validation, persistence, application matching and the arithmetic
//! that turns physical wheel deltas into the deltas sent back to the system.
//! Keeping these decisions here makes them easy to test on every platform.

mod model;
mod policy;
mod store;

pub use model::{
    ActionCategory, AppProfile, ButtonAction, ButtonMappings, ButtonSource, CONFIG_VERSION, Config,
    MAX_SCROLL_SPEED, MIN_SCROLL_SPEED, MouseSettings, SPEED_PRESETS, Scrolling, format_speed,
    normalize_app_pattern,
};
pub use policy::{
    ScrollAccumulator, ScrollAxis, latest_profile_for_app, latest_profile_name, scaled_wheel_delta,
};
pub use store::{ConfigError, load_config, load_or_init, save_config};
