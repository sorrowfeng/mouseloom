//! All layout code for the main window, grouped by screen.
//!
//! The views are plain functions of `MouseloomApp` state; every interaction
//! calls one of the state transitions in `app/mod.rs`. Keeping the rendering
//! side effect small makes the interface easy to reason about.

use gpui::prelude::*;
use gpui::{
    AnyElement, Context, Div, FontWeight, IntoElement, SharedString, Stateful, div, img, px, rgb,
    rgba,
};
use mouseloom_core::{ButtonAction, ButtonSource, MouseSettings, format_speed};

use super::overlays;
use super::{EditTarget, EngineSlot, MouseloomApp, Page};
use crate::theme::{FONT_DISPLAY, FONT_MONO, FONT_SANS, RADIUS_CARD, RADIUS_HERO, color};
use crate::ui::{
    self, ButtonKind, ICON_ARROW_RIGHT, ICON_BUTTONS, ICON_CHEVRON_RIGHT, ICON_CLOSE, ICON_FOLDER,
    ICON_INFO, ICON_LAYERS, ICON_MOUSE, ICON_PLUS, ICON_POWER, ICON_REFRESH, ICON_SCROLL,
    ICON_SHIELD, ICON_SPARK, ICON_TARGET, action_button, divider, icon, icon_button, icon_tile,
    soft_icon_tile, switch, tag,
};

