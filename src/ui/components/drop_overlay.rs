use crate::ui::components::widgets::icon;
use crate::ui::theme::Palette;
use crate::ui::theme::adapter::{hex, hexa};
use gpui_kit::assets::IconName;
use gpui_kit::*;

pub fn render_drop_overlay(p: Palette) -> Div {
    div()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .bg(rgba(p.scrim))
        .child(
            div()
                .w(px(440.0))
                .px_7()
                .py_8()
                .rounded(px(16.0))
                .bg(hex(p.surface_raised))
                .border_2()
                .border_color(hex(p.accent))
                .flex()
                .flex_col()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .size(px(56.0))
                        .rounded_full()
                        .bg(hexa(p.accent, 0.14))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon(IconName::Download, p.accent_foreground, 28.0)),
                )
                .child(
                    div()
                        .text_size(px(20.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(hex(p.foreground))
                        .child("Cargar Documento"),
                )
                .child(
                    div()
                        .text_size(px(14.0))
                        .text_color(hex(p.secondary_foreground))
                        .text_center()
                        .child("Suelta tu archivo .md o .txt para comenzar la narración."),
                ),
        )
}
