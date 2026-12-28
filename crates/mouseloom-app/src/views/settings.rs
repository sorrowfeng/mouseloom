use gpui_kit::assets::IconName;
use gpui_kit::component::*;
use gpui_kit::component::{
    button::{Button, ButtonVariants},
    switch::Switch,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::{EngineSlot, MouseloomApp, Page};
use crate::icons::AppIcon;
use crate::ui;

impl MouseloomApp {
    pub(crate) fn render_settings(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.theme().clone();
        let autostart_error = self.autostart_error.clone();
        let config_path = self.config_path.display().to_string();
        let failures = match &self.engine {
            EngineSlot::Failed(error) => Some(error.clone()),
            _ => None,
        };

        let appearance = ui::card(&theme).flex_1().min_w(px(0.)).p(px(20.)).child(
            v_flex()
                .gap(px(12.))
                .child(ui::section_heading(
                    &theme,
                    IconName::Sun,
                    theme.chart_2,
                    "外观",
                    "暖纸与墨色，跟随 Still 风格的明暗主题。",
                ))
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(
                            Button::new("settings-light-mode")
                                .icon(IconName::Sun)
                                .label("浅色")
                                .when(!self.dark, |button| button.primary())
                                .when(self.dark, |button| button.outline())
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.set_dark(false, window, cx)
                                })),
                        )
                        .child(
                            Button::new("settings-dark-mode")
                                .icon(IconName::Moon)
                                .label("深色")
                                .when(self.dark, |button| button.primary())
                                .when(!self.dark, |button| button.outline())
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.set_dark(true, window, cx)
                                })),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child("Ctrl+Shift+T 快速切换"),
                        ),
                ),
        );

        let startup = ui::card(&theme).flex_1().min_w(px(0.)).p(px(20.)).child(
            v_flex()
                .gap(px(12.))
                .child(ui::section_heading(
                    &theme,
                    IconName::Power,
                    theme.primary,
                    "启动",
                    "登录 Windows 后自动就绪，不打扰你的桌面。",
                ))
                .child(
                    h_flex()
                        .items_center()
                        .justify_between()
                        .gap_4()
                        .child(
                            v_flex()
                                .gap_1()
                                .flex_1()
                                .min_w(px(0.))
                                .child(div().text_sm().font_medium().child("随 Windows 启动"))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child("登录后隐藏到任务栏通知区域，鼠标规则立即生效。"),
                                ),
                        )
                        .child(
                            Switch::new("settings-autostart")
                                .small()
                                .checked(self.autostart_enabled)
                                .accessibility_label("随 Windows 启动")
                                .on_change(cx.listener(|this, checked, window, cx| {
                                    if this.autostart_enabled != *checked {
                                        this.toggle_autostart(window, cx);
                                    }
                                })),
                        ),
                )
                .when_some(autostart_error, |this, error| {
                    this.child(
                        div()
                            .text_xs()
                            .line_height(px(18.))
                            .text_color(theme.danger)
                            .child(error),
                    )
                }),
        );

        let engine = ui::card(&theme).p(px(22.)).child(
            v_flex()
                .gap(px(14.))
                .child(
                    h_flex()
                        .items_center()
                        .justify_between()
                        .gap_4()
                        .child(v_flex().flex_1().min_w(px(0.)).child(ui::section_heading(
                            &theme,
                            AppIcon::Mouse,
                            theme.chart_1,
                            "鼠标引擎",
                            "接管滚轮、中键与两个侧键；规则修改会即时热更新。",
                        )))
                        .child(
                            h_flex()
                                .gap_3()
                                .items_center()
                                .child(engine_status_pill(&self.engine, &theme))
                                .child(
                                    h_flex()
                                        .gap_2()
                                        .items_center()
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(theme.muted_foreground)
                                                .child("启用规则"),
                                        )
                                        .child(
                                            Switch::new("settings-master-switch")
                                                .small()
                                                .checked(self.config.enabled)
                                                .accessibility_label("启用鼠标规则")
                                                .on_change(cx.listener(|this, checked, _, cx| {
                                                    this.set_enabled(*checked, cx)
                                                })),
                                        ),
                                ),
                        ),
                )
                .when_some(failures, |this, error| {
                    this.child(div().text_xs().text_color(theme.danger).child(error))
                })
                .child(ui::divider(&theme))
                .child(
                    h_flex()
                        .items_center()
                        .justify_between()
                        .gap_4()
                        .child(
                            v_flex()
                                .gap(px(3.))
                                .flex_1()
                                .min_w(px(0.))
                                .child(div().text_sm().font_medium().child("配置文件"))
                                .child(
                                    div()
                                        .truncate()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child(config_path),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child("可读 JSON，原子保存；手动编辑后请重启应用。"),
                                ),
                        )
                        .child(
                            Button::new("settings-open-config-folder")
                                .outline()
                                .small()
                                .icon(IconName::FolderOpen)
                                .label("打开文件夹")
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.open_config_folder(cx)),
                                ),
                        ),
                ),
        );

        let reset = ui::card(&theme).flex_1().min_w(px(0.)).p(px(20.)).child(
            v_flex()
                .gap(px(10.))
                .child(ui::section_heading(
                    &theme,
                    IconName::RotateCw,
                    theme.danger,
                    "重新开始",
                    "回到干净的起点。",
                ))
                .child(
                    div()
                        .text_xs()
                        .line_height(px(19.))
                        .text_color(theme.muted_foreground)
                        .child("清空所有应用场景，并把全局的滚轮与按键规则恢复出厂值。"),
                )
                .child(
                    h_flex().pt(px(2.)).child(
                        Button::new("settings-reset")
                            .danger()
                            .outline()
                            .small()
                            .icon(IconName::RotateCw)
                            .label("恢复默认设置")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_reset_dialog(window, cx)
                            })),
                    ),
                ),
        );

        let about = ui::card(&theme)
            .flex_1()
            .min_w(px(0.))
            .p(px(20.))
            .child(
                h_flex()
                    .gap_3()
                    .items_start()
                    .child(
                        div()
                            .size(px(46.))
                            .flex_shrink_0()
                            .rounded(px(14.))
                            .bg(theme.primary)
                            .text_color(theme.primary_foreground)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(Icon::new(AppIcon::Mouse).size(px(24.))),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(0.))
                            .gap_1()
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .flex_wrap()
                                    .child(
                                        div()
                                            .text_size(px(19.))
                                            .font_semibold()
                                            .child("Mouseloom"),
                                    )
                                    .child(ui::pill(
                                        format!("v{}", env!("CARGO_PKG_VERSION")),
                                        theme.muted_foreground,
                                    ))
                                    .child(ui::pill("GPUI Kit 1.0", theme.primary)),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .line_height(px(19.))
                                    .text_color(theme.muted_foreground)
                                    .child("本地优先的 Windows 鼠标定制工具。界面以 still-gpui 为参考，使用 GPUI Kit 与 Rust 构建。"),
                            )
                            .child(
                                h_flex()
                                    .gap_1()
                                    .items_center()
                                    .flex_wrap()
                                    .pt(px(3.))
                                    .child(
                                        Button::new("about-gpui-kit")
                                            .ghost()
                                            .xsmall()
                                            .icon(IconName::ExternalLink)
                                            .label("GPUI Kit")
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.open_external_link(
                                                    "https://gpui-kit.com",
                                                    window,
                                                    cx,
                                                )
                                            })),
                                    )
                                    .child(
                                        Button::new("about-still")
                                            .ghost()
                                            .xsmall()
                                            .icon(IconName::ExternalLink)
                                            .label("still-gpui")
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.open_external_link(
                                                    "https://github.com/sorrowfeng/still-gpui",
                                                    window,
                                                    cx,
                                                )
                                            })),
                                    )
                                    .child(
                                        Button::new("about-linearmouse")
                                            .ghost()
                                            .xsmall()
                                            .icon(IconName::ExternalLink)
                                            .label("LinearMouse")
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.open_external_link(
                                                    "https://linearmouse.app",
                                                    window,
                                                    cx,
                                                )
                                            })),
                                    ),
                            ),
                    ),
            );

        v_flex()
            .id("mouseloom-settings-page")
            .size_full()
            .overflow_y_scroll()
            .p(px(28.))
            .gap(px(20.))
            .children(super::banners(self, &theme, cx))
            .child(ui::page_header(
                &theme,
                Page::Settings.eyebrow(),
                Page::Settings.headline(),
                Page::Settings.description(),
                ui::pill("更改即时生效", theme.primary),
            ))
            .child(
                h_flex()
                    .gap_4()
                    .items_stretch()
                    .child(appearance)
                    .child(startup),
            )
            .child(engine)
            .child(h_flex().gap_4().items_stretch().child(reset).child(about))
            .into_any_element()
    }
}

fn engine_status_pill(engine: &EngineSlot, theme: &Theme) -> Div {
    match engine {
        EngineSlot::Running(_) => ui::pill("低级鼠标钩子运行中", theme.primary),
        EngineSlot::Preview => ui::pill("预览模式 · 未安装钩子", theme.warning),
        EngineSlot::Failed(_) => ui::pill("引擎启动失败", theme.danger),
    }
}
