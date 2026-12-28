use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::*;
use gpui_kit::*;
use mouseloom_core::{SPEED_PRESETS, format_speed};

use crate::app::{MouseloomApp, Page};
use crate::icons::AppIcon;
use crate::ui;

impl MouseloomApp {
    pub(crate) fn render_scroll(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.theme().clone();
        let settings = self.current_settings().clone();
        let is_profile = self.editing_is_profile();
        let target_name = self.editing_name();
        let reverse_vertical = settings.scrolling.reverse_vertical;
        let reverse_horizontal = settings.scrolling.reverse_horizontal;
        let speed = settings.scrolling.speed;

        let trailing = ui::pill(
            if is_profile {
                format!("仅 {target_name} 生效")
            } else {
                "所有应用的默认".to_owned()
            },
            theme.primary,
        );

        let direction_card = ui::card(&theme).p(px(22.)).child(
            v_flex()
                .gap(px(14.))
                .child(ui::section_heading(
                    &theme,
                    AppIcon::Mouse,
                    theme.primary,
                    "滚轮方向",
                    "独立设置垂直与水平轴。反转只改变方向，不改变滚轮行程。",
                ))
                .child(ui::divider(&theme))
                .child(direction_row(
                    &theme,
                    AppIcon::ArrowUpDown,
                    theme.chart_1,
                    "垂直滚动",
                    "页面的上下滚动 · 滚轮主刻度",
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(
                            choice_button("scroll-vertical-standard", "标准", !reverse_vertical)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.set_reverse_vertical(false, cx)
                                })),
                        )
                        .child(
                            choice_button("scroll-vertical-reverse", "反转", reverse_vertical)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.set_reverse_vertical(true, cx)
                                })),
                        ),
                ))
                .child(ui::divider(&theme))
                .child(direction_row(
                    &theme,
                    AppIcon::ArrowLeftRight,
                    theme.chart_2,
                    "水平滚动",
                    "倾斜滚轮或横向手势 · 左右轴",
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(
                            choice_button(
                                "scroll-horizontal-standard",
                                "标准",
                                !reverse_horizontal,
                            )
                            .on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.set_reverse_horizontal(false, cx)
                                }),
                            ),
                        )
                        .child(
                            choice_button("scroll-horizontal-reverse", "反转", reverse_horizontal)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.set_reverse_horizontal(true, cx)
                                })),
                        ),
                )),
        );

        let speed_card = ui::card(&theme).p(px(22.)).child(
            v_flex()
                .gap(px(16.))
                .child(
                    h_flex()
                        .items_start()
                        .justify_between()
                        .gap_4()
                        .child(v_flex().flex_1().min_w(px(0.)).child(ui::section_heading(
                            &theme,
                            AppIcon::Speed,
                            theme.chart_2,
                            "滚轮速度",
                            "倍率作用于每个滚动增量；小数余量会保留到下一个事件。",
                        )))
                        .child(
                            h_flex()
                                .gap_1()
                                .items_center()
                                .child(
                                    Button::new("scroll-speed-down")
                                        .ghost()
                                        .small()
                                        .icon(IconName::Minus)
                                        .tooltip("减慢 0.05×")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.nudge_scroll_speed(-1, cx)
                                        })),
                                )
                                .child(
                                    Button::new("scroll-speed-up")
                                        .ghost()
                                        .small()
                                        .icon(IconName::Plus)
                                        .tooltip("加快 0.05×")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.nudge_scroll_speed(1, cx)
                                        })),
                                ),
                        ),
                )
                .child(
                    h_flex()
                        .gap_3()
                        .items_end()
                        .child(
                            div()
                                .text_size(px(46.))
                                .font_semibold()
                                .line_height(px(52.))
                                .child(format_speed(speed)),
                        )
                        .child(
                            v_flex()
                                .gap_0()
                                .pb(px(5.))
                                .child(div().text_sm().font_medium().child("当前倍率"))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child(speed_mood(speed)),
                                ),
                        )
                        .child(div().flex_1())
                        .child(
                            div()
                                .pb(px(7.))
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child("每次微调 0.05×"),
                        ),
                )
                .child(
                    h_flex().gap_2().items_center().children(
                        SPEED_PRESETS
                            .into_iter()
                            .enumerate()
                            .map(|(index, preset)| {
                                let active = (speed - preset).abs() < 0.001;
                                choice_button(
                                    ("scroll-speed-preset", index),
                                    format_speed(preset),
                                    active,
                                )
                                .flex_1()
                                .justify_center()
                                .on_click(cx.listener(
                                    move |this, _, _, cx| this.set_scroll_speed(preset, cx),
                                ))
                            }),
                    ),
                )
                .child(ui::divider(&theme))
                .child(
                    h_flex()
                        .items_center()
                        .justify_between()
                        .gap_4()
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child("0.5× 从容精确  ·  1× Windows 默认  ·  3× 快速掠过"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child("配置会立即保存并热更新到引擎"),
                        ),
                ),
        );

        let note = ui::note(
            &theme,
            IconName::Info,
            if is_profile {
                "调整会立即保存，并仅在该应用位于前台时生效；其余时间继续使用全局设置。它不会修改 Windows 的系统滚轮设置。"
            } else {
                "调整会立即保存并热更新到引擎，不需要重启。它不会修改 Windows 的系统滚轮设置。"
            },
        );

        v_flex()
            .id("mouseloom-scroll-page")
            .size_full()
            .overflow_y_scroll()
            .p(px(28.))
            .gap(px(20.))
            .children(super::banners(self, &theme, cx))
            .child(ui::page_header(
                &theme,
                Page::Scroll.eyebrow(),
                Page::Scroll.headline(),
                Page::Scroll.description(),
                trailing,
            ))
            .child(super::context_bar(self, &theme, cx))
            .child(direction_card)
            .child(speed_card)
            .child(note)
            .into_any_element()
    }
}

fn choice_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    selected: bool,
) -> Button {
    let button = Button::new(id).small().label(label);
    if selected {
        button.primary()
    } else {
        button.outline()
    }
}

fn direction_row(
    theme: &Theme,
    icon: impl Into<Icon>,
    color: Hsla,
    title: &'static str,
    description: &'static str,
    controls: impl IntoElement,
) -> Div {
    h_flex()
        .items_center()
        .justify_between()
        .gap_4()
        .py(px(10.))
        .child(
            h_flex()
                .gap_3()
                .items_center()
                .flex_1()
                .min_w(px(0.))
                .child(ui::icon_tile(icon, color, px(34.)))
                .child(
                    v_flex()
                        .gap(px(2.))
                        .min_w(px(0.))
                        .child(
                            div()
                                .text_sm()
                                .font_medium()
                                .text_color(theme.foreground)
                                .child(title),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child(description),
                        ),
                ),
        )
        .child(controls.into_any_element())
}

pub(crate) fn speed_mood(speed: f32) -> &'static str {
    if speed < 0.75 {
        "从容精确，适合细节操作"
    } else if speed < 1.0 {
        "轻缓一档，细水长流"
    } else if (speed - 1.0).abs() < 0.001 {
        "Windows 默认速度"
    } else if speed <= 1.25 {
        "轻快一档"
    } else if speed <= 1.75 {
        "明显更快，适合长页面"
    } else {
        "快速掠过，适合长文档"
    }
}
