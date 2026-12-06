use crate::features::document::{DocumentStats, SkippedRange};
use crate::features::piper::{PiperDownloadProgress, PiperEngineProgress, PiperModelFile};
use crate::features::speech::audio_player::AudioPlayer;
use crate::features::speech::{PlaybackState, SpeechSettings, SystemVoice, VoiceProvider, tts};
use crate::features::updates::UpdateState;
use crate::platform::config::{self, AppSettings};
use crate::ui::app_init::{build_controls_and_subscriptions, load_initial_document};
use crate::ui::components::drop_overlay::render_drop_overlay;
use crate::ui::components::editor::{EditorParams, render_editor};
use crate::ui::components::sidebar::{SidebarParams, render_sidebar};
use crate::ui::components::title_bar::render_title_bar;
use crate::ui::components::voice_selector::render_voice_dropdown_overlay;
use crate::ui::modals::about_modal::render_about_modal;
use crate::ui::modals::settings::{SettingsModalState, render_settings_modal};
use crate::ui::theme::Palette;
use crate::ui::theme::adapter::{apply_theme, hex};
use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::component::slider::SliderState;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

actions!(
    wintts,
    [
        SaveDocument,
        SaveDocumentAs,
        OpenDocument,
        PlayPauseAction,
        StopAction
    ]
);

pub struct WinTtsApp {
    pub runtime: tokio::runtime::Handle,
    pub window_id: WindowId,
    pub app_icon: Arc<Image>,
    pub focus: FocusHandle,
    pub system_dark: bool,
    pub app_settings: AppSettings,
    pub speech_settings: SpeechSettings,
    pub system_voices: Vec<SystemVoice>,
    pub voices: Vec<SystemVoice>,
    pub piper_installed: Vec<PiperModelFile>,
    pub piper_engine_ready: bool,
    pub piper_download: Option<PiperDownloadProgress>,
    pub piper_engine_install: Option<PiperEngineProgress>,
    pub piper_error: Option<String>,
    pub markdown: String,
    pub skipped_ranges: Vec<SkippedRange>,
    pub file_path: Option<String>,
    pub file_name: String,
    pub is_dirty: bool,
    pub is_preview: bool,
    pub stats: DocumentStats,
    pub playback_state: PlaybackState,
    pub status_text: String,
    pub progress_percent: u8,
    pub is_exporting: bool,
    pub audio_player: AudioPlayer,
    pub is_dragging_file: bool,
    pub is_about_open: bool,
    pub about_licenses_open: bool,
    pub modal_backdrop: Option<Arc<RenderImage>>,
    pub update_state: UpdateState,
    pub open_voice_dropdown: Option<VoiceProvider>,
    pub system_trigger_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    pub piper_trigger_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    pub settings_modal: SettingsModalState,
    pub editor_state: Entity<TextareaState>,
    pub voice_search_input: Entity<InputState>,
    pub volume_slider: Entity<SliderState>,
    pub rate_slider: Entity<SliderState>,
    pub pitch_slider: Entity<SliderState>,
    _subscriptions: Vec<Subscription>,
}

pub fn is_dark_appearance(appearance: WindowAppearance) -> bool {
    matches!(
        appearance,
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    )
}

impl WinTtsApp {
    pub fn new(
        runtime: tokio::runtime::Handle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window, cx);

        let system_dark = is_dark_appearance(window.appearance());
        let app_settings = config::load_app_settings();
        let speech_settings = config::load_speech_settings();
        apply_theme(app_settings.appearance.palette(system_dark), cx);

        let (markdown, file_path, file_name, is_dirty, stats) = load_initial_document();
        let settings_modal = SettingsModalState::new(&app_settings, window, cx);
        let controls =
            build_controls_and_subscriptions(&markdown, &speech_settings, &settings_modal, window, cx);

        window.on_window_should_close(cx, |window, _| {
            config::save_window_bounds(window, 860.0, 620.0);
            true
        });

