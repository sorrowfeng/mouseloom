//! A theme-aware quick menu rendered by GPUI next to the notification-area
//! icon. Keeping this menu in GPUI (instead of a native Win32 popup) lets it
//! follow Mouseloom Light/Dark, typography, icons and spacing.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use mouseloom_core::{SPEED_PRESETS, format_speed};

use crate::app::{CloseTrayMenu, MouseloomApp, Page};
use crate::icons::AppIcon;
use crate::tray::MENU_INSET;

pub(crate) const TRAY_MENU_CONTEXT: &str = "mouseloom_tray_menu";

pub(crate) struct TrayMenu {
    app: Entity<MouseloomApp>,
    open_flag: Rc<Cell<bool>>,
    focus: FocusHandle,
}

impl TrayMenu {
    pub(crate) fn new(
        app: Entity<MouseloomApp>,
        open_flag: Rc<Cell<bool>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);

        // A tray popup behaves like a light-dismiss menu: losing foreground
        // activation closes it. The tick limit also covers the rare case where
        // Windows refuses activation; the menu must not become unclosable.
        let window_handle = window.window_handle();
        let alive_flag = open_flag.clone();
        cx.spawn(async move |_this, cx| {
            let mut saw_active = false;
            let mut ticks = 0u32;
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(70))
                    .await;
                ticks = ticks.saturating_add(1);
                let outcome = window_handle.update(cx, |_, window, _| {
                    if !alive_flag.get() {
                        return true;
                    }
                    let active = window.is_window_active();
                    if active {
                        saw_active = true;
                    }
                    let close = (!active && (saw_active || ticks > 15)) || !alive_flag.get();
                    if close {
                        window.remove_window();
                    }
                    close
                });
                if outcome.is_err() || matches!(outcome, Ok(true)) {
                    break;
                }
            }
        })
        .detach();

        Self {
            app,
            open_flag,
            focus,
        }
    }
}

impl Drop for TrayMenu {
    fn drop(&mut self) {
        self.open_flag.set(false);
    }
}

impl Render for TrayMenu {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let (enabled, reverse_vertical, reverse_horizontal, speed) = {
            let app = self.app.read(cx);
            (
                app.config.enabled,
                app.config.settings.scrolling.reverse_vertical,
                app.config.settings.scrolling.reverse_horizontal,
                app.config.settings.scrolling.speed,
            )
        };
        let focus = self.focus.clone();
        let hover_bg = theme.accent;

