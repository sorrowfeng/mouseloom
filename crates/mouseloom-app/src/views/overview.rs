use gpui_kit::assets::IconName;
use gpui_kit::component::*;
use gpui_kit::component::{
    button::{Button, ButtonVariants},
    switch::Switch,
};
use gpui_kit::*;
use mouseloom_core::{ButtonAction, ButtonSource, MouseSettings, format_speed};

use crate::app::{MouseloomApp, Page, friendly_app_name};
use crate::ui;

impl MouseloomApp {
    pub(crate) fn render_overview(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.theme().clone();
        let header_action = h_flex()
            .gap_2()
            .items_center()
            .child(ui::pill(
                if self.config.enabled {
                    "规则启用"
                } else {
                    "规则暂停"
                },
                if self.config.enabled {
                    theme.primary
                } else {
                    theme.warning
                },
            ))
            .child(
                Switch::new("overview-master-switch")
                    .small()
                    .checked(self.config.enabled)
                    .accessibility_label("启用鼠标规则")
                    .on_change(cx.listener(|this, checked, _, cx| this.set_enabled(*checked, cx))),
            );

        let page = v_flex()
            .id("mouseloom-overview-scroll")
            .size_full()
            .overflow_y_scroll()
            .p(px(28.))
            .gap(px(20.))
            .children(super::banners(self, &theme, cx))
            .child(ui::page_header(
                &theme,
                Page::Overview.eyebrow(),
                Page::Overview.headline(),
                Page::Overview.description(),
                header_action,
            ))
            .child(
                h_flex()
                    .gap_4()
                    .items_start()
                    .child(self.overview_hero(&theme, cx))
                    .child(self.overview_current(&theme)),
            )
            .child(self.overview_stats(&theme))
            .child(self.overview_privacy(&theme));
        page.into_any_element()
    }

