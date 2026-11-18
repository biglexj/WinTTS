use crate::models::{PlaybackState, SpeechSettings, SystemVoice, VoiceProvider};
use crate::theme::Palette;
use crate::theme::adapter::hex;
use crate::ui::app::WinTtsApp;
use crate::ui::voice_selector::render_voice_trigger;
use crate::ui::widgets::{base_button, danger_button, pill, primary_button, section_label};
use gpui_kit::assets::IconName;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::slider::{Slider, SliderState};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

pub struct SidebarParams<'a> {
    pub voices: &'a [SystemVoice],
    pub settings: &'a SpeechSettings,
    pub playback_state: PlaybackState,
    pub is_exporting: bool,
    pub piper_active: bool,
    pub system_voice_languages: &'a [String],
    pub open_dropdown: Option<VoiceProvider>,
    pub volume_slider: &'a Entity<SliderState>,
    pub rate_slider: &'a Entity<SliderState>,
    pub pitch_slider: &'a Entity<SliderState>,
}

pub fn filter_system_voices(voices: &[SystemVoice], languages: &[String]) -> Vec<SystemVoice> {
    let raw: Vec<SystemVoice> = voices
        .iter()
        .filter(|v| v.provider == VoiceProvider::System)
        .cloned()
        .collect();
    if languages.is_empty() || languages.iter().any(|l| l == "all") {
        return raw;
    }
    let filtered: Vec<SystemVoice> = raw
        .iter()
        .filter(|v| {
            let culture = v.culture.to_lowercase();
            let name = v.name.to_lowercase();
            languages.iter().any(|lang| {
                let l = lang.to_lowercase();
                culture.starts_with(&l)
                    || culture.contains(&format!("-{l}"))
                    || culture.contains(&format!("_{l}"))
                    || (l == "en"
                        && (name.contains("english")
                            || name.contains("inglés")
                            || name.contains("david")
                            || name.contains("zira")
                            || name.contains("mark")))
                    || (l == "es"
                        && (name.contains("spanish")
                            || name.contains("español")
                            || name.contains("helena")
                            || name.contains("sabina")
                            || name.contains("pablo")
                            || name.contains("raul")))
                    || (l == "fr" && (name.contains("french") || name.contains("français")))
                    || (l == "de" && (name.contains("german") || name.contains("deutsch")))
                    || (l == "it" && (name.contains("italian") || name.contains("italiano")))
                    || (l == "pt" && (name.contains("portuguese") || name.contains("português")))
                    || (l == "ja" && (name.contains("japanese") || name.contains("japonés")))
                    || (l == "zh" && (name.contains("chinese") || name.contains("chino")))
            })
        })
        .cloned()
        .collect();
    if filtered.is_empty() { raw } else { filtered }
}