        v_flex()
            .size_full()
            .p(px(MENU_INSET))
            .font_family(theme.font_family.clone())
            .track_focus(&focus)
            .key_context(TRAY_MENU_CONTEXT)
            .on_action(cx.listener(|_, &CloseTrayMenu, window, _| {
                window.remove_window();
            }))
            .child(
                v_flex()
                    .size_full()
                    .overflow_hidden()
                    .rounded(px(16.))
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.popover)
                    .text_color(theme.foreground)
                    .shadow_md()
                    // Header: brand mark, title and the global scope pill.
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .px(px(12.))
                            .pt(px(11.))
                            .pb(px(9.))
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        div()
                                            .size(px(34.))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .rounded(px(11.))
                                            .bg(theme.primary)
                                            .text_color(theme.primary_foreground)
                                            .child(Icon::new(AppIcon::Mouse).size(px(20.))),
                                    )
                                    .child(
                                        v_flex()
                                            .gap(px(1.))
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_semibold()
                                                    .whitespace_nowrap()
                                                    .child("Mouseloom"),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(theme.muted_foreground)
                                                    .whitespace_nowrap()
                                                    .child("托盘快捷控制"),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .h(px(22.))
                                    .px(px(9.))
                                    .flex()
                                    .items_center()
                                    .rounded_full()
                                    .bg(theme.primary.opacity(0.10))
                                    .text_color(theme.primary)
                                    .text_xs()
                                    .font_medium()
                                    .child("全局"),
                            ),
                    )
                    .child(divider(&theme))
                    // Quick controls.
                    .child(
                        v_flex()
                            .px(px(8.))
                            .pt(px(6.))
                            .pb(px(6.))
                            .gap(px(1.))
                            .child(
                                div()
                                    .px(px(9.))
                                    .pb(px(4.))
                                    .text_xs()
                                    .font_medium()
                                    .text_color(theme.muted_foreground)
                                    .child("快速控制"),
                            )
                            .child(
                                menu_row("tray-master", hover_bg)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.app.update(cx, |app, cx| app.toggle_enabled(cx));
                                        cx.notify();
                                    }))
                                    .child(row_icon(
                                        &theme,
                                        if enabled {
                                            IconName::Pause
                                        } else {
                                            IconName::Play
                                        },
                                    ))
                                    .child(
                                        div()
                                            .flex_1()
                                            .text_sm()
                                            .font_medium()
                                            .whitespace_nowrap()
                                            .child(if enabled {
                                                "暂停鼠标规则"
                                            } else {
                                                "恢复鼠标规则"
                                            }),
                                    )
                                    .child(state_pill(&theme, enabled)),
                            )
                            .child(
                                menu_row("tray-reverse-vertical", hover_bg)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.app.update(cx, |app, cx| {
                                            app.set_global_reverse_vertical(!reverse_vertical, cx)
                                        });
                                        cx.notify();
                                    }))
                                    .child(row_icon(&theme, AppIcon::ArrowUpDown))
                                    .child(
                                        div()
                                            .flex_1()
                                            .text_sm()
                                            .font_medium()
                                            .whitespace_nowrap()
                                            .child("反转垂直滚动"),
                                    )
                                    .child(toggle_pill(&theme, reverse_vertical)),
                            )
                            .child(
                                menu_row("tray-reverse-horizontal", hover_bg)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.app.update(cx, |app, cx| {
                                            app.set_global_reverse_horizontal(
                                                !reverse_horizontal,
                                                cx,
                                            )
                                        });
                                        cx.notify();
                                    }))
                                    .child(row_icon(&theme, AppIcon::ArrowLeftRight))
                                    .child(
                                        div()
                                            .flex_1()
                                            .text_sm()
                                            .font_medium()
                                            .whitespace_nowrap()
                                            .child("反转水平滚动"),
                                    )
                                    .child(toggle_pill(&theme, reverse_horizontal)),
                            )
                            .child(
                                h_flex()
                                    .h(px(32.))
                                    .gap_2()
                                    .items_center()
                                    .px(px(9.))
                                    .child(row_icon(&theme, AppIcon::Speed))
                                    .child(div().flex_1().text_sm().font_medium().child("滚轮速度"))
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_semibold()
                                            .text_color(theme.primary)
                                            .child(format_speed(speed)),
                                    ),
                            )
                            .child(
                                h_flex().gap(px(3.)).px(px(7.)).pb(px(2.)).children(
                                    SPEED_PRESETS.iter().copied().enumerate().map(
                                        |(index, preset)| {
                                            let selected = (speed - preset).abs() < 0.001;
                                            let chip_hover = theme.accent;
                                            let primary = theme.primary;
                                            let primary_foreground = theme.primary_foreground;
                                            let foreground = theme.foreground;
                                            let muted = theme.muted.opacity(0.55);
                                            div()
                                                .id(("tray-speed", index))
                                                .flex()
                                                .flex_1()
                                                .h(px(28.))
                                                .items_center()
                                                .justify_center()
                                                .rounded(px(8.))
                                                .cursor_pointer()
                                                .text_size(px(11.))
                                                .font_weight(if selected {
                                                    FontWeight::SEMIBOLD
                                                } else {
                                                    FontWeight::MEDIUM
                                                })
                                                .text_color(if selected {
                                                    primary_foreground
                                                } else {
                                                    foreground.opacity(0.82)
                                                })
                                                .bg(if selected { primary } else { muted })
                                                .hover(move |style| {
                                                    if selected {
                                                        style
                                                    } else {
                                                        style.bg(chip_hover)
                                                    }
                                                })
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.app.update(cx, |app, cx| {
                                                        app.set_global_scroll_speed(preset, cx)
                                                    });
                                                    cx.notify();
                                                }))
                                                .child(format_speed(preset))
                                        },
                                    ),
                                ),
                            ),
                    )
                    .child(divider(&theme))
                    // Window actions.
                    .child(
                        v_flex()
                            .px(px(8.))
                            .py(px(6.))
                            .gap(px(1.))
                            .child(
                                menu_row("tray-open", hover_bg)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.app
                                            .update(cx, |app, cx| app.show_main_window(None, cx));
                                        window.remove_window();
                                    }))
                                    .child(row_icon(&theme, AppIcon::Overview))
                                    .child(
                                        div().flex_1().text_sm().font_medium().child("打开主窗口"),
                                    )
                                    .child(
                                        Icon::new(IconName::ChevronRight)
                                            .size(px(14.))
                                            .text_color(theme.muted_foreground),
                                    ),
                            )
                            .child(
                                menu_row("tray-settings", hover_bg)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.app.update(cx, |app, cx| {
                                            app.show_main_window(Some(Page::Settings), cx)
                                        });
                                        window.remove_window();
                                    }))
                                    .child(row_icon(&theme, AppIcon::Sliders))
                                    .child(div().flex_1().text_sm().font_medium().child("打开设置"))
                                    .child(
                                        Icon::new(IconName::ChevronRight)
                                            .size(px(14.))
                                            .text_color(theme.muted_foreground),
                                    ),
                            )
                            .child(
                                menu_row("tray-minimize", hover_bg)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.app.update(cx, |app, cx| app.hide_main_window(cx));
                                        window.remove_window();
                                    }))
                                    .child(row_icon(&theme, IconName::Minus))
                                    .child(
                                        div()
                                            .flex_1()
                                            .text_sm()
                                            .font_medium()
                                            .child("最小化到托盘"),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(theme.muted_foreground)
                                            .child("仅保留图标"),
                                    ),
                            ),
                    )
                    .child(divider(&theme))
                    // Destructive terminal action, visually separated.
                    .child(
                        div().px(px(8.)).py(px(6.)).child(
                            menu_row("tray-quit", hover_bg)
                                .text_color(theme.danger)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    window.remove_window();
                                    this.app.update(cx, |_, cx| cx.quit());
                                }))
                                .child(row_icon(&theme, IconName::Power))
                                .child(
                                    div()
                                        .flex_1()
                                        .text_sm()
                                        .font_medium()
                                        .child("退出 Mouseloom"),
                                ),
                        ),
                    ),
            )
    }
}

