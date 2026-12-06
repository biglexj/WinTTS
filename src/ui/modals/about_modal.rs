use crate::features::updates::{UpdateOutcome, UpdateState, format_bytes};
use crate::platform::dialog::open_external_url;
use crate::ui::app::WinTtsApp;
use crate::ui::components::widgets::icon;
use crate::ui::theme::adapter::{hex, hexa};
use crate::ui::theme::{Palette, palette_version};
use gpui_kit::assets::IconName;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use std::sync::Arc;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
const DONATIONS_URL: &str = "https://www.biglexj.com/donaciones";
const COFFEE_URL: &str = "https://buymeacoffee.com/biglexj";
const GITHUB_URL: &str = "https://github.com/biglexj";
const ISSUES_URL: &str = "https://github.com/biglexj/WinTTS/issues";
const APP_URL: &str = "https://biglexj.com/desarrollo/wintts";
const REPO_URL: &str = "https://github.com/biglexj/WinTTS";

pub fn render_about_modal(
    app_icon: &Arc<Image>,
    about_backdrop: Option<&Arc<RenderImage>>,
    viewport: Size<Pixels>,
    piper_active: bool,
    licenses_open: bool,
    update_state: &UpdateState,
    p: Palette,
    cx: &mut Context<WinTtsApp>,
) -> Stateful<Div> {
    let pink = if p.dark { 0xEC4899 } else { 0xDB2777 };
    let amber = if p.dark { 0xF59E0B } else { 0xD97706 };
    let emerald = if p.dark { 0x10B981 } else { 0x047857 };
    let info = if p.dark { 0x38BDF8 } else { 0x0369A1 };

    let modal_width = px(660.0).min((viewport.width - px(48.0)).max(px(1.0)));
    let compact = modal_width < px(480.0);

    let panel = || {
        div()
            .w_full()
            .rounded(px(16.0))
            .border_1()
            .border_color(hex(p.border_subtle))
            .bg(hex(p.surface))
            .p(px(16.0))
            .flex()
            .flex_col()
    };
    let chip = |text: String, bg: Hsla, text_color: Hsla, border: Option<Hsla>, bold: bool| {
        div()
            .rounded_full()
            .bg(bg)
            .when_some(border, |d, c| d.border_1().border_color(c))
            .px(px(10.0))
            .py(px(2.0))
            .text_size(px(12.0))
            .font_weight(if bold {
                FontWeight::BOLD
            } else {
                FontWeight::MEDIUM
            })
            .text_color(text_color)
            .child(text)
    };
    let link_inner = |id: &'static str, label: &'static str, icon_el: AnyElement, url: &'static str| {
        div()
            .id(id)
            .cursor_pointer()
            .h(px(30.0))
            .px(px(12.0))
            .rounded(px(8.0))
            .border_1()
            .border_color(hex(p.border_subtle))
            .bg(hex(p.surface_raised))
            .flex()
            .items_center()
            .gap(px(8.0))
            .text_size(px(12.0))
            .font_weight(FontWeight::MEDIUM)
            .text_color(hex(p.foreground))
            .hover(move |s| s.bg(hex(p.surface_hover)).border_color(hex(p.accent_foreground)))
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                open_external_url(url);
            })
            .child(icon_el)
            .child(label)
    };
    let link = |id: &'static str, label: &'static str, image: IconName, icon_size: f32, url: &'static str| {
        link_inner(
            id,
            label,
            icon(image, p.secondary_foreground, icon_size).into_any_element(),
            url,
        )
    };
    let about_svg = |path: &'static str, color: u32, size_px: f32| {
        svg()
            .path(path)
            .size(px(size_px))
            .text_color(hex(color))
            .flex_shrink_0()
    };
    let support = |id: &'static str,
                   label: &'static str,
                   icon_path: &'static str,
                   color: u32,
                   note: &'static str,
                   url: &'static str| {
        div()
            .id(id)
            .cursor_pointer()
            .flex_1()
            .min_w_0()
            .rounded(px(12.0))
            .bg(hexa(color, 0.14))
            .border_1()
            .border_color(hexa(color, 0.32))
            .px(px(12.0))
            .py(px(12.0))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .hover(move |s| s.bg(hexa(color, 0.22)))
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                open_external_url(url);
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .child(
                        div()
                            .size(px(32.0))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .bg(hexa(color, 0.18))
                            .child(about_svg(icon_path, color, 16.0)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(hex(p.foreground))
                                    .truncate()
                                    .child(label),
                            )
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(hex(p.secondary_foreground))
                                    .truncate()
                                    .child(note),
                            ),
                    ),
            )
            .child(icon(IconName::ExternalLink, p.secondary_foreground, 14.0))
    };

    let checking = matches!(update_state, UpdateState::Checking);
    let update_msg = match update_state {
        UpdateState::Idle => format!("Versión instalada · v{APP_VERSION}"),
        UpdateState::Checking => "Buscando actualizaciones…".into(),
        UpdateState::Done(UpdateOutcome::Current(_)) => "Estás en la última versión".into(),
        UpdateState::Done(UpdateOutcome::Available { version, bytes, .. }) => match bytes {
            Some(sz) => format!("v{version} disponible · {} · fuente oficial", format_bytes(*sz)),
            None => format!("v{version} disponible · fuente oficial"),
        },
        UpdateState::Done(UpdateOutcome::Ahead(version)) => {
            if cfg!(debug_assertions) {
                format!("Versión de desarrollo · publicada v{version}")
            } else {
                format!("Estás en la última versión · v{APP_VERSION}")
            }
        }
        UpdateState::Done(UpdateOutcome::NoRelease) => {
            "No se encontró una versión estable publicada.".into()
        }
        UpdateState::Failed(err) => err.clone(),
    };

    let (btn_label, btn_icon, btn_primary, release_url) = match update_state {
        UpdateState::Done(UpdateOutcome::Available { url, .. }) => {
            ("Actualizar", None, true, Some(url.clone()))
        }
        UpdateState::Failed(_) => ("Reintentar", Some(IconName::RefreshCw), false, None),
        UpdateState::Checking => ("Buscando…", Some(IconName::RefreshCw), false, None),
        _ => (
            "Buscar actualizaciones",
            Some(IconName::RefreshCw),
            false,
            None,
        ),
    };

    let btn_text_color = if checking {
        p.disabled_foreground
    } else if btn_primary {
        p.on_accent
    } else {
        p.foreground
    };

    let update_action_btn = div()
        .id("about-update-action")
        .flex_shrink_0()
        .h(px(34.0))
        .px(px(12.0))
        .rounded(px(8.0))
        .border_1()
        .border_color(hex(if btn_primary {
            p.accent
        } else {
            p.control_border
        }))
        .bg(hex(if checking {
            p.disabled_surface
        } else if btn_primary {
            p.accent
        } else {
            p.surface_raised
        }))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(8.0))
        .text_size(px(12.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(hex(btn_text_color))
        .when(checking, |b| b.cursor_default())
        .when(!checking, |b| {
            b.cursor_pointer().hover(move |s| {
                s.bg(hex(if btn_primary {
                    p.accent_hover
                } else {
                    p.surface_hover
                }))
            })
        })
        .on_click(cx.listener(move |app, _, _, cx| {
            cx.stop_propagation();
            if checking {
                return;
            }
            if let Some(url) = &release_url {
                open_external_url(url);
            } else {
                app.check_updates(cx);
            }
        }))
        .when_some(btn_icon, |btn, ic| {
            btn.child(icon(ic, btn_text_color, 14.0))
        })
        .child(btn_label);

    let support_cards = if compact {
        div().w_full().flex().flex_col().gap(px(8.0))
    } else {
        div().w_full().flex().flex_row().gap(px(12.0))
    }
    .child(support(
        "about-donate",
        "Donaciones Oficiales",
        "icons/about-heart.svg",
        pink,
        "Yape, Plin y transferencias",
        DONATIONS_URL,
    ))
    .child(support(
        "about-coffee",
        "Buy Me a Coffee",
        "icons/about-coffee.svg",
        amber,
        "Apoyo para café y servidores",
        COFFEE_URL,
    ));

    div()
        .id("about-overlay")
        .absolute()
        .inset_0()
        .occlude()
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .absolute()
                .inset_0()
                .overflow_hidden()
                .children(about_backdrop.cloned().map(|backdrop| {
                    img(backdrop)
                        .absolute()
                        .inset_0()
                        .size_full()
                        .object_fit(ObjectFit::Cover)
                }))
                .child(div().absolute().inset_0().bg(hexa(p.background, 0.70))),
        )
        .on_click(cx.listener(|app, _, window, cx| {
            cx.stop_propagation();
            app.close_about(window, cx);
        }))
        .child(
            div()
                .id("about-card")
                .flex()
                .flex_col()
                .gap(px(12.0))
                .p(px(24.0))
                .w(modal_width)
                .max_h((viewport.height - px(40.0)).max(px(120.0)))
                .rounded(px(24.0))
                .border_1()
                .border_color(hex(p.border_subtle))
                .bg(hex(p.surface_raised))
                .overflow_hidden()
                .occlude()
                .on_click(|_, _, cx| cx.stop_propagation())
                .child(
                    div()
                        .w_full()
                        .h(px(3.0))
                        .flex_shrink_0()
                        .rounded_full()
                        .bg(hex(p.accent)),
                )
                .child(
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .flex_shrink_0()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .min_w_0()
                                .flex_1()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .min_w_0()
                                        .gap(px(8.0))
                                        .child(about_svg(
                                            "icons/about-info.svg",
                                            p.accent_foreground,
                                            18.0,
                                        ))
                                        .child(
                                            div()
                                                .text_size(px(18.0))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(hex(p.foreground))
                                                .truncate()
                                                .child("Acerca de WinTTS"),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.0))
                                        .text_color(hex(p.secondary_foreground))
                                        .child("Información del producto, licencia y canales oficiales"),
                                ),
                        )
                        .child(
                            div()
                                .id("about-close-x")
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(px(30.0))
                                .flex_shrink_0()
                                .rounded(px(8.0))
                                .border_1()
                                .border_color(hex(p.border_subtle))
                                .bg(hex(p.surface))
                                .cursor_pointer()
                                .hover(move |s| s.bg(hex(p.surface_hover)))
                                .on_click(cx.listener(|app, _, window, cx| {
                                    cx.stop_propagation();
                                    app.close_about(window, cx);
                                }))
                                .child(icon(IconName::X, p.secondary_foreground, 15.0)),
                        ),
                )
                .child(
                    div()
                        .w_full()
                        .h(px(1.0))
                        .flex_shrink_0()
                        .bg(hex(p.border_subtle)),
                )
                .child(
                    div()
                        .id("about-body")
                        .w_full()
                        .min_w_0()
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scrollbar()
                        .child(
                            div()
                                .w_full()
                                .flex()
                                .flex_col()
                                .gap(px(12.0))
                                .child(
                                    panel().child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(16.0))
                                            .child(
                                                img(app_icon.clone())
                                                    .size(px(56.0))
                                                    .flex_shrink_0()
                                                    .rounded(px(12.0)),
                                            )
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .flex()
                                                    .flex_col()
                                                    .gap(px(4.0))
                                                    .child(
                                                        div()
                                                            .text_size(px(18.0))
                                                            .font_weight(FontWeight::BOLD)
                                                            .text_color(hex(p.foreground))
                                                            .truncate()
                                                            .child("WinTTS Desktop"),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_size(px(12.0))
                                                            .text_color(hex(p.secondary_foreground))
                                                            .child("Lectura y síntesis de voz local, con exportación de narraciones WAV y MP3."),
                                                    )
                                                    .child(
                                                        div()
                                                            .pt(px(4.0))
                                                            .flex()
                                                            .flex_wrap()
                                                            .items_center()
                                                            .gap(px(8.0))
                                                            .child(chip(
                                                                format!("v{APP_VERSION}"),
                                                                hexa(p.accent, 0.18),
                                                                hex(p.accent_foreground),
                                                                None,
                                                                true,
                                                            ))
                                                            .child(chip(
                                                                "Windows 64-bit".into(),
                                                                hexa(info, 0.14),
                                                                hex(info),
                                                                None,
                                                                false,
                                                            ))
                                                            .child(chip(
                                                                "Licencia MIT".into(),
                                                                hexa(emerald, 0.15),
                                                                hex(emerald),
                                                                None,
                                                                false,
                                                            ))
                                                            .child(chip(
                                                                "biglexj © 2026".into(),
                                                                hex(p.surface_raised),
                                                                hex(p.secondary_foreground),
                                                                Some(hex(p.border_subtle)),
                                                                false,
                                                            )),
                                                    ),
                                            ),
                                    ),
                                )
                                .child(
                                    panel().gap(px(8.0)).child(
                                        div()
                                            .w_full()
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .justify_between()
                                            .gap(px(12.0))
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w(px(220.0))
                                                    .flex()
                                                    .flex_col()
                                                    .gap(px(2.0))
                                                    .child(
                                                        div()
                                                            .flex()
                                                            .items_center()
                                                            .gap(px(8.0))
                                                            .text_size(px(14.0))
                                                            .font_weight(FontWeight::BOLD)
                                                            .text_color(hex(p.foreground))
                                                            .child(about_svg(
                                                                "icons/about-clock.svg",
                                                                p.accent_foreground,
                                                                16.0,
                                                            ))
                                                            .child("Actualizaciones"),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_size(px(12.0))
                                                            .text_color(hex(
                                                                if matches!(
                                                                    update_state,
                                                                    UpdateState::Failed(_)
                                                                ) {
                                                                    p.danger
                                                                } else {
                                                                    p.secondary_foreground
                                                                },
                                                            ))
                                                            .child(update_msg),
                                                    ),
                                            )
                                            .child(update_action_btn),
                                    ),
                                )
                                .child(
                                    panel()
                                        .gap(px(12.0))
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap(px(8.0))
                                                .text_size(px(14.0))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(hex(p.foreground))
                                                .child(about_svg("icons/about-heart.svg", pink, 15.0))
                                                .child("Apoyo y comunidad"),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(12.0))
                                                .text_color(hex(p.secondary_foreground))
                                                .child("Gracias por usar WinTTS. Puedes apoyar su desarrollo."),
                                        )
                                        .child(support_cards)
                                        .child(
                                            div()
                                                .w_full()
                                                .flex()
                                                .flex_wrap()
                                                .items_center()
                                                .gap(px(8.0))
                                                .child(link_inner(
                                                    "about-site",
                                                    "biglexj.com",
                                                    svg()
                                                        .path("icons/biglexj-symbol.svg")
                                                        .size(px(13.0))
                                                        .text_color(hex(p.secondary_foreground))
                                                        .into_any_element(),
                                                    APP_URL,
                                                ))
                                                .child(link(
                                                    "about-github",
                                                    "@biglexj",
                                                    IconName::Github,
                                                    14.0,
                                                    GITHUB_URL,
                                                ))
                                                .child(link(
                                                    "about-repo",
                                                    "Repositorio",
                                                    IconName::ExternalLink,
                                                    13.0,
                                                    REPO_URL,
                                                ))
                                                .child(link(
                                                    "about-issues",
                                                    "Reportar un problema",
                                                    IconName::Bug,
                                                    13.0,
                                                    ISSUES_URL,
                                                )),
                                        ),
                                )
                                .child(
                                    div()
                                        .w_full()
                                        .flex()
                                        .flex_col()
                                        .gap(px(8.0))
                                        .child(
                                            div()
                                                .id("about-licenses-toggle")
                                                .cursor_pointer()
                                                .flex()
                                                .items_center()
                                                .gap(px(6.0))
                                                .text_size(px(12.0))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(hex(p.foreground))
                                                .hover(move |s| {
                                                    s.text_color(hex(p.accent_foreground))
                                                })
                                                .on_click(cx.listener(|app, _, _, cx| {
                                                    cx.stop_propagation();
                                                    app.about_licenses_open =
                                                        !app.about_licenses_open;
                                                    cx.notify();
                                                }))
                                                .child(icon(
                                                    if licenses_open {
                                                        IconName::ChevronDown
                                                    } else {
                                                        IconName::ChevronRight
                                                    },
                                                    p.secondary_foreground,
                                                    14.0,
                                                ))
                                                .child(icon(
                                                    IconName::ShieldCheck,
                                                    p.secondary_foreground,
                                                    14.0,
                                                ))
                                                .child("Licencias y componentes de terceros"),
                                        )
                                        .when(licenses_open, |col| {
                                            col.child(
                                                panel().child(
                                                    div()
                                                        .text_size(px(12.0))
                                                        .text_color(hex(p.secondary_foreground))
                                                        .child(format!(
                                                            "Licencia MIT · biglexj (2026) · Rust + GPUI · Paleta {}{}",
                                                            palette_version(),
                                                            if piper_active {
                                                                " · Piper activo"
                                                            } else {
                                                                ""
                                                            }
                                                        )),
                                                ),
                                            )
                                        }),
                                ),
                        ),
                ),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[::core::prelude::v1::test]
    fn official_support_links_are_https() {
        for url in [DONATIONS_URL, COFFEE_URL, GITHUB_URL, ISSUES_URL, APP_URL, REPO_URL] {
            assert!(url.starts_with("https://"));
        }
        assert!(!APP_VERSION.is_empty());
    }
}
