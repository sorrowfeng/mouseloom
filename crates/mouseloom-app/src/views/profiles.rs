use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use mouseloom_core::{AppProfile, ButtonAction, ButtonSource, MouseSettings, format_speed};

use crate::app::{MouseloomApp, Page};
use crate::icons::AppIcon;
use crate::ui;

impl MouseloomApp {
    pub(crate) fn render_profiles(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.theme().clone();
        let profiles = self.config.profiles.clone();
        let global = self.config.settings.clone();
        let active_id = self
            .config
            .profile_for(self.foreground_exe.as_deref())
            .map(|profile| profile.id.clone());

        let header_action = Button::new("mouseloom-add-profile")
            .primary()
            .icon(IconName::Plus)
            .label("添加应用场景")
            .on_click(cx.listener(|this, _, window, cx| this.open_app_picker(window, cx)));

        let content: AnyElement = if profiles.is_empty() {
            empty_state(&theme, cx)
        } else {
            let mut list = v_flex().gap_3();
            for (index, profile) in profiles.into_iter().enumerate() {
                list = list.child(profile_card(
                    &theme,
                    index,
                    profile,
                    &global,
                    active_id.as_deref(),
                    cx,
                ));
            }
            v_flex()
                .gap_3()
                .child(ui::note(
                    &theme,
                    IconName::Info,
                    "每个场景保存一份完整设置，仅在其应用位于前台时生效。场景按列表从上到下匹配，靠后的优先；修改全局不会回溯已创建的场景。",
                ))
                .child(list)
                .into_any_element()
        };

        v_flex()
            .id("mouseloom-profiles-page")
            .size_full()
            .overflow_y_scroll()
            .p(px(28.))
            .gap(px(20.))
            .children(super::banners(self, &theme, cx))
            .child(ui::page_header(
                &theme,
                Page::Profiles.eyebrow(),
                Page::Profiles.headline(),
                Page::Profiles.description(),
                header_action,
            ))
            .child(content)
            .into_any_element()
    }
}

fn empty_state(theme: &Theme, cx: &mut Context<MouseloomApp>) -> AnyElement {
    ui::card(theme)
        .py(px(46.))
        .px(px(28.))
        .flex()
        .flex_col()
        .items_center()
        .child(
            div()
                .size(px(86.))
                .rounded(px(27.))
                .bg(theme.primary.opacity(0.12))
                .text_color(theme.primary)
                .flex()
                .items_center()
                .justify_center()
                .child(Icon::new(AppIcon::Layers).size(px(36.))),
        )
        .child(
            div()
                .mt(px(18.))
                .text_size(px(22.))
                .font_semibold()
                .child("为常用应用，准备一套专属手感"),
        )
        .child(
            div()
                .mt(px(8.))
                .max_w(px(500.))
                .text_center()
                .text_sm()
                .line_height(px(22.))
                .text_color(theme.muted_foreground)
                .child("当 Chrome 在前台时反转滚轮，切到 VS Code 时恢复标准滚动。每个场景都会保存自己的滚轮和按键映射。"),
        )
        .child(
            h_flex()
                .mt(px(22.))
                .gap_2()
                .items_center()
                .flex_wrap()
                .children(
                    [
                        ("01", "选择正在运行的应用"),
                        ("02", "调整滚轮与按键"),
                        ("03", "切回应用即可生效"),
                    ]
                    .into_iter()
                    .map(|(number, label)| {
                        h_flex()
                            .gap_2()
                            .items_center()
                            .rounded(theme.radius)
                            .bg(theme.muted)
                            .px(px(11.))
                            .py(px(8.))
                            .child(
                                div()
                                    .text_xs()
                                    .font_semibold()
                                    .text_color(theme.primary)
                                    .child(number),
                            )
                            .child(div().text_xs().child(label))
                    }),
                ),
        )
        .child(
            div().mt(px(24.)).child(
                Button::new("mouseloom-empty-add-profile")
                    .primary()
                    .icon(IconName::Plus)
                    .label("选择应用")
                    .on_click(cx.listener(|this, _, window, cx| this.open_app_picker(window, cx))),
            ),
        )
        .into_any_element()
}

