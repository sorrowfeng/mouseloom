use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::*;
use gpui_kit::*;
use mouseloom_core::{ButtonAction, ButtonSource, MouseSettings};

use crate::app::{MouseloomApp, Page};
use crate::ui;

impl MouseloomApp {
    pub(crate) fn render_buttons(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.theme().clone();
        let settings = self.current_settings().clone();
        let is_profile = self.editing_is_profile();
        let target_name = self.editing_name();
        let trailing = ui::pill(
            if is_profile {
                format!("仅 {target_name} 生效")
            } else {
                "所有应用的默认".to_owned()
            },
            theme.primary,
        );

        let mapping_card = ui::card(&theme).p(px(22.)).child(
            v_flex()
                .gap(px(12.))
                .child(ui::section_heading(
                    &theme,
                    IconName::MousePointerClick,
                    theme.primary,
                    "按键映射",
                    "把中键与两个侧键，变成你更常用的动作。左键和右键永远不会被接管。",
                ))
                .child(ui::divider(&theme))
                .children(mapping_rows(&theme, &settings, cx)),
        );

        let recipes = ui::card(&theme).p(px(14.)).child(
            h_flex()
                .gap_2()
                .items_center()
                .flex_wrap()
                .child(
                    h_flex()
                        .gap(px(6.))
                        .items_center()
                        .mr(px(4.))
                        .child(
                            Icon::new(IconName::Sparkles)
                                .size(px(16.))
                                .text_color(theme.chart_2),
                        )
                        .child(div().text_sm().font_medium().child("常用配方")),
                )
                .child(recipe_button(
                    "buttons-recipe-middle",
                    "中键 → 粘贴",
                    ButtonSource::Middle,
                    ButtonAction::Paste,
                    cx,
                ))
                .child(recipe_button(
                    "buttons-recipe-back",
                    "后退键 → 复制",
                    ButtonSource::Back,
                    ButtonAction::Copy,
                    cx,
                ))
                .child(recipe_button(
                    "buttons-recipe-forward",
                    "前进键 → 播放 / 暂停",
                    ButtonSource::Forward,
                    ButtonAction::PlayPause,
                    cx,
                )),
        );

        let note = ui::note(
            &theme,
            IconName::Info,
            if is_profile {
                "映射会立即保存，并仅在该应用位于前台时生效。鼠标类动作会完整跟踪按下与抬起，避免卡键。"
            } else {
                "映射在按下时触发。鼠标类动作会同步跟踪按住和抬起；快捷键类动作只触发一次并使用标准虚拟键。"
            },
        );

        v_flex()
            .id("mouseloom-buttons-page")
            .size_full()
            .overflow_y_scroll()
            .p(px(28.))
            .gap(px(20.))
            .children(super::banners(self, &theme, cx))
            .child(ui::page_header(
                &theme,
                Page::Buttons.eyebrow(),
                Page::Buttons.headline(),
                Page::Buttons.description(),
                trailing,
            ))
            .child(super::context_bar(self, &theme, cx))
            .child(mapping_card)
            .child(recipes)
            .child(note)
            .into_any_element()
    }
}

fn mapping_rows(
    theme: &Theme,
    settings: &MouseSettings,
    cx: &mut Context<MouseloomApp>,
) -> Vec<AnyElement> {
    let mut rows = Vec::new();
    for (index, source) in ButtonSource::ALL.into_iter().enumerate() {
        let action = settings.buttons.get(source);
        let custom = action != ButtonAction::Default;
        let color = match source {
            ButtonSource::Middle => theme.primary,
            ButtonSource::Back => theme.chart_2,
            ButtonSource::Forward => theme.chart_3,
        };
        let icon = match source {
            ButtonSource::Middle => IconName::Mouse,
            ButtonSource::Back => IconName::ArrowLeft,
            ButtonSource::Forward => IconName::ArrowRight,
        };
        let selector_bg = if custom {
            theme.primary.opacity(0.10)
        } else {
            theme.muted
        };
        let selector_border = if custom {
            theme.primary.opacity(0.50)
        } else {
            theme.border
        };
        let hover_bg = theme.accent;
        let hover_border = theme.primary.opacity(0.55);
        let action_color = if custom {
            theme.foreground
        } else {
            theme.muted_foreground
        };

        rows.push(
            h_flex()
                .gap_3()
                .items_center()
                .py(px(10.))
                .child(
                    h_flex()
                        .gap_3()
                        .items_center()
                        .w(px(202.))
                        .flex_shrink_0()
                        .child(ui::icon_bubble(icon, color))
                        .child(
                            v_flex()
                                .gap(px(2.))
                                .child(
                                    div()
                                        .text_sm()
                                        .font_medium()
                                        .text_color(theme.foreground)
                                        .child(source.label()),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child(source.hint()),
                                ),
                        ),
                )
                .child(
                    Icon::new(IconName::ArrowRight)
                        .size(px(17.))
                        .text_color(theme.muted_foreground.opacity(0.6)),
                )
                .child(
                    h_flex()
                        .id(("mouseloom-action-selector", index))
                        .flex_1()
                        .min_w(px(0.))
                        .gap_3()
                        .items_center()
                        .justify_between()
                        .h(px(58.))
                        .px(px(14.))
                        .rounded(theme.radius)
                        .border_1()
                        .border_color(selector_border)
                        .bg(selector_bg)
                        .cursor_pointer()
                        .hover(move |style| style.bg(hover_bg).border_color(hover_border))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_action_picker(source, window, cx)
                        }))
                        .child(
                            v_flex()
                                .gap(px(2.))
                                .flex_1()
                                .min_w(px(0.))
                                .child(
                                    div()
                                        .text_sm()
                                        .font_medium()
                                        .text_color(action_color)
                                        .child(action.label()),
                                )
                                .child(
                                    div()
                                        .truncate()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child(action.hint()),
                                ),
                        )
                        .child(
                            Icon::new(IconName::ChevronRight)
                                .size(px(16.))
                                .text_color(theme.muted_foreground),
                        ),
                )
                .into_any_element(),
        );
        if index + 1 < ButtonSource::ALL.len() {
            rows.push(ui::divider(theme).into_any_element());
        }
    }
    rows
}

fn recipe_button(
    id: &'static str,
    label: &'static str,
    source: ButtonSource,
    action: ButtonAction,
    cx: &mut Context<MouseloomApp>,
) -> Button {
    Button::new(id)
        .outline()
        .small()
        .label(label)
        .on_click(cx.listener(move |this, _, window, cx| {
            this.choose_action(source, action, cx);
            window.push_notification(
                format!("{} 已映射为 {}", source.short_label(), action.label()),
                cx,
            );
        }))
}