        let system_voices = tts::get_system_voices();
        let mut app = Self {
            runtime,
            window_id: window.window_handle().window_id(),
            app_icon: Arc::new(Image::from_bytes(
                ImageFormat::Png,
                include_bytes!("../../assets/branding/icons/icon-transparent.png").to_vec(),
            )),
            focus,
            system_dark,
            app_settings,
            speech_settings,
            system_voices,
            voices: Vec::new(),
            piper_installed: Vec::new(),
            piper_engine_ready: false,
            piper_download: None,
            piper_engine_install: None,
            piper_error: None,
            markdown,
            skipped_ranges: Vec::new(),
            file_path,
            file_name,
            is_dirty,
            is_preview: true,
            stats,
            playback_state: PlaybackState::Idle,
            status_text: "Listo".into(),
            progress_percent: 0,
            is_exporting: false,
            audio_player: AudioPlayer::new(),
            is_dragging_file: false,
            is_about_open: false,
            about_licenses_open: false,
            modal_backdrop: None,
            update_state: UpdateState::Idle,
            open_voice_dropdown: None,
            system_trigger_bounds: Rc::new(Cell::new(None)),
            piper_trigger_bounds: Rc::new(Cell::new(None)),
            settings_modal,
            editor_state: controls.editor_state,
            voice_search_input: controls.voice_search_input,
            volume_slider: controls.volume_slider,
            rate_slider: controls.rate_slider,
            pitch_slider: controls.pitch_slider,
            _subscriptions: controls.subscriptions,
        };
        app.refresh_voices_and_piper(cx);
        app.check_updates(cx);
        app
    }

    pub fn current_palette(&self) -> Palette {
        self.app_settings.appearance.palette(self.system_dark)
    }

    pub fn tick_playback(&mut self, cx: &mut Context<Self>) {
        if self.playback_state != PlaybackState::Speaking {
            return;
        }
        if let Some((pct, finished)) = self.audio_player.poll_progress() {
            let changed = pct != self.progress_percent || finished;
            self.progress_percent = pct;
            if finished {
                self.playback_state = PlaybackState::Idle;
                self.progress_percent = 100;
                self.status_text = "Lectura completada.".into();
                gpui_kit::base::TextSelection::clear_for_window(self.window_id, cx);
            }
            if changed {
                cx.notify();
            }
        }
    }

    pub fn toggle_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.is_preview = !self.is_preview;
        if !self.is_preview {
            let md = self.markdown.clone();
            self.editor_state
                .update(cx, |input, cx| input.set_value(md, window, cx));
        }
        cx.notify();
    }

    pub fn toggle_voice_dropdown(
        &mut self,
        provider: VoiceProvider,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.open_voice_dropdown == Some(provider) {
            self.open_voice_dropdown = None;
        } else {
            self.voice_search_input
                .update(cx, |input, cx| input.set_value("", window, cx));
            self.open_voice_dropdown = Some(provider);
        }
        cx.notify();
    }

    pub fn select_voice(&mut self, voice_name: String, cx: &mut Context<Self>) {
        self.speech_settings.voice_name = Some(voice_name);
        let _ = config::save_speech_settings(&self.speech_settings);
        self.open_voice_dropdown = None;
        cx.notify();
    }

    pub fn has_modal_open(&self) -> bool {
        self.is_about_open || self.settings_modal.is_open
    }

    pub fn capture_modal_backdrop_if_opening(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.has_modal_open() {
            return;
        }
        self.drop_modal_backdrop(Some(window), cx);
        self.modal_backdrop = crate::platform::modal_backdrop::capture(window);
    }

    pub fn drop_modal_backdrop(&mut self, window: Option<&mut Window>, cx: &mut Context<Self>) {
        if let Some(backdrop) = self.modal_backdrop.take() {
            cx.drop_image(backdrop, window);
        }
    }

    fn handle_escape(&mut self, _: &StopAction, window: &mut Window, cx: &mut Context<Self>) {
        if self.open_voice_dropdown.is_some() {
            self.open_voice_dropdown = None;
            cx.notify();
        } else if self.is_about_open {
            self.close_about(window, cx);
        } else if self.settings_modal.is_open {
            self.close_settings(Some(window), cx);
        } else {
            gpui_kit::base::TextSelection::clear(window, cx);
            self.stop_playback(cx);
        }
    }
}

