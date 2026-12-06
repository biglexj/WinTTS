pub mod appearance_tab;
pub mod piper_catalog;
pub mod piper_tab;
pub mod preferences_tab;
pub mod voices_tab;

use crate::features::speech::SystemVoice;
use crate::platform::config::AppSettings;
use crate::ui::app::WinTtsApp;
use crate::ui::components::widgets::{base_button, icon};
use crate::ui::theme::Palette;
use crate::ui::theme::adapter::{hex, hexa};
use gpui_kit::assets::IconName;
use gpui_kit::component::input::InputState;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    Preferences,
    SystemVoices,
    Piper,
}

pub struct SettingsModalState {
    pub is_open: bool,
    pub active_tab: SettingsTab,
    pub sample_rate_open: bool,
    pub prefix_input: Entity<InputState>,
    pub piper_binary_input: Entity<InputState>,
    pub piper_models_dir_input: Entity<InputState>,
    pub language_filter: String,
    pub test_status: Option<String>,
    pub install_status: Option<String>,
    pub is_testing: bool,
}

impl SettingsModalState {
    pub fn new(settings: &AppSettings, window: &mut Window, cx: &mut App) -> Self {
        Self {
            is_open: false,
            active_tab: SettingsTab::Preferences,
            sample_rate_open: false,
            prefix_input: cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value(settings.default_save_prefix.clone())
                    .placeholder("WinTTS-")
            }),
            piper_binary_input: cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value(settings.piper_binary_path.clone())
                    .placeholder("Ruta de piper.exe")
            }),
            piper_models_dir_input: cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value(settings.piper_models_dir.clone())
                    .placeholder("Carpeta predeterminada de modelos")
            }),
            language_filter: "all".to_string(),
            test_status: None,
            install_status: None,
            is_testing: false,
        }
    }

    pub fn sync_from(&mut self, settings: &AppSettings, window: &mut Window, cx: &mut App) {
        self.sample_rate_open = false;
        self.test_status = None;
        self.install_status = None;
        if self.prefix_input.read(cx).value() != settings.default_save_prefix {
            self.prefix_input.update(cx, |input, cx| {
                input.set_value(settings.default_save_prefix.clone(), window, cx)
            });
        }
        if self.piper_binary_input.read(cx).value() != settings.piper_binary_path {
            self.piper_binary_input.update(cx, |input, cx| {
                input.set_value(settings.piper_binary_path.clone(), window, cx)
            });
        }
        if self.piper_models_dir_input.read(cx).value() != settings.piper_models_dir {
            self.piper_models_dir_input.update(cx, |input, cx| {
                input.set_value(settings.piper_models_dir.clone(), window, cx)
            });
        }
    }
}

