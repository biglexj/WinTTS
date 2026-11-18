use crate::services::dialog::open_external_url;
use crate::theme::{Palette, palette_version};
use crate::theme::adapter::hex;
use crate::ui::app::WinTtsApp;
use crate::ui::widgets::{base_button, icon, pill, primary_button};
use gpui_kit::assets::IconName;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use std::sync::Arc;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
const DONATIONS_URL: &str = "https://www.biglexj.com/donaciones";
const COFFEE_URL: &str = "https://buymeacoffee.com/biglexj";
const GITHUB_URL: &str = "https://github.com/biglexj";
const ISSUES_URL: &str = "https://github.com/biglexj/WinTTS/issues";

pub fn render_about_modal(
    app_icon: &Arc<Image>,
    piper_active: bool,
    p: Palette,
    cx: &mut Context<WinTtsApp>,
) -> Stateful<Div> {
    div()
        .id("about-scrim")
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .p_5()
        .bg(rgba(p.scrim))
        .on_click(cx.listener(|this, _, _, cx| {
            this.is_about_open = false;
            cx.notify();
        }))
        .child(
            div()
                .id("about-card")
                .w(px(540.0))
                .max_w_full()
                .rounded(px(16.0))
                .bg(hex(p.surface_raised))
                .border_1()
                .border_color(hex(p.border_subtle))
                .overflow_hidden()
                .p_6()
                .flex()
                .flex_col()
                .gap_4()
                .on_click(|_, _, cx| cx.stop_propagation())
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_3()
                                .child(img(app_icon.clone()).size(px(42.0)))
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_0p5()
                                        .child(
                                            div()
                                                .text_size(px(20.0))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(hex(p.foreground))
                                                .child("WinTTS"),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(13.0))
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(hex(p.accent_foreground))
                                                .child(format!("v{APP_VERSION} · Local Speech")),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .id("about-close-x")
                                .size(px(32.0))
                                .rounded(px(8.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(move |s| s.bg(hex(p.surface_raised_hover)))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.is_about_open = false;
                                    cx.notify();
                                }))
                                .child(icon(IconName::X, p.secondary_foreground, 16.0)),
                        ),
                )
                .child(
                    div()
                        .text_size(px(13.5))
                        .text_color(hex(p.foreground))
                        .child("Lector de síntesis de voz 100 % local y privado. Preprocesa Markdown, permite omitir fragmentos en lectura y exporta narraciones en WAV y MP3."),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap_2()
                        .child(pill("Rust + GPUI", p.accent_foreground, p))
                        .child(pill("100% Privado Offline", p.accent_foreground, p))
                        .child(pill(format!("Aurora {}", palette_version()), p.secondary_foreground, p))
                        .when(piper_active, |d| d.child(pill("Piper Neural Ready", p.piper_accent, p))),
                )
                .child(div().h(px(1.0)).w_full().bg(hex(p.border_subtle)))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .text_size(px(13.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(hex(p.foreground))
                                .child("Autoría y licencia"),
                        )
                        .child(
                            div()
                                .text_size(px(13.0))
                                .text_color(hex(p.secondary_foreground))
                                .child("Desarrollado por biglexj (2026) · Licencia MIT · Código Abierto"),
                        )
                        .child(
                            div()
                                .text_size(px(13.0))
                                .text_color(hex(p.secondary_foreground))
                                .child("Gracias por usar WinTTS. Si te resulta útil en tu flujo diario, puedes apoyar su desarrollo continuo."),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .gap_2()
                                .child(
                                    primary_button(
                                        "about-donate",
                                        "Donaciones Oficiales",
                                        Some(IconName::Heart),
                                        false,
                                        p,
                                    )
                                    .w_0()
                                    .min_w_0()
                                    .flex_1()
                                    .h(px(38.0))
                                    .text_size(px(13.0))
                                    .on_click(|_, _, _| open_external_url(DONATIONS_URL)),
                                )
                                .child(
                                    base_button(
                                        "about-coffee",
                                        "Buy Me a Coffee",
                                        Some(IconName::Coffee),
                                        false,
                                        p,
                                    )
                                    .w_0()
                                    .min_w_0()
                                    .flex_1()
                                    .h(px(38.0))
                                    .on_click(|_, _, _| open_external_url(COFFEE_URL)),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .gap_2()
                                .child(
                                    base_button(
                                        "about-github",
                                        "Perfil de GitHub",
                                        Some(IconName::Github),
                                        false,
                                        p,
                                    )
                                    .w_0()
                                    .min_w_0()
                                    .flex_1()
                                    .h(px(38.0))
                                    .on_click(|_, _, _| open_external_url(GITHUB_URL)),
                                )
                                .child(
                                    base_button(
                                        "about-issues",
                                        "Reportar un error",
                                        Some(IconName::ExternalLink),
                                        false,
                                        p,
                                    )
                                    .w_0()
                                    .min_w_0()
                                    .flex_1()
                                    .h(px(38.0))
                                    .on_click(|_, _, _| open_external_url(ISSUES_URL)),
                                ),
                        ),
                )
                .child(
                    div()
                        .pt_2()
                        .border_t_1()
                        .border_color(hex(p.border_subtle))
                        .flex()
                        .justify_end()
                        .child(
                            base_button("about-close-btn", "Cerrar", None, false, p)
                                .h(px(36.0))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.is_about_open = false;
                                    cx.notify();
                                })),
                        ),
                ),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn official_support_links_are_https() {
        for url in [DONATIONS_URL, COFFEE_URL, GITHUB_URL, ISSUES_URL] {
            assert!(url.starts_with("https://"), "Enlace no seguro: {url}");
        }
        assert!(!APP_VERSION.is_empty());
    }
}