fn menu_row(id: impl Into<ElementId>, hover_bg: Hsla) -> Stateful<Div> {
    h_flex()
        .id(id)
        .w_full()
        .h(px(38.))
        .gap_2()
        .items_center()
        .px(px(9.))
        .rounded(px(10.))
        .cursor_pointer()
        .hover(move |style| style.bg(hover_bg))
}

fn row_icon(theme: &Theme, icon: impl Into<Icon>) -> Div {
    div()
        .size(px(24.))
        .flex()
        .items_center()
        .justify_center()
        .text_color(theme.muted_foreground)
        .child(Icon::new(icon).size(px(16.)))
}

fn toggle_pill(theme: &Theme, on: bool) -> Div {
    h_flex()
        .w(px(32.))
        .h(px(18.))
        .flex_shrink_0()
        .items_center()
        .px(px(2.))
        .rounded_full()
        .bg(if on { theme.primary } else { theme.muted })
        .when(on, |this| this.justify_end())
        .child(div().size(px(14.)).rounded_full().bg(if on {
            theme.primary_foreground
        } else {
            theme.muted_foreground.opacity(0.55)
        }))
}

fn state_pill(theme: &Theme, enabled: bool) -> Div {
    let color = if enabled {
        theme.primary
    } else {
        theme.warning
    };
    h_flex()
        .h(px(22.))
        .px(px(8.))
        .gap(px(5.))
        .items_center()
        .flex_shrink_0()
        .rounded_full()
        .bg(color.opacity(0.12))
        .text_color(color)
        .child(div().size(px(5.)).rounded_full().bg(color))
        .child(
            div()
                .text_xs()
                .font_medium()
                .whitespace_nowrap()
                .child(if enabled { "运行中" } else { "已暂停" }),
        )
}

fn divider(theme: &Theme) -> Div {
    div().h(px(1.)).mx(px(10.)).bg(theme.border)
}
