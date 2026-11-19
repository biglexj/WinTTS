use crate::models::{SystemVoice, VoiceProvider};
use crate::theme::Palette;
use crate::theme::adapter::{hex, hexa};
use crate::ui::app::WinTtsApp;
use crate::ui::widgets::icon;
use gpui_kit::assets::IconName;
use gpui_kit::component::switch::Switch;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

const LANGUAGES: &[(&str, &str, &str)] = &[
    ("es", "Español", "España, México, Latam"),
    ("en", "Inglés", "EE. UU., Reino Unido"),
    ("fr", "Francés", "Francia, Canadá"),
    ("de", "Alemán", "Alemania, Austria"),
    ("it", "Italiano", "Italia"),
    ("pt", "Portugués", "Brasil, Portugal"),
    ("ja", "Japonés", "Japón"),
    ("zh", "Chino", "Mandarín"),
];

pub fn render_voices_tab(
    app: &WinTtsApp,
    voices: &[SystemVoice],
    p: Palette,
    cx: &mut Context<WinTtsApp>,
) -> Div {
    let current = &app.settings_modal.draft.system_voice_languages;
    let is_all = current.iter().any(|l| l == "all");
    let system_voices: Vec<&SystemVoice> = voices
        .iter()
        .filter(|v| v.provider == VoiceProvider::System)
        .collect();
    let matched_count = if is_all {
        system_voices.len()
    } else {
        system_voices
            .iter()
            .filter(|v| {
                let c = v.culture.to_lowercase();
                current.iter().any(|lang| c.starts_with(&lang.to_lowercase()))
            })
            .count()
    };

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap_4()
        .child(
            div()
                .text_size(px(13.0))
                .text_color(hex(p.secondary_foreground))
                .child("Elige los idiomas que aparecerán en el selector de voz."),
        )
        .child(
            div()
                .px_3p5()
                .py_2p5()
                .rounded(px(10.0))
                .bg(hex(p.surface_raised))
                .border_1()
                .border_color(hex(p.border_subtle))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(13.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(hex(p.foreground))
                        .child("Mostrar todos los idiomas"),
                )
                .child(
                    Switch::new("toggle-all-langs")
                        .checked(is_all)
                        .color(hex(p.accent))
                        .on_change(cx.listener(|this, _, _, cx| {
                            this.toggle_voice_language("all", cx);
                        })),
                ),
        )
        .when(!is_all, |d| {
            d.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2p5()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(13.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(hex(p.foreground))
                                    .child("Idiomas visibles"),
                            )
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .text_color(hex(p.secondary_foreground))
                                    .child(format!(
                                        "{matched_count} {}",
                                        if matched_count == 1 { "voz" } else { "voces" }
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .children(LANGUAGES.chunks(3).enumerate().map(|(row_idx, row_langs)| {
                                let mut row = div().flex().flex_row().gap_2();
                                for (col_idx, (code, name, region)) in row_langs.iter().enumerate() {
                                    let idx = row_idx * 3 + col_idx;
                                    let code_str = (*code).to_string();
                                    let checked = current.iter().any(|l| l == code);
                                    row = row.child(
                                        div()
                                            .id(("lang-opt", idx))
                                            .w_0()
                                            .min_w_0()
                                            .flex_1()
                                            .px_3()
                                            .py_2p5()
                                            .rounded(px(8.0))
                                            .cursor_pointer()
                                            .border_1()
                                            .border_color(if checked {
                                                hex(p.accent_foreground)
                                            } else {
                                                hex(p.control_border)
                                            })
                                            .bg(if checked {
                                                hexa(p.accent, 0.12)
                                            } else {
                                                hex(p.surface_raised)
                                            })
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .justify_between()
                                            .gap_2()
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.toggle_voice_language(&code_str, cx);
                                            }))
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .flex()
                                                    .flex_col()
                                                    .gap_0p5()
                                                    .child(
                                                        div()
                                                            .text_size(px(13.0))
                                                            .font_weight(if checked {
                                                                FontWeight::SEMIBOLD
                                                            } else {
                                                                FontWeight::MEDIUM
                                                            })
                                                            .text_color(hex(if checked {
                                                                p.foreground
                                                            } else {
                                                                p.secondary_foreground
                                                            }))
                                                            .truncate()
                                                            .child(*name),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_size(px(11.0))
                                                            .text_color(hex(p.secondary_foreground))
                                                            .truncate()
                                                            .child(*region),
                                                    ),
                                            )
                                            .when(checked, |cell| {
                                                cell.child(icon(
                                                    IconName::Check,
                                                    p.accent_foreground,
                                                    14.0,
                                                ))
                                            }),
                                    );
                                }
                                for _ in row_langs.len()..3 {
                                    row = row.child(div().w_0().min_w_0().flex_1());
                                }
                                row
                            })),
                    ),
            )
        })
}
