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
    about_backdrop: Option<&Arc<Image>>,
    piper_active: bool,
    licenses_open: bool,
    update_state: &UpdateState,
    update_toast: Option<&str>,
    p: Palette,
    cx: &mut Context<WinTtsApp>,
) -> Stateful<Div> {
    let pink = if p.dark { 0xEC4899 } else { 0xDB2777 };
    let amber = if p.dark { 0xF59E0B } else { 0xD97706 };
    let emerald = if p.dark { 0x10B981 } else { 0x047857 };
    let info = if p.dark { 0x38BDF8 } else { 0x0369A1 };

    let panel = || {
        div().w_full().p_4().rounded_xl().border_1().border_color(hex(p.border_subtle))
            .bg(hex(p.surface)).flex().flex_col().gap_3()
    };
    let chip = |text: String, color: u32| {
        div().px_2().py(px(2.)).rounded(px(5.)).bg(hexa(color, 0.15))
            .text_size(px(10.5)).font_weight(FontWeight::SEMIBOLD).text_color(hex(color)).child(text)
    };
    let link_inner = |id: &'static str, label: &'static str, icon_el: AnyElement, url: &'static str| {
        div().id(id).cursor_pointer().px_3().py_2().rounded_lg().border_1()
            .border_color(hex(p.control_border)).bg(hex(p.surface_raised)).flex().items_center().gap_2()
            .text_size(px(12.)).text_color(hex(p.foreground)).hover(move |s| s.bg(hex(p.surface_hover)))
            .on_click(move |_, _, _| open_external_url(url))
            .child(icon_el).child(label)
    };
    let link = |id: &'static str, label: &'static str, image: IconName, url: &'static str| {
        link_inner(id, label, icon(image, p.foreground, 14.).into_any_element(), url)
    };
    let support = |id: &'static str, label: &'static str, image: IconName, color: u32, note: &'static str, url: &'static str| {
        div().id(id).cursor_pointer().flex_1().min_w(px(220.)).p_3().rounded_xl().border_1()
            .border_color(hexa(color, 0.34)).bg(hexa(color, 0.14)).flex().items_center().gap_3()
            .text_color(hex(p.foreground)).hover(move |s| s.bg(hexa(color, 0.22)))
            .on_click(move |_, _, _| open_external_url(url))
            .child(div().size(px(34.)).rounded_lg().bg(hexa(color, 0.16)).border_1().border_color(hexa(color, 0.34))
                .flex_shrink_0().flex().items_center().justify_center().child(icon(image, color, 17.)))
            .child(div().flex_1().min_w_0().flex().flex_col().gap(px(2.))
                .child(div().text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).child(label))
                .child(div().text_size(px(11.)).text_color(hex(p.secondary_foreground)).child(note)))
            .child(icon(IconName::ExternalLink, p.secondary_foreground, 13.))
    };

    let checking = matches!(update_state, UpdateState::Checking);
    let update_msg = match update_state {
        UpdateState::Idle => format!("Versión instalada · v{APP_VERSION}"),
        UpdateState::Checking => "Buscando actualizaciones…".into(),
        UpdateState::Done(UpdateOutcome::Current(_)) => "No se han encontrado actualizaciones".into(),
        UpdateState::Done(UpdateOutcome::Available { version, bytes, .. }) => match bytes {
            Some(sz) => format!("v{version} disponible · {} · fuente oficial", format_bytes(*sz)),
            None => format!("v{version} disponible · fuente oficial"),
        },
        UpdateState::Done(UpdateOutcome::Ahead(version)) => {
            if cfg!(debug_assertions) {
                format!("Tu v{APP_VERSION} es más reciente que la publicada · v{version}")
            } else {
                "No se han encontrado actualizaciones".into()
            }
        }
        UpdateState::Done(UpdateOutcome::NoRelease) => "No se encontró una versión estable publicada.".into(),
        UpdateState::Failed(err) => err.clone(),
    };

    let (btn_label, btn_primary, release_url) = match update_state {
        UpdateState::Done(UpdateOutcome::Available { url, .. }) => ("Actualizar", true, Some(url.clone())),
        UpdateState::Failed(_) => ("Reintentar", false, None),
        UpdateState::Checking => ("Buscando…", false, None),
        _ => ("Buscar actualizaciones", false, None),
    };

    let update_action_btn = div().id("about-update-action").flex_shrink_0().px_3().py_2().rounded_lg().border_1()
        .border_color(hex(if btn_primary { p.accent } else { p.control_border }))
        .bg(hex(if btn_primary { p.accent } else { p.surface_raised }))
        .text_size(px(12.)).font_weight(FontWeight::SEMIBOLD)
        .text_color(hex(if btn_primary { p.on_accent } else { p.foreground }))
        .when(checking, |b| b.opacity(0.6).cursor_default())
        .when(!checking, |b| b.cursor_pointer().hover(move |s| s.bg(hex(if btn_primary { p.accent_hover } else { p.surface_hover }))))
        .on_click(cx.listener(move |app, _, _, cx| {
            if let Some(url) = &release_url {
                open_external_url(url);
            } else {
                app.check_updates(true, cx);
            }
        }))
        .child(btn_label);

    let accent_bar = linear_gradient(
        135.0,
        linear_color_stop(hex(p.accent), 0.0),
        linear_color_stop(hex(pink), 1.0),
    );

    div().id("about-overlay").absolute().inset_0().flex().items_center().justify_center().p_4()
        .children(about_backdrop.map(|backdrop| img(backdrop.clone()).absolute().inset_0().size_full()))
        .child(div().absolute().inset_0().bg(hexa(p.background, 0.70)))
        .on_click(cx.listener(|app, _, window, cx| app.close_about(window, cx)))
        .when_some(update_toast, |root, msg| {
            root.child(div().absolute().top(px(14.)).left_0().right_0().flex().justify_center()
                .child(div().px_3().py_2().rounded_lg().border_1().border_color(hex(p.border_subtle))
                    .bg(hex(p.surface_raised)).flex().items_center().gap_2()
                    .text_size(px(12.)).font_weight(FontWeight::SEMIBOLD).text_color(hex(p.foreground))
                    .child(icon(IconName::Check, p.accent_foreground, 14.)).child(msg.to_string())))
        })
        .child(
            div().id("about-card").w(px(620.)).max_w_full().max_h(relative(0.92))
                .rounded_2xl().bg(hex(p.surface_raised)).border_1().border_color(hex(p.border_subtle))
                .overflow_hidden().flex().flex_col().on_click(|_, _, cx| cx.stop_propagation())
                .child(div().mx_4().mt_1().h(px(3.)).flex_shrink_0().rounded_full().bg(accent_bar))
                .child(
                    div().px_4().pt_3().pb_2().flex_shrink_0().flex().items_center().gap_3()
                        .child(div().size(px(34.)).rounded_lg().bg(hexa(p.accent, 0.16)).border_1()
                            .border_color(hexa(p.accent, 0.34)).flex_shrink_0().flex().items_center().justify_center()
                            .child(icon(IconName::Info, p.accent_foreground, 18.)))
                        .child(div().flex_1().min_w_0().flex().flex_col().gap(px(2.))
                            .child(div().text_size(px(15.)).font_weight(FontWeight::BOLD).child("Acerca de WinTTS"))
                            .child(div().text_size(px(11.)).text_color(hex(p.secondary_foreground))
                                .child("Información del producto, licencia y canales oficiales")))
                        .child(div().id("about-close-x").cursor_pointer().p_2().rounded_lg()
                            .hover(move |s| s.bg(hex(p.surface_hover)))
                            .on_click(cx.listener(|app, _, window, cx| app.close_about(window, cx)))
                            .child(icon(IconName::X, p.foreground, 16.))),
                )
                .child(
                    div().id("about-body").flex_1().min_h_0().px_4().pb_4().overflow_y_scrollbar()
                        .flex().flex_col().gap_3()
                        .child(panel().child(div().flex().items_center().gap_3()
                            .child(img(app_icon.clone()).size(px(52.)).flex_shrink_0().rounded_lg())
                            .child(div().flex_1().min_w_0().flex().flex_col().gap_2()
                                .child(div().text_size(px(16.)).font_weight(FontWeight::BOLD)
                                    .text_color(hex(p.foreground)).child("WinTTS Desktop"))
                                .child(div().text_size(px(12.)).text_color(hex(p.secondary_foreground))
                                    .child("Lectura y síntesis de voz local, con exportación de narraciones WAV y MP3."))
                                .child(div().flex().flex_wrap().gap_2()
                                    .child(chip(format!("v{APP_VERSION}"), p.accent_foreground))
                                    .child(chip("Windows 64-bit".into(), info))
                                    .child(chip("Licencia MIT".into(), emerald))
                                    .child(chip("biglexj © 2026".into(), p.secondary_foreground))))))
                        .child(panel().child(div().flex().flex_wrap().items_center().justify_between().gap_3()
                            .child(div().flex_1().min_w(px(180.)).flex().flex_col().gap_1()
                                .child(div().flex().items_center().gap_2()
                                    .child(icon(IconName::RefreshCw, p.accent_foreground, 14.))
                                    .child(div().text_size(px(13.)).font_weight(FontWeight::SEMIBOLD)
                                        .text_color(hex(p.foreground)).child("Actualizaciones")))
                                .child(div().text_size(px(12.))
                                    .text_color(hex(if matches!(update_state, UpdateState::Failed(_)) {
                                        p.danger
                                    } else {
                                        p.secondary_foreground
                                    }))
                                    .child(update_msg)))
                            .child(update_action_btn)))
                        .child(
                            panel()
                                .child(div().flex().items_center().gap_2()
                                    .child(icon(IconName::Heart, pink, 15.))
                                    .child(div().text_size(px(13.)).font_weight(FontWeight::SEMIBOLD)
                                        .text_color(hex(p.foreground)).child("Apoyo Oficial & Canales de la Comunidad")))
                                .child(div().text_size(px(12.)).text_color(hex(p.secondary_foreground))
                                    .child("WinTTS es un proyecto abierto de biglexj. Si te resulta útil, puedes apoyar su desarrollo."))
                                .child(div().flex().flex_wrap().gap_2()
                                    .child(support("about-donate", "Donaciones Oficiales", IconName::Heart, pink, "Yape, Plin y transferencias", DONATIONS_URL))
                                    .child(support("about-coffee", "Buy Me a Coffee", IconName::Coffee, amber, "Apoyo para café y servidores", COFFEE_URL)))
                                .child(div().flex().flex_wrap().gap_2()
                                    .child(link_inner("about-site", "biglexj.com", svg().path("icons/biglexj-symbol.svg").size(px(14.)).text_color(hex(p.foreground)).into_any_element(), APP_URL))
                                    .child(link("about-github", "@biglexj", IconName::Github, GITHUB_URL))
                                    .child(link("about-repo", "Repositorio", IconName::ExternalLink, REPO_URL))
                                    .child(link("about-issues", "Reportar un problema", IconName::Bug, ISSUES_URL))),
                        )
                        .child(
                            div().flex().flex_col().gap_2()
                                .child(div().id("about-licenses-toggle").cursor_pointer().flex().items_center().gap_2()
                                    .px_2().py_1().rounded_lg().text_size(px(12.)).font_weight(FontWeight::SEMIBOLD)
                                    .text_color(hex(p.secondary_foreground)).hover(move |s| s.bg(hex(p.surface_hover)))
                                    .on_click(cx.listener(|app, _, _, cx| {
                                        app.about_licenses_open = !app.about_licenses_open;
                                        cx.notify();
                                    }))
                                    .child(icon(IconName::ShieldCheck, p.secondary_foreground, 15.))
                                    .child(if licenses_open {
                                        "Ocultar licencia e información técnica"
                                    } else {
                                        "Licencia e información técnica"
                                    }))
                                .when(licenses_open, |col| {
                                    col.child(panel().child(div().text_size(px(11.)).text_color(hex(p.secondary_foreground))
                                        .child(format!(
                                            "Licencia MIT · biglexj (2026) · Rust + GPUI · Paleta {}{}",
                                            palette_version(),
                                            if piper_active { " · Piper activo" } else { "" }
                                        ))))
                                }),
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
