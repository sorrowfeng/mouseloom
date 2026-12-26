//! Small application-level presentation helpers composed from GPUI Kit
//! primitives and semantic theme tokens. No colors are hard-coded here, so
//! every card follows both Mouseloom Light and Mouseloom Dark.

use gpui_kit::assets::IconName;
use gpui_kit::component::*;
use gpui_kit::*;

/// The main card surface used across Mouseloom.
pub fn card(theme: &Theme) -> Div {
    div()
        .bg(theme.sidebar)
        .border_1()
        .border_color(theme.border)
        .rounded(theme.radius_lg)
}

/// A rounded icon tile with a softly tinted background.
pub fn icon_bubble(icon: IconName, color: Hsla) -> Div {
    div()
        .size(px(38.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(12.))
        .bg(color.opacity(0.12))
        .text_color(color)
        .child(Icon::new(icon).size(px(18.)))
}

/// A slightly larger icon tile for empty states and cards.
pub fn icon_tile(icon: IconName, color: Hsla, size: Pixels) -> Div {
    div()
        .size(size)
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(size * 0.32)
        .bg(color.opacity(0.12))
        .text_color(color)
        .child(Icon::new(icon).size(size * 0.48))
}

/// A small semantic pill; color carries meaning as well as the text.
pub fn pill(label: impl Into<SharedString>, color: Hsla) -> Div {
    let label: SharedString = label.into();
    div()
        .flex()
        .items_center()
        .rounded_full()
        .px(px(10.))
        .py(px(4.))
        .bg(color.opacity(0.12))
        .text_color(color)
        .text_xs()
        .font_medium()
        .whitespace_nowrap()
        .child(label)
}

/// A status dot plus a tiny uppercase-ish label, used in dark gradient cards.
pub fn live_label(label: impl Into<SharedString>, color: Hsla, dot: Hsla) -> Div {
    h_flex()
        .gap_2()
        .items_center()
        .child(div().size(px(8.)).rounded_full().bg(dot))
        .child(
            div()
                .text_xs()
                .font_semibold()
                .text_color(color)
                .child(label.into()),
        )
}

/// Shared page heading: an eyebrow, a sentence-case title and a short brief.
pub fn page_header(
    theme: &Theme,
    eyebrow: &'static str,
    title: &'static str,
    description: &'static str,
    trailing: impl IntoElement,
) -> Div {
    h_flex()
        .justify_between()
        .items_end()
        .gap_4()
        .child(
            v_flex()
                .gap_1()
                .min_w(px(0.))
                .flex_1()
                .child(
                    div()
                        .text_xs()
                        .font_semibold()
                        .text_color(theme.primary)
                        .child(eyebrow),
                )
                .child(
                    div()
                        .text_size(px(30.))
                        .font_semibold()
                        .text_color(theme.foreground)
                        .child(title),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.muted_foreground)
                        .child(description),
                ),
        )
        .child(trailing.into_any_element())
}

/// A small label row that introduces a card section.
pub fn section_heading(
    theme: &Theme,
    icon: IconName,
    color: Hsla,
    title: &'static str,
    description: &'static str,
) -> Div {
    h_flex()
        .gap_3()
        .items_center()
        .child(icon_bubble(icon, color))
        .child(
            v_flex()
                .gap(px(2.))
                .min_w(px(0.))
                .child(
                    div()
                        .text_size(px(18.))
                        .font_semibold()
                        .text_color(theme.foreground)
                        .child(title),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(description),
                ),
        )
}

/// Hairline divider built from the semantic border token.
pub fn divider(theme: &Theme) -> Div {
    div().h(px(1.)).w_full().flex_shrink_0().bg(theme.border)
}

/// A low-emphasis informational strip at the bottom of a page.
pub fn note(theme: &Theme, icon: IconName, message: impl Into<SharedString>) -> Div {
    h_flex()
        .gap_2()
        .items_center()
        .rounded(theme.radius)
        .bg(theme.muted)
        .px(px(14.))
        .py(px(10.))
        .text_xs()
        .text_color(theme.muted_foreground)
        .child(Icon::new(icon).size(px(15.)).text_color(theme.primary))
        .child(div().flex_1().child(message.into()))
}

/// Reusable one-line fact row for the overview and settings pages.
pub fn fact_row(
    theme: &Theme,
    icon: IconName,
    color: Hsla,
    label: &'static str,
    value: SharedString,
) -> Div {
    h_flex()
        .gap_2()
        .items_center()
        .justify_between()
        .py(px(5.))
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .child(icon_tile(icon, color, px(27.)))
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(label),
                ),
        )
        .child(
            div()
                .text_sm()
                .font_medium()
                .text_color(theme.foreground)
                .whitespace_nowrap()
                .child(value),
        )
}
