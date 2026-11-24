use crate::features::document::{DocumentStats, SkippedRange};
use crate::ui::app::WinTtsApp;
use crate::ui::components::markdown_view::render_markdown_preview;
use crate::ui::components::widgets::{base_button, icon};
use crate::ui::theme::Palette;
use crate::ui::theme::adapter::hex;
use gpui_kit::assets::IconName;
use gpui_kit::component::input::{Textarea, TextareaState};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

pub struct EditorParams<'a> {
    pub markdown: &'a str,
    pub skipped_ranges: &'a [SkippedRange],
    pub stats: &'a DocumentStats,
    pub file_name: &'a str,
    pub is_dirty: bool,
    pub is_preview: bool,
    pub editor_state: &'a Entity<TextareaState>,
}

pub fn render_editor(
    params: EditorParams<'_>,
    p: Palette,
    cx: &mut Context<WinTtsApp>,
) -> Div {
    let title_name = if params.file_name.is_empty() {
        "Documento sin título".to_string()
    } else {
        params.file_name.to_string()
    };
    let display_name = if params.is_dirty {
        format!("{title_name} •")
    } else {
        title_name
    };
    let has_skips = !params.skipped_ranges.is_empty();

    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .rounded(px(12.0))
        .bg(hex(p.surface))
        .border_1()
        .border_color(hex(p.border_subtle))
        .p_5()
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(
            div()
                .flex()
                .flex_row()
                .items_end()
                .justify_between()
                .gap_3()
                .mb_3()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_0p5()
                        .child(
                            div()
                                .text_size(px(22.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(hex(p.foreground))
                                .child("Editor de narración"),
                        )
                        .child(
                            div()
                                .text_size(px(13.0))
                                .text_color(hex(p.secondary_foreground))
                                .child("Selecciona texto para leerlo o marcarlo como omitido."),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .flex_shrink_0()
                        .child(
                            div()
                                .max_w(px(240.0))
                                .truncate()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(hex(if params.is_dirty {
                                    p.skipped
                                } else {
                                    p.foreground
                                }))
                                .child(display_name),
                        )
                        .child(
                            div()
                                .text_size(px(13.0))
                                .text_color(hex(p.secondary_foreground))
                                .child(format!(
                                    "{} palabras · ~{} min",
                                    params.stats.word_count, params.stats.estimated_minutes
                                )),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap_2()
                .mb_2p5()
                .child(
                    base_button(
                        "btn-read-selection",
                        "Leer selección",
                        Some(IconName::Volume2),
                        false,
                        p,
                    )
                    .h(px(34.0))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.read_selection(window, cx);
                    })),
                )
                .child(
                    base_button(
                        "btn-skip-selection",
                        "Omitir selección",
                        Some(IconName::EyeOff),
                        false,
                        p,
                    )
                    .h(px(34.0))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.skip_selection(window, cx);
                    })),
                )
                .child(
                    base_button(
                        "btn-include-selection",
                        "Volver a incluir",
                        Some(IconName::RotateCcw),
                        false,
                        p,
                    )
                    .h(px(34.0))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.include_selection(window, cx);
                    })),
                )
                .child(
                    base_button(
                        "btn-clear-skips",
                        "Limpiar omisiones",
                        Some(IconName::Trash),
                        !has_skips,
                        p,
                    )
                    .h(px(34.0))
                    .when(has_skips, |d| {
                        d.on_click(cx.listener(|this, _, _, cx| {
                            this.clear_skips(cx);
                        }))
                    }),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_h_0()
                .w_full()
                .rounded(px(10.0))
                .bg(hex(p.background))
                .border_1()
                .border_color(hex(p.border_subtle))
                .flex()
                .flex_col()
                .overflow_hidden()
                .when(params.is_preview, |d| {
                    d.child(
                        div()
                            .id("editor-preview-scroll")
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_h_0()
                            .w_full()
                            .p_4()
                            .overflow_y_scrollbar()
                            .child(render_markdown_preview(
                                params.markdown,
                                params.skipped_ranges,
                                p,
                            )),
                    )
                })
                .when(!params.is_preview, |d| {
                    d.child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .w_full()
                            .p_3()
                            .flex()
                            .flex_col()
                            .overflow_hidden()
                            .child(
                                Textarea::new(params.editor_state)
                                    .h(relative(1.0))
                                    .appearance(false)
                                    .bordered(false),
                            ),
                    )
                }),
        )
        .child(
            div()
                .mt_2p5()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .id("btn-toggle-preview")
                        .cursor_pointer()
                        .px_3()
                        .py_1p5()
                        .rounded(px(6.0))
                        .border_1()
                        .border_color(if params.is_preview {
                            hex(p.accent_foreground)
                        } else {
                            hex(p.control_border)
                        })
                        .bg(if params.is_preview {
                            hex(p.selection)
                        } else {
                            hex(p.surface_raised)
                        })
                        .text_color(if params.is_preview {
                            hex(p.accent_foreground)
                        } else {
                            hex(p.foreground)
                        })
                        .text_size(px(13.0))
                        .font_weight(FontWeight::MEDIUM)
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .hover(move |s| s.bg(hex(p.surface_hover)))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.toggle_preview(window, cx);
                        }))
                        .child(icon(
                            if params.is_preview {
                                IconName::Eye
                            } else {
                                IconName::Code
                            },
                            if params.is_preview {
                                p.accent_foreground
                            } else {
                                p.foreground
                            },
                            15.0,
                        ))
                        .child(if params.is_preview {
                            "Vista Markdown"
                        } else {
                            "Editar Markdown"
                        }),
                ),
        )
}
