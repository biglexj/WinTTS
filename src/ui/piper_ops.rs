use crate::models::{
    DEFAULT_PIPER_MODEL_ID, PIPER_POPULAR_MODELS, PiperDownloadProgress, PiperEngineProgress,
};
use crate::services::{config, dialog, piper};
use crate::theme::adapter::apply_theme;
use crate::ui::app::WinTtsApp;
use gpui_kit::*;
use std::sync::{Arc, atomic::{AtomicU64, Ordering}};
use std::time::Duration;

impl WinTtsApp {
    pub fn refresh_voices_and_piper(&mut self, cx: &mut Context<Self>) {
        let models_dir = config::effective_piper_models_dir(&self.app_settings.piper_models_dir);
        self.piper_installed = piper::list_installed_models(&models_dir);
        self.piper_engine_ready = piper::engine_available(&self.app_settings.piper_binary_path);
        self.app_settings.installed_piper_models =
            self.piper_installed.iter().map(|m| m.id.clone()).collect();
        let _ = config::save_app_settings(&self.app_settings);

        let mut all = self.system_voices.clone();
        all.extend(self.piper_voice_summary());
        self.voices = all;

        if self.voices.is_empty() {
            self.status_text = "No se encontraron voces habilitadas en el sistema.".into();
        } else if self
            .speech_settings
            .voice_name
            .as_deref()
            .is_none_or(|name| !self.voices.iter().any(|v| v.name == name))
        {
            if let Some(prev) = self.speech_settings.voice_name.clone() {
                self.status_text = format!(
                    "La voz '{prev}' ya no está disponible. Se usará la primera voz habilitada."
                );
            }
            self.speech_settings.voice_name = self.voices.first().map(|v| v.name.clone());
            let _ = config::save_speech_settings(&self.speech_settings);
        }
        cx.notify();
    }

