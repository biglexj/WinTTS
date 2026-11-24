use futures_util::StreamExt;
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

pub const PIPER_ENGINE_URL: &str =
    "https://github.com/rhasspy/piper/releases/download/2023.11.14-2/piper_windows_amd64.zip";

pub const PIPER_ENGINE_SHA256: &str =
    "f3c58906402b24f3a96d92145f58acba6d86c9b5db896d207f78dc80811efcea";

pub const PIPER_ENGINE_SIZE: u64 = 22_477_236;

pub async fn download_to_file<F>(url: &str, dest_path: &str, mut on_progress: F) -> Result<u64, String>
where
    F: FnMut(u64, u64),
{
    let client = reqwest::Client::new();
    let response = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("No se pudo iniciar la descarga: {e}"))?;

    if !response.status().is_success() {
        return Err(format!(
            "El servidor respondió {} al descargar '{url}'.",
            response.status()
        ));
    }

    let total = response.content_length().unwrap_or(0);
    if let Some(parent) = Path::new(dest_path).parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("No se pudo preparar la carpeta de destino: {e}"))?;
        }
    }

    let temp_path = format!("{dest_path}.part");
    let mut file =
        File::create(&temp_path).map_err(|e| format!("No se pudo crear el archivo temporal: {e}"))?;

    let mut stream = response.bytes_stream();
    let mut downloaded: u64 = 0;
    let mut last_reported: u64 = 0;

    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| format!("Error de red durante la descarga: {e}"))?;
        file.write_all(&chunk)
            .map_err(|e| format!("Error al escribir el archivo: {e}"))?;
        downloaded += chunk.len() as u64;

        if downloaded - last_reported >= 512_000 {
            last_reported = downloaded;
            on_progress(downloaded, total);
        }
    }

    file.flush()
        .map_err(|e| format!("Error al cerrar el archivo: {e}"))?;
    drop(file);

    fs::rename(&temp_path, dest_path)
        .map_err(|e| format!("No se pudo finalizar la descarga: {e}"))?;
    on_progress(downloaded, total);
    Ok(downloaded)
}

pub fn sha256_of_file(path: &Path) -> Result<String, String> {
    let mut file = File::open(path)
        .map_err(|e| format!("No se pudo abrir '{}' para verificarlo: {e}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];

    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|e| format!("No se pudo leer '{}': {e}", path.display()))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }

    Ok(hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

fn entry_relative_path(name: &str) -> Option<PathBuf> {
    let mut normalized = PathBuf::new();
    for component in Path::new(name).components() {
        match component {
            std::path::Component::Normal(part) => normalized.push(part),
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir
            | std::path::Component::RootDir
            | std::path::Component::Prefix(_) => return None,
        }
    }
    if normalized.as_os_str().is_empty() {
        None
    } else {
        Some(normalized)
    }
}

fn common_root_component(archive: &mut zip::ZipArchive<File>) -> Option<String> {
    let mut root: Option<String> = None;
    for index in 0..archive.len() {
        let name = match archive.by_index(index) {
            Ok(entry) => entry.name().map(|n| n.into_owned()).unwrap_or_default(),
            Err(_) => continue,
        };
        let first = name.split('/').next().unwrap_or_default().to_string();
        if first.is_empty() {
            continue;
        }
        match root.as_deref() {
            None => root = Some(first),
            Some(current) if current == first => {}
            Some(_) => return None,
        }
    }
    root
}

pub fn extract_engine_zip(zip_path: &Path, dest: &Path) -> Result<String, String> {
    let file =
        File::open(zip_path).map_err(|e| format!("No se pudo abrir el motor descargado: {e}"))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|e| format!("El motor descargado está dañado: {e}"))?;
    let root = common_root_component(&mut archive);

    fs::create_dir_all(dest)
        .map_err(|e| format!("No se pudo preparar la carpeta del motor: {e}"))?;

    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|e| format!("El motor descargado está dañado: {e}"))?;

        let Some(relative) = entry
            .enclosed_name()
            .and_then(|path| entry_relative_path(&path.to_string_lossy()))
        else {
            continue;
        };

        let relative = match root.as_deref() {
            Some(prefix) => match relative.strip_prefix(prefix) {
                Ok(stripped) => stripped.to_path_buf(),
                Err(_) => relative,
            },
            None => relative,
        };

        if relative.as_os_str().is_empty() {
            continue;
        }

        let target = dest.join(&relative);
        if entry.is_dir() {
            fs::create_dir_all(&target)
                .map_err(|e| format!("No se pudo crear '{}': {e}", target.display()))?;
            continue;
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("No se pudo crear '{}': {e}", parent.display()))?;
        }

        let mut output = File::create(&target)
            .map_err(|e| format!("No se pudo escribir '{}': {e}", target.display()))?;
        std::io::copy(&mut entry, &mut output)
            .map_err(|e| format!("No se pudo extraer '{}': {e}", target.display()))?;
    }

    let executable = dest.join("piper.exe");
    if !executable.is_file() {
        return Err("El paquete descargado no contiene piper.exe.".to_string());
    }
    Ok(executable.to_string_lossy().to_string())
}

