//! Mouseloom's small, hand-drawn application icon set.
//!
//! These icons are deliberately simpler than a general-purpose icon pack:
//! one or two shapes, a single stroke weight and no decorative ticks. GPUI
//! Kit's own Lucide catalog stays available for standard chrome (window
//! controls, search, sun/moon, close, etc.); this module only replaces the
//! icons that carry Mouseloom's own concepts.

use std::borrow::Cow;

use gpui_kit::assets::{AllAssets, IconNamed};
use gpui_kit::{AssetSource, Result, SharedString};

/// Simple line icons used on the sidebar, overview, and page headings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppIcon {
    /// A mouse capsule with one short wheel mark: brand mark and scroll page.
    Mouse,
    /// A single rounded dashboard card with two short lines.
    Overview,
    /// A plain cursor, without the old click rays.
    Pointer,
    /// Two overlapping card edges for application profiles.
    Layers,
    /// Two sliders for settings.
    Sliders,
    /// A minimal gauge arc with one needle.
    Speed,
    /// A plain shield outline without a check mark.
    Shield,
    ArrowUpDown,
    ArrowLeftRight,
    ArrowLeft,
    ArrowRight,
}

impl AppIcon {
    pub const ALL: [Self; 11] = [
        Self::Mouse,
        Self::Overview,
        Self::Pointer,
        Self::Layers,
        Self::Sliders,
        Self::Speed,
        Self::Shield,
        Self::ArrowUpDown,
        Self::ArrowLeftRight,
        Self::ArrowLeft,
        Self::ArrowRight,
    ];

    pub const fn path(self) -> &'static str {
        match self {
            Self::Mouse => "icons/app/mouse.svg",
            Self::Overview => "icons/app/overview.svg",
            Self::Pointer => "icons/app/pointer.svg",
            Self::Layers => "icons/app/layers.svg",
            Self::Sliders => "icons/app/sliders.svg",
            Self::Speed => "icons/app/speed.svg",
            Self::Shield => "icons/app/shield.svg",
            Self::ArrowUpDown => "icons/app/arrow-up-down.svg",
            Self::ArrowLeftRight => "icons/app/arrow-left-right.svg",
            Self::ArrowLeft => "icons/app/arrow-left.svg",
            Self::ArrowRight => "icons/app/arrow-right.svg",
        }
    }

    pub const fn data(self) -> &'static [u8] {
        match self {
            Self::Mouse => include_bytes!("../assets/icons/app/mouse.svg"),
            Self::Overview => include_bytes!("../assets/icons/app/overview.svg"),
            Self::Pointer => include_bytes!("../assets/icons/app/pointer.svg"),
            Self::Layers => include_bytes!("../assets/icons/app/layers.svg"),
            Self::Sliders => include_bytes!("../assets/icons/app/sliders.svg"),
            Self::Speed => include_bytes!("../assets/icons/app/speed.svg"),
            Self::Shield => include_bytes!("../assets/icons/app/shield.svg"),
            Self::ArrowUpDown => include_bytes!("../assets/icons/app/arrow-up-down.svg"),
            Self::ArrowLeftRight => include_bytes!("../assets/icons/app/arrow-left-right.svg"),
            Self::ArrowLeft => include_bytes!("../assets/icons/app/arrow-left.svg"),
            Self::ArrowRight => include_bytes!("../assets/icons/app/arrow-right.svg"),
        }
    }

    fn from_path(path: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|icon| AppIcon::path(*icon) == path)
    }
}

impl IconNamed for AppIcon {
    fn path(self) -> SharedString {
        AppIcon::path(self).into()
    }
}

/// The application asset source: Mouseloom's small custom set first, then
/// GPUI Kit's complete bundled catalog for every component chrome icon.
pub struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some(icon) = AppIcon::from_path(path) {
            return Ok(Some(Cow::Borrowed(icon.data())));
        }
        <AllAssets as AssetSource>::load(&AllAssets, path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut entries = <AllAssets as AssetSource>::list(&AllAssets, path)?;
        for icon in AppIcon::ALL {
            let icon_path = AppIcon::path(icon);
            if icon_path.starts_with(path) {
                entries.push(icon_path.into());
            }
        }
        Ok(entries)
    }
}