    fn overview_hero(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let foreground = theme.primary_foreground;
        let settings = &self.config.settings;
        let mapped = settings.remapped_button_count();
        let active = self.config.profile_for(self.foreground_exe.as_deref());
        let active_name = active
            .map(|profile| profile.name.clone())
            .unwrap_or_else(|| "全局设置".to_owned());
        let profile_count = self.config.profiles.len();
        let speed = format_speed(settings.scrolling.speed);
        let fill = linear_gradient(
            128.,
            linear_color_stop(theme.primary, 0.),
            linear_color_stop(theme.chart_5, 1.),
        );
        let muted_on_hero = foreground.opacity(0.72);
        let pill_bg = foreground.opacity(0.14);

        v_flex()
            .relative()
            .flex_1()
            .min_w(px(0.))
            .min_h(px(342.))
            .overflow_hidden()
            .rounded(theme.radius_lg)
            .bg(fill)
            .text_color(foreground)
            .child(
                div()
                    .absolute()
                    .top(px(-118.))
                    .right(px(-92.))
                    .size(px(328.))
                    .rounded_full()
                    .border_1()
                    .border_color(foreground.opacity(0.12)),
            )
            .child(
                div()
                    .absolute()
                    .bottom(px(-150.))
                    .left(px(140.))
                    .size(px(280.))
                    .rounded_full()
                    .bg(foreground.opacity(0.045)),
            )
            .child(
                v_flex()
                    .relative()
                    .size_full()
                    .p(px(24.))
                    .gap(px(16.))
                    .child(
                        h_flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(ui::live_label(
                                "MOUSELOOM ENGINE",
                                foreground.opacity(0.94),
                                foreground,
                            ))
                            .child(
                                div()
                                    .rounded_full()
                                    .px(px(12.))
                                    .py(px(6.))
                                    .bg(pill_bg)
                                    .text_xs()
                                    .font_medium()
                                    .child(format!("当前 · {active_name}")),
                            ),
                    )
                    .child(
                        h_flex()
                            .flex_1()
                            .min_h(px(0.))
                            .gap(px(16.))
                            .items_center()
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .gap_2()
                                    .items_start()
                                    .child(
                                        div()
                                            .text_size(px(29.))
                                            .font_semibold()
                                            .line_height(px(38.))
                                            .child("让鼠标，趁手一点。"),
                                    )
                                    .child(
                                        div()
                                            .max_w(px(430.))
                                            .text_sm()
                                            .line_height(px(22.))
                                            .text_color(muted_on_hero)
                                            .child("滚轮、按键和应用场景，都在这台电脑上即时生效。安静的界面，可靠的规则。"),
                                    )
                                    .child(
                                        h_flex()
                                            .gap_2()
                                            .items_center()
                                            .flex_wrap()
                                            .pt(px(2.))
                                            .child(hero_fact(
                                                IconName::Gauge,
                                                format!("{speed} 速度"),
                                                foreground,
                                                pill_bg,
                                            ))
                                            .child(hero_fact(
                                                IconName::MousePointerClick,
                                                format!("{mapped}/3 按键已定制"),
                                                foreground,
                                                pill_bg,
                                            ))
                                            .child(hero_fact(
                                                IconName::Layers,
                                                format!("{profile_count} 个应用场景"),
                                                foreground,
                                                pill_bg,
                                            )),
                                    ),
                            )
                            .child(
                                div()
                                    .relative()
                                    .size(px(186.))
                                    .flex_shrink_0()
                                    .rounded_full()
                                    .border_1()
                                    .border_color(foreground.opacity(0.22))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        div()
                                            .size(px(134.))
                                            .rounded_full()
                                            .bg(foreground.opacity(0.10))
                                            .border_1()
                                            .border_color(foreground.opacity(0.10))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .child(
                                                Icon::new(IconName::Mouse)
                                                    .size(px(72.))
                                                    .text_color(foreground),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        h_flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        Button::new("mouseloom-hero-scroll")
                                            .primary()
                                            .icon(IconName::ScrollText)
                                            .label("调校滚轮")
                                            .bg(foreground)
                                            .text_color(theme.primary)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.navigate(Page::Scroll, cx)
                                            })),
                                    )
                                    .child(
                                        Button::new("mouseloom-hero-profiles")
                                            .ghost()
                                            .icon(IconName::Layers)
                                            .label("管理应用场景")
                                            .text_color(foreground.opacity(0.88))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.navigate(Page::Profiles, cx)
                                            })),
                                    ),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(foreground.opacity(0.62))
                                    .child(format!(
                                        "本地引擎 · 配置格式 v{}",
                                        mouseloom_core::CONFIG_VERSION
                                    )),
                            ),
                    ),
            )
            .into_any_element()
    }

    fn overview_current(&self, theme: &Theme) -> AnyElement {
        let active_profile = self.config.profile_for(self.foreground_exe.as_deref());
        let scope_name = active_profile
            .map(|profile| profile.name.clone())
            .unwrap_or_else(|| "全局".to_owned());
        let settings = self.config.settings_for(self.foreground_exe.as_deref());
        let foreground_text = match (&self.foreground_exe, active_profile.is_some()) {
            (Some(exe), true) => format!("{} 正在前台 · 使用专属场景", friendly_app_name(exe)),
            (Some(exe), false) => format!("{} 没有专属场景 · 使用全局设置", friendly_app_name(exe)),
            (None, _) => "未检测到前台窗口 · 使用全局设置".to_owned(),
        };
        let scroll_value = format!(
            "{} · {}",
            scroll_direction_label(settings),
            format_speed(settings.scrolling.speed)
        );

        let cards = v_flex()
            .gap(px(6.))
            .child(ui::fact_row(
                theme,
                IconName::ScrollText,
                theme.primary,
                "滚轮",
                scroll_value.into(),
            ))
            .child(ui::fact_row(
                theme,
                IconName::Mouse,
                theme.chart_2,
                "中键",
                settings.buttons.get(ButtonSource::Middle).label().into(),
            ))
            .child(ui::fact_row(
                theme,
                IconName::ArrowLeft,
                theme.chart_3,
                "后退键",
                settings.buttons.get(ButtonSource::Back).label().into(),
            ))
            .child(ui::fact_row(
                theme,
                IconName::ArrowRight,
                theme.chart_4,
                "前进键",
                settings.buttons.get(ButtonSource::Forward).label().into(),
            ));

        ui::card(theme)
            .w(px(336.))
            .flex_shrink_0()
            .min_h(px(342.))
            .p(px(20.))
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                h_flex()
                    .justify_between()
                    .items_start()
                    .gap_3()
                    .child(
                        v_flex()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(18.))
                                    .font_semibold()
                                    .child("此刻的生效规则"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.muted_foreground)
                                    .child("跟随前台应用自动切换"),
                            ),
                    )
                    .child(ui::pill(scope_name, theme.primary)),
            )
            .child(
                div()
                    .text_xs()
                    .line_height(px(18.))
                    .text_color(theme.muted_foreground)
                    .child(foreground_text),
            )
            .child(ui::divider(theme))
            .child(cards)
            .child(div().flex_1())
            .child(
                div()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child("切换前台应用时，这里会自动更新。"),
            )
            .into_any_element()
    }

    fn overview_stats(&self, theme: &Theme) -> AnyElement {
        let settings = &self.config.settings;
        let mapped: Vec<String> = ButtonSource::ALL
            .iter()
            .filter_map(|source| {
                let action = settings.buttons.get(*source);
                (action != ButtonAction::Default)
                    .then(|| format!("{} → {}", source.short_label(), action.label()))
            })
            .collect();
        let mapping_note = if mapped.is_empty() {
            "三个可定制按键都保持原始功能".to_owned()
        } else {
            mapped.join(" · ")
        };
        let profile_count = self.config.profiles.len();
        let profile_note = if profile_count == 0 {
            "还没有专属场景，先从常用应用开始".to_owned()
        } else {
            self.config
                .profiles
                .iter()
                .take(2)
                .map(|profile| profile.name.clone())
                .collect::<Vec<_>>()
                .join("、")
                + if profile_count > 2 { " 等" } else { "" }
        };

        h_flex()
            .gap_4()
            .items_stretch()
            .children([
                stat_card(
                    theme,
                    IconName::Gauge,
                    theme.chart_2,
                    "滚轮倍率",
                    format_speed(settings.scrolling.speed),
                    scroll_direction_label(settings).to_owned(),
                ),
                stat_card(
                    theme,
                    IconName::MousePointerClick,
                    theme.primary,
                    "按键映射",
                    format!("{}/3 已定制", settings.remapped_button_count()),
                    mapping_note,
                ),
                stat_card(
                    theme,
                    IconName::Layers,
                    theme.chart_3,
                    "应用场景",
                    format!("{profile_count} 个"),
                    profile_note,
                ),
            ])
            .into_any_element()
    }

    fn overview_privacy(&self, theme: &Theme) -> AnyElement {
        ui::card(theme)
            .p(px(16.))
            .child(
                h_flex()
                    .gap_3()
                    .items_center()
                    .justify_between()
                    .child(
                        h_flex()
                            .gap_3()
                            .items_center()
                            .flex_1()
                            .min_w(px(0.))
                            .child(ui::icon_bubble(IconName::ShieldCheck, theme.primary))
                            .child(
                                v_flex()
                                    .gap_1()
                                    .min_w(px(0.))
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_medium()
                                            .child("所有规则都在本机运行"),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(theme.muted_foreground)
                                            .child("没有账号与遥测；配置只保存在这台电脑，可随时备份或手动编辑。"),
                                    ),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .flex_shrink_0()
                            .child(ui::pill("无账号", theme.muted_foreground))
                            .child(ui::pill("无遥测", theme.muted_foreground))
                            .child(ui::pill("离线可用", theme.primary)),
                    ),
            )
            .into_any_element()
    }
}

