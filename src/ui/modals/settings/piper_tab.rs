use crate::features::piper::PIPER_ENGINE_SIZE_MB;
use crate::ui::app::WinTtsApp;
use crate::ui::components::widgets::{base_button, icon};
use crate::ui::modals::settings::piper_catalog::{catalog_progress_bar, render_piper_catalog};
use crate::ui::theme::Palette;
use crate::ui::theme::adapter::{hex, hexa};
use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

pub fn render_piper_tab(app: &WinTtsApp, p: Palette, cx: &mut Context<WinTtsApp>) -> Div {
    let ready = app.piper_engine_ready;

    div()
        .flex_1()
        .min_h_0()
        .w_full()
        .flex()
        .flex_col()
        .gap_3()
        .when_some(app.piper_error.as_ref(), |d, err| {
            d.child(
                div()
                    .px_4()
                    .py_3()
                    .rounded(px(10.0))
                    .bg(hexa(p.skipped, 0.12))
                    .border_1()
                    .border_color(hexa(p.skipped, 0.35))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(icon(IconName::TriangleAlert, p.skipped, 18.0))
                    .child(
                        div()
                            .text_size(px(12.5))
                            .text_color(hex(p.foreground))
                            .child(err.clone()),
                    ),
            )
        })
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1p5()
                .child(
                    div()
                        .text_size(px(13.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(hex(p.foreground))
                        .child("Ubicación de Piper"),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(
                                    Input::new(&app.settings_modal.piper_binary_input)
                                        .min_h(px(38.0))
                                        .max_h(px(38.0))
                                        .rounded(px(8.0))
                                        .bg(hex(p.surface)),
                                ),
                        )
                        .child(
                            base_button(
                                "piper-pick-bin",
                                "Examinar…",
                                Some(IconName::FolderOpen),
                                false,
                                p,
                            )
                            .h(px(38.0))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.pick_piper_binary(window, cx);
                            })),
                        )
                        .child(if ready {
                            base_button(
                                "piper-test-btn",
                                if app.settings_modal.is_testing {
                                    "Probando…"
                                } else {
                                    "Probar"
                                },
                                Some(IconName::Play),
                                app.settings_modal.is_testing,
                                p,
                            )
                            .h(px(38.0))
                            .when(!app.settings_modal.is_testing, |b| {
                                b.on_click(cx.listener(|this, _, _, cx| {
                                    this.test_piper_engine(cx);
                                }))
                            })
                        } else {
                            let installing = app.piper_engine_install.is_some();
                            base_button(
                                "piper-install-btn",
                                if installing {
                                    "Instalando…"
                                } else {
                                    "Instalar"
                                },
                                Some(IconName::Download),
                                installing,
                                p,
                            )
                            .h(px(38.0))
                            .when(!installing, |b| {
                                b.on_click(cx.listener(|this, _, window, cx| {
                                    this.install_piper_engine(window, cx);
                                }))
                            })
                        }),
                )
                .when(!ready && app.piper_engine_install.is_none(), |d| {
                    d.child(
                        div()
                            .text_size(px(12.0))
                            .text_color(hex(p.secondary_foreground))
                            .child(format!(
                                "Motor no detectado. Pulsa «Instalar» para descargar ({PIPER_ENGINE_SIZE_MB} MB)."
                            )),
                    )
                })
                .when_some(app.piper_engine_install.as_ref(), |d, prog| {
                    let ratio = if prog.total > 0 {
                        (prog.downloaded as f32 / prog.total as f32).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    d.child(catalog_progress_bar(
                        ratio,
                        format!(
                            "{:.1} MB de {PIPER_ENGINE_SIZE_MB} MB",
                            prog.downloaded as f64 / 1_048_576.0
                        ),
                        p,
                    ))
                })
                .when_some(app.settings_modal.install_status.as_ref(), |d, msg| {
                    d.child(
                        div()
                            .text_size(px(12.5))
                            .text_color(hex(p.accent_foreground))
                            .child(msg.clone()),
                    )
                })
                .when_some(app.settings_modal.test_status.as_ref(), |d, msg| {
                    d.child(
                        div()
                            .text_size(px(12.5))
                            .text_color(hex(p.accent_foreground))
                            .child(msg.clone()),
                    )
                }),
        )
        .when(
            !app.piper_installed.is_empty() || !app.app_settings.piper_models_dir.is_empty(),
            |d| {
                d.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1p5()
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
                                        .child("Carpeta de voces"),
                                )
                                .child(
                                    div()
                                        .id("piper-reset-dir")
                                        .cursor_pointer()
                                        .text_size(px(12.0))
                                        .text_color(hex(p.accent_foreground))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.reset_piper_models_dir(window, cx);
                                        }))
                                        .child("Restablecer"),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .child(
                                            Input::new(&app.settings_modal.piper_models_dir_input)
                                                .min_h(px(38.0))
                                                .max_h(px(38.0))
                                                .rounded(px(8.0))
                                                .bg(hex(p.surface)),
                                        ),
                                )
                                .child(
                                    base_button(
                                        "piper-pick-dir",
                                        "Examinar…",
                                        Some(IconName::FolderOpen),
                                        false,
                                        p,
                                    )
                                    .h(px(38.0))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.pick_piper_models_dir(window, cx);
                                    })),
                                ),
                        ),
                )
            },
        )
        .child(render_piper_catalog(app, p, cx))
}