impl MouseloomApp {
    pub(crate) fn render_root(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .relative()
            .flex()
            .size_full()
            .bg(rgb(color::BG))
            .font_family(FONT_SANS)
            .text_color(rgb(color::TEXT))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .size_full()
                    .child(self.render_sidebar(cx))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .child(self.render_topbar(cx))
                            .child(
                                div()
                                    .id(("page-scroll", self.page as usize))
                                    .flex_1()
                                    .min_h_0()
                                    .overflow_y_scroll()
                                    .child(
                                        div()
                                            .w_full()
                                            .max_w(px(1080.))
                                            .mx_auto()
                                            .px(px(34.))
                                            .pb(px(36.))
                                            .child(self.render_page(cx)),
                                    ),
                            ),
                    ),
            )
            .child(overlays::render_modal(self, cx))
    }

    // ------------------------------------------------------------------
    // Shell: sidebar, topbar, banners
    // ------------------------------------------------------------------

    fn render_sidebar(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let profile_count = self.config.profiles.len();
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(232.))
            .h_full()
            .bg(rgb(color::SIDEBAR))
            .px(px(18.))
            .pt(px(26.))
            .pb(px(17.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(11.))
                    .px(px(4.))
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(40.))
                            .rounded(px(13.))
                            .bg(rgb(color::LIME))
                            .child(icon(ICON_MOUSE, 22., color::SIDEBAR)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(1.))
                            .child(
                                div()
                                    .font_family(FONT_DISPLAY)
                                    .text_size(px(22.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(color::CREAM))
                                    .line_height(px(25.))
                                    .child("mouseloom"),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(rgb(color::SIDEBAR_MUTED))
                                    .child("鼠标定制工作台"),
                            ),
                    ),
            )
            .child(sidebar_section_label("工作台", px(30.)))
            .child(
                div().flex().flex_col().gap(px(4.)).children(
                    Page::WORKSPACE
                        .into_iter()
                        .map(|page| self.render_nav_item(page, None, cx)),
                ),
            )
            .child(sidebar_section_label("按应用定制", px(25.)))
            .child(self.render_nav_item(Page::Profiles, Some(profile_count), cx))
            .child(div().flex_1())
            .child(self.render_nav_item(Page::Settings, None, cx))
            .child(div().mt(px(12.)).child(self.render_engine_card()))
            .child(
                div()
                    .mt(px(13.))
                    .flex()
                    .justify_center()
                    .text_size(px(9.5))
                    .text_color(rgb(color::SIDEBAR_MUTED))
                    .child("v0.1.0  ·  MIT License  ·  Rust + GPUI"),
            )
    }

    fn render_nav_item(
        &self,
        page: Page,
        badge: Option<usize>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let active = self.page == page;
        let ink = if active {
            color::CREAM
        } else {
            color::SIDEBAR_TEXT
        };
        let icon_ink = if active {
            color::LIME
        } else {
            color::SIDEBAR_MUTED
        };

        div()
            .id(("nav", page as usize))
            .flex()
            .items_center()
            .gap(px(11.))
            .h(px(43.))
            .px(px(12.))
            .rounded(px(12.))
            .text_color(rgb(ink))
            .text_size(px(13.))
            .font_weight(if active {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::NORMAL
            })
            .cursor_pointer()
            .when(active, |el| el.bg(rgba(0xFFFFFF10)))
            .when(!active, |el| el.hover(|style| style.bg(rgba(0xFFFFFF08))))
            .on_click(cx.listener(move |this, _, _, cx| this.navigate(page, cx)))
            .child(icon(page.icon(), 18., icon_ink))
            .child(div().flex_1().child(page.title()))
            .when_some(badge, |el, count| {
                el.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .min_w(px(24.))
                        .h(px(22.))
                        .px(px(6.))
                        .rounded(px(8.))
                        .bg(rgba(0xFFFFFF10))
                        .text_size(px(10.5))
                        .text_color(rgb(color::SIDEBAR_MUTED))
                        .child(count.to_string()),
                )
            })
            .when(badge.is_none() && active, |el| {
                el.child(
                    div()
                        .w(px(12.))
                        .h(px(3.))
                        .rounded_full()
                        .bg(rgb(color::LIME)),
                )
            })
    }

    fn render_engine_card(&self) -> impl IntoElement {
        let (dot, title, subtitle) = match &self.engine {
            EngineSlot::Running(_) if self.config.enabled => {
                (color::LIME, "引擎运行中", "低级鼠标钩子已就绪")
            }
            EngineSlot::Running(_) => (color::ORANGE, "规则已暂停", "右上角开关可恢复"),
            EngineSlot::Preview => (color::ORANGE, "预览模式", "未接管真实鼠标输入"),
            EngineSlot::Failed(_) => (color::ORANGE, "引擎启动失败", "请到设置页查看原因"),
        };
        div()
            .flex()
            .flex_col()
            .gap(px(3.))
            .rounded(px(14.))
            .bg(rgb(color::SIDEBAR_SURFACE))
            .border_1()
            .border_color(rgb(color::SIDEBAR_LINE))
            .px(px(12.))
            .py(px(11.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .child(div().size(px(7.)).rounded_full().bg(rgb(dot)))
                    .child(
                        div()
                            .text_size(px(11.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(color::CREAM))
                            .child(title),
                    ),
            )
            .child(
                div()
                    .pl(px(14.))
                    .text_size(px(10.))
                    .text_color(rgb(color::SIDEBAR_MUTED))
                    .child(subtitle),
            )
    }

    fn render_topbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let page = self.page;
        let enabled = self.config.enabled;
        let (status, hint, status_color) = if enabled {
            ("规则已启用", "滚轮与按键设置正在生效", color::INK)
        } else {
            ("规则已暂停", "鼠标保持系统原始行为", color::WARNING)
        };

        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .gap(px(20.))
            .px(px(34.))
            .pt(px(25.))
            .pb(px(20.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(
                        div()
                            .text_size(px(27.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(color::INK))
                            .line_height(px(34.))
                            .child(page.title()),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(color::MUTED))
                            .child(page.subtitle()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(11.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_end()
                            .gap(px(2.))
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(status_color))
                                    .child(status),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(rgb(color::FAINT))
                                    .child(hint),
                            ),
                    )
                    .child(switch(
                        ("master-switch", 0usize),
                        enabled,
                        cx.listener(|this, _, _, cx| this.toggle_enabled(cx)),
                    )),
            )
    }

    fn render_page(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut banners: Vec<AnyElement> = Vec::new();
        if let Some(notice) = self.startup_notice.clone() {
            banners.push(self.render_banner(notice, false, cx));
        }
        if let Some(error) = self.save_error.clone() {
            banners.push(self.render_banner(error, true, cx));
        }

        let mut container = div().flex().flex_col().gap(px(14.));
        if !banners.is_empty() {
            container = container.child(div().flex().flex_col().gap(px(8.)).children(banners));
        }
        container.child(match self.page {
            Page::Overview => self.render_overview(cx).into_any_element(),
            Page::Scroll => self.render_scroll(cx).into_any_element(),
            Page::Buttons => self.render_buttons(cx).into_any_element(),
            Page::Profiles => self.render_profiles(cx).into_any_element(),
            Page::Settings => self.render_settings(cx).into_any_element(),
        })
    }

    fn render_banner(&self, text: String, is_error: bool, cx: &mut Context<Self>) -> AnyElement {
        let (fg, bg, border) = if is_error {
            (color::DANGER, color::DANGER_SOFT, color::DANGER_BORDER)
        } else {
            (color::WARNING, color::WARNING_SOFT, 0xE9D8B8)
        };
        div()
            .flex()
            .items_center()
            .gap(px(9.))
            .px(px(13.))
            .py(px(8.))
            .rounded(px(12.))
            .border_1()
            .border_color(rgb(border))
            .bg(rgb(bg))
            .child(icon(ICON_INFO, 15., fg))
            .child(
                div()
                    .flex_1()
                    .text_size(px(11.5))
                    .line_height(px(18.))
                    .text_color(rgb(fg))
                    .child(text),
            )
            .child(icon_button(
                ("banner-close", is_error as usize),
                ICON_CLOSE,
                ButtonKind::Ghost,
                cx.listener(|this, _, _, cx| this.clear_banners(cx)),
            ))
            .into_any_element()
    }

    // ------------------------------------------------------------------
    // Overview
    // ------------------------------------------------------------------

    fn render_overview(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let settings = self.config.settings.clone();
        let profiles = self.config.profiles.clone();
        let profile_count = profiles.len();
        let mapped_count = settings.remapped_button_count();
        let speed_text = format_speed(settings.scrolling.speed);
        let active_profile =
            self.config
                .profile_for(self.foreground_exe.as_deref())
                .map(|profile| {
                    (
                        profile.name.clone(),
                        profile.apps.first().cloned().unwrap_or_default(),
                    )
                });
        let active_name = active_profile
            .as_ref()
            .map(|(name, _)| name.clone())
            .unwrap_or_else(|| "全局设置".to_owned());
        let active_exe = active_profile
            .as_ref()
            .map(|(_, exe)| exe.clone())
            .or_else(|| self.foreground_exe.clone())
            .unwrap_or_else(|| "未检测到前台窗口".to_owned());

        let scroll_summary = scroll_direction_summary(&settings);
        let mapping_preview = ButtonSource::ALL
            .iter()
            .filter_map(|source| {
                let action = settings.buttons.get(*source);
                (action != ButtonAction::Default)
                    .then(|| format!("{} → {}", source.short_label(), action.label()))
            })
            .collect::<Vec<_>>()
            .join(" · ");
        let mapping_preview = if mapping_preview.is_empty() {
            "三个可定制按键都保持原始功能".to_owned()
        } else {
            mapping_preview
        };
        let profile_preview = if profiles.is_empty() {
            "为 Chrome、VS Code 定制专属手感".to_owned()
        } else {
            profiles
                .iter()
                .take(2)
                .map(|profile| profile.name.clone())
                .collect::<Vec<_>>()
                .join("、")
                + if profile_count > 2 { " 等" } else { "" }
        };

        div()
            .flex()
            .flex_col()
            .gap(px(15.))
            // Hero ---------------------------------------------------------
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(10.))
                    .flex_none()
                    .h(px(286.))
                    .rounded(px(RADIUS_HERO))
                    .bg(rgb(color::FOREST))
                    .overflow_hidden()
                    .px(px(34.))
                    .py(px(28.))
                    .child(
                        div()
                            .absolute()
                            .right(px(-52.))
                            .top(px(-96.))
                            .size(px(280.))
                            .rounded_full()
                            .bg(rgba(0xFFFFFF08)),
                    )
                    .child(
                        div()
                            .absolute()
                            .right(px(88.))
                            .bottom(px(-138.))
                            .size(px(260.))
                            .rounded_full()
                            .bg(rgba(0xC8F16D0A)),
                    )
                    .child(
                        div()
                            .relative()
                            .flex()
                            .flex_none()
                            .flex_col()
                            .items_start()
                            .gap(px(11.))
                            .max_w(px(560.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(7.))
                                    .child(div().size(px(6.)).rounded_full().bg(rgb(color::LIME)))
                                    .child(
                                        div()
                                            .text_size(px(10.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(color::LIME))
                                            .child("为手感而生"),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(36.))
                                    .font_weight(FontWeight::BOLD)
                                    .line_height(px(47.))
                                    .text_color(rgb(color::CREAM))
                                    .child("让鼠标，趁手一点。"),
                            )
                            .child(
                                div()
                                    .max_w(px(465.))
                                    .text_size(px(13.))
                                    .line_height(px(22.))
                                    .text_color(rgba(0xF4F0E3C4))
                                    .child("从滚轮的方向到侧键的用途，按应用定制手感。受 LinearMouse 启发，所有规则都在本机实时生效。"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(9.))
                                    .mt(px(4.))
                                    .child(action_button(
                                        ("hero-scroll", 0usize),
                                        "调校滚轮",
                                        Some(ICON_SCROLL),
                                        ButtonKind::Primary,
                                        cx.listener(|this, _, _, cx| this.navigate(Page::Scroll, cx)),
                                    ))
                                    .child(action_button(
                                        ("hero-profiles", 0usize),
                                        "按应用定制",
                                        Some(ICON_LAYERS),
                                        ButtonKind::OnDark,
                                        cx.listener(|this, _, _, cx| {
                                            this.navigate(Page::Profiles, cx)
                                        }),
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .relative()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .w(px(300.))
                            .h(px(288.))
                            .child(
                                img("images/mouse-hero.png")
                                    .w(px(300.))
                                    .h(px(280.)),
                            ),
                    ),
            )
            // Quick stats ---------------------------------------------------
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(14.))
                    .h(px(154.))
                    .child(
                        stat_shell()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(icon_tile(
                                        ICON_SCROLL,
                                        color::MOSS,
                                        color::LIME_SOFT,
                                        33.,
                                    ))
                                    .child(tag(scroll_summary, color::MUTED, color::SURFACE_SOFT)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_baseline()
                                    .gap(px(7.))
                                    .mt(px(11.))
                                    .child(big_stat(speed_text))
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .text_color(rgb(color::MUTED))
                                            .child("滚轮倍率"),
                                    ),
                            )
                            .child(
                                div()
                                    .mt(px(8.))
                                    .flex()
                                    .items_center()
                                    .gap(px(5.))
                                    .child(direction_tag(
                                        "垂直",
                                        settings.scrolling.reverse_vertical,
                                    ))
                                    .child(direction_tag(
                                        "水平",
                                        settings.scrolling.reverse_horizontal,
                                    )),
                            ),
                    )
                    .child(
                        stat_shell()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(icon_tile(
                                        ICON_BUTTONS,
                                        color::WARNING,
                                        color::ORANGE_SOFT,
                                        33.,
                                    ))
                                    .child(tag("可定制 3 键", color::MUTED, color::SURFACE_SOFT)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_baseline()
                                    .gap(px(7.))
                                    .mt(px(11.))
                                    .child(big_stat(format!("{mapped_count}/3")))
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .text_color(rgb(color::MUTED))
                                            .child("已定制按键"),
                                    ),
                            )
                            .child(
                                div()
                                    .mt(px(11.))
                                    .w_full()
                                    .truncate()
                                    .text_size(px(10.8))
                                    .text_color(rgb(if mapped_count > 0 {
                                        color::MOSS
                                    } else {
                                        color::MUTED
                                    }))
                                    .child(mapping_preview),
                            ),
                    )
                    .child(
                        stat_shell()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(icon_tile(
                                        ICON_LAYERS,
                                        color::FOREST,
                                        color::LIME_SOFT,
                                        33.,
                                    ))
                                    .child(tag(
                                        format!("{profile_count} 个"),
                                        color::MUTED,
                                        color::SURFACE_SOFT,
                                    )),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_baseline()
                                    .gap(px(7.))
                                    .mt(px(11.))
                                    .child(big_stat(profile_count.to_string()))
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .text_color(rgb(color::MUTED))
                                            .child("专属应用场景"),
                                    ),
                            )
                            .child(
                                div()
                                    .mt(px(11.))
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(8.))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .truncate()
                                            .text_size(px(10.8))
                                            .text_color(rgb(color::MUTED))
                                            .child(profile_preview),
                                    )
                                    .child(
                                        div()
                                            .id("overview-manage-profiles")
                                            .flex()
                                            .flex_none()
                                            .items_center()
                                            .gap(px(3.))
                                            .text_size(px(10.8))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(color::INK))
                                            .cursor_pointer()
                                            .hover(|style| style.text_color(rgb(color::MOSS)))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.navigate(Page::Profiles, cx)
                                            }))
                                            .child("管理")
                                            .child(icon(ICON_ARROW_RIGHT, 13., color::INK)),
                                    ),
                            ),
                    ),
            )
            // Privacy / live foreground strip ------------------------------
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .rounded(px(RADIUS_CARD))
                    .bg(rgb(color::SURFACE))
                    .border_1()
                    .border_color(rgb(color::BORDER))
                    .px(px(17.))
                    .py(px(13.))
                    .child(soft_icon_tile(
                        ICON_SHIELD,
                        color::MOSS,
                        color::LIME_SOFT,
                        36.,
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(color::INK))
                                    .child("所有规则都在本机运行"),
                            )
                            .child(
                                div()
                                    .text_size(px(10.8))
                                    .line_height(px(17.))
                                    .text_color(rgb(color::MUTED))
                                    .child("没有账号与遥测；配置只保存在这台电脑，可随时备份或手动编辑。"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .flex_col()
                            .items_end()
                            .gap(px(3.))
                            .pl(px(14.))
                            .border_l_1()
                            .border_color(rgb(color::BORDER))
                            .child(
                                div()
                                    .max_w(px(230.))
                                    .truncate()
                                    .text_size(px(9.8))
                                    .text_color(rgb(color::FAINT))
                                    .child(format!("当前生效 · {active_exe}")),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(7.))
                                    .child(div().size(px(6.)).rounded_full().bg(rgb(if self.config.enabled {
                                        color::MOSS
                                    } else {
                                        color::ORANGE
                                    })))
                                    .child(
                                        div()
                                            .max_w(px(190.))
                                            .truncate()
                                            .text_size(px(12.))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(color::INK))
                                            .child(active_name),
                                    ),
                            ),
                    ),
            )
    }

    // ------------------------------------------------------------------
    // Scrolling page
    // ------------------------------------------------------------------

    fn render_scroll(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let settings = self.current_settings().clone();
        let reverse_vertical = settings.scrolling.reverse_vertical;
        let reverse_horizontal = settings.scrolling.reverse_horizontal;
        let speed = settings.scrolling.speed;
        let is_profile = self.editing_is_profile();

        div()
            .flex()
            .flex_col()
            .gap(px(15.))
            .child(self.render_context_strip(cx))
            // Direction card ------------------------------------------------
            .child(
                panel_surface()
                    .child(section_header(
                        ICON_SCROLL,
                        color::MOSS,
                        color::LIME_SOFT,
                        "滚轮方向",
                        "独立设置垂直与水平轴。反转只改变方向，不改变滚轮行程。",
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .rounded(px(14.))
                            .bg(rgb(color::SURFACE_SOFT))
                            .px(px(16.))
                            .child(direction_row(
                                "垂直滚动",
                                "页面的上下滚动 · 滚轮主刻度",
                                mode_segment(
                                    "vertical-mode",
                                    reverse_vertical,
                                    "标准",
                                    "反转",
                                    cx.listener(|this, _, _, cx| {
                                        this.set_reverse_vertical(false, cx)
                                    }),
                                    cx.listener(|this, _, _, cx| {
                                        this.set_reverse_vertical(true, cx)
                                    }),
                                ),
                            ))
                            .child(divider())
                            .child(direction_row(
                                "水平滚动",
                                "倾斜滚轮或横向手势 · 左右轴",
                                mode_segment(
                                    "horizontal-mode",
                                    reverse_horizontal,
                                    "标准",
                                    "反转",
                                    cx.listener(|this, _, _, cx| {
                                        this.set_reverse_horizontal(false, cx)
                                    }),
                                    cx.listener(|this, _, _, cx| {
                                        this.set_reverse_horizontal(true, cx)
                                    }),
                                ),
                            )),
                    ),
            )
            // Speed card ----------------------------------------------------
            .child(
                panel_surface()
                    .child(section_header(
                        ICON_SPARK,
                        color::WARNING,
                        color::ORANGE_SOFT,
                        "滚轮速度",
                        "倍率作用于每一个滚动增量；小数余量会保留到下一个事件。",
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(12.))
                            .child(
                                div()
                                    .flex()
                                    .items_baseline()
                                    .gap(px(10.))
                                    .child(
                                        div()
                                            .font_family(FONT_DISPLAY)
                                            .text_size(px(46.))
                                            .font_weight(FontWeight::BOLD)
                                            .line_height(px(50.))
                                            .text_color(rgb(color::INK))
                                            .child(format_speed(speed)),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap(px(2.))
                                            .child(
                                                div()
                                                    .text_size(px(11.5))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(rgb(color::TEXT))
                                                    .child("当前倍率"),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(10.5))
                                                    .text_color(rgb(color::MUTED))
                                                    .child(speed_mood(speed)),
                                            ),
                                    ),
                            )
                            .child(div().flex_1())
                            .child(step_button(
                                ("speed-step", 0usize),
                                "−",
                                cx.listener(|this, _, _, cx| this.nudge_scroll_speed(-1, cx)),
                            ))
                            .child(step_button(
                                ("speed-step", 1usize),
                                "+",
                                cx.listener(|this, _, _, cx| this.nudge_scroll_speed(1, cx)),
                            )),
                    )
                    .child(div().flex().flex_row().gap(px(8.)).children(
                        mouseloom_core::SPEED_PRESETS.into_iter().enumerate().map(
                            |(index, preset)| {
                                let active = (speed - preset).abs() < 0.001;
                                div()
                                    .id(("speed-preset", index))
                                    .flex()
                                    .flex_1()
                                    .items_center()
                                    .justify_center()
                                    .h(px(38.))
                                    .rounded(px(10.))
                                    .border_1()
                                    .border_color(rgb(if active {
                                        color::LIME
                                    } else {
                                        color::BORDER
                                    }))
                                    .bg(rgb(if active { color::LIME } else { color::SURFACE }))
                                    .text_color(rgb(if active { color::INK } else { color::MUTED }))
                                    .text_size(px(12.))
                                    .font_weight(if active {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::MEDIUM
                                    })
                                    .cursor_pointer()
                                    .when(!active, |el| {
                                        el.hover(|style| {
                                            style
                                                .bg(rgb(color::SURFACE_SOFT))
                                                .border_color(rgb(color::BORDER_STRONG))
                                        })
                                    })
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.set_scroll_speed(preset, cx)
                                    }))
                                    .child(format_speed(preset))
                            },
                        ),
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(rgb(color::FAINT))
                                    .child("0.5× 从容精确  ·  1× Windows 默认  ·  3× 快速掠过"),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(rgb(color::FAINT))
                                    .child("每次微调 0.05×"),
                            ),
                    ),
            )
            .child(info_note(
                if is_profile {
                    "调整会立即保存，并仅在该应用位于前台时生效；其余时间继续使用全局设置。"
                } else {
                    "调整会立即保存并热更新到引擎，不需要重启。它不会修改 Windows 的系统滚轮设置。"
                },
                ICON_INFO,
            ))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .text_size(px(9.5))
                    .text_color(rgb(color::FAINT))
                    .child("更改会自动保存  ·  配置格式 v1"),
            )
    }

    // ------------------------------------------------------------------
    // Buttons page
    // ------------------------------------------------------------------

    fn render_buttons(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let settings = self.current_settings().clone();
        let is_profile = self.editing_is_profile();
        let mut rows: Vec<AnyElement> = Vec::new();
        for (index, source) in ButtonSource::ALL.into_iter().enumerate() {
            let action = settings.buttons.get(source);
            let custom = action != ButtonAction::Default;
            rows.push(button_mapping_row(source, index, action, custom, cx).into_any_element());
            if index + 2 < ButtonSource::ALL.len() + 1 {
                rows.push(divider().into_any_element());
            }
        }

        div()
            .flex()
            .flex_col()
            .gap(px(15.))
            .child(self.render_context_strip(cx))
            .child(
                panel_surface()
                    .child(section_header(
                        ICON_BUTTONS,
                        color::WARNING,
                        color::ORANGE_SOFT,
                        "按键映射",
                        "点击右侧的动作胶囊即可更换用途。鼠标左键和右键始终保留，避免误锁自己。",
                    ))
                    .child(div().flex().flex_col().children(rows)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_wrap()
                    .gap(px(8.))
                    .rounded(px(16.))
                    .bg(rgb(color::SURFACE))
                    .border_1()
                    .border_color(rgb(color::BORDER))
                    .px(px(15.))
                    .py(px(11.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .mr(px(4.))
                            .child(icon(ICON_SPARK, 15., color::WARNING))
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(color::TEXT))
                                    .child("常用配方"),
                            ),
                    )
                    .children(
                        [
                            ("中键", "粘贴", ButtonSource::Middle, ButtonAction::Paste),
                            ("后退键", "复制", ButtonSource::Back, ButtonAction::Copy),
                            ("前进键", "播放 / 暂停", ButtonSource::Forward, ButtonAction::PlayPause),
                        ]
                        .into_iter()
                        .enumerate()
                        .map(|(index, (source_label, action_label, source, action))| {
                            div()
                                .id(("recipe", index))
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .h(px(31.))
                                .px(px(10.))
                                .rounded(px(9.))
                                .bg(rgb(color::SURFACE_SOFT))
                                .text_size(px(11.))
                                .text_color(rgb(color::TEXT))
                                .cursor_pointer()
                                .hover(|style| style.bg(rgb(color::LIME_SOFT)))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.choose_action(source, action, cx)
                                }))
                                .child(format!("{source_label} → {action_label}"))
                        }),
                    ),
            )
            .child(info_note(
                if is_profile {
                    "映射会立即保存，并仅在该应用位于前台时生效。鼠标类动作会完整跟踪按下与抬起，避免卡键。"
                } else {
                    "映射在按下时触发。鼠标类动作会同步跟踪按住和抬起；快捷键类动作只触发一次并使用标准虚拟键。"
                },
                ICON_INFO,
            ))
    }

    // ------------------------------------------------------------------
    // App profiles page
    // ------------------------------------------------------------------

    fn render_profiles(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let profiles = self.config.profiles.clone();
        let global = self.config.settings.clone();

        div()
            .flex()
            .flex_col()
            .gap(px(15.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(16.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(3.))
                            .child(
                                div()
                                    .text_size(px(13.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(color::INK))
                                    .child("每个应用，都可以有自己的手感"),
                            )
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(rgb(color::MUTED))
                                    .child("为常用应用保存一份独立的滚轮与按键设置。"),
                            ),
                    )
                    .child(action_button(
                        ("add-app", 0usize),
                        "添加应用场景",
                        Some(ICON_PLUS),
                        ButtonKind::Dark,
                        cx.listener(|this, _, _, cx| this.open_app_picker(cx)),
                    )),
            )
            .child(if profiles.is_empty() {
                self.render_profiles_empty(cx).into_any_element()
            } else {
                let mut list = div().flex().flex_col().gap(px(10.));
                for (index, profile) in profiles.into_iter().enumerate() {
                    list = list.child(self.render_profile_card(index, profile, &global, cx));
                }
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(info_note(
                        "每个场景保存一份完整设置，仅在其应用位于前台时生效。场景按列表从上到下匹配，靠后的优先；修改全局不会回溯已创建的场景。",
                        ICON_INFO,
                    ))
                    .child(list)
                    .into_any_element()
            })
    }

    fn render_profiles_empty(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .items_center()
            .rounded(px(22.))
            .bg(rgb(color::SURFACE))
            .border_1()
            .border_color(rgb(color::BORDER))
            .px(px(36.))
            .py(px(40.))
            .child(
                div()
                    .relative()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(84.))
                    .rounded(px(27.))
                    .bg(rgb(color::LIME_SOFT))
                    .child(icon(ICON_LAYERS, 36., color::MOSS))
                    .child(
                        div()
                            .absolute()
                            .top(px(-4.))
                            .right(px(-4.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(23.))
                            .rounded_full()
                            .bg(rgb(color::ORANGE))
                            .border_2()
                            .border_color(rgb(color::SURFACE))
                            .child(icon(ICON_PLUS, 12., color::SURFACE)),
                    ),
            )
            .child(
                div()
                    .mt(px(18.))
                    .text_size(px(22.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(color::INK))
                    .child("为常用应用，准备一套专属手感"),
            )
            .child(
                div()
                    .mt(px(8.))
                    .max_w(px(480.))
                    .text_center()
                    .text_size(px(12.5))
                    .line_height(px(22.))
                    .text_color(rgb(color::MUTED))
                    .child("当 Chrome 在前台时反转滚轮，切到 VS Code 时恢复标准滚动。每个场景都会保存自己的滚轮和按键映射。"),
            )
            .child(
                div()
                    .mt(px(22.))
                    .flex()
                    .gap(px(8.))
                    .children([
                        ("01", "选择正在运行的应用"),
                        ("02", "调整滚轮与按键"),
                        ("03", "切回应用即可生效"),
                    ]
                    .into_iter()
                    .map(|(number, text)| {
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .px(px(11.))
                            .py(px(8.))
                            .rounded(px(10.))
                            .bg(rgb(color::SURFACE_SOFT))
                            .child(
                                div()
                                    .font_family(FONT_MONO)
                                    .text_size(px(10.))
                                    .text_color(rgb(color::MOSS))
                                    .child(number),
                            )
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(rgb(color::TEXT))
                                    .child(text),
                            )
                    })),
            )
            .child(
                div().mt(px(24.)).child(
                    div()
                        .id("empty-add-app")
                        .flex()
                        .items_center()
                        .gap(px(7.))
                        .h(px(40.))
                        .px(px(17.))
                        .rounded(px(11.))
                        .bg(rgb(color::LIME))
                        .text_color(rgb(color::INK))
                        .text_size(px(12.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .cursor_pointer()
                        .hover(|style| style.bg(rgb(color::LIME_HOVER)))
                        .on_click(cx.listener(|this, _, _, cx| this.open_app_picker(cx)))
                        .child(icon(ICON_PLUS, 15., color::INK))
                        .child("选择应用"),
                ),
            )
    }

    fn render_profile_card(
        &mut self,
        index: usize,
        profile: mouseloom_core::AppProfile,
        global: &MouseSettings,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let (tile_bg, tile_fg) = avatar_palette(index);
        let initial = profile
            .name
            .chars()
            .next()
            .map(|ch| ch.to_uppercase().collect::<String>())
            .unwrap_or_else(|| "•".to_owned());
        let summary = settings_summary(&profile.settings);
        let same_as_global = profile.settings == *global;
        let exe_text = profile.apps.join("  ·  ");
        let profile_id = profile.id.clone();
        let delete_copy = profile.clone();

        div()
            .flex()
            .items_center()
            .gap(px(13.))
            .rounded(px(18.))
            .bg(rgb(color::SURFACE))
            .border_1()
            .border_color(rgb(color::BORDER))
            .px(px(16.))
            .py(px(13.))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(44.))
                    .rounded(px(13.))
                    .bg(rgb(tile_bg))
                    .text_color(rgb(tile_fg))
                    .text_size(px(18.))
                    .font_weight(FontWeight::BOLD)
                    .child(initial),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(3.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(7.))
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(color::INK))
                                    .truncate()
                                    .child(profile.name.clone()),
                            )
                            .child(if same_as_global {
                                tag("与全局相同", color::MUTED, color::SURFACE_SOFT)
                                    .into_any_element()
                            } else {
                                tag("专属设置", color::MOSS, color::LIME_SOFT).into_any_element()
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .min_w_0()
                            .child(icon(ICON_TARGET, 12., color::FAINT))
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .font_family(FONT_MONO)
                                    .text_size(px(10.))
                                    .text_color(rgb(color::FAINT))
                                    .child(exe_text),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .truncate()
                            .text_size(px(10.8))
                            .text_color(rgb(color::MUTED))
                            .child(summary),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(6.))
                    .child(action_button(
                        ("profile-scroll", index),
                        "滚轮",
                        Some(ICON_SCROLL),
                        ButtonKind::Soft,
                        {
                            let id = profile_id.clone();
                            cx.listener(move |this, _, _, cx| this.edit_profile_scroll(&id, cx))
                        },
                    ))
                    .child(action_button(
                        ("profile-buttons", index),
                        "按键",
                        Some(ICON_BUTTONS),
                        ButtonKind::Soft,
                        {
                            let id = profile_id.clone();
                            cx.listener(move |this, _, _, cx| this.edit_profile_buttons(&id, cx))
                        },
                    ))
                    .child(icon_button(
                        ("profile-delete", index),
                        ui::ICON_TRASH,
                        ButtonKind::Danger,
                        cx.listener(move |this, _, _, cx| {
                            this.request_delete_profile(&delete_copy, cx)
                        }),
                    )),
            )
    }

    // ------------------------------------------------------------------
    // Settings page
    // ------------------------------------------------------------------

    fn render_settings(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let enabled = self.config.enabled;
        let autostart = self.autostart_enabled;
        let autostart_error = self.autostart_error.clone();
        let config_path = self.config_path.display().to_string();
        let engine_view = match &self.engine {
            EngineSlot::Running(_) => {
                div().child(tag("低级鼠标钩子运行中", color::MOSS, color::LIME_SOFT))
            }
            EngineSlot::Preview => div().child(tag(
                "预览模式 · 未安装钩子",
                color::WARNING,
                color::WARNING_SOFT,
            )),
            EngineSlot::Failed(_) => {
                div().child(tag("引擎启动失败", color::DANGER, color::DANGER_SOFT))
            }
        };
        let engine_failure = match &self.engine {
            EngineSlot::Failed(error) => Some(error.clone()),
            _ => None,
        };

        div()
            .flex()
            .flex_col()
            .gap(px(14.))
            // Startup ------------------------------------------------------
            .child(settings_panel(
                ICON_POWER,
                color::MOSS,
                color::LIME_SOFT,
                "启动",
                "让 Mouseloom 在你登录 Windows 后自动就绪。",
                vec![
                    setting_row(
                        "随 Windows 启动",
                        "登录后以最小化窗口启动，鼠标规则立即生效。",
                        switch(
                            ("autostart-switch", 0usize),
                            autostart,
                            cx.listener(|this, _, _, cx| this.toggle_autostart(cx)),
                        )
                        .into_any_element(),
                    )
                    .into_any_element(),
                    autostart_error
                        .map(|error| {
                            div()
                                .mt(px(2.))
                                .text_size(px(11.))
                                .line_height(px(18.))
                                .text_color(rgb(color::DANGER))
                                .child(error)
                                .into_any_element()
                        })
                        .unwrap_or_else(|| div().into_any_element()),
                ],
            ))
            // Engine -------------------------------------------------------
            .child(settings_panel(
                ICON_MOUSE,
                color::WARNING,
                color::ORANGE_SOFT,
                "鼠标引擎",
                "查看接管状态，找到配置文件，或暂停全部规则。",
                vec![
                    setting_row(
                        "鼠标接管",
                        "启用后接管滚轮、中键和两个侧键；可在右上角随时暂停。",
                        switch(
                            ("settings-engine-switch", 0usize),
                            enabled,
                            cx.listener(|this, _, _, cx| this.toggle_enabled(cx)),
                        )
                        .into_any_element(),
                    )
                    .into_any_element(),
                    div()
                        .flex()
                        .items_center()
                        .gap(px(7.))
                        .child(engine_view)
                        .when_some(engine_failure, |el, error| {
                            el.child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(px(10.8))
                                    .text_color(rgb(color::DANGER))
                                    .child(error),
                            )
                        })
                        .into_any_element(),
                    divider().into_any_element(),
                    div()
                        .flex()
                        .items_center()
                        .gap(px(16.))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(4.))
                                .flex_1()
                                .min_w_0()
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgb(color::TEXT))
                                        .child("配置文件"),
                                )
                                .child(
                                    div()
                                        .w_full()
                                        .truncate()
                                        .font_family(FONT_MONO)
                                        .text_size(px(10.))
                                        .text_color(rgb(color::MUTED))
                                        .child(config_path),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .line_height(px(17.))
                                        .text_color(rgb(color::FAINT))
                                        .child("保存为可读 JSON，每次修改都会原子写入。手动编辑后请重启应用。"),
                                ),
                        )
                        .child(action_button(
                            ("open-config-folder", 0usize),
                            "打开文件夹",
                            Some(ICON_FOLDER),
                            ButtonKind::Soft,
                            cx.listener(|this, _, _, cx| this.open_config_folder(cx)),
                        ))
                        .into_any_element(),
                ],
            ))
            // Reset --------------------------------------------------------
            .child(settings_panel(
                ICON_REFRESH,
                color::DANGER,
                color::DANGER_SOFT,
                "重置",
                "回到干净的起点。",
                vec![setting_row(
                    "恢复默认设置",
                    "清空所有应用场景，并把全局的滚轮与按键规则恢复出厂值。",
                    action_button(
                        ("reset-config", 0usize),
                        "恢复默认",
                        None,
                        ButtonKind::Danger,
                        cx.listener(|this, _, _, cx| this.request_reset_config(cx)),
                    )
                    .into_any_element(),
                )
                .into_any_element()],
            ))
            // About --------------------------------------------------------
            .child(self.render_about(cx))
    }

    fn render_about(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .rounded(px(RADIUS_CARD))
            .bg(rgb(color::SURFACE))
            .border_1()
            .border_color(rgb(color::BORDER))
            .px(px(22.))
            .py(px(18.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(42.))
                            .rounded(px(13.))
                            .bg(rgb(color::LIME))
                            .child(icon(ICON_MOUSE, 23., color::FOREST)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.))
                                    .child(
                                        div()
                                            .font_family(FONT_DISPLAY)
                                            .text_size(px(19.))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(color::INK))
                                            .child("Mouseloom"),
                                    )
                                    .child(tag("v0.1.0", color::MUTED, color::SURFACE_SOFT))
                                    .child(tag("MIT License", color::MOSS, color::LIME_SOFT)),
                            )
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(rgb(color::MUTED))
                                    .child("本地优先的 Windows 鼠标定制工具 · 用 Rust 与 GPUI 构建"),
                            ),
                    ),
            )
            .child(
                div()
                    .text_size(px(11.5))
                    .line_height(px(19.))
                    .text_color(rgb(color::MUTED))
                    .child("Mouseloom 是一个独立的开源项目，灵感来自 macOS 上的 LinearMouse；它不是 LinearMouse 的官方 Windows 版本。"),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(action_button(
                        ("about-linearmouse", 0usize),
                        "LinearMouse 的灵感",
                        Some(ui::ICON_EXTERNAL),
                        ButtonKind::Soft,
                        cx.listener(|this, _, _, cx| {
                            this.open_external_link("https://linearmouse.app", cx)
                        }),
                    ))
                    .child(action_button(
                        ("about-gpui", 0usize),
                        "GPUI 框架",
                        Some(ui::ICON_EXTERNAL),
                        ButtonKind::Soft,
                        cx.listener(|this, _, _, cx| {
                            this.open_external_link("https://gpui.rs", cx)
                        }),
                    )),
            )
    }

    // ------------------------------------------------------------------
    // Shared editing-context strip for Scroll and Buttons pages
    // ------------------------------------------------------------------

    fn render_context_strip(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let editing_id = self.editing_profile().map(|profile| profile.id.clone());
        let profiles: Vec<(String, String)> = self
            .config
            .profiles
            .iter()
            .map(|profile| (profile.id.clone(), profile.name.clone()))
            .collect();
        let is_profile = editing_id.is_some();

        let mut chips = div().flex().flex_wrap().items_center().gap(px(6.)).flex_1();
        let global_active = !is_profile;
        chips = chips.child(
            div()
                .id(("target-chip", 0usize))
                .flex()
                .items_center()
                .gap(px(6.))
                .h(px(31.))
                .px(px(11.))
                .rounded(px(9.))
                .text_size(px(11.5))
                .font_weight(FontWeight::MEDIUM)
                .cursor_pointer()
                .when(global_active, |el| {
                    el.bg(rgb(color::INK)).text_color(rgb(color::CREAM))
                })
                .when(!global_active, |el| {
                    el.bg(rgb(color::SURFACE_SOFT))
                        .text_color(rgb(color::MUTED))
                        .hover(|style| style.bg(rgb(0xE5E3DA)))
                })
                .on_click(
                    cx.listener(|this, _, _, cx| this.set_edit_target(EditTarget::Global, cx)),
                )
                .child(icon(
                    ICON_MOUSE,
                    13.,
                    if global_active {
                        color::LIME
                    } else {
                        color::MUTED
                    },
                ))
                .child("全局"),
        );
        for (index, (id, name)) in profiles.into_iter().enumerate() {
            let active = editing_id.as_deref() == Some(id.as_str());
            let target = EditTarget::Profile(id.clone());
            chips = chips.child(
                div()
                    .id(("target-chip", index + 1))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .h(px(31.))
                    .px(px(11.))
                    .rounded(px(9.))
                    .text_size(px(11.5))
                    .font_weight(FontWeight::MEDIUM)
                    .cursor_pointer()
                    .when(active, |el| {
                        el.bg(rgb(color::INK)).text_color(rgb(color::CREAM))
                    })
                    .when(!active, |el| {
                        el.bg(rgb(color::SURFACE_SOFT))
                            .text_color(rgb(color::MUTED))
                            .hover(|style| style.bg(rgb(0xE5E3DA)))
                    })
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.set_edit_target(target.clone(), cx)),
                    )
                    .child(icon(
                        ICON_LAYERS,
                        13.,
                        if active { color::LIME } else { color::MUTED },
                    ))
                    .child(name),
            );
        }

        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .rounded(px(15.))
            .bg(rgb(color::SURFACE))
            .border_1()
            .border_color(rgb(color::BORDER))
            .px(px(13.))
            .py(px(10.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(
                        div()
                            .flex_none()
                            .text_size(px(10.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(color::MUTED))
                            .child("正在配置"),
                    )
                    .child(chips),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .child(icon(ICON_INFO, 13., color::FAINT))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(rgb(color::MUTED))
                                    .child(if is_profile {
                                        "仅当这个应用位于前台时生效；其余时间继续使用全局设置。"
                                    } else {
                                        "全局设置是所有应用的默认手感。修改会立即生效并自动保存。"
                                    }),
                            ),
                    )
                    .when(is_profile, |el| {
                        el.child(
                            div()
                                .id("sync-global-settings")
                                .flex()
                                .flex_none()
                                .items_center()
                                .gap(px(5.))
                                .text_size(px(10.5))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(color::MUTED))
                                .cursor_pointer()
                                .hover(|style| style.text_color(rgb(color::INK)))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.sync_current_profile_with_global(cx)
                                }))
                                .child(icon(ICON_REFRESH, 12., color::MUTED))
                                .child("同步当前全局设置"),
                        )
                    }),
            )
    }
}