    pub fn open_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_voice_dropdown = None;
        self.settings_modal.sync_from(&self.app_settings, window, cx);
        self.settings_modal.is_open = true;
        cx.notify();
    }

    pub fn open_about(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        self.open_voice_dropdown = None;
        self.is_about_open = true;
        cx.notify();
    }

    pub fn close_settings(&mut self, cx: &mut Context<Self>) {
        self.settings_modal.is_open = false;
        self.settings_modal.sample_rate_open = false;
        let p = self.app_settings.appearance.palette(self.system_dark);
        apply_theme(p, cx);
        cx.notify();
    }

    pub fn save_settings_modal(&mut self, cx: &mut Context<Self>) {
        let mut next = self.settings_modal.draft.clone();
        next.default_save_prefix = self.settings_modal.prefix_input.read(cx).value().to_string();
        next.piper_binary_path = self
            .settings_modal
            .piper_binary_input
            .read(cx)
            .value()
            .to_string();
        next.piper_models_dir = self
            .settings_modal
            .piper_models_dir_input
            .read(cx)
            .value()
            .to_string();

        self.app_settings = next;
        let _ = config::save_app_settings(&self.app_settings);
        let p = self.app_settings.appearance.palette(self.system_dark);
        apply_theme(p, cx);
        self.settings_modal.is_open = false;
        self.settings_modal.sample_rate_open = false;
        self.refresh_voices_and_piper(cx);
        self.status_text = "Configuración actualizada correctamente.".into();
        cx.notify();
    }

    pub fn toggle_voice_language(&mut self, code: &str, cx: &mut Context<Self>) {
        let current = &self.settings_modal.draft.system_voice_languages;
        let next = if code == "all" {
            if current.iter().any(|c| c == "all") {
                vec!["es".to_string()]
            } else {
                vec!["all".to_string()]
            }
        } else {
            let mut active: Vec<String> = current.iter().filter(|c| *c != "all").cloned().collect();
            if active.iter().any(|c| c == code) {
                active.retain(|c| c != code);
            } else {
                active.push(code.to_string());
            }
            if active.is_empty() {
                active.push("es".to_string());
            }
            active
        };
        self.settings_modal.draft.system_voice_languages = next;
        self.app_settings.system_voice_languages =
            self.settings_modal.draft.system_voice_languages.clone();
        let _ = config::save_app_settings(&self.app_settings);
        cx.notify();
    }

    pub fn pick_piper_binary(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(path) =
            dialog::pick_open_file("Seleccionar ejecutable de Piper", "Ejecutable", &["exe", "bin"])
        {
            let value = path.to_string_lossy().to_string();
            self.settings_modal.draft.piper_binary_path = value.clone();
            self.settings_modal
                .piper_binary_input
                .update(cx, |input, cx| input.set_value(value.clone(), window, cx));
            self.app_settings.piper_binary_path = value;
            let _ = config::save_app_settings(&self.app_settings);
            self.refresh_voices_and_piper(cx);
        }
    }

    pub fn pick_piper_models_dir(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Ok(Some(path)) = dialog::pick_folder("Seleccionar directorio de modelos Piper ONNX") {
            let value = path.to_string_lossy().to_string();
            self.settings_modal.draft.piper_models_dir = value.clone();
            self.settings_modal
                .piper_models_dir_input
                .update(cx, |input, cx| input.set_value(value.clone(), window, cx));
            self.app_settings.piper_models_dir = value;
            let _ = config::save_app_settings(&self.app_settings);
            self.refresh_voices_and_piper(cx);
        }
    }

    pub fn reset_piper_models_dir(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.settings_modal.draft.piper_models_dir.clear();
        self.settings_modal
            .piper_models_dir_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.app_settings.piper_models_dir.clear();
        let _ = config::save_app_settings(&self.app_settings);
        self.refresh_voices_and_piper(cx);
    }

    pub fn install_piper_engine(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.piper_error = None;
        self.settings_modal.install_status = None;
        let total = piper::PIPER_ENGINE_SIZE;
        self.piper_engine_install = Some(PiperEngineProgress { downloaded: 0, total });
        let downloaded_atomic = Arc::new(AtomicU64::new(0));
        let total_atomic = Arc::new(AtomicU64::new(total));
        let dl_ref = downloaded_atomic.clone();
        let tot_ref = total_atomic.clone();
        let dest_root = config::piper_runtime_dir();
        let runtime = self.runtime.clone();

        let task = runtime.spawn(async move {
            piper::install_engine_to(&dest_root, move |dl, tot| {
                dl_ref.store(dl, Ordering::Relaxed);
                if tot > 0 {
                    tot_ref.store(tot, Ordering::Relaxed);
                }
            })
            .await
        });

        let window_handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            let executor = cx.background_executor().clone();
            while !task.is_finished() {
                executor.timer(Duration::from_millis(120)).await;
                let dl = downloaded_atomic.load(Ordering::Relaxed);
                let tot = total_atomic.load(Ordering::Relaxed);
                let _ = this.update(cx, |this, cx| {
                    this.piper_engine_install = Some(PiperEngineProgress {
                        downloaded: dl,
                        total: tot,
                    });
                    cx.notify();
                });
            }
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.piper_engine_install = None;
                match result {
                    Ok(Ok(path)) => {
                        this.app_settings.piper_binary_path = path.clone();
                        this.settings_modal.draft.piper_binary_path = path.clone();
                        let _ = window_handle.update(cx, |_, window, cx| {
                            this.settings_modal
                                .piper_binary_input
                                .update(cx, |input, cx| input.set_value(path.clone(), window, cx));
                        });
                        let _ = config::save_app_settings(&this.app_settings);
                        this.refresh_voices_and_piper(cx);
                        this.settings_modal.install_status = Some(
                            "Motor Piper instalado. Descargando la voz por defecto…".into(),
                        );
                        if this.piper_installed.is_empty() {
                            this.download_piper_model(DEFAULT_PIPER_MODEL_ID, cx);
                        }
                    }
                    Ok(Err(err)) => this.piper_error = Some(err),
                    Err(err) => this.piper_error = Some(err.to_string()),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub fn download_piper_model(&mut self, model_id: &'static str, cx: &mut Context<Self>) {
        let Some(model) = PIPER_POPULAR_MODELS.iter().find(|m| m.id == model_id).copied() else {
            return;
        };
        let models_dir = config::effective_piper_models_dir(&self.app_settings.piper_models_dir);
        let model_dest = format!("{models_dir}\\{}.onnx", model.id);
        let config_dest = format!("{models_dir}\\{}.onnx.json", model.id);
        let model_url = crate::models::piper_model_url(&model);
        let config_url = crate::models::piper_config_url(&model);

        self.piper_error = None;
        let total = (model.size_mb * 1024.0 * 1024.0) as u64;
        self.piper_download = Some(PiperDownloadProgress {
            model_id: model.id.to_string(),
            downloaded: 0,
            total,
        });

        let dl_atomic = Arc::new(AtomicU64::new(0));
        let tot_atomic = Arc::new(AtomicU64::new(total));
        let dl_ref = dl_atomic.clone();
        let tot_ref = tot_atomic.clone();
        let runtime = self.runtime.clone();

        let task = runtime.spawn(async move {
            piper::download_to_file(&model_url, &model_dest, move |dl, tot| {
                dl_ref.store(dl, Ordering::Relaxed);
                if tot > 0 {
                    tot_ref.store(tot, Ordering::Relaxed);
                }
            })
            .await?;
            if let Err(err) = piper::download_to_file(&config_url, &config_dest, |_, _| {}).await {
                let _ = piper::remove_model(&model_dest);
                return Err(err);
            }
            Ok::<_, String>(())
        });

        cx.spawn(async move |this, cx| {
            let executor = cx.background_executor().clone();
            while !task.is_finished() {
                executor.timer(Duration::from_millis(120)).await;
                let dl = dl_atomic.load(Ordering::Relaxed);
                let tot = tot_atomic.load(Ordering::Relaxed);
                let _ = this.update(cx, |this, cx| {
                    this.piper_download = Some(PiperDownloadProgress {
                        model_id: model.id.to_string(),
                        downloaded: dl,
                        total: tot,
                    });
                    cx.notify();
                });
            }
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.piper_download = None;
                match result {
                    Ok(Ok(())) => {
                        this.settings_modal.install_status =
                            Some(format!("Voz «{}» descargada.", model.name));
                    }
                    Ok(Err(err)) => this.piper_error = Some(err),
                    Err(err) => this.piper_error = Some(err.to_string()),
                }
                this.refresh_voices_and_piper(cx);
            });
        })
        .detach();
        cx.notify();
    }

    pub fn uninstall_piper_model(&mut self, model_id: &str, cx: &mut Context<Self>) {
        if let Some(target) = self.piper_installed.iter().find(|m| m.id == model_id) {
            if let Err(err) = piper::remove_model(&target.path) {
                self.piper_error = Some(err);
            }
            self.refresh_voices_and_piper(cx);
        }
    }

    pub fn test_piper_engine(&mut self, cx: &mut Context<Self>) {
        if !self.piper_engine_ready {
            self.settings_modal.test_status =
                Some("Instala el motor de Piper o indica la ruta de piper.exe antes de probarlo.".into());
            cx.notify();
            return;
        }
        let Some(first) = self.piper_installed.first() else {
            self.settings_modal.test_status =
                Some("Descarga al menos un modelo para poder probar el motor.".into());
            cx.notify();
            return;
        };
        let binary_path = self.app_settings.piper_binary_path.clone();
        let model_path = first.path.clone();
        let output_path = config::cache_dir()
            .join("piper_test.wav")
            .to_string_lossy()
            .to_string();
        let volume = self.speech_settings.volume;
        self.settings_modal.is_testing = true;
        self.settings_modal.test_status = Some("Probando motor Piper…".into());
        cx.notify();

        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let res = runtime
                .spawn_blocking(move || {
                    piper::synthesize(
                        &binary_path,
                        &model_path,
                        "WinTTS, prueba de voz neural.",
                        &output_path,
                        Some(1.0),
                    )
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.settings_modal.is_testing = false;
                match res {
                    Ok(Ok(wav)) => match this.audio_player.play_wav_file(&wav, volume) {
                        Ok(()) => {
                            this.settings_modal.test_status =
                                Some("Prueba correcta: el motor Piper generó y reprodujo el audio.".into());
                        }
                        Err(err) => this.settings_modal.test_status = Some(err),
                    },
                    Ok(Err(err)) => this.settings_modal.test_status = Some(err),
                    Err(err) => this.settings_modal.test_status = Some(err.to_string()),
                }
                cx.notify();
            });
        })
        .detach();
    }
}