pub async fn install_engine_to<F>(dest_root: &Path, mut on_progress: F) -> Result<String, String>
where
    F: FnMut(u64, u64),
{
    fs::create_dir_all(dest_root)
        .map_err(|e| format!("No se pudo preparar la carpeta del motor: {e}"))?;

    let archive_path = dest_root.join("piper-engine.zip");
    download_to_file(
        PIPER_ENGINE_URL,
        &archive_path.to_string_lossy(),
        |downloaded, total| on_progress(downloaded, total),
    )
    .await?;

    let hash = sha256_of_file(&archive_path)?;
    if !hash.eq_ignore_ascii_case(PIPER_ENGINE_SHA256) {
        let _ = fs::remove_file(&archive_path);
        return Err(
            "El motor descargado no coincide con el binario oficial de Piper. No se instala nada."
                .to_string(),
        );
    }

    let archive_for_extract = archive_path.clone();
    let dest_for_extract = dest_root.to_path_buf();
    let executable = tokio::task::spawn_blocking(move || {
        extract_engine_zip(&archive_for_extract, &dest_for_extract)
    })
    .await
    .map_err(|e| format!("La instalación del motor falló: {e}"))??;

    let _ = fs::remove_file(&archive_path);
    Ok(executable)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_test_zip(path: &Path, entries: &[(&str, &[u8])]) {
        let file = File::create(path).unwrap();
        let mut writer = zip::ZipWriter::new(file);
        for (name, content) in entries {
            writer
                .start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            writer.write_all(content).unwrap();
        }
        writer.finish().unwrap();
    }

    #[test]
    fn entry_relative_path_rejects_traversal() {
        assert!(entry_relative_path("../evil.txt").is_none());
        assert!(entry_relative_path("piper/../../evil.txt").is_none());
        assert!(entry_relative_path("/raiz/evil.txt").is_none());
        assert!(entry_relative_path("").is_none());
        assert_eq!(
            entry_relative_path("piper/piper.exe").unwrap(),
            PathBuf::from("piper").join("piper.exe")
        );
    }

    #[test]
    fn extract_engine_zip_extracts_piper_exe() {
        let dir = std::env::temp_dir().join("wintts_piper_zip_test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let archive = dir.join("motor.zip");
        let dest = dir.join("runtime");

        write_test_zip(
            &archive,
            &[
                ("piper/piper.exe", b"MZ motor"),
                ("piper/espeak-ng-data/voices/x.txt", b"datos"),
            ],
        );

        let executable = extract_engine_zip(&archive, &dest).unwrap();
        assert!(executable.ends_with("piper.exe"));
        assert!(dest.join("piper.exe").is_file());
    }
}
