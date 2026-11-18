#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PiperQuality {
    XLow,
    Low,
    Medium,
    High,
}

impl PiperQuality {
    pub fn label(self) -> &'static str {
        match self {
            PiperQuality::XLow => "X_LOW",
            PiperQuality::Low => "LOW",
            PiperQuality::Medium => "MEDIUM",
            PiperQuality::High => "HIGH",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PiperCatalogModel {
    pub id: &'static str,
    pub name: &'static str,
    pub language: &'static str,
    pub locale: &'static str,
    pub gender: &'static str,
    pub quality: PiperQuality,
    pub size_mb: f32,
    pub hugging_face_url: &'static str,
    pub model_path: &'static str,
}

pub const PIPER_BASE_URL: &str = "https://huggingface.co/rhasspy/piper-voices/resolve/main/";
pub const DEFAULT_PIPER_MODEL_ID: &str = "es_AR-daniela-high";
pub const PIPER_ENGINE_SIZE_MB: u64 = 22;

pub fn piper_model_url(model: &PiperCatalogModel) -> String {
    format!("{PIPER_BASE_URL}{}/{}.onnx", model.model_path, model.id)
}

pub fn piper_config_url(model: &PiperCatalogModel) -> String {
    format!("{PIPER_BASE_URL}{}/{}.onnx.json", model.model_path, model.id)
}

pub const PIPER_POPULAR_MODELS: &[PiperCatalogModel] = &[
    // --- ESPAÑOL ---
    PiperCatalogModel {
        id: "es_AR-daniela-high",
        name: "Español Argentina — Daniela",
        language: "Español",
        locale: "es-AR",
        gender: "Female",
        quality: PiperQuality::High,
        size_mb: 108.9,
        hugging_face_url: "https://huggingface.co/rhasspy/piper-voices/tree/main/es/es_AR/daniela/high",
        model_path: "es/es_AR/daniela/high",
    },
    PiperCatalogModel {
        id: "es_MX-claude-high",
        name: "Español México — Claude",
        language: "Español",
        locale: "es-MX",
        gender: "Male",
        quality: PiperQuality::High,
        size_mb: 60.2,
        hugging_face_url: "https://huggingface.co/rhasspy/piper-voices/tree/main/es/es_MX/claude/high",
        model_path: "es/es_MX/claude/high",
    },
    PiperCatalogModel {
        id: "es_MX-ald-medium",
        name: "Español México — Ald",
        language: "Español",
        locale: "es-MX",
        gender: "Male",
        quality: PiperQuality::Medium,
        size_mb: 60.3,
        hugging_face_url: "https://huggingface.co/rhasspy/piper-voices/tree/main/es/es_MX/ald/medium",
        model_path: "es/es_MX/ald/medium",
    },
    PiperCatalogModel {
        id: "es_ES-carlfm-x_low",
        name: "Español España — Carlfm (Ligera)",
        language: "Español",
        locale: "es-ES",
        gender: "Male",
        quality: PiperQuality::XLow,
        size_mb: 26.8,
        hugging_face_url: "https://huggingface.co/rhasspy/piper-voices/tree/main/es/es_ES/carlfm/x_low",
        model_path: "es/es_ES/carlfm/x_low",
    },
    PiperCatalogModel {
        id: "es_ES-davefx-medium",
        name: "Español España — Davefx",
        language: "Español",
        locale: "es-ES",
        gender: "Male",
        quality: PiperQuality::Medium,
        size_mb: 60.3,
        hugging_face_url: "https://huggingface.co/rhasspy/piper-voices/tree/main/es/es_ES/davefx/medium",
        model_path: "es/es_ES/davefx/medium",
    },
    PiperCatalogModel {
        id: "es_ES-sharvard-medium",
        name: "Español España — Sharvard",
        language: "Español",
        locale: "es-ES",
        gender: "Female",
        quality: PiperQuality::Medium,
        size_mb: 73.2,
        hugging_face_url: "https://huggingface.co/rhasspy/piper-voices/tree/main/es/es_ES/sharvard/medium",
        model_path: "es/es_ES/sharvard/medium",
    },
    PiperCatalogModel {
        id: "es_ES-mls_10246-low",
        name: "Español España — MLS 10246",
        language: "Español",
        locale: "es-ES",
        gender: "Female",
        quality: PiperQuality::Low,
        size_mb: 60.2,
        hugging_face_url: "https://huggingface.co/rhasspy/piper-voices/tree/main/es/es_ES/mls_10246/low",
        model_path: "es/es_ES/mls_10246/low",
    },
    // --- ENGLISH ---
    PiperCatalogModel {
        id: "en_US-lessac-high",
        name: "English US — Lessac (Studio)",
        language: "English",
        locale: "en-US",
        gender: "Female",
        quality: PiperQuality::High,
        size_mb: 108.6,
        hugging_face_url: "https://huggingface.co/rhasspy/piper-voices/tree/main/en/en_US/lessac/high",
        model_path: "en/en_US/lessac/high",
    },
    PiperCatalogModel {
        id: "en_US-lessac-medium",
        name: "English US — Lessac",
        language: "English",
        locale: "en-US",
        gender: "Female",
        quality: PiperQuality::Medium,
        size_mb: 60.3,
        hugging_face_url: "https://huggingface.co/rhasspy/piper-voices/tree/main/en/en_US/lessac/medium",
        model_path: "en/en_US/lessac/medium",
    },
    PiperCatalogModel {
        id: "en_US-ryan-high",
        name: "English US — Ryan (Studio)",
        language: "English",
        locale: "en-US",
        gender: "Male",
        quality: PiperQuality::High,
        size_mb: 115.2,
        hugging_face_url: "https://huggingface.co/rhasspy/piper-voices/tree/main/en/en_US/ryan/high",
        model_path: "en/en_US/ryan/high",
    },
    PiperCatalogModel {
        id: "en_US-ryan-medium",
        name: "English US — Ryan",
        language: "English",
        locale: "en-US",
        gender: "Male",
        quality: PiperQuality::Medium,
        size_mb: 60.3,
        hugging_face_url: "https://huggingface.co/rhasspy/piper-voices/tree/main/en/en_US/ryan/medium",
        model_path: "en/en_US/ryan/medium",
    },
    PiperCatalogModel {
        id: "en_US-amy-medium",
        name: "English US — Amy",
        language: "English",
        locale: "en-US",
        gender: "Female",
        quality: PiperQuality::Medium,
        size_mb: 60.3,
        hugging_face_url: "https://huggingface.co/rhasspy/piper-voices/tree/main/en/en_US/amy/medium",
        model_path: "en/en_US/amy/medium",
    },
    PiperCatalogModel {
        id: "en_US-bryce-medium",
        name: "English US — Bryce",
        language: "English",
        locale: "en-US",
        gender: "Male",
        quality: PiperQuality::Medium,
        size_mb: 60.6,
        hugging_face_url: "https://huggingface.co/rhasspy/piper-voices/tree/main/en/en_US/bryce/medium",
        model_path: "en/en_US/bryce/medium",
    },
    PiperCatalogModel {
        id: "en_GB-alan-medium",
        name: "English UK — Alan",
        language: "English",
        locale: "en-GB",
        gender: "Male",
        quality: PiperQuality::Medium,
        size_mb: 60.3,
        hugging_face_url: "https://huggingface.co/rhasspy/piper-voices/tree/main/en/en_GB/alan/medium",
        model_path: "en/en_GB/alan/medium",
    },
    PiperCatalogModel {
        id: "en_GB-alba-medium",
        name: "English UK — Alba",
        language: "English",
        locale: "en-GB",
        gender: "Female",
        quality: PiperQuality::Medium,
        size_mb: 60.3,
        hugging_face_url: "https://huggingface.co/rhasspy/piper-voices/tree/main/en/en_GB/alba/medium",
        model_path: "en/en_GB/alba/medium",
    },
    // --- OTROS IDIOMAS ---
    PiperCatalogModel {
        id: "fr_FR-siwis-medium",
        name: "Français — Siwis",
        language: "Français",
        locale: "fr-FR",
        gender: "Female",
        quality: PiperQuality::Medium,
        size_mb: 60.3,
        hugging_face_url: "https://huggingface.co/rhasspy/piper-voices/tree/main/fr/fr_FR/siwis/medium",
        model_path: "fr/fr_FR/siwis/medium",
    },
    PiperCatalogModel {
        id: "de_DE-thorsten-high",
        name: "Deutsch — Thorsten (Studio)",
        language: "Deutsch",
        locale: "de-DE",
        gender: "Male",
        quality: PiperQuality::High,
        size_mb: 108.6,
        hugging_face_url: "https://huggingface.co/rhasspy/piper-voices/tree/main/de/de_DE/thorsten/high",
        model_path: "de/de_DE/thorsten/high",
    },
    PiperCatalogModel {
        id: "pt_BR-faber-medium",
        name: "Português Brasil — Faber",
        language: "Português",
        locale: "pt-BR",
        gender: "Male",
        quality: PiperQuality::Medium,
        size_mb: 60.3,
        hugging_face_url: "https://huggingface.co/rhasspy/piper-voices/tree/main/pt/pt_BR/faber/medium",
        model_path: "pt/pt_BR/faber/medium",
    },
    PiperCatalogModel {
        id: "it_IT-riccardo-x_low",
        name: "Italiano — Riccardo (Ligera)",
        language: "Italiano",
        locale: "it-IT",
        gender: "Male",
        quality: PiperQuality::XLow,
        size_mb: 26.8,
        hugging_face_url: "https://huggingface.co/rhasspy/piper-voices/tree/main/it/it_IT/riccardo/x_low",
        model_path: "it/it_IT/riccardo/x_low",
    },
];