fn profile_card(
    theme: &Theme,
    index: usize,
    profile: AppProfile,
    global: &MouseSettings,
    active_id: Option<&str>,
    cx: &mut Context<MouseloomApp>,
) -> AnyElement {
    let colors = [theme.primary, theme.chart_2, theme.chart_3, theme.chart_4];
    let color = colors[index % colors.len()];
    let is_active = active_id == Some(profile.id.as_str());
    let same_as_global = profile.settings == *global;
    let summary = settings_summary(&profile.settings);
    let initial = profile
        .name
        .chars()
        .next()
        .map(|ch| ch.to_uppercase().collect::<String>())
        .unwrap_or_else(|| "•".to_owned());
    let delete_id = profile.id.clone();
    let delete_name = profile.name.clone();
    let edit_scroll_id = profile.id.clone();
    let edit_buttons_id = profile.id.clone();

    ui::card(theme)
        .p(px(18.))
        .child(
            h_flex()
                .gap_4()
                .items_center()
                .child(
                    div()
                        .size(px(44.))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(14.))
                        .bg(color.opacity(0.12))
                        .text_color(color)
                        .text_size(px(18.))
                        .font_semibold()
                        .child(initial),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w(px(0.))
                        .gap(px(4.))
                        .child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .flex_wrap()
                                .child(
                                    div()
                                        .text_size(px(18.))
                                        .font_semibold()
                                        .child(profile.name.clone()),
                                )
                                .when(is_active, |this| {
                                    this.child(ui::pill("当前生效", theme.primary))
                                })
                                .when(!is_active && same_as_global, |this| {
                                    this.child(ui::pill("与全局相同", theme.muted_foreground))
                                })
                                .when(!is_active && !same_as_global, |this| {
                                    this.child(ui::pill("专属设置", theme.chart_2))
                                }),
                        )
                        .child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .flex_wrap()
                                .children(
                                    profile
                                        .apps
                                        .iter()
                                        .map(|app| ui::pill(app.clone(), theme.muted_foreground)),
                                )
                                .child(
                                    div()
                                        .min_w(px(0.))
                                        .truncate()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child(summary),
                                ),
                        ),
                )
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .flex_shrink_0()
                        .child(
                            Button::new(("mouseloom-profile-scroll", index))
                                .outline()
                                .small()
                                .icon(AppIcon::Mouse)
                                .label("滚轮")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.edit_profile_scroll(&edit_scroll_id, cx)
                                })),
                        )
                        .child(
                            Button::new(("mouseloom-profile-buttons", index))
                                .outline()
                                .small()
                                .icon(AppIcon::Pointer)
                                .label("按键")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.edit_profile_buttons(&edit_buttons_id, cx)
                                })),
                        )
                        .child(
                            Button::new(("mouseloom-profile-delete", index))
                                .ghost()
                                .small()
                                .icon(IconName::Trash)
                                .tooltip("移除场景")
                                .text_color(theme.danger)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.open_delete_profile_dialog(
                                        delete_id.clone(),
                                        delete_name.clone(),
                                        window,
                                        cx,
                                    )
                                })),
                        ),
                ),
        )
        .into_any_element()
}

fn settings_summary(settings: &MouseSettings) -> String {
    let mut summaries = Vec::new();
    if settings.scrolling.reverse_vertical {
        summaries.push("垂直反转".to_owned());
    }
    if settings.scrolling.reverse_horizontal {
        summaries.push("水平反转".to_owned());
    }
    if (settings.scrolling.speed - 1.0).abs() > 0.001 {
        summaries.push(format!("速度 {}", format_speed(settings.scrolling.speed)));
    }
    for source in ButtonSource::ALL {
        let action = settings.buttons.get(source);
        if action != ButtonAction::Default {
            summaries.push(format!("{} → {}", source.short_label(), action.label()));
        }
    }
    if summaries.is_empty() {
        "保持 Windows 默认的滚轮与按键行为".to_owned()
    } else {
        summaries.join("  ·  ")
    }
}
