use crate::features::document::{self, preprocessor};
use crate::features::piper;
use crate::features::speech::{VoiceProvider, tts};
use crate::features::updates::{self, UpdateOutcome, UpdateState};
use crate::platform::{config, dialog};
use crate::ui::app::WinTtsApp;
use crate::ui::modals::about_modal::APP_VERSION;
use gpui_kit::*;
use std::path::Path;

impl WinTtsApp {
    pub fn open_document(&mut self, cx: &mut Context<Self>) {
        let Some(path) = dialog::pick_open_file(
            "Abrir documento",
            "Documentos de texto",
            &["md", "markdown", "txt"],
        ) else {
            return;
        };
        self.load_file_from_path(&path, false, cx);
    }

    pub fn load_file_from_path(&mut self, path: &Path, as_unsaved_drop: bool, cx: &mut Context<Self>) {
        let path_str = path.to_string_lossy().to_string();
        match document::read_text_file(&path_str) {
            Ok(res) => {
                self.markdown = res.content;
                self.skipped_ranges.clear();
                self.file_path = if as_unsaved_drop { None } else { res.path };
                self.file_name = res.filename.clone();
                self.is_dirty = false;
                self.stats = document::compute_stats(&self.markdown);
                self.sync_draft();
                self.status_text = if as_unsaved_drop {
                    format!("Archivo cargado: {} (aún sin guardar en disco)", res.filename)
                } else {
                    "Documento abierto.".into()
                };
            }
            Err(err) => {
                self.status_text = err;
            }
        }
        cx.notify();
    }

    pub fn save_document(&mut self, cx: &mut Context<Self>) {
        let Some(target) = self.file_path.clone() else {
            self.save_document_as(cx);
            return;
        };
        match document::save_text_file(&target, &self.markdown) {
            Ok(()) => {
                self.is_dirty = false;
                self.sync_draft();
                self.status_text = "Documento guardado.".into();
            }
            Err(err) => self.status_text = err,
        }
        cx.notify();
    }

    pub fn save_document_as(&mut self, cx: &mut Context<Self>) {
        let suggestion = if self.file_name.is_empty() {
            "documento.md"
        } else {
            &self.file_name
        };
        let Some(path) = dialog::pick_save_file(
            "Guardar documento",
            suggestion,
            "Markdown",
            &["md", "txt"],
            "md",
        ) else {
            return;
        };
        let target = path.to_string_lossy().to_string();
        match document::save_text_file(&target, &self.markdown) {
            Ok(()) => {
                self.file_path = Some(target);
                self.file_name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("documento.md")
                    .to_string();
                self.is_dirty = false;
                self.sync_draft();
                self.status_text = "Documento guardado.".into();
            }
            Err(err) => self.status_text = err,
        }
        cx.notify();
    }

