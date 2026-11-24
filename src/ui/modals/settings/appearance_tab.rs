use crate::ui::app::WinTtsApp;
use crate::ui::components::widgets::icon;
use crate::ui::theme::adapter::{apply_theme, hex, hexa};
use crate::ui::theme::{Palette, ThemeMode, ThemeName};
use gpui_kit::assets::IconName;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

const THEMES: &[ThemeName] = &[ThemeName::Aurora, ThemeName::Classic];
const MODES: &[(ThemeMode, IconName)] = &[
    (ThemeMode::System, IconName::Monitor),
    (ThemeMode::Light, IconName::Sun),
    (ThemeMode::Dark, IconName::Moon),
];

pub fn render_appearance_section(
    app: &WinTtsApp,
    p: Palette,
    cx: &mut Context<WinTtsApp>,
) -> Div {
    let draft_appearance = app.settings_modal.draft.appearance;

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap_4()
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2p5()
                .child(
                    div()
                        .text_size(px(16.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(hex(p.accent_foreground))
                        .child("Apariencia"),
                )
                .child(
                    div()
                        .text_size(px(13.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(hex(p.foreground))
                        .child("Tema de la aplicación"),
                )
                .child(
                    div()
                        .w_full()
                        .grid()
                        .grid_cols(2)
                        .gap_2p5()
                        .children(THEMES.iter().enumerate().map(|(idx, theme)| {
                            let selected = draft_appearance.theme == *theme;
                            let preview_palette = crate::ui::theme::palette(
                                *theme,
                                draft_appearance.resolved_dark(app.system_dark),
                            );
                            let t = *theme;
                            div()
                                .id(("theme-card", idx))
                                .w_full()
                                .min_w_0()
                                .px_3()
                                .py_3()
                                .rounded(px(10.0))
                                .cursor_pointer()
                                .border_1()
                                .border_color(if selected {
                                    hex(p.accent_foreground)
                                } else {
                                    hex(p.control_border)
                                })
                                .bg(if selected {
                                    hex(p.selection)
                                } else {
                                    hex(p.surface_raised)
                                })
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.settings_modal.draft.appearance.theme = t;
                                    let next_p = this
                                        .settings_modal
                                        .draft
                                        .appearance
                                        .palette(this.system_dark);
                                    apply_theme(next_p, cx);
                                    cx.notify();
                                }))
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap_2()
                                        .min_w_0()
                                        .child(
                                            div()
                                                .size(px(26.0))
                                                .flex_shrink_0()
                                                .rounded(px(7.0))
                                                .bg(hex(preview_palette.background))
                                                .border_2()
                                                .border_color(hex(preview_palette.accent))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .child(
                                                    div()
                                                        .size(px(9.0))
                                                        .rounded_full()
                                                        .bg(hex(preview_palette.accent)),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(13.5))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(hex(p.foreground))
                                                .truncate()
                                                .child(theme.label()),
                                        ),
                                )
                                .when(selected, |row| {
                                    row.child(
                                        div()
                                            .px_1p5()
                                            .py_0p5()
                                            .rounded(px(5.0))
                                            .bg(hexa(p.accent, 0.16))
                                            .text_size(px(10.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(hex(p.accent_foreground))
                                            .flex_shrink_0()
                                            .child("Activo"),
                                    )
                                })
                        })),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .text_size(px(13.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(hex(p.foreground))
                        .child("Modo de color"),
                )
                .child(
                    div()
                        .w_full()
                        .grid()
                        .grid_cols(3)
                        .gap_2()
                        .children(MODES.iter().enumerate().map(|(idx, (mode, ic))| {
                            let selected = draft_appearance.mode == *mode;
                            let m = *mode;
                            div()
                                .id(("mode-opt", idx))
                                .w_full()
                                .min_w_0()
                                .py_2p5()
                                .px_2()
                                .rounded(px(10.0))
                                .cursor_pointer()
                                .border_1()
                                .border_color(if selected {
                                    hex(p.accent_foreground)
                                } else {
                                    hex(p.control_border)
                                })
                                .bg(if selected {
                                    hex(p.selection)
                                } else {
                                    hex(p.surface_raised)
                                })
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_center()
                                .gap_1p5()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.settings_modal.draft.appearance.mode = m;
                                    let next_p = this
                                        .settings_modal
                                        .draft
                                        .appearance
                                        .palette(this.system_dark);
                                    apply_theme(next_p, cx);
                                    cx.notify();
                                }))
                                .child(icon(
                                    *ic,
                                    if selected {
                                        p.accent_foreground
                                    } else {
                                        p.foreground
                                    },
                                    14.0,
                                ))
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .font_weight(if selected {
                                            FontWeight::SEMIBOLD
                                        } else {
                                            FontWeight::MEDIUM
                                        })
                                        .text_color(hex(p.foreground))
                                        .truncate()
                                        .child(mode.label()),
                                )
                        })),
                ),
        )
}