impl Render for WinTtsApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.current_palette();
        let search_query = self.voice_search_input.read(cx).value().to_string();

        div()
            .id("wintts-root")
            .key_context("WinTTS")
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &SaveDocument, _, cx| this.save_document(cx)))
            .on_action(cx.listener(|this, _: &SaveDocumentAs, _, cx| this.save_document_as(cx)))
            .on_action(cx.listener(|this, _: &OpenDocument, _, cx| this.open_document(cx)))
            .on_action(cx.listener(|this, _: &PlayPauseAction, _, cx| this.toggle_play_pause(cx)))
            .on_action(cx.listener(Self::handle_escape))
            .on_drag_move::<ExternalPaths>(cx.listener(|this, _, _, cx| {
                if !this.is_dragging_file {
                    this.is_dragging_file = true;
                    cx.notify();
                }
            }))
            .on_drop::<ExternalPaths>(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                this.is_dragging_file = false;
                if let Some(first) = paths.paths().first() {
                    let ext = first
                        .extension()
                        .and_then(|e| e.to_str())
                        .unwrap_or_default()
                        .to_lowercase();
                    if matches!(ext.as_str(), "md" | "markdown" | "txt") {
                        this.load_file_from_path(first, true, cx);
                    } else {
                        this.status_text = "Formato no soportado. Usa .md, .markdown o .txt.".into();
                        cx.notify();
                    }
                }
            }))
            .relative()
            .size_full()
            .bg(hex(p.background))
            .text_color(hex(p.foreground))
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(render_title_bar(
                &self.app_icon,
                self.settings_modal.is_open,
                self.is_about_open,
                p,
                window,
                cx,
            ))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .p_4()
                    .flex()
                    .flex_row()
                    .gap_4()
                    .overflow_hidden()
                    .child(render_sidebar(
                        SidebarParams {
                            voices: &self.voices,
                            settings: &self.speech_settings,
                            playback_state: self.playback_state,
                            is_exporting: self.is_exporting,
                            piper_active: self.piper_engine_ready,
                            system_voice_languages: &self.app_settings.system_voice_languages,
                            open_dropdown: self.open_voice_dropdown,
                            system_trigger_bounds: &self.system_trigger_bounds,
                            piper_trigger_bounds: &self.piper_trigger_bounds,
                            viewport_height: window.viewport_size().height,
                            volume_slider: &self.volume_slider,
                            rate_slider: &self.rate_slider,
                            pitch_slider: &self.pitch_slider,
                        },
                        p,
                        cx,
                    ))
                    .child(render_editor(
                        EditorParams {
                            markdown: &self.markdown,
                            skipped_ranges: &self.skipped_ranges,
                            stats: &self.stats,
                            file_name: &self.file_name,
                            is_dirty: self.is_dirty,
                            is_preview: self.is_preview,
                            editor_state: &self.editor_state,
                        },
                        p,
                        cx,
                    )),
            )
            .when_some(self.open_voice_dropdown, |root, provider| {
                let filtered_voices = if provider == VoiceProvider::System {
                    crate::ui::components::voice_selector::filter_system_voices(
                        &self.voices,
                        &self.app_settings.system_voice_languages,
                    )
                } else {
                    self.voices.clone()
                };
                let trigger_bounds = match provider {
                    VoiceProvider::System => self.system_trigger_bounds.get(),
                    VoiceProvider::Piper => self.piper_trigger_bounds.get(),
                };
                root.child(render_voice_dropdown_overlay(
                    provider,
                    &filtered_voices,
                    self.speech_settings.voice_name.as_deref(),
                    &self.voice_search_input,
                    &search_query,
                    trigger_bounds,
                    window.viewport_size().height,
                    p,
                    cx,
                ))
            })
            .when(self.settings_modal.is_open, |root| {
                root.child(render_settings_modal(self, &self.voices, p, cx))
            })
            .when(self.is_about_open, |root| {
                root.child(render_about_modal(
                    &self.app_icon,
                    self.modal_backdrop.as_ref(),
                    window.viewport_size(),
                    self.piper_engine_ready,
                    self.about_licenses_open,
                    &self.update_state,
                    p,
                    cx,
                ))
            })
            .when(self.is_dragging_file, |root| {
                root.child(render_drop_overlay(p))
            })
    }
}