pub fn render_settings_modal(
    app: &WinTtsApp,
    voices: &[SystemVoice],
    p: Palette,
    cx: &mut Context<WinTtsApp>,
) -> Stateful<Div> {
    let active_tab = app.settings_modal.active_tab;

    div()
        .id("settings-scrim")
        .absolute()
        .inset_0()
        .occlude()
        .child(
            div()
                .absolute()
                .inset_0()
                .overflow_hidden()
                .children(app.modal_backdrop.as_ref().cloned().map(|backdrop| {
                    img(backdrop)
                        .absolute()
                        .inset_0()
                        .size_full()
                        .object_fit(ObjectFit::Cover)
                }))
                .child(div().absolute().inset_0().bg(hexa(p.background, 0.70))),
        )
        .flex()
        .items_center()
        .justify_center()
        .p_5()
        .on_click(cx.listener(|this, _, window, cx| {
            cx.stop_propagation();
            this.close_settings(Some(window), cx);
        }))
        .child(
            div()
                .id("settings-card")
                .w(px(860.0))
                .max_w_full()
                .h(px(640.0))
                .max_h(relative(0.92))
                .rounded(px(16.0))
                .bg(hex(p.surface_raised))
                .border_1()
                .border_color(hex(p.border_subtle))
                .overflow_hidden()
                .flex()
                .flex_col()
                .occlude()
                .on_click(|_, _, cx| cx.stop_propagation())
                .child(
                    div()
                        .px_6()
                        .py_4()
                        .border_b_1()
                        .border_color(hex(p.border_subtle))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_3()
                                .child(
                                    div()
                                        .size(px(38.0))
                                        .rounded(px(10.0))
                                        .bg(hexa(p.accent, 0.14))
                                        .border_1()
                                        .border_color(hexa(p.accent_foreground, 0.35))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(icon(IconName::Settings, p.accent_foreground, 18.0)),
                                )
                                .child(
                                    div()
                                        .text_size(px(17.0))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(hex(p.foreground))
                                        .child("Configuración"),
                                ),
                        )
                        .child(
                            div()
                                .id("settings-close-x")
                                .size(px(34.0))
                                .rounded(px(8.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(move |s| s.bg(hex(p.surface_hover)))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.close_settings(Some(window), cx);
                                }))
                                .child(icon(IconName::X, p.secondary_foreground, 16.0)),
                        ),
                )
                .child(
                    div()
                        .px_6()
                        .border_b_1()
                        .border_color(hex(p.border_subtle))
                        .flex()
                        .flex_row()
                        .gap_2()
                        .child(tab_button(
                            "tab-prefs",
                            "Preferencias",
                            IconName::SlidersHorizontal,
                            SettingsTab::Preferences,
                            active_tab,
                            p,
                            cx,
                        ))
                        .child(tab_button(
                            "tab-system",
                            "Voces del sistema",
                            IconName::Mic,
                            SettingsTab::SystemVoices,
                            active_tab,
                            p,
                            cx,
                        ))
                        .child(tab_button(
                            "tab-piper",
                            "Piper",
                            IconName::Brain,
                            SettingsTab::Piper,
                            active_tab,
                            p,
                            cx,
                        )),
                )
                .child(if active_tab == SettingsTab::Piper {
                    div()
                        .flex_1()
                        .min_h_0()
                        .w_full()
                        .px_6()
                        .py_4()
                        .flex()
                        .flex_col()
                        .overflow_hidden()
                        .child(piper_tab::render_piper_tab(app, p, cx))
                        .into_any_element()
                } else {
                    div()
                        .id("settings-body-scroll")
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_h_0()
                        .w_full()
                        .px_6()
                        .py_5()
                        .overflow_y_scrollbar()
                        .child(match active_tab {
                            SettingsTab::Preferences => {
                                preferences_tab::render_preferences_tab(app, p, cx).into_any_element()
                            }
                            SettingsTab::SystemVoices => {
                                voices_tab::render_voices_tab(app, voices, p, cx).into_any_element()
                            }
                            SettingsTab::Piper => div().into_any_element(),
                        })
                        .into_any_element()
                })
                .child(
                    div()
                        .px_6()
                        .py_3p5()
                        .border_t_1()
                        .border_color(hex(p.border_subtle))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            div()
                                .text_size(px(12.0))
                                .text_color(hex(p.secondary_foreground))
                                .child("Los cambios se aplican y guardan automáticamente."),
                        )
                        .child(
                            base_button("settings-close", "Cerrar", None, false, p)
                                .h(px(36.0))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.close_settings(Some(window), cx);
                                })),
                        ),
                ),
        )
}

fn tab_button(
    id: impl Into<ElementId>,
    label: &'static str,
    ic: IconName,
    tab: SettingsTab,
    active_tab: SettingsTab,
    p: Palette,
    cx: &mut Context<WinTtsApp>,
) -> Stateful<Div> {
    let active = tab == active_tab;
    let text_color = if active {
        p.accent_foreground
    } else {
        p.secondary_foreground
    };

    div()
        .id(id)
        .px_4()
        .py_3()
        .cursor_pointer()
        .border_b_2()
        .border_color(if active {
            hex(p.accent_foreground)
        } else {
            transparent_black()
        })
        .flex()
        .flex_row()
        .items_center()
        .gap_2()
        .text_size(px(13.0))
        .font_weight(if active {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        })
        .text_color(hex(text_color))
        .when(!active, |d| {
            d.hover(move |s| s.text_color(hex(p.foreground)))
        })
        .on_click(cx.listener(move |this, _, _, cx| {
            this.settings_modal.active_tab = tab;
            this.settings_modal.sample_rate_open = false;
            cx.notify();
        }))
        .child(icon(ic, text_color, 15.0))
        .child(label)
}
