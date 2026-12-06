use crate::ui::app::WinTtsApp;
use crate::ui::components::widgets::icon;
use crate::ui::modals::settings::appearance_tab::render_appearance_section;
use crate::ui::theme::Palette;
use crate::ui::theme::adapter::hex;
use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::switch::Switch;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

const SAMPLE_RATES: &[(u32, &str, &str)] = &[
    (22050, "22,050 Hz (Estándar TTS)", "TTS"),
    (44100, "44,100 Hz (Alta fidelidad)", "44.1 kHz"),
    (48000, "48,000 Hz (Estudio / Broadcast)", "Estudio"),
];

pub fn render_preferences_tab(
    app: &WinTtsApp,
    p: Palette,
    cx: &mut Context<WinTtsApp>,
) -> Div {
    let settings = &app.app_settings;
    let current_rate = SAMPLE_RATES
        .iter()
        .find(|(v, _, _)| *v == settings.sample_rate)
        .unwrap_or(&SAMPLE_RATES[0]);

    div()
        .w_full()
        .flex()
        .flex_row()
        .gap_6()
        .items_start()
        .child(
            div()
                .w_0()
                .min_w_0()
                .flex_1()
                .child(render_appearance_section(app, p, cx)),
        )
        .child(
            div()
                .w_0()
                .min_w_0()
                .flex_1()
                .flex()
                .flex_col()
                .gap_5()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(
                            div()
                                .text_size(px(16.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(hex(p.accent_foreground))
                                .child("Audio y exportación"),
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
                                        .child("Frecuencia de muestreo"),
                                )
                                .child(
                                    div()
                                        .id("sample-rate-trigger")
                                        .h(px(44.0))
                                        .px_3p5()
                                        .rounded(px(10.0))
                                        .bg(hex(p.surface_raised))
                                        .border_1()
                                        .border_color(if app.settings_modal.sample_rate_open {
                                            hex(p.accent_foreground)
                                        } else {
                                            hex(p.control_border)
                                        })
                                        .cursor_pointer()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .justify_between()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.settings_modal.sample_rate_open =
                                                !this.settings_modal.sample_rate_open;
                                            cx.notify();
                                        }))
                                        .child(
                                            div()
                                                .text_size(px(13.5))
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(hex(p.foreground))
                                                .truncate()
                                                .child(current_rate.1),
                                        )
                                        .child(icon(
                                            if app.settings_modal.sample_rate_open {
                                                IconName::ChevronUp
                                            } else {
                                                IconName::ChevronDown
                                            },
                                            p.secondary_foreground,
                                            15.0,
                                        )),
                                )
                                .when(app.settings_modal.sample_rate_open, |d| {
                                    d.child(
                                        div()
                                            .rounded(px(10.0))
                                            .bg(hex(p.surface_raised))
                                            .border_1()
                                            .border_color(hex(p.control_border))
                                            .p_1()
                                            .flex()
                                            .flex_col()
                                            .gap_1()
                                            .children(SAMPLE_RATES.iter().map(|(val, label, tag)| {
                                                let rate = *val;
                                                let selected = settings.sample_rate == rate;
                                                div()
                                                    .id(("sr-opt", rate as usize))
                                                    .px_3()
                                                    .py_2()
                                                    .rounded(px(8.0))
                                                    .cursor_pointer()
                                                    .flex()
                                                    .flex_row()
                                                    .items_center()
                                                    .justify_between()
                                                    .when(selected, |row| row.bg(hex(p.selection)))
                                                    .when(!selected, |row| {
                                                        row.hover(move |s| {
                                                            s.bg(hex(p.surface_raised_hover))
                                                        })
                                                    })
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        this.app_settings.sample_rate = rate;
                                                        this.settings_modal.sample_rate_open = false;
                                                        let _ = crate::platform::config::save_app_settings(&this.app_settings);
                                                        cx.notify();
                                                    }))
                                                    .child(
                                                        div()
                                                            .flex()
                                                            .flex_row()
                                                            .items_center()
                                                            .gap_2()
                                                            .child(
                                                                div()
                                                                    .text_size(px(13.0))
                                                                    .text_color(hex(p.foreground))
                                                                    .child(*label),
                                                            )
                                                            .child(
                                                                div()
                                                                    .px_1p5()
                                                                    .py_0p5()
                                                                    .rounded(px(4.0))
                                                                    .bg(hex(p.surface))
                                                                    .text_size(px(10.5))
                                                                    .text_color(hex(p.secondary_foreground))
                                                                    .child(*tag),
                                                            ),
                                                    )
                                                    .when(selected, |row| {
                                                        row.child(icon(
                                                            IconName::Check,
                                                            p.accent_foreground,
                                                            14.0,
                                                        ))
                                                    })
                                            })),
                                    )
                                }),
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
                                        .child("Prefijo de los archivos de audio"),
                                )
                                .child(
                                    Input::new(&app.settings_modal.prefix_input)
                                        .rounded(px(10.0))
                                        .bg(hex(p.surface))
                                        .py_1(),
                                ),
                        ),
                )
                .child(div().h(px(1.0)).w_full().bg(hex(p.border_subtle)))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(
                            div()
                                .text_size(px(16.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(hex(p.accent_foreground))
                                .child("Lectura del texto"),
                        )
                        .child(toggle_row(
                            "toggle-strip-emojis",
                            "Omitir emojis",
                            settings.strip_emojis,
                            p,
                            cx.listener(|this, checked: &bool, _, cx| {
                                this.app_settings.strip_emojis = *checked;
                                let _ = crate::platform::config::save_app_settings(&this.app_settings);
                                cx.notify();
                            }),
                        ))
                        .child(toggle_row(
                            "toggle-strip-code",
                            "Omitir bloques de código",
                            settings.strip_code_blocks,
                            p,
                            cx.listener(|this, checked: &bool, _, cx| {
                                this.app_settings.strip_code_blocks = *checked;
                                let _ = crate::platform::config::save_app_settings(&this.app_settings);
                                cx.notify();
                            }),
                        )),
                ),
        )
}

fn toggle_row(
    id: &'static str,
    label: &'static str,
    checked: bool,
    p: Palette,
    on_change: impl Fn(&bool, &mut Window, &mut App) + 'static,
) -> Div {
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
        .gap_3()
        .child(
            div()
                .text_size(px(13.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(hex(p.foreground))
                .child(label),
        )
        .child(
            Switch::new(id)
                .checked(checked)
                .color(hex(p.accent))
                .on_change(on_change),
        )
}
