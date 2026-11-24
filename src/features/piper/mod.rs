pub mod catalog;
pub mod install;

pub use catalog::{
    DEFAULT_PIPER_MODEL_ID, PIPER_BASE_URL, PIPER_ENGINE_SIZE_MB, PIPER_POPULAR_MODELS,
    PiperCatalogModel, PiperQuality, piper_config_url, piper_model_url,
};
pub use install::{
    PIPER_ENGINE_SHA256, PIPER_ENGINE_SIZE, PIPER_ENGINE_URL, download_to_file,
    extract_engine_zip, install_engine_to, sha256_of_file,
};

use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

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

pub fn remove_model(model_path: &str) -> Result<(), String> {
    let path = Path::new(model_path);
    if path.extension().and_then(|e| e.to_str()) != Some("onnx") {
        return Err("Solo se pueden eliminar modelos .onnx de Piper.".to_string());
    }

    if path.is_file() {
        fs::remove_file(path).map_err(|e| format!("No se pudo eliminar el modelo: {e}"))?;
    }

    let config_path = format!("{model_path}.json");
    if Path::new(&config_path).is_file() {
        fs::remove_file(&config_path)
            .map_err(|e| format!("No se pudo eliminar la configuración del modelo: {e}"))?;
    }

    Ok(())
}

pub fn list_installed_models(dir: &str) -> Vec<PiperModelFile> {
    let mut models = Vec::new();
    let entries = match fs::read_dir(Path::new(dir)) {
        Ok(entries) => entries,
        Err(_) => return models,
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("onnx") {
            continue;
        }
        let config_path = format!("{}.json", path.to_string_lossy());
        if !Path::new(&config_path).is_file() {
            continue;
        }
        let size_bytes = entry.metadata().map(|m| m.len()).unwrap_or(0);
        let id = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_string();

        models.push(PiperModelFile {
            id,
            path: path.to_string_lossy().to_string(),
            size_bytes,
        });
    }

    models.sort_by(|a, b| a.id.cmp(&b.id));
    models
}

pub fn engine_available(binary_path: &str) -> bool {
    let trimmed = binary_path.trim();
    !trimmed.is_empty() && Path::new(trimmed).is_file()
}

pub fn synthesize(
    binary_path: &str,
    model_path: &str,
    text: &str,
    output_path: &str,
    length_scale: Option<f64>,
) -> Result<String, String> {
    if !engine_available(binary_path) {
        return Err(format!(
            "No se encontró el ejecutable de Piper en '{binary_path}'. Configura la ruta en Configuración → Piper."
        ));
    }
    if !Path::new(model_path).is_file() {
        return Err(format!("El modelo '{model_path}' no existe en disco."));
    }
    if text.trim().is_empty() {
        return Err("No hay texto para sintetizar.".to_string());
    }
    if let Some(parent) = Path::new(output_path).parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("No se pudo preparar la carpeta de salida: {e}"))?;
        }
    }

    let mut command = Command::new(binary_path);
    command
        .arg("--model")
        .arg(model_path)
        .arg("--output_file")
        .arg(output_path);

    if let Some(scale) = length_scale {
        command
            .arg("--length_scale")
            .arg(format!("{:.3}", scale.clamp(0.4, 2.5)));
    }

    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("No se pudo iniciar Piper: {e}"))?;

    if let Some(stdin) = child.stdin.as_mut() {
        stdin
            .write_all(text.as_bytes())
            .map_err(|e| format!("Error al enviar el texto a Piper: {e}"))?;
    }
    drop(child.stdin.take());

    let output = child
        .wait_with_output()
        .map_err(|e| format!("Error al esperar a Piper: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let detail = if stderr.trim().is_empty() {
            output.status.to_string()
        } else {
            stderr.trim().to_string()
        };
        return Err(format!("Piper terminó con error: {detail}"));
    }

    if !Path::new(output_path).is_file() {
        return Err("Piper no generó el archivo de audio esperado.".to_string());
    }

    Ok(output_path.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;

    fn temp_dir(name: &str) -> String {
        let dir = std::env::temp_dir().join(format!("wintts_piper_test_{name}"));
        let _ = fs::remove_dir_all(&dir);
        let _ = fs::create_dir_all(&dir);
        dir.to_string_lossy().to_string()
    }

    #[test]
    fn list_installed_models_requires_onnx_and_json() {
        let dir = temp_dir("list");
        let dir_path = Path::new(&dir);
        File::create(dir_path.join("es_ES-davefx-medium.onnx")).unwrap();
        fs::write(dir_path.join("es_ES-davefx-medium.onnx.json"), "{}").unwrap();
        File::create(dir_path.join("es_ES-huerfano-medium.onnx")).unwrap();
        fs::write(dir_path.join("es_ES-solo-json.onnx.json"), "{}").unwrap();

        let models = list_installed_models(&dir);
        assert_eq!(models.len(), 1);
        assert_eq!(models[0].id, "es_ES-davefx-medium");
    }

    #[test]
    fn engine_available_rejects_blank_and_missing() {
        assert!(!engine_available(""));
        assert!(!engine_available("   "));
        assert!(!engine_available("C:/no/existe/piper.exe"));
    }

    #[test]
    fn synthesize_reports_missing_binary() {
        let err = synthesize("C:/no/existe/piper.exe", "modelo.onnx", "hola", "out.wav", None)
            .unwrap_err();
        assert!(err.contains("ejecutable de Piper"));
    }
}