// ----------------------------------------------------------------------
// Free-standing visual helpers
// ----------------------------------------------------------------------

fn sidebar_section_label(label: &'static str, top_margin: gpui::Pixels) -> impl IntoElement {
    div()
        .mt(top_margin)
        .mb(px(8.))
        .px(px(11.))
        .text_size(px(10.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(color::SIDEBAR_MUTED))
        .child(label)
}

fn stat_shell() -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .h(px(154.))
        .rounded(px(RADIUS_CARD))
        .bg(rgb(color::SURFACE))
        .border_1()
        .border_color(rgb(color::BORDER))
        .px(px(17.))
        .py(px(15.))
}

fn big_stat(label: impl Into<SharedString>) -> impl IntoElement {
    div()
        .font_family(FONT_DISPLAY)
        .text_size(px(33.))
        .font_weight(FontWeight::BOLD)
        .line_height(px(37.))
        .text_color(rgb(color::INK))
        .child(label.into())
}

fn direction_tag(label: &'static str, reversed: bool) -> impl IntoElement {
    let text = format!("{label} {}", if reversed { "反转" } else { "标准" });
    tag(
        text,
        if reversed {
            color::WARNING
        } else {
            color::MUTED
        },
        if reversed {
            color::WARNING_SOFT
        } else {
            color::SURFACE_SOFT
        },
    )
}