pub fn render_sidebar(
    params: SidebarParams<'_>,
    p: Palette,
    cx: &mut Context<WinTtsApp>,
) -> Div {
    let current_voice = params
        .settings
        .voice_name
        .as_deref()
        .and_then(|name| params.voices.iter().find(|v| v.name == name));
    let is_piper_active = current_voice.is_some_and(|v| v.provider == VoiceProvider::Piper);
    let is_system_active = current_voice.is_some() && !is_piper_active;

    let system_voices = filter_system_voices(params.voices, params.system_voice_languages);
    let piper_voices: Vec<SystemVoice> = params
        .voices
        .iter()
        .filter(|v| v.provider == VoiceProvider::Piper)
        .cloned()
        .collect();

    let (play_label, play_icon) = match params.playback_state {
        PlaybackState::Speaking => ("Pausar", IconName::Pause),
        PlaybackState::Paused => ("Reanudar", IconName::Play),
        PlaybackState::Stopping => ("Deteniendo…", IconName::Play),
        _ => ("Reproducir", IconName::Play),
    };
    let play_disabled = params.playback_state == PlaybackState::Stopping || params.voices.is_empty();
    let stop_disabled = params.playback_state == PlaybackState::Idle;

    div()
        .w(px(270.0))
        .min_w(px(270.0))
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
                .id("sidebar-scroll")
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .w_full()
                .pr_2()
                .overflow_y_scrollbar()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .text_size(px(20.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(hex(p.accent_foreground))
                        .child("Documento"),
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
                                    base_button(
                                        "doc-open",
                                        "Abrir",
                                        Some(IconName::FolderOpen),
                                        false,
                                        p,
                                    )
                                    .flex_1()
                                    .h(px(34.0))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.open_document(cx);
                                    })),
                                )
                                .child(
                                    base_button(
                                        "doc-save",
                                        "Guardar",
                                        Some(IconName::Save),
                                        false,
                                        p,
                                    )
                                    .flex_1()
                                    .h(px(34.0))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.save_document(cx);
                                    })),
                                ),
                        )
                        .child(
                            base_button(
                                "doc-save-as",
                                "Guardar como",
                                Some(IconName::Save),
                                false,
                                p,
                            )
                            .w_full()
                            .h(px(34.0))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.save_document_as(cx);
                            })),
                        ),
                )
                .child(div().h(px(1.0)).w_full().my_1().bg(hex(p.border_subtle)))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .text_size(px(20.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(hex(p.accent_foreground))
                                .child("Narración"),
                        )
                        .child(
                            div()
                                .text_size(px(13.0))
                                .text_color(hex(p.secondary_foreground))
                                .child("Ajusta cómo quieres escuchar y exportar el texto."),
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
                                .items_center()
                                .justify_between()
                                .child(section_label("VOZ DEL SISTEMA", p))
                                .when(is_system_active, |d| d.child(pill("ACTIVA", p.accent_foreground, p))),
                        )
                        .child(render_voice_trigger(
                            "voice-system-trigger",
                            VoiceProvider::System,
                            &system_voices,
                            if is_system_active {
                                params.settings.voice_name.as_deref()
                            } else {
                                None
                            },
                            is_system_active,
                            params.playback_state == PlaybackState::Stopping,
                            "Seleccionar voz del sistema…",
                            params.open_dropdown == Some(VoiceProvider::System),
                            p,
                            cx,
                        )),
                )
                .when(params.piper_active, |d| {
                    d.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(section_label("VOZ PIPER (NEURAL)", p))
                                    .when(is_piper_active, |row| {
                                        row.child(pill("ACTIVA", p.piper_accent, p))
                                    }),
                            )
                            .child(render_voice_trigger(
                                "voice-piper-trigger",
                                VoiceProvider::Piper,
                                &piper_voices,
                                if is_piper_active {
                                    params.settings.voice_name.as_deref()
                                } else {
                                    None
                                },
                                is_piper_active,
                                params.playback_state == PlaybackState::Stopping,
                                "Seleccionar voz neuronal…",
                                params.open_dropdown == Some(VoiceProvider::Piper),
                                p,
                                cx,
                            )),
                    )
                })
                .child(slider_field(
                    "VOLUMEN",
                    format!("{}%", params.settings.volume),
                    params.volume_slider,
                    p,
                ))
                .child(slider_field(
                    "VELOCIDAD",
                    format_signed(params.settings.rate),
                    params.rate_slider,
                    p,
                ))
                .child(slider_field(
                    "TONO",
                    format_signed(params.settings.pitch),
                    params.pitch_slider,
                    p,
                ))
                .child(div().h(px(1.0)).w_full().my_1().bg(hex(p.border_subtle)))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2p5()
                        .child(
                            primary_button("btn-play-pause", play_label, Some(play_icon), play_disabled, p)
                                .h(px(48.0))
                                .w_full()
                                .text_size(px(15.0))
                                .when(!play_disabled, |d| {
                                    d.on_click(cx.listener(|this, _, _, cx| {
                                        this.toggle_play_pause(cx);
                                    }))
                                }),
                        )
                        .child(
                            danger_button("btn-stop", "Detener", Some(IconName::Square), stop_disabled, p)
                                .h(px(44.0))
                                .w_full()
                                .when(!stop_disabled, |d| {
                                    d.on_click(cx.listener(|this, _, _, cx| {
                                        this.stop_playback(cx);
                                    }))
                                }),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .gap_2()
                                .child(
                                    base_button(
                                        "btn-export-wav",
                                        "WAV",
                                        Some(IconName::Download),
                                        params.is_exporting,
                                        p,
                                    )
                                    .flex_1()
                                    .h(px(42.0))
                                    .when(!params.is_exporting, |d| {
                                        d.on_click(cx.listener(|this, _, _, cx| {
                                            this.export_audio("wav", cx);
                                        }))
                                    }),
                                )
                                .child(
                                    base_button(
                                        "btn-export-mp3",
                                        "MP3",
                                        Some(IconName::Download),
                                        params.is_exporting,
                                        p,
                                    )
                                    .flex_1()
                                    .h(px(42.0))
                                    .when(!params.is_exporting, |d| {
                                        d.on_click(cx.listener(|this, _, _, cx| {
                                            this.export_audio("mp3", cx);
                                        }))
                                    }),
                                ),
                        ),
                ),
        )
}

fn slider_field(label: &str, value_text: String, state: &Entity<SliderState>, p: Palette) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_1p5()
        .child(section_label(label.to_string(), p))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_3()
                .child(div().flex_1().child(Slider::new(state)))
                .child(
                    div()
                        .min_w(px(36.0))
                        .text_right()
                        .text_size(px(13.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(hex(p.foreground))
                        .child(value_text),
                ),
        )
}

fn format_signed(val: i32) -> String {
    if val > 0 {
        format!("+{val}")
    } else {
        val.to_string()
    }
}