    pub fn export_audio(&mut self, format: &'static str, cx: &mut Context<Self>) {
        let readable = document::readable_text(&self.markdown, &self.skipped_ranges);
        if readable.trim().is_empty() {
            self.status_text = "No hay texto legible para exportar.".into();
            cx.notify();
            return;
        }
        let default_name = format!("{}export.{format}", self.app_settings.default_save_prefix);
        let filter_name = if format == "mp3" {
            "Audio MP3 (*.mp3)"
        } else {
            "Audio WAV (*.wav)"
        };
        let Some(dest) = dialog::pick_save_file(
            &format!("Exportar narración {}", format.to_uppercase()),
            &default_name,
            filter_name,
            &[format],
            format,
        ) else {
            return;
        };
        let dest_str = dest.to_string_lossy().to_string();
        self.is_exporting = true;
        self.status_text = format!("Generando audio {}…", format.to_uppercase());
        cx.notify();

        let voice = self.selected_voice();
        let speech = self.speech_settings.clone();
        let strip_emojis = self.app_settings.strip_emojis;
        let strip_code = self.app_settings.strip_code_blocks;
        let runtime = self.runtime.clone();

        if let Some(v) = voice.filter(|v| v.provider == VoiceProvider::Piper) {
            let model_id = v.id.trim_start_matches("piper-").to_string();
            let model_path = self
                .piper_installed
                .iter()
                .find(|m| m.id == model_id)
                .map(|m| m.path.clone());
            let binary_path = self.app_settings.piper_binary_path.clone();
            let clean = preprocessor::prepare_text_with_options(&readable, strip_emojis, strip_code);
            let rate_mult = if speech.rate >= 0 {
                1.0 + (speech.rate as f64 / 10.0)
            } else {
                1.0 + (speech.rate as f64 / 10.0) * 0.5
            };
            let length_scale = 1.0 / rate_mult.clamp(0.5, 2.5);
            let temp_wav = config::cache_dir()
                .join(format!("piper_export_{model_id}.wav"))
                .to_string_lossy()
                .to_string();

            cx.spawn(async move |this, cx| {
                let res = runtime
                    .spawn(async move {
                        let m_path = model_path.ok_or_else(|| {
                            format!("El modelo '{model_id}' no está instalado en este equipo.")
                        })?;
                        let wav = tokio::task::spawn_blocking(move || {
                            piper::synthesize(
                                &binary_path,
                                &m_path,
                                &clean,
                                &temp_wav,
                                Some(length_scale),
                            )
                        })
                        .await
                        .map_err(|e| e.to_string())??;
                        tts::export_wav_file(&wav, &dest_str, format).await
                    })
                    .await;
                let _ = this.update(cx, |this, cx| {
                    this.is_exporting = false;
                    match res {
                        Ok(Ok(_)) => {
                            this.status_text =
                                format!("Audio {} guardado exitosamente.", format.to_uppercase());
                        }
                        Ok(Err(err)) => this.status_text = format!("Error al exportar audio: {err}"),
                        Err(err) => this.status_text = format!("Error al exportar audio: {err}"),
                    }
                    cx.notify();
                });
            })
            .detach();
            return;
        }

        cx.spawn(async move |this, cx| {
            let res = runtime
                .spawn(async move {
                    tts::export_to_audio(
                        &readable,
                        &dest_str,
                        &speech,
                        format,
                        strip_emojis,
                        strip_code,
                    )
                    .await
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.is_exporting = false;
                match res {
                    Ok(Ok(_)) => {
                        this.status_text =
                            format!("Audio {} guardado exitosamente.", format.to_uppercase());
                    }
                    Ok(Err(err)) => this.status_text = format!("Error al exportar audio: {err}"),
                    Err(err) => this.status_text = format!("Error al exportar audio: {err}"),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn open_about(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_voice_dropdown = None;
        self.about_backdrop = crate::platform::modal_backdrop::capture(window);
        self.is_about_open = true;
        cx.notify();
    }

    pub fn close_about(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        self.is_about_open = false;
        self.about_backdrop = None;
        cx.notify();
    }

    pub fn check_updates(&mut self, manual: bool, cx: &mut Context<Self>) {
        if matches!(self.update_state, UpdateState::Checking) {
            return;
        }
        self.update_state = UpdateState::Checking;
        if manual {
            self.update_toast = None;
        }
        cx.notify();
        let task = self.runtime.spawn(updates::check(APP_VERSION));
        cx.spawn(async move |this, cx| {
            let outcome = task
                .await
                .unwrap_or_else(|_| Err("Se interrumpió la consulta.".into()));
            let show_toast = manual
                && match &outcome {
                    Ok(UpdateOutcome::Current(_)) => true,
                    Ok(UpdateOutcome::Ahead(_)) => !cfg!(debug_assertions),
                    _ => false,
                };
            let mut active_nonce = None;
            let _ = this.update(cx, |this, cx| {
                this.update_state = match outcome {
                    Ok(res) => UpdateState::Done(res),
                    Err(err) => UpdateState::Failed(err),
                };
                if show_toast {
                    this.toast_nonce += 1;
                    active_nonce = Some(this.toast_nonce);
                    this.update_toast = Some("No se han encontrado actualizaciones".into());
                }
                cx.notify();
            });
            if let Some(nonce) = active_nonce {
                cx.background_executor()
                    .timer(std::time::Duration::from_secs(4))
                    .await;
                let _ = this.update(cx, |this, cx| {
                    if this.toast_nonce == nonce {
                        this.update_toast = None;
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }
}
