//! Small, stateless building blocks shared by the views.

use gpui::prelude::*;
use gpui::{
    App, ClickEvent, Div, ElementId, FontWeight, IntoElement, SharedString, Stateful, Window, div,
    px, rgb, rgba, svg,
};

use crate::theme::color;

pub const ICON_OVERVIEW: &[u8] = include_bytes!("../assets/icons/overview.svg");
pub const ICON_SCROLL: &[u8] = include_bytes!("../assets/icons/scroll.svg");
pub const ICON_BUTTONS: &[u8] = include_bytes!("../assets/icons/buttons.svg");
pub const ICON_LAYERS: &[u8] = include_bytes!("../assets/icons/layers.svg");
pub const ICON_SETTINGS: &[u8] = include_bytes!("../assets/icons/settings.svg");
pub const ICON_MOUSE: &[u8] = include_bytes!("../assets/icons/mouse.svg");
pub const ICON_POWER: &[u8] = include_bytes!("../assets/icons/power.svg");
pub const ICON_CHEVRON_RIGHT: &[u8] = include_bytes!("../assets/icons/chevron-right.svg");
pub const ICON_ARROW_RIGHT: &[u8] = include_bytes!("../assets/icons/arrow-right.svg");
pub const ICON_PLUS: &[u8] = include_bytes!("../assets/icons/plus.svg");
pub const ICON_CLOSE: &[u8] = include_bytes!("../assets/icons/close.svg");
pub const ICON_CHECK: &[u8] = include_bytes!("../assets/icons/check.svg");
pub const ICON_TRASH: &[u8] = include_bytes!("../assets/icons/trash.svg");
pub const ICON_FOLDER: &[u8] = include_bytes!("../assets/icons/folder.svg");
pub const ICON_REFRESH: &[u8] = include_bytes!("../assets/icons/refresh.svg");
pub const ICON_SPARK: &[u8] = include_bytes!("../assets/icons/spark.svg");
pub const ICON_INFO: &[u8] = include_bytes!("../assets/icons/info.svg");
pub const ICON_SHIELD: &[u8] = include_bytes!("../assets/icons/shield.svg");
pub const ICON_EXTERNAL: &[u8] = include_bytes!("../assets/icons/external.svg");
pub const ICON_TARGET: &[u8] = include_bytes!("../assets/icons/target.svg");
/// Render one of our embedded, `currentColor`-aware line icons.
pub fn icon(data: &'static [u8], size: f32, color: u32) -> impl IntoElement {
    svg()
        .size(px(size))
        .flex_none()
        .data(data)
        .text_color(rgb(color))
}

/// A rounded square tile holding an icon, used at the top of settings cards.
pub fn icon_tile(
    data: &'static [u8],
    icon_color: u32,
    tile_color: u32,
    size: f32,
) -> impl IntoElement {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(size))
        .rounded(px(size * 0.32))
        .bg(rgb(tile_color))
        .child(icon(data, size * 0.48, icon_color))
}

/// A tiny status/feature pill.
pub fn tag(label: impl Into<SharedString>, fg: u32, bg: u32) -> impl IntoElement {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .h(px(24.))
        .px(px(9.))
        .rounded(px(8.))
        .bg(rgb(bg))
        .text_color(rgb(fg))
        .text_size(px(11.))
        .font_weight(FontWeight::MEDIUM)
        .child(label.into())
}

pub fn soft_icon_tile(data: &'static [u8], tint: u32, bg: u32, size: f32) -> impl IntoElement {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(size))
        .rounded_full()
        .bg(rgb(bg))
        .child(icon(data, size * 0.46, tint))
}

#[derive(Clone, Copy, Debug)]
pub enum ButtonKind {
    /// Lime call-to-action.
    Primary,
    /// White card-like button with a hairline border.
    Soft,
    /// No chrome until hovered.
    Ghost,
    /// White on deep green.
    OnDark,
    /// Quiet destructive outline.
    Danger,
    /// Deep green filled action.
    Dark,
}

