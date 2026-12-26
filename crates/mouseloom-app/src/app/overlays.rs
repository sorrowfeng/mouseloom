//! Modal overlays: the action picker, running-app picker and the two
//! destructive confirmations. All are siblings of the main layout at the
//! window root, so they paint above every page without clipping.

use gpui::prelude::*;
use gpui::{
    AnyElement, Context, Div, ElementId, FontWeight, IntoElement, SharedString, Stateful, div, px,
    rgb, rgba,
};
use mouseloom_core::{ActionCategory, ButtonAction, ButtonSource};

use super::{Modal, MouseloomApp, friendly_app_name};
use crate::backend::RunningApp;
use crate::theme::{FONT_MONO, color};
use crate::ui::{
    ButtonKind, ICON_LAYERS, ICON_PLUS, ICON_TRASH, action_button, icon, icon_button, icon_tile,
};

pub(super) fn render_modal(app: &mut MouseloomApp, cx: &mut Context<MouseloomApp>) -> AnyElement {
    match app.modal.clone() {
        Modal::None => div().into_any_element(),
        Modal::ActionPicker(source) => render_action_picker(app, source, cx),
        Modal::AddApp => render_app_picker(app, cx),
        Modal::DeleteProfile { id, name } => confirm_dialog(
            "移除应用场景",
            format!("移除「{name}」场景？"),
            "这会删除该应用独立的滚轮与按键设置，之后它将使用全局设置。这个操作无法撤销。",
            "保留场景",
            "移除场景",
            ICON_TRASH,
            color::DANGER,
            color::DANGER_SOFT,
            ("confirm-delete", 0usize),
            move |this: &mut MouseloomApp, cx: &mut Context<MouseloomApp>| {
                this.confirm_delete_profile(&id, cx)
            },
            cx,
        ),
        Modal::ResetConfig => confirm_dialog(
            "重置全部配置",
            "恢复默认设置？",
            "所有应用场景将被清空，全局的滚轮方向、速度和按键映射将恢复默认。这个操作无法撤销。",
            "暂不重置",
            "清空并恢复默认",
            ICON_TRASH,
            color::DANGER,
            color::DANGER_SOFT,
            ("confirm-reset", 0usize),
            |this: &mut MouseloomApp, cx: &mut Context<MouseloomApp>| this.confirm_reset_config(cx),
            cx,
        ),
    }
}

fn overlay(panel: impl IntoElement, cx: &mut Context<MouseloomApp>) -> Div {
    div()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .occlude()
        .child(
            div()
                .id("modal-scrim")
                .absolute()
                .inset_0()
                .bg(rgba(0x07130EC8))
                .occlude()
                .on_click(cx.listener(|this, _, _, cx| this.close_modal(cx))),
        )
        .child(panel)
}

fn modal_panel() -> Div {
    div()
        .flex()
        .flex_col()
        .occlude()
        .rounded(px(22.))
        .bg(rgb(color::SURFACE))
        .border_1()
        .border_color(rgba(0xFFFFFF48))
        .shadow_lg()
}

// ----------------------------------------------------------------------
// Action picker
// ----------------------------------------------------------------------

