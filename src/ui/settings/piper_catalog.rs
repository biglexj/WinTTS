use crate::models::PIPER_POPULAR_MODELS;
use crate::services::dialog::open_external_url;
use crate::theme::Palette;
use crate::theme::adapter::hex;
use crate::ui::app::WinTtsApp;
use crate::ui::widgets::{base_button, icon, pill};
use gpui_kit::assets::IconName;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use std::collections::HashSet;

const CATALOG_LANGS: &[&str] = &[
    "all",
    "Español",
    "English",
    "Français",
    "Deutsch",
    "Português",
    "Italiano",
];

pub fn render_piper_catalog(app: &WinTtsApp, p: Palette, cx: &mut Context<WinTtsApp>) -> Div {
    let installed_ids: HashSet<&str> = app.piper_installed.iter().map(|m| m.id.as_str()).collect();
    let lang_filter = &app.settings_modal.language_filter;
    let filtered_models: Vec<_> = PIPER_POPULAR_MODELS
        .iter()
        .filter(|m| lang_filter == "all" || m.language.eq_ignore_ascii_case(lang_filter))
        .collect();

    div()
        .p_3p5()
        .rounded(px(12.0))
        .bg(hex(p.surface))
        .border_1()
        .border_color(hex(p.border_subtle))
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_1p5()
                        .child(icon(IconName::Sparkles, p.piper_accent, 14.0))
                        .child(
                            div()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::BOLD)
                                .text_color(hex(p.foreground))
                                .child("Voces neuronales"),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap_1()
                        .children(CATALOG_LANGS.iter().enumerate().map(|(idx, lang)| {
                            let active = lang_filter == *lang;
                            let next = (*lang).to_string();
                            div()
                                .id(("cat-chip", idx))
                                .px_2()
                                .py_1()
                                .rounded(px(6.0))
                                .cursor_pointer()
                                .border_1()
                                .border_color(if active {
                                    hex(p.accent_foreground)
                                } else {
                                    hex(p.control_border)
                                })
                                .bg(if active {
                                    hex(p.selection)
                                } else {
                                    hex(p.surface)
                                })
                                .text_size(px(11.0))
                                .font_weight(if active {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::NORMAL
                                })
                                .text_color(hex(if active {
                                    p.accent_foreground
                                } else {
                                    p.secondary_foreground
                                }))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.settings_modal.language_filter = next.clone();
                                    cx.notify();
                                }))
                                .child(if *lang == "all" { "Todos" } else { *lang })
                        })),
                ),
        )
        .child(
            div()
                .id("piper-catalog-scroll")
                .flex()
                .flex_col()
                .gap_2()
                .w_full()
                .h(px(if filtered_models.is_empty() { 72.0 } else { 260.0 }))
                .pr_2()
                .overflow_y_scrollbar()
                .children(filtered_models.chunks(2).enumerate().map(|(row_idx, pair)| {
                    let mut row = div().flex().flex_row().gap_2p5().w_full();
                    for (col_idx, model) in pair.iter().enumerate() {
                        let idx = row_idx * 2 + col_idx;
                        let is_installed = installed_ids.contains(model.id);
                        let dl = app
                            .piper_download
                            .as_ref()
                            .filter(|d| d.model_id == model.id);
                        let model_id = model.id;
                        let hf_url = model.hugging_face_url;
                        row = row.child(
                            div()
                                .w_0()
                                .min_w_0()
                                .flex_1()
                                .p_3()
                                .rounded(px(8.0))
                                .bg(hex(p.surface_raised))
                                .border_1()
                                .border_color(hex(p.border_subtle))
                                .flex()
                                .flex_col()
                                .justify_between()
                                .gap_2()
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .justify_between()
                                                .gap_1p5()
                                                .child(
                                                    div()
                                                        .flex_1()
                                                        .min_w_0()
                                                        .truncate()
                                                        .text_size(px(12.5))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(hex(p.foreground))
                                                        .child(model.name),
                                                )
                                                .child(pill(model.quality.label(), p.piper_accent, p)),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(11.0))
                                                .text_color(hex(p.secondary_foreground))
                                                .truncate()
                                                .child(format!(
                                                    "{} • {} • ~{:.1} MB",
                                                    model.locale,
                                                    if model.gender == "Female" {
                                                        "Mujer"
                                                    } else {
                                                        "Hombre"
                                                    },
                                                    model.size_mb
                                                )),
                                        )
                                        .when_some(dl, |card, prog| {
                                            let ratio = if prog.total > 0 {
                                                (prog.downloaded as f32 / prog.total as f32).clamp(0.0, 1.0)
                                            } else {
                                                0.0
                                            };
                                            card.child(catalog_progress_bar(
                                                ratio,
                                                format!(
                                                    "{:.0}% · {:.1} MB",
                                                    ratio * 100.0,
                                                    prog.downloaded as f64 / 1_048_576.0
                                                ),
                                                p,
                                            ))
                                        }),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .justify_end()
                                        .gap_1p5()
                                        .child(
                                            div()
                                                .id(("hf-link", idx))
                                                .size(px(28.0))
                                                .rounded(px(6.0))
                                                .border_1()
                                                .border_color(hex(p.control_border))
                                                .cursor_pointer()
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .hover(move |s| s.bg(hex(p.surface_hover)))
                                                .on_click(move |_, _, _| open_external_url(hf_url))
                                                .child(icon(
                                                    IconName::ExternalLink,
                                                    p.secondary_foreground,
                                                    13.0,
                                                )),
                                        )
                                        .child(if is_installed {
                                            base_button(
                                                ("rm-model", idx),
                                                "Eliminar",
                                                Some(IconName::Trash),
                                                false,
                                                p,
                                            )
                                            .h(px(28.0))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.uninstall_piper_model(model_id, cx);
                                            }))
                                        } else {
                                            let busy = dl.is_some();
                                            base_button(
                                                ("dl-model", idx),
                                                if busy { "Descargando…" } else { "Descargar" },
                                                Some(IconName::Download),
                                                busy,
                                                p,
                                            )
                                            .h(px(28.0))
                                            .when(!busy, |b| {
                                                b.on_click(cx.listener(move |this, _, _, cx| {
                                                    this.download_piper_model(model_id, cx);
                                                }))
                                            })
                                        }),
                                ),
                        );
                    }
                    if pair.len() == 1 {
                        row = row.child(div().w_0().min_w_0().flex_1());
                    }
                    row
                })),
        )
}

pub fn catalog_progress_bar(ratio: f32, label: String, p: Palette) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .w_full()
                .h(px(4.0))
                .rounded(px(999.0))
                .bg(hex(p.surface_raised))
                .overflow_hidden()
                .child(div().h_full().w(relative(ratio)).rounded(px(999.0)).bg(hex(p.accent))),
        )
        .child(
            div()
                .text_size(px(11.0))
                .text_color(hex(p.secondary_foreground))
                .child(label),
        )
}
