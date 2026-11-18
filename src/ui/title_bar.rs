use crate::theme::Palette;
use crate::theme::adapter::hex;
use crate::ui::app::WinTtsApp;
use crate::ui::widgets::icon;
use gpui_kit::assets::IconName;
use gpui_kit::component::TitleBar;
use gpui_kit::*;
use std::sync::Arc;

pub fn render_title_bar(
    app_icon: &Arc<gpui::Image>,
    p: Palette,
    cx: &mut Context<WinTtsApp>,
) -> impl IntoElement {
    TitleBar::new()
        .h(px(46.0))
        .bg(hex(p.background))
        .border_b_1()
        .border_color(hex(p.border_subtle))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_2p5()
                .pl_1()
                .child(img(app_icon.clone()).size(px(20.0)))
                .child(
                    div()
                        .text_size(px(14.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(hex(p.foreground))
                        .child("WinTTS"),
                )
                .child(
                    div()
                        .text_size(px(13.0))
                        .text_color(hex(p.secondary_foreground))
                        .child("· Local Speech & Neural Reader"),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_1()
                .pr_2()
                .child(
                    div()
                        .id("titlebar-settings")
                        .w(px(36.0))
                        .h(px(30.0))
                        .rounded(px(6.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(move |s| s.bg(hex(p.surface_hover)))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_settings(window, cx);
                        }))
                        .child(icon(IconName::Settings, p.secondary_foreground, 15.0)),
                )
                .child(
                    div()
                        .id("titlebar-about")
                        .w(px(36.0))
                        .h(px(30.0))
                        .rounded(px(6.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(move |s| s.bg(hex(p.surface_hover)))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_about(window, cx);
                        }))
                        .child(icon(IconName::Info, p.secondary_foreground, 15.0)),
                )
                .child(div().w(px(1.0)).h(px(16.0)).mx_1().bg(hex(p.border_subtle))),
        )
}