fn render_action_picker(
    app: &mut MouseloomApp,
    source: ButtonSource,
    cx: &mut Context<MouseloomApp>,
) -> AnyElement {
    let current = app.current_settings().buttons.get(source);
    let target = app.editing_name();
    let mut groups: Vec<AnyElement> = Vec::new();
    let mut choice_index = 0usize;

    for category in ActionCategory::ALL {
        let actions: Vec<ButtonAction> = ButtonAction::ALL
            .into_iter()
            .filter(|action| action.category() == category)
            .collect();
        let mut grid = div().flex().flex_col().gap(px(6.));
        for chunk in actions.chunks(5) {
            let mut row = div().flex().items_center().gap(px(8.));
            for action in chunk {
                let index = choice_index;
                choice_index += 1;
                row = row.child(action_choice(index, *action, current, source, cx));
            }
            grid = grid.child(row);
        }
        groups.push(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(
                    div()
                        .text_size(px(10.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(color::MUTED))
                        .child(category.label()),
                )
                .child(grid)
                .into_any_element(),
        );
    }

    let panel = modal_panel()
        .w(px(924.))
        .px(px(24.))
        .py(px(21.))
        .child(
            div()
                .flex()
                .items_start()
                .justify_between()
                .gap(px(16.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(3.))
                        .child(
                            div()
                                .text_size(px(10.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(color::MOSS))
                                .child(format!("按键映射 · 正在配置 {target}")),
                        )
                        .child(
                            div()
                                .text_size(px(21.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(color::INK))
                                .line_height(px(28.))
                                .child(format!("为「{}」选择动作", source.label())),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(color::MUTED))
                                .child("点击任意动作即可应用；再次打开可以随时更换。"),
                        ),
                )
                .child(icon_button(
                    ("modal-close", 0usize),
                    crate::ui::ICON_CLOSE,
                    ButtonKind::Ghost,
                    cx.listener(|this, _, _, cx| this.close_modal(cx)),
                )),
        )
        .child(
            div()
                .id("action-grid-scroll")
                .mt(px(13.))
                .flex()
                .flex_col()
                .gap(px(10.))
                .max_h(px(560.))
                .overflow_y_scroll()
                .children(groups),
        );

    overlay(panel, cx).into_any_element()
}

fn action_choice(
    index: usize,
    action: ButtonAction,
    current: ButtonAction,
    source: ButtonSource,
    cx: &mut Context<MouseloomApp>,
) -> Stateful<Div> {
    let selected = action == current;
    div()
        .id(("action-choice", index))
        .flex()
        .items_center()
        .gap(px(7.))
        .w(px(168.))
        .h(px(54.))
        .px(px(11.))
        .rounded(px(11.))
        .border_1()
        .border_color(rgb(if selected { 0xBDD78E } else { color::BORDER }))
        .bg(rgb(if selected {
            color::LIME_SOFT
        } else {
            color::SURFACE
        }))
        .cursor_pointer()
        .hover(move |style| {
            style
                .bg(rgb(if selected {
                    color::LIME_SOFT
                } else {
                    color::SURFACE_SOFT
                }))
                .border_color(rgb(if selected {
                    0xBDD78E
                } else {
                    color::BORDER_STRONG
                }))
        })
        .on_click(cx.listener(move |this, _, _, cx| this.choose_action(source, action, cx)))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .whitespace_nowrap()
                        .text_size(px(12.5))
                        .font_weight(if selected {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::MEDIUM
                        })
                        .text_color(rgb(if selected { color::INK } else { color::TEXT }))
                        .child(action.label()),
                )
                .child(
                    div()
                        .truncate()
                        .text_size(px(9.8))
                        .text_color(rgb(color::MUTED))
                        .child(picker_hint(action)),
                ),
        )
        .when(selected, |el| {
            el.child(icon(crate::ui::ICON_CHECK, 14., color::MOSS))
        })
}

fn picker_hint(action: ButtonAction) -> &'static str {
    match action {
        ButtonAction::Default => "原始功能，不拦截",
        ButtonAction::Disabled => "禁用，不发送事件",
        ButtonAction::LeftClick => "发送左键事件",
        ButtonAction::RightClick => "发送右键事件",
        ButtonAction::MiddleClick => "发送中键事件",
        ButtonAction::Back => "X1 后退键",
        ButtonAction::Forward => "X2 前进键",
        _ => action.hint(),
    }
}

// ----------------------------------------------------------------------
// Running-app picker
// ----------------------------------------------------------------------