fn hero_fact(icon: IconName, label: String, color: Hsla, bg: Hsla) -> Div {
    h_flex()
        .gap(px(6.))
        .items_center()
        .rounded_full()
        .px(px(10.))
        .py(px(5.))
        .bg(bg)
        .text_color(color.opacity(0.92))
        .child(Icon::new(icon).size(px(13.)))
        .child(div().text_xs().font_medium().child(label))
}

fn stat_card(
    theme: &Theme,
    icon: IconName,
    color: Hsla,
    label: &'static str,
    value: String,
    note: String,
) -> AnyElement {
    ui::card(theme)
        .flex_1()
        .min_w(px(0.))
        .p(px(16.))
        .child(
            h_flex()
                .gap_3()
                .items_center()
                .child(ui::icon_bubble(icon, color))
                .child(
                    v_flex()
                        .gap_1()
                        .min_w(px(0.))
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child(label),
                        )
                        .child(div().text_size(px(22.)).font_semibold().child(value))
                        .child(
                            div()
                                .w_full()
                                .truncate()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child(note),
                        ),
                ),
        )
        .into_any_element()
}

fn scroll_direction_label(settings: &MouseSettings) -> &'static str {
    match (
        settings.scrolling.reverse_vertical,
        settings.scrolling.reverse_horizontal,
    ) {
        (false, false) => "标准方向",
        (true, false) => "垂直反转",
        (false, true) => "水平反转",
        (true, true) => "双轴反转",
    }
}
