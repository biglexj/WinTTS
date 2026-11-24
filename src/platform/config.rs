use crate::features::speech::SpeechSettings;
use crate::ui::theme::Appearance;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

const APP_SETTINGS_FILE: &str = "app_settings.json";
const SPEECH_SETTINGS_FILE: &str = "speech_settings.json";
const DRAFT_FILE: &str = "draft.json";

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

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StoredDraft {
    pub file_path: Option<String>,
    pub file_name: String,
    pub content: String,
    pub dirty: bool,
}

pub fn app_data_dir() -> PathBuf {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        if !local.trim().is_empty() {
            return PathBuf::from(local).join("WinTTS");
        }
    }
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.trim().is_empty() {
            return PathBuf::from(xdg).join("wintts");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        if !home.trim().is_empty() {
            return PathBuf::from(home).join(".config").join("wintts");
        }
    }
    std::env::temp_dir().join("WinTTS")
}

pub fn piper_runtime_dir() -> PathBuf {
    app_data_dir().join("runtime").join("piper")
}

pub fn default_piper_models_dir() -> PathBuf {
    app_data_dir().join("piper").join("models")
}

pub fn cache_dir() -> PathBuf {
    app_data_dir().join("cache")
}

pub fn effective_piper_models_dir(configured: &str) -> String {
    let trimmed = configured.trim();
    if trimmed.is_empty() || trimmed.contains('%') {
        default_piper_models_dir().to_string_lossy().to_string()
    } else {
        trimmed.to_string()
    }
}

fn load_json_or_default<T: for<'de> Deserialize<'de> + Default>(path: &Path) -> T {
    let Ok(raw) = fs::read_to_string(path) else {
        return T::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

fn save_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("No se pudo crear la carpeta de configuración: {e}"))?;
    }
    let body = serde_json::to_string_pretty(value)
        .map_err(|e| format!("No se pudo serializar la configuración: {e}"))?;
    fs::write(path, body).map_err(|e| format!("No se pudo guardar '{}': {e}", path.display()))
}

pub fn load_app_settings() -> AppSettings {
    load_json_or_default(&app_data_dir().join(APP_SETTINGS_FILE))
}

pub fn save_app_settings(settings: &AppSettings) -> Result<(), String> {
    save_json(&app_data_dir().join(APP_SETTINGS_FILE), settings)
}

pub fn load_speech_settings() -> SpeechSettings {
    load_json_or_default(&app_data_dir().join(SPEECH_SETTINGS_FILE))
}

pub fn save_speech_settings(settings: &SpeechSettings) -> Result<(), String> {
    save_json(&app_data_dir().join(SPEECH_SETTINGS_FILE), settings)
}

pub fn load_draft() -> Option<StoredDraft> {
    let path = app_data_dir().join(DRAFT_FILE);
    let raw = fs::read_to_string(path).ok()?;
    let draft: StoredDraft = serde_json::from_str(&raw).ok()?;
    if draft.content.is_empty() {
        None
    } else {
        Some(draft)
    }
}

pub fn save_draft(draft: &StoredDraft) -> Result<(), String> {
    save_json(&app_data_dir().join(DRAFT_FILE), draft)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_app_settings_in_temp_file() {
        let path = std::env::temp_dir().join("wintts_test_settings.json");
        let mut settings = AppSettings::default();
        settings.sample_rate = 44100;
        settings.default_save_prefix = "Nota-".into();
        save_json(&path, &settings).unwrap();
        let loaded: AppSettings = load_json_or_default(&path);
        assert_eq!(loaded, settings);
        let _ = fs::remove_file(&path);
    }
}