fn scroll_direction_summary(settings: &MouseSettings) -> &'static str {
    match (
        settings.scrolling.reverse_vertical,
        settings.scrolling.reverse_horizontal,
    ) {
        (false, false) => "标准方向",
        (true, false) => "垂直已反转",
        (false, true) => "水平已反转",
        (true, true) => "双轴已反转",
    }
}

fn speed_mood(speed: f32) -> &'static str {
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

fn avatar_palette(index: usize) -> (u32, u32) {
    const PALETTES: [(u32, u32); 5] = [
        (color::LIME_SOFT, color::MOSS),
        (color::ORANGE_SOFT, color::WARNING),
        (0xE3EDF5, 0x3E678E),
        (0xEEE7F6, 0x6A4B8C),
        (0xE2F1EA, 0x30715A),
    ];
    PALETTES[index % PALETTES.len()]
}

fn panel_surface() -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(14.))
        .rounded(px(RADIUS_CARD))
        .bg(rgb(color::SURFACE))
        .border_1()
        .border_color(rgb(color::BORDER))
        .px(px(23.))
        .py(px(21.))
}

fn section_header(
    icon_data: &'static [u8],
    icon_color: u32,
    tile_color: u32,
    title: &'static str,
    subtitle: &'static str,
) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(12.))
        .child(icon_tile(icon_data, icon_color, tile_color, 38.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .text_size(px(14.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(color::INK))
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .line_height(px(17.))
                        .text_color(rgb(color::MUTED))
                        .child(subtitle),
                ),
        )
}

