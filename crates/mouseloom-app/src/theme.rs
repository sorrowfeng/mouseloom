//! Registers Mouseloom's bundled palette with GPUI Kit.
//!
//! The token structure and the calm warm-paper / teal art direction are
//! adapted from the Still example application (still-gpui, MIT). Names are
//! changed so the two projects can be told apart at runtime.

use gpui_kit::App;
use gpui_kit::component::{Theme, ThemeMode, ThemeRegistry};

/// Register the bundled Mouseloom Light / Dark themes and start in light mode.
pub fn install(cx: &mut App) {
    ThemeRegistry::global_mut(cx)
        .load_themes_from_str(include_str!("../../../themes/mouseloom.json"))
        .expect("the bundled Mouseloom theme should be valid");

    let registry = ThemeRegistry::global(cx);
    let light = registry.themes().get("Mouseloom Light").cloned();
    let dark = registry.themes().get("Mouseloom Dark").cloned();

    Theme::update(cx, |theme| {
        if let Some(light) = light {
            theme.light_theme = light;
        }
        if let Some(dark) = dark {
            theme.dark_theme = dark;
        }
    });
    Theme::change(ThemeMode::Light, None, cx);
}
