use crate::features::document::{self, DocumentStats};
use crate::features::speech::SpeechSettings;
use crate::platform::config;
use crate::ui::app::{WinTtsApp, is_dark_appearance};
use crate::ui::modals::settings::SettingsModalState;
use crate::ui::theme::adapter::apply_theme;
use gpui_kit::component::input::{InputEvent, InputState, TextareaState};
use gpui_kit::component::slider::{SliderEvent, SliderState};
use gpui_kit::*;
use std::time::Duration;

pub struct AppControls {
    pub editor_state: Entity<TextareaState>,
    pub voice_search_input: Entity<InputState>,
    pub volume_slider: Entity<SliderState>,
    pub rate_slider: Entity<SliderState>,
    pub pitch_slider: Entity<SliderState>,
    pub subscriptions: Vec<Subscription>,
}

pub fn load_initial_document() -> (String, Option<String>, String, bool, DocumentStats) {
    let (markdown, file_path, file_name, is_dirty) = match config::load_draft() {
        Some(d) => (d.content, d.file_path, d.file_name, d.dirty),
        None => (
            document::INITIAL_SAMPLE_MARKDOWN.to_string(),
            None,
            String::new(),
            false,
        ),
    };
    let stats = document::compute_stats(&markdown);
    (markdown, file_path, file_name, is_dirty, stats)
}

pub fn build_controls_and_subscriptions(
    markdown: &str,
    speech_settings: &SpeechSettings,
    settings_modal: &SettingsModalState,
    window: &mut Window,
    cx: &mut Context<WinTtsApp>,
) -> AppControls {
    let editor_state = cx.new(|cx| {
        TextareaState::new(window, cx)
            .default_value(markdown.to_string())
            .placeholder("Escribe o pega texto en formato Markdown aquí...")
    });
    let voice_search_input = cx.new(|cx| {
        InputState::new(window, cx).placeholder("Buscar voces por nombre o idioma...")
    });
    let volume_slider = cx.new(|_| {
        SliderState::new()
            .min(0.0)
            .max(100.0)
            .step(1.0)
            .default_value(speech_settings.volume as f32)
    });
    let rate_slider = cx.new(|_| {
        SliderState::new()
            .min(-10.0)
            .max(10.0)
            .step(1.0)
            .default_value(speech_settings.rate as f32)
    });
    let pitch_slider = cx.new(|_| {
        SliderState::new()
            .min(-10.0)
            .max(10.0)
            .step(1.0)
            .default_value(speech_settings.pitch as f32)
    });

    let mut subscriptions = Vec::new();

    subscriptions.push(cx.observe_window_appearance(window, |this, window, cx| {
        let dark = is_dark_appearance(window.appearance());
        if this.system_dark != dark {
            this.system_dark = dark;
            let p = this.current_palette();
            apply_theme(p, cx);
            cx.notify();
        }
    }));

    subscriptions.push(cx.subscribe(&editor_state, |this, entity, ev: &InputEvent, cx| {
        if matches!(ev, InputEvent::Change) {
            let next = entity.read(cx).value().to_string();
            if next != this.markdown {
                this.skipped_ranges =
                    document::rebase_skipped_ranges(&this.skipped_ranges, &this.markdown, &next);
                this.markdown = next;
                this.is_dirty = true;
                this.stats = document::compute_stats(&document::readable_text(
                    &this.markdown,
                    &this.skipped_ranges,
                ));
                this.sync_draft();
                cx.notify();
            }
        }
    }));

    subscriptions.push(cx.subscribe(&voice_search_input, |_, _, ev: &InputEvent, cx| {
        if matches!(ev, InputEvent::Change) {
            cx.notify();
        }
    }));

    subscriptions.push(cx.subscribe(
        &settings_modal.prefix_input,
        |this, entity, ev: &InputEvent, cx| {
            if matches!(ev, InputEvent::Change) {
                let next = entity.read(cx).value().to_string();
                if next != this.app_settings.default_save_prefix {
                    this.app_settings.default_save_prefix = next;
                    let _ = config::save_app_settings(&this.app_settings);
                }
            }
        },
    ));

    subscriptions.push(cx.subscribe(
        &settings_modal.piper_binary_input,
        |this, entity, ev: &InputEvent, cx| {
            if matches!(ev, InputEvent::Change) {
                let next = entity.read(cx).value().to_string();
                if next != this.app_settings.piper_binary_path {
                    this.app_settings.piper_binary_path = next;
                    let _ = config::save_app_settings(&this.app_settings);
                    this.refresh_voices_and_piper(cx);
                }
            }
        },
    ));

    subscriptions.push(cx.subscribe(
        &settings_modal.piper_models_dir_input,
        |this, entity, ev: &InputEvent, cx| {
            if matches!(ev, InputEvent::Change) {
                let next = entity.read(cx).value().to_string();
                if next != this.app_settings.piper_models_dir {
                    this.app_settings.piper_models_dir = next;
                    let _ = config::save_app_settings(&this.app_settings);
                    this.refresh_voices_and_piper(cx);
                }
            }
        },
    ));

    subscriptions.push(cx.subscribe(&volume_slider, |this, _, ev: &SliderEvent, cx| {
        let val = match ev {
            SliderEvent::Change(v) | SliderEvent::Release(v) => v.end().round() as i32,
        };
        this.speech_settings.volume = val.clamp(0, 100);
        this.audio_player.set_volume(this.speech_settings.volume);
        let _ = config::save_speech_settings(&this.speech_settings);
        cx.notify();
    }));

    subscriptions.push(cx.subscribe(&rate_slider, |this, _, ev: &SliderEvent, cx| {
        let val = match ev {
            SliderEvent::Change(v) | SliderEvent::Release(v) => v.end().round() as i32,
        };
        this.speech_settings.rate = val.clamp(-10, 10);
        let _ = config::save_speech_settings(&this.speech_settings);
        cx.notify();
    }));

    subscriptions.push(cx.subscribe(&pitch_slider, |this, _, ev: &SliderEvent, cx| {
        let val = match ev {
            SliderEvent::Change(v) | SliderEvent::Release(v) => v.end().round() as i32,
        };
        this.speech_settings.pitch = val.clamp(-10, 10);
        let _ = config::save_speech_settings(&this.speech_settings);
        cx.notify();
    }));

    cx.spawn(async move |view, cx| {
        let executor = cx.background_executor().clone();
        loop {
            executor.timer(Duration::from_millis(80)).await;
            if view.update(cx, |view, cx| view.tick_playback(cx)).is_err() {
                break;
            }
        }
    })
    .detach();

    AppControls {
        editor_state,
        voice_search_input,
        volume_slider,
        rate_slider,
        pitch_slider,
        subscriptions,
    }
}