fn direction_row(title: &'static str, subtitle: &'static str, control: impl IntoElement) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.))
        .h(px(60.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(3.))
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(color::TEXT))
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(rgb(color::MUTED))
                        .child(subtitle),
                ),
        )
        .child(control)
}

fn mode_segment<F1, F2>(
    id_base: &'static str,
    selected_second: bool,
    label_first: &'static str,
    label_second: &'static str,
    on_first: F1,
    on_second: F2,
) -> Div
where
    F1: Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
    F2: Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
{
    div()
        .flex()
        .items_center()
        .gap(px(2.))
        .p(px(3.))
        .rounded(px(11.))
        .bg(rgb(color::SURFACE_SOFT))
        .child(mode_segment_button(
            (id_base, 0),
            label_first,
            !selected_second,
            on_first,
        ))
        .child(mode_segment_button(
            (id_base, 1),
            label_second,
            selected_second,
            on_second,
        ))
}

fn mode_segment_button<F>(
    id: (&'static str, usize),
    label: &'static str,
    selected: bool,
    on_click: F,
) -> Stateful<Div>
where
    F: Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
{
    let base = div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .w(px(88.))
        .h(px(33.))
        .rounded(px(8.))
        .text_size(px(11.5))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .on_click(on_click);
    if selected {
        base.bg(rgb(color::INK)).text_color(rgb(color::CREAM))
    } else {
        base.text_color(rgb(color::MUTED))
            .hover(|style| style.bg(rgb(color::SURFACE)))
    }
    .child(label)
}

fn step_button<I, F>(id: I, label: &'static str, on_click: F) -> Stateful<Div>
where
    I: Into<gpui::ElementId>,
    F: Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
{
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(34.))
        .rounded(px(10.))
        .border_1()
        .border_color(rgb(color::BORDER))
        .bg(rgb(color::SURFACE))
        .text_color(rgb(color::TEXT))
        .text_size(px(18.))
        .cursor_pointer()
        .hover(|style| style.bg(rgb(color::SURFACE_SOFT)))
        .on_click(on_click)
        .child(label)
}

fn button_mapping_row(
    source: ButtonSource,
    index: usize,
    action: ButtonAction,
    custom: bool,
    cx: &mut Context<MouseloomApp>,
) -> Div {
    let source_badge = match source {
        ButtonSource::Middle => "中",
        ButtonSource::Back => "后",
        ButtonSource::Forward => "前",
    };

    div()
        .flex()
        .items_center()
        .gap(px(11.))
        .min_h(px(74.))
        .py(px(8.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(11.))
                .w(px(176.))
                .flex_none()
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .size(px(38.))
                        .rounded(px(12.))
                        .bg(rgb(color::SURFACE_SOFT))
                        .text_color(rgb(color::MOSS))
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(source_badge),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            div()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(color::TEXT))
                                .child(source.label()),
                        )
                        .child(
                            div()
                                .text_size(px(10.))
                                .text_color(rgb(color::FAINT))
                                .child(source.hint()),
                        ),
                ),
        )
        .child(icon(ui::ICON_ARROW_RIGHT, 16., color::FAINT))
        .child(
            div()
                .id(("action-selector", index))
                .flex()
                .flex_1()
                .min_w_0()
                .items_center()
                .gap(px(10.))
                .h(px(54.))
                .px(px(13.))
                .rounded(px(12.))
                .border_1()
                .border_color(rgb(if custom { 0xBDD78E } else { color::BORDER }))
                .bg(rgb(if custom {
                    color::LIME_SOFT
                } else {
                    color::SURFACE_SOFT
                }))
                .cursor_pointer()
                .hover(|style| style.border_color(rgb(color::MOSS)))
                .on_click(cx.listener(move |this, _, _, cx| this.open_action_picker(source, cx)))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .gap(px(2.))
                        .child(
                            div()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(if custom { color::INK } else { color::MUTED }))
                                .child(action.label()),
                        )
                        .child(
                            div()
                                .w_full()
                                .truncate()
                                .text_size(px(10.))
                                .text_color(rgb(color::MUTED))
                                .child(action.hint()),
                        ),
                )
                .child(icon(ICON_CHEVRON_RIGHT, 16., color::MUTED)),
        )
}

