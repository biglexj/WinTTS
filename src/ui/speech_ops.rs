use crate::features::document::{self, preprocessor};
use crate::features::piper::{self, PIPER_POPULAR_MODELS};
use crate::features::speech::{PlaybackState, SystemVoice, VoiceProvider, tts};
use crate::platform::config;
use crate::ui::app::WinTtsApp;
use gpui_kit::base::TextSelection;
use gpui_kit::*;

impl WinTtsApp {
    pub fn selected_voice(&self) -> Option<SystemVoice> {
        let name = self.speech_settings.voice_name.as_deref()?;
        self.voices.iter().find(|v| v.name == name).cloned()
    }

    pub fn sync_draft(&self) {
        let _ = config::save_draft(&config::StoredDraft {
            file_path: self.file_path.clone(),
            file_name: self.file_name.clone(),
            content: self.markdown.clone(),
            dirty: self.is_dirty,
        });
    }

    pub fn toggle_play_pause(&mut self, cx: &mut Context<Self>) {
        match self.playback_state {
            PlaybackState::Speaking => {
                self.audio_player.pause();
                self.playback_state = PlaybackState::Paused;
                self.status_text = "Lectura en pausa.".into();
                cx.notify();
            }
            PlaybackState::Paused => {
                self.audio_player.resume();
                self.playback_state = PlaybackState::Speaking;
                self.status_text = "Reanudando lectura…".into();
                cx.notify();
            }
            _ => {
                let readable = document::readable_text(&self.markdown, &self.skipped_ranges);
                self.speak_text(readable, "Leyendo documento", cx);
            }
        }
    }

    pub fn stop_playback(&mut self, cx: &mut Context<Self>) {
        self.audio_player.stop();
        self.playback_state = PlaybackState::Idle;
        self.progress_percent = 0;
        self.status_text = "Lectura detenida.".into();
        TextSelection::clear_for_window(self.window_id, cx);
        cx.notify();
    }

