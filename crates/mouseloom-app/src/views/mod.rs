mod buttons;
mod overview;
mod profiles;
mod scroll;
mod settings;

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::sidebar::{
    Sidebar, SidebarCollapsible, SidebarFooter, SidebarGroup, SidebarHeader, SidebarMenu,
    SidebarMenuItem,
};
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::{EditTarget, EngineSlot, MouseloomApp, Page};
use crate::ui;

/// Sidebar built with GPUI Kit's Sidebar components, following the layout
/// rhythm of still-gpui: brand header, grouped navigation, local status footer.
pub(crate) fn render_sidebar(
    app: &MouseloomApp,
    _window: &mut Window,
    cx: &mut Context<MouseloomApp>,
) -> AnyElement {
    let theme = cx.theme().clone();
    let page = app.page;
    let collapsed = app.sidebar_collapsed;
    let (status_color, status_icon, status_title, status_detail) = match &app.engine {
        EngineSlot::Running(_) if app.config.enabled => (
            theme.primary,
            IconName::CircleCheck,
            "引擎运行中",
            "低级鼠标钩子已就绪",
        ),
        EngineSlot::Running(_) => (
            theme.warning,
            IconName::Pause,
            "规则已暂停",
            "右上角开关可恢复",
        ),
        EngineSlot::Preview => (
            theme.warning,
            IconName::CircleAlert,
            "预览模式",
            "未接管真实鼠标输入",
        ),
        EngineSlot::Failed(_) => (
            theme.danger,
            IconName::TriangleAlert,
            "引擎启动失败",
            "请到设置页查看原因",
        ),
    };
    let logo_size = if collapsed { px(30.) } else { px(34.) };
    let footer_tile = if collapsed { px(30.) } else { px(32.) };

    h_flex()
        .h_full()
        .flex_shrink_0()
        .child(
            Sidebar::new("mouseloom-sidebar")
                .collapsible(SidebarCollapsible::Icon)
                .collapsed(collapsed)
                .w(px(236.))
                .header(
                    SidebarHeader::new()
                        .when(collapsed, |this| this.p_0().justify_center())
                        .child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .child(
                                    div()
                                        .size(logo_size)
                                        .flex_shrink_0()
                                        .rounded(if collapsed { px(10.) } else { px(11.) })
                                        .bg(theme.primary)
                                        .text_color(theme.primary_foreground)
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(Icon::new(IconName::Mouse).size(px(18.))),
                                )
                                .when(!collapsed, |this| {
                                    this.child(
                                        v_flex()
                                            .gap_0()
                                            .child(div().font_semibold().child("Mouseloom"))
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(theme.muted_foreground)
                                                    .child("鼠标定制工作台"),
                                            ),
                                    )
                                }),
                        ),
                )
                .child(
                    SidebarGroup::new("工作台").child(
                        SidebarMenu::new()
                            .child(
                                SidebarMenuItem::new(Page::Overview.nav_title())
                                    .icon(Page::Overview.icon())
                                    .active(page == Page::Overview)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.navigate(Page::Overview, cx)
                                    })),
                            )
                            .child(
                                SidebarMenuItem::new(Page::Scroll.nav_title())
                                    .icon(Page::Scroll.icon())
                                    .active(page == Page::Scroll)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.navigate(Page::Scroll, cx)
                                    })),
                            )
                            .child(
                                SidebarMenuItem::new(Page::Buttons.nav_title())
                                    .icon(Page::Buttons.icon())
                                    .active(page == Page::Buttons)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.navigate(Page::Buttons, cx)
                                    })),
                            ),
                    ),
                )
                .child(
                    SidebarGroup::new("按应用定制").child(
                        SidebarMenu::new().child(
                            SidebarMenuItem::new(Page::Profiles.nav_title())
                                .icon(Page::Profiles.icon())
                                .active(page == Page::Profiles)
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.navigate(Page::Profiles, cx)),
                                ),
                        ),
                    ),
                )
                .child(
                    SidebarGroup::new("系统").child(
                        SidebarMenu::new().child(
                            SidebarMenuItem::new(Page::Settings.nav_title())
                                .icon(Page::Settings.icon())
                                .active(page == Page::Settings)
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.navigate(Page::Settings, cx)),
                                ),
                        ),
                    ),
                )
                .footer(
                    SidebarFooter::new()
                        .when(collapsed, |this| this.justify_center())
                        .child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .child(
                                    div()
                                        .size(footer_tile)
                                        .flex_shrink_0()
                                        .rounded_full()
                                        .bg(status_color.opacity(0.14))
                                        .text_color(status_color)
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(Icon::new(status_icon).size(px(16.))),
                                )
                                .when(!collapsed, |this| {
                                    this.child(
                                        v_flex()
                                            .gap_0()
                                            .flex_1()
                                            .min_w(px(0.))
                                            .child(
                                                h_flex()
                                                    .gap(px(6.))
                                                    .items_center()
                                                    .child(
                                                        div()
                                                            .size(px(6.))
                                                            .rounded_full()
                                                            .bg(status_color),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_sm()
                                                            .font_medium()
                                                            .child(status_title),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(theme.muted_foreground)
                                                    .child(status_detail),
                                            ),
                                    )
                                }),
                        ),
                ),
        )
        .into_any_element()
}