fn render_app_picker(app: &mut MouseloomApp, cx: &mut Context<MouseloomApp>) -> AnyElement {
    let available: Vec<RunningApp> = app
        .running_apps
        .iter()
        .filter(|running| {
            !app.config
                .profiles
                .iter()
                .any(|profile| profile.apps.iter().any(|app| app == &running.exe))
        })
        .cloned()
        .collect();

    let list: AnyElement = if available.is_empty() {
        div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .py(px(34.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(54.))
                    .rounded(px(17.))
                    .bg(rgb(color::SURFACE_SOFT))
                    .child(icon(ICON_LAYERS, 24., color::FAINT)),
            )
            .child(
                div()
                    .mt(px(13.))
                    .text_size(px(14.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(color::TEXT))
                    .child("没有其他可添加的应用"),
            )
            .child(
                div()
                    .mt(px(5.))
                    .text_size(px(11.))
                    .line_height(px(18.))
                    .text_center()
                    .max_w(px(360.))
                    .text_color(rgb(color::MUTED))
                    .child("先打开想定制的应用，再回到这里选择它。已添加过的应用不会重复出现。"),
            )
            .into_any_element()
    } else {
        div()
            .id("app-picker-scroll")
            .flex()
            .flex_col()
            .gap(px(6.))
            .max_h(px(414.))
            .overflow_y_scroll()
            .children(
                available
                    .iter()
                    .enumerate()
                    .map(|(index, running)| app_choice(index, running, cx)),
            )
            .into_any_element()
    };

    let panel = modal_panel()
        .w(px(624.))
        .px(px(24.))
        .py(px(21.))
        .child(
            div()
                .flex()
                .items_start()
                .justify_between()
                .gap(px(16.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(3.))
                        .child(
                            div()
                                .text_size(px(10.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(color::MOSS))
                                .child("应用场景"),
                        )
                        .child(
                            div()
                                .text_size(px(21.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(color::INK))
                                .line_height(px(28.))
                                .child("选择要定制的应用"),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .line_height(px(18.))
                                .text_color(rgb(color::MUTED))
                                .child("为它复制一份当前全局设置，之后可以独立调整滚轮与按键。"),
                        ),
                )
                .child(icon_button(
                    ("modal-close", 0usize),
                    crate::ui::ICON_CLOSE,
                    ButtonKind::Ghost,
                    cx.listener(|this, _, _, cx| this.close_modal(cx)),
                )),
        )
        .child(div().mt(px(14.)).child(list))
        .child(
            div()
                .mt(px(13.))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(14.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(icon(crate::ui::ICON_SHIELD, 14., color::MOSS))
                        .child(
                            div()
                                .text_size(px(10.3))
                                .line_height(px(17.))
                                .text_color(rgb(color::MUTED))
                                .child("仅读取本机窗口列表 · 不联网查询应用信息"),
                        ),
                )
                .child(action_button(
                    ("app-picker-cancel", 0usize),
                    "取消",
                    None,
                    ButtonKind::Soft,
                    cx.listener(|this, _, _, cx| this.close_modal(cx)),
                )),
        );

    overlay(panel, cx).into_any_element()
}

fn app_choice(index: usize, running: &RunningApp, cx: &mut Context<MouseloomApp>) -> Stateful<Div> {
    let name = friendly_app_name(&running.exe);
    let initial = name
        .chars()
        .next()
        .map(|ch| ch.to_uppercase().collect::<String>())
        .unwrap_or_else(|| "•".to_owned());
    let (tile_bg, tile_fg) = match index % 5 {
        0 => (color::LIME_SOFT, color::MOSS),
        1 => (color::ORANGE_SOFT, color::WARNING),
        2 => (0xE3EDF5, 0x3E678E),
        3 => (0xEEE7F6, 0x6A4B8C),
        _ => (0xE2F1EA, 0x30715A),
    };
    let selected = running.clone();

    div()
        .id(("app-choice", index))
        .flex()
        .items_center()
        .gap(px(11.))
        .h(px(60.))
        .px(px(11.))
        .rounded(px(12.))
        .border_1()
        .border_color(rgb(color::BORDER))
        .bg(rgb(color::SURFACE))
        .cursor_pointer()
        .hover(|style| {
            style
                .bg(rgb(color::SURFACE_SOFT))
                .border_color(rgb(color::BORDER_STRONG))
        })
        .on_click(cx.listener(move |this, _, _, cx| this.add_profile_for(&selected, cx)))
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(36.))
                .rounded(px(11.))
                .bg(rgb(tile_bg))
                .text_color(rgb(tile_fg))
                .text_size(px(15.))
                .font_weight(FontWeight::BOLD)
                .child(initial),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .flex_none()
                .w(px(147.))
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(color::INK))
                        .truncate()
                        .child(name),
                )
                .child(
                    div()
                        .font_family(FONT_MONO)
                        .text_size(px(10.))
                        .text_color(rgb(color::FAINT))
                        .truncate()
                        .child(running.exe.clone()),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_right()
                .text_size(px(10.5))
                .text_color(rgb(color::MUTED))
                .child(running.title.clone()),
        )
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(28.))
                .rounded(px(9.))
                .bg(rgb(color::SURFACE_SOFT))
                .child(icon(ICON_PLUS, 14., color::MOSS)),
        )
}

// ----------------------------------------------------------------------
// Destructive confirmations
// ----------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn confirm_dialog<F>(
    eyebrow: &'static str,
    title: impl Into<SharedString>,
    description: &'static str,
    cancel_label: &'static str,
    confirm_label: &'static str,
    icon_data: &'static [u8],
    icon_color: u32,
    tile_color: u32,
    confirm_id: impl Into<ElementId>,
    on_confirm: F,
    cx: &mut Context<MouseloomApp>,
) -> AnyElement
where
    F: Fn(&mut MouseloomApp, &mut Context<MouseloomApp>) + 'static,
{
    let panel = modal_panel()
        .w(px(438.))
        .px(px(25.))
        .py(px(23.))
        .child(icon_tile(icon_data, icon_color, tile_color, 40.))
        .child(
            div()
                .mt(px(15.))
                .text_size(px(10.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(color::MUTED))
                .child(eyebrow),
        )
        .child(
            div()
                .mt(px(5.))
                .text_size(px(20.))
                .font_weight(FontWeight::SEMIBOLD)
                .line_height(px(28.))
                .text_color(rgb(color::INK))
                .child(title.into()),
        )
        .child(
            div()
                .mt(px(8.))
                .text_size(px(12.))
                .line_height(px(21.))
                .text_color(rgb(color::MUTED))
                .child(description),
        )
        .child(
            div()
                .mt(px(20.))
                .flex()
                .items_center()
                .justify_end()
                .gap(px(8.))
                .child(action_button(
                    ("confirm-cancel", 0usize),
                    cancel_label,
                    None,
                    ButtonKind::Soft,
                    cx.listener(|this, _, _, cx| this.close_modal(cx)),
                ))
                .child(action_button(
                    confirm_id,
                    confirm_label,
                    None,
                    ButtonKind::Danger,
                    cx.listener(move |this, _, _, cx| on_confirm(this, cx)),
                )),
        );

    overlay(panel, cx).into_any_element()
}