    pub fn speak_text(&mut self, text: String, status: &str, cx: &mut Context<Self>) {
        let clean = preprocessor::prepare_text_with_options(
            &text,
            self.app_settings.strip_emojis,
            self.app_settings.strip_code_blocks,
        );
        if clean.trim().is_empty() {
            self.status_text = "No hay texto legible en el alcance elegido.".into();
            cx.notify();
            return;
        }

        self.audio_player.stop();
        self.progress_percent = 0;
        self.playback_state = PlaybackState::Speaking;

        let voice = self.selected_voice();
        let speech = self.speech_settings.clone();
        let volume = speech.volume;

        if let Some(v) = voice.filter(|v| v.provider == VoiceProvider::Piper) {
            let model_id = v.id.trim_start_matches("piper-").to_string();
            let Some(model_path) = self
                .piper_installed
                .iter()
                .find(|m| m.id == model_id)
                .map(|m| m.path.clone())
            else {
                self.playback_state = PlaybackState::Error;
                self.status_text = format!("El modelo '{model_id}' no está instalado.");
                cx.notify();
                return;
            };
            if !self.piper_engine_ready {
                self.playback_state = PlaybackState::Error;
                self.status_text = "El motor Piper no está instalado.".into();
                cx.notify();
                return;
            }
            let binary_path = self.app_settings.piper_binary_path.clone();
            let rate_mult = if speech.rate >= 0 {
                1.0 + (speech.rate as f64 / 10.0)
            } else {
                1.0 + (speech.rate as f64 / 10.0) * 0.5
            };
            let length_scale = 1.0 / rate_mult.clamp(0.5, 2.5);
            let out_wav = config::cache_dir()
                .join(format!("piper_{model_id}.wav"))
                .to_string_lossy()
                .to_string();

            self.status_text = "Preparando la voz neural…".into();
            cx.notify();

            let runtime = self.runtime.clone();
            cx.spawn(async move |this, cx| {
                let res = runtime
                    .spawn_blocking(move || {
                        piper::synthesize(
                            &binary_path,
                            &model_path,
                            &clean,
                            &out_wav,
                            Some(length_scale),
                        )
                    })
                    .await;
                let _ = this.update(cx, |this, cx| {
                    match res {
                        Ok(Ok(wav_path)) => match this.audio_player.play_wav_file(&wav_path, volume) {
                            Ok(()) => {
                                this.playback_state = PlaybackState::Speaking;
                                this.status_text = "Leyendo con voz neural…".into();
                            }
                            Err(err) => {
                                this.playback_state = PlaybackState::Error;
                                this.status_text = err;
                            }
                        },
                        Ok(Err(err)) => {
                            this.playback_state = PlaybackState::Error;
                            this.status_text = format!("Error de voz neural: {err}");
                        }
                        Err(err) => {
                            this.playback_state = PlaybackState::Error;
                            this.status_text = format!("La síntesis falló: {err}");
                        }
                    }
                    cx.notify();
                });
            })
            .detach();
            return;
        }

        self.status_text = status.to_string();
        cx.notify();

        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let res = runtime
                .spawn_blocking(move || tts::synthesize_system_wav_bytes(&clean, &speech))
                .await;
            let _ = this.update(cx, |this, cx| {
                match res {
                    Ok(Ok(bytes)) => match this.audio_player.play_wav_bytes(&bytes, volume) {
                        Ok(()) => this.playback_state = PlaybackState::Speaking,
                        Err(err) => {
                            this.playback_state = PlaybackState::Error;
                            this.status_text = err;
                        }
                    },
                    Ok(Err(err)) => {
                        this.playback_state = PlaybackState::Error;
                        this.status_text = format!("Error de síntesis: {err}");
                    }
                    Err(err) => {
                        this.playback_state = PlaybackState::Error;
                        this.status_text = format!("La síntesis falló: {err}");
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn selection_byte_range(&self, window: &mut Window, cx: &mut App) -> Option<(usize, usize)> {
        if !self.is_preview {
            let range = self.editor_state.read(cx).selected_range();
            if range.end > range.start && range.end <= self.markdown.len() {
                return Some((range.start, range.end));
            }
            return None;
        }
        let selected = TextSelection::selected_text(window, cx);
        let trimmed = selected.trim();
        if trimmed.is_empty() {
            return None;
        }
        if let Some(pos) = self.markdown.find(&selected) {
            return Some((pos, pos + selected.len()));
        }
        if let Some(pos) = self.markdown.find(trimmed) {
            return Some((pos, pos + trimmed.len()));
        }
        None
    }

    pub fn read_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((start, end)) = self.selection_byte_range(window, cx) else {
            self.status_text = "Selecciona primero el fragmento que deseas leer.".into();
            cx.notify();
            return;
        };
        let text = document::readable_selection(&self.markdown, start, end, &self.skipped_ranges);
        if text.is_empty() {
            self.status_text = "El fragmento seleccionado está vacío u omitido.".into();
            cx.notify();
            return;
        }
        self.speak_text(text, "Leyendo selección", cx);
    }

    pub fn skip_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ok = self
            .selection_byte_range(window, cx)
            .is_some_and(|(s, e)| {
                document::mark_range_skipped(&mut self.skipped_ranges, &self.markdown, s, e)
            });
        self.stats = document::compute_stats(&document::readable_text(
            &self.markdown,
            &self.skipped_ranges,
        ));
        if ok {
            TextSelection::clear(window, cx);
        }
        self.status_text = if ok {
            "La selección se omitirá en lectura y exportación.".into()
        } else {
            "Selecciona primero el fragmento que deseas omitir.".into()
        };
        cx.notify();
    }

    pub fn include_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ok = self
            .selection_byte_range(window, cx)
            .is_some_and(|(s, e)| {
                document::include_range(&mut self.skipped_ranges, &self.markdown, s, e)
            });
        self.stats = document::compute_stats(&document::readable_text(
            &self.markdown,
            &self.skipped_ranges,
        ));
        if ok {
            TextSelection::clear(window, cx);
        }
        self.status_text = if ok {
            "La selección volverá a incluirse.".into()
        } else {
            "Selecciona primero el fragmento omitido que deseas incluir.".into()
        };
        cx.notify();
    }

    pub fn clear_skips(&mut self, cx: &mut Context<Self>) {
        self.skipped_ranges.clear();
        self.stats = document::compute_stats(&self.markdown);
        self.status_text = "Se eliminaron todas las omisiones.".into();
        cx.notify();
    }

    pub fn piper_voice_summary(&self) -> Vec<SystemVoice> {
        if !self.piper_engine_ready {
            return Vec::new();
        }
        self.piper_installed
            .iter()
            .filter_map(|inst| PIPER_POPULAR_MODELS.iter().find(|m| m.id == inst.id))
            .map(|item| SystemVoice {
                id: format!("piper-{}", item.id),
                name: format!("Piper Neural — {}", item.name),
                culture: item.locale.to_string(),
                gender: item.gender.to_string(),
                provider: VoiceProvider::Piper,
            })
            .collect()
    }
}
