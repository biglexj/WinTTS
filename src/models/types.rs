use crate::theme::Appearance;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VoiceProvider {
    System,
    Piper,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpeechSettings {
    #[serde(rename = "voiceName")]
    pub voice_name: Option<String>,
    pub volume: i32,
    pub rate: i32,
    pub pitch: i32,
}

impl Default for SpeechSettings {
    fn default() -> Self {
        Self {
            voice_name: None,
            volume: 100,
            rate: 0,
            pitch: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemVoice {
    pub id: String,
    pub name: String,
    pub culture: String,
    pub gender: String,
    pub provider: VoiceProvider,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackState {
    Idle,
    Speaking,
    Paused,
    Stopping,
    Exporting,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileImportResult {
    pub filename: String,
    pub path: Option<String>,
    pub content: String,
    pub word_count: usize,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DocumentStats {
    pub word_count: usize,
    pub char_count: usize,
    pub estimated_minutes: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkippedRange {
    pub id: String,
    pub start: usize,
    pub end: usize,
    pub text: String,
}

/// Modelo Piper realmente presente en disco.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PiperModelFile {
    pub id: String,
    pub path: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone)]
pub struct PiperDownloadProgress {
    pub model_id: String,
    pub downloaded: u64,
    pub total: u64,
}

#[derive(Debug, Clone)]
pub struct PiperEngineProgress {
    pub downloaded: u64,
    pub total: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub piper_binary_path: String,
    pub piper_models_dir: String,
    pub installed_piper_models: Vec<String>,
    pub system_voice_languages: Vec<String>,
    pub sample_rate: u32,
    pub strip_emojis: bool,
    pub strip_code_blocks: bool,
    pub default_save_prefix: String,
    pub appearance: Appearance,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            piper_binary_path: String::new(),
            piper_models_dir: String::new(),
            installed_piper_models: Vec::new(),
            system_voice_languages: vec!["es".to_string()],
            sample_rate: 22050,
            strip_emojis: true,
            strip_code_blocks: true,
            default_save_prefix: "WinTTS-".to_string(),
            appearance: Appearance::default(),
        }
    }
}
