pub mod audio_player;
pub mod tts;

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