/// A button with consistent height, radius, hover state and optional leading icon.
pub fn action_button<I, F>(
    id: I,
    label: impl Into<SharedString>,
    icon_data: Option<&'static [u8]>,
    kind: ButtonKind,
    on_click: F,
) -> Stateful<Div>
where
    I: Into<ElementId>,
    F: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
{
    let label: SharedString = label.into();
    let (fg, bg, border, hover_bg, hover_border) = match kind {
        ButtonKind::Primary => (
            color::INK,
            color::LIME,
            color::LIME,
            color::LIME_HOVER,
            color::LIME_HOVER,
        ),
        ButtonKind::Soft => (
            color::TEXT,
            color::SURFACE,
            color::BORDER,
            color::SURFACE_SOFT,
            color::BORDER_STRONG,
        ),
        ButtonKind::Ghost => (
            color::MUTED,
            color::BG,
            color::BG,
            color::SURFACE_SOFT,
            color::SURFACE_SOFT,
        ),
        ButtonKind::OnDark => (
            color::CREAM,
            color::FOREST_LIGHT,
            0x3B6451,
            0x2C5C47,
            0x4E7864,
        ),
        ButtonKind::Danger => (
            color::DANGER,
            color::SURFACE,
            color::DANGER_BORDER,
            color::DANGER_SOFT,
            color::DANGER_BORDER,
        ),
        ButtonKind::Dark => (
            color::CREAM,
            color::FOREST,
            color::FOREST,
            color::FOREST_LIGHT,
            color::FOREST_LIGHT,
        ),
    };

    let mut button = div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .gap(px(7.))
        .h(px(38.))
        .px(px(14.))
        .rounded(px(11.))
        .border_1()
        .border_color(rgb(border))
        .bg(rgb(bg))
        .text_color(rgb(fg))
        .text_size(px(12.5))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .cursor_pointer()
        .hover(move |style| style.bg(rgb(hover_bg)).border_color(rgb(hover_border)))
        .on_click(on_click);
    if let Some(icon_data) = icon_data {
        button = button.child(icon(icon_data, 15.5, fg));
    }
    button.child(label)
}

/// Square icon-only button for close, delete and other compact affordances.
pub fn icon_button<I, F>(
    id: I,
    icon_data: &'static [u8],
    kind: ButtonKind,
    on_click: F,
) -> Stateful<Div>
where
    I: Into<ElementId>,
    F: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
{
    let opaque = |c: u32| (c << 8) | 0xFF;
    let (fg, bg, border, hover_bg) = match kind {
        ButtonKind::Primary => (
            color::INK,
            opaque(color::LIME),
            opaque(color::LIME),
            opaque(color::LIME_HOVER),
        ),
        ButtonKind::Soft => (
            color::MUTED,
            opaque(color::SURFACE),
            opaque(color::BORDER),
            opaque(color::SURFACE_SOFT),
        ),
        ButtonKind::Ghost => (
            color::MUTED,
            0xFFFFFF00,
            0xFFFFFF00,
            opaque(color::SURFACE_SOFT),
        ),
        ButtonKind::OnDark => (color::CREAM, 0xFFFFFF12, 0xFFFFFF1A, 0xFFFFFF22),
        ButtonKind::Danger => (
            color::DANGER,
            0xFFFFFF00,
            0xFFFFFF00,
            opaque(color::DANGER_SOFT),
        ),
        ButtonKind::Dark => (
            color::CREAM,
            opaque(color::FOREST),
            opaque(color::FOREST),
            opaque(color::FOREST_LIGHT),
        ),
    };
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(34.))
        .rounded(px(10.))
        .border_1()
        .border_color(rgba(border))
        .bg(rgba(bg))
        .cursor_pointer()
        .hover(move |style| style.bg(rgba(hover_bg)))
        .on_click(on_click)
        .child(icon(icon_data, 16., fg))
}

/// A compact on/off switch. The caller owns the boolean and persistence.
pub fn switch<I, F>(id: I, on: bool, on_click: F) -> Stateful<Div>
where
    I: Into<ElementId>,
    F: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
{
    let hover_track = if on { color::LIME } else { 0xBCC4BC };
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .w(px(46.))
        .h(px(26.))
        .px(px(3.))
        .rounded_full()
        .cursor_pointer()
        .when(on, |el| el.justify_end().bg(rgb(color::LIME)))
        .when(!on, |el| el.justify_start().bg(rgb(color::SWITCH_OFF)))
        .hover(move |style| style.bg(rgb(if on { color::LIME_HOVER } else { hover_track })))
        .on_click(on_click)
        .child(
            div()
                .size(px(20.))
                .rounded_full()
                .bg(rgb(if on { color::INK } else { color::SURFACE }))
                .shadow_sm(),
        )
}

/// Hairline divider that reads as content structure instead of chrome.
pub fn divider() -> impl IntoElement {
    div().w_full().h(px(1.)).flex_none().bg(rgb(color::BORDER))
}