/// "Editing target" switcher shared by the Scroll and Buttons pages.
pub(super) fn context_bar(
    app: &MouseloomApp,
    theme: &Theme,
    cx: &mut Context<MouseloomApp>,
) -> AnyElement {
    let editing_id = app.editing_profile().map(|profile| profile.id.clone());
    let mut targets: Vec<(EditTarget, String, IconName)> =
        vec![(EditTarget::Global, "全局".to_owned(), IconName::Mouse)];
    targets.extend(app.config.profiles.iter().map(|profile| {
        (
            EditTarget::Profile(profile.id.clone()),
            profile.name.clone(),
            IconName::Layers,
        )
    }));
    let is_profile = editing_id.is_some();
    let mut chips = h_flex().gap_2().items_center().flex_wrap().flex_1();
    for (index, (target, label, icon)) in targets.into_iter().enumerate() {
        let active = match (&target, &editing_id) {
            (EditTarget::Global, None) => true,
            (EditTarget::Profile(id), Some(editing)) => id == editing,
            _ => false,
        };
        let target_for_click = target.clone();
        chips = chips.child(
            Button::new(("mouseloom-edit-target", index))
                .small()
                .icon(icon)
                .label(label)
                .when(active, |button| button.primary())
                .when(!active, |button| button.outline())
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.set_edit_target(target_for_click.clone(), cx)
                })),
        );
    }

    let bar = ui::card(theme).p(px(12.)).child(
        h_flex()
            .gap_4()
            .items_center()
            .child(
                div()
                    .flex_shrink_0()
                    .text_xs()
                    .font_semibold()
                    .text_color(theme.muted_foreground)
                    .child("正在配置"),
            )
            .child(chips)
            .when(is_profile, |this| {
                this.child(
                    Button::new("mouseloom-sync-global")
                        .ghost()
                        .small()
                        .icon(IconName::RotateCw)
                        .label("同步当前全局")
                        .tooltip("把当前全局设置复制进这个场景")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.sync_current_profile_with_global(window, cx)
                        })),
                )
            }),
    );
    v_flex()
        .gap_2()
        .child(bar)
        .child(
            div()
                .px(px(4.))
                .text_xs()
                .text_color(theme.muted_foreground)
                .child(if is_profile {
                    "仅当这个应用位于前台时生效；其余时间继续使用全局设置。"
                } else {
                    "全局设置是所有应用的默认手感。修改会立即生效并自动保存。"
                }),
        )
        .into_any_element()
}

/// Non-blocking startup/save notices rendered above a page's primary content.
pub(super) fn banners(
    app: &MouseloomApp,
    theme: &Theme,
    cx: &mut Context<MouseloomApp>,
) -> Vec<AnyElement> {
    let mut messages: Vec<(usize, String, Hsla)> = Vec::new();
    if let Some(notice) = app.startup_notice.clone() {
        messages.push((0, notice, theme.warning));
    }
    if let Some(error) = app.save_error.clone() {
        messages.push((1, error, theme.danger));
    }
    messages
        .into_iter()
        .map(|(slot, message, color)| {
            h_flex()
                .gap_2()
                .items_center()
                .rounded(theme.radius)
                .border_1()
                .border_color(color.opacity(0.32))
                .bg(color.opacity(0.10))
                .px(px(13.))
                .py(px(9.))
                .child(
                    Icon::new(IconName::TriangleAlert)
                        .size(px(16.))
                        .text_color(color),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_xs()
                        .text_color(theme.foreground)
                        .child(message),
                )
                .child(
                    Button::new(("mouseloom-dismiss-banner", slot))
                        .ghost()
                        .xsmall()
                        .icon(IconName::Close)
                        .tooltip("忽略提示")
                        .on_click(cx.listener(|this, _, _, cx| this.clear_banners(cx))),
                )
                .into_any_element()
        })
        .collect()
}