fn info_note(text: impl Into<SharedString>, icon_data: &'static [u8]) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(9.))
        .rounded(px(14.))
        .bg(rgb(color::SURFACE))
        .border_1()
        .border_color(rgb(color::BORDER))
        .px(px(14.))
        .py(px(10.))
        .child(icon(icon_data, 15., color::MOSS))
        .child(
            div()
                .text_size(px(10.8))
                .line_height(px(18.))
                .text_color(rgb(color::MUTED))
                .child(text.into()),
        )
}

fn settings_panel(
    icon_data: &'static [u8],
    icon_color: u32,
    tile_color: u32,
    title: &'static str,
    subtitle: &'static str,
    children: Vec<AnyElement>,
) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .rounded(px(RADIUS_CARD))
        .bg(rgb(color::SURFACE))
        .border_1()
        .border_color(rgb(color::BORDER))
        .px(px(22.))
        .py(px(17.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(11.))
                .child(icon_tile(icon_data, icon_color, tile_color, 34.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            div()
                                .text_size(px(13.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(color::INK))
                                .child(title),
                        )
                        .child(
                            div()
                                .text_size(px(10.8))
                                .text_color(rgb(color::MUTED))
                                .child(subtitle),
                        ),
                ),
        )
        .children(children)
}

fn setting_row(title: &'static str, description: &'static str, action: AnyElement) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(18.))
        .py(px(2.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(3.))
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(color::TEXT))
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(10.8))
                        .line_height(px(17.))
                        .text_color(rgb(color::MUTED))
                        .child(description),
                ),
        )
        .child(action)
}
