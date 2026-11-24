//! Consulta de releases estables de WinTTS en GitHub; no descarga ni instala paquetes.
use semver::Version;
use serde::Deserialize;
use std::cmp::Ordering;
use std::time::Duration;

const ENDPOINT: &str = "https://api.github.com/repos/biglexj/WinTTS/releases/latest";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateOutcome {
    Current(String),
    Available {
        version: String,
        url: String,
        bytes: Option<u64>,
    },
    Ahead(String),
    NoRelease,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum UpdateState {
    #[default]
    Idle,
    Checking,
    Done(UpdateOutcome),
    Failed(String),
}

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    html_url: Option<String>,
    draft: bool,
    prerelease: bool,
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
}

fn parse_semver(raw: &str) -> Option<Version> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let version = Version::parse(trimmed).ok()?;
    version.pre.is_empty().then_some(version)
}

fn is_valid_https_url(url: &str) -> bool {
    reqwest::Url::parse(url).is_ok_and(|parsed| {
        parsed.scheme() == "https"
            && parsed.host_str().is_some()
            && parsed.username().is_empty()
            && parsed.password().is_none()
    })
}

pub fn parse_release(body: &str, installed: &str) -> Result<UpdateOutcome, String> {
    let release: GithubRelease = serde_json::from_str(body)
        .map_err(|_| "GitHub devolvió una respuesta de versión no válida.".to_string())?;
    if release.draft || release.prerelease {
        return Err("La respuesta no corresponde a una versión estable publicada.".into());
    }
    let remote = parse_semver(&release.tag_name)
        .ok_or_else(|| "La versión publicada tiene un formato desconocido.".to_string())?;
    let local = parse_semver(installed)
        .ok_or_else(|| "No se pudo leer la versión instalada.".to_string())?;

    let exe_asset = release.assets.iter().find(|asset| {
        asset.name.to_ascii_lowercase().ends_with(".exe")
            && is_valid_https_url(&asset.browser_download_url)
    });
    let url = exe_asset
        .map(|asset| asset.browser_download_url.clone())
        .or_else(|| release.html_url.filter(|u| is_valid_https_url(u)))
        .unwrap_or_else(|| "https://github.com/biglexj/WinTTS/releases/latest".to_string());
    let bytes = exe_asset.map(|asset| asset.size).filter(|&s| s > 0);
    let version_str = format!("{}.{}.{}", remote.major, remote.minor, remote.patch);

    Ok(match remote.cmp_precedence(&local) {
        Ordering::Greater => UpdateOutcome::Available {
            version: version_str,
            url,
            bytes,
        },
        Ordering::Equal => UpdateOutcome::Current(version_str),
        Ordering::Less => UpdateOutcome::Ahead(version_str),
    })
}

pub async fn check(installed: &str) -> Result<UpdateOutcome, String> {
    let client = reqwest::Client::builder()
        .https_only(true)
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(15))
        .user_agent(concat!("WinTTS/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|_| "No se pudo iniciar la consulta de actualizaciones.".to_string())?;
    let response = client
        .get(ENDPOINT)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|_| {
            "No se pudo conectar con GitHub. Revisa tu conexión y vuelve a intentarlo.".to_string()
        })?;
    if response.status().as_u16() == 404 {
        return Ok(UpdateOutcome::NoRelease);
    }
    if !response.status().is_success() {
        return Err(format!(
            "GitHub no permitió comprobar las actualizaciones (HTTP {}). Reinténtalo más tarde.",
            response.status().as_u16()
        ));
    }
    let body = response
        .text()
        .await
        .map_err(|_| "No se pudo leer la respuesta de GitHub.".to_string())?;
    if body.len() > 1_048_576 {
        return Err("La respuesta de actualizaciones es demasiado grande.".into());
    }
    parse_release(&body, installed)
}

pub fn format_bytes(bytes: u64) -> String {
    const MIB: f64 = 1024.0 * 1024.0;
    if bytes < 1024 * 1024 {
        format!("{:.0} KiB", bytes as f64 / 1024.0)
    } else {
        format!("{:.1} MiB", bytes as f64 / MIB)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_new_equal_and_older_releases() {
        let release = |tag| {
            format!(
                r#"{{"tag_name":"{tag}","html_url":"https://github.com/biglexj/WinTTS/releases/tag/{tag}","draft":false,"prerelease":false,"assets":[]}}"#
            )
        };
        assert_eq!(
            parse_release(&release("v2.0.1"), "2.0.0"),
            Ok(UpdateOutcome::Available {
                version: "2.0.1".into(),
                url: "https://github.com/biglexj/WinTTS/releases/tag/v2.0.1".into(),
                bytes: None,
            })
        );
        assert_eq!(
            parse_release(&release("v2.0.0"), "2.0.0"),
            Ok(UpdateOutcome::Current("2.0.0".into()))
        );
        assert_eq!(
            parse_release(&release("v1.0.1"), "2.0.0"),
            Ok(UpdateOutcome::Ahead("1.0.1".into()))
        );
        assert_eq!(
            parse_release(&release("v2.0.0+ci"), "2.0.0"),
            Ok(UpdateOutcome::Current("2.0.0".into()))
        );
    }

    #[test]
    fn prefers_exe_asset_when_present() {
        let json = r#"{
            "tag_name": "v2.1.0",
            "html_url": "https://github.com/biglexj/WinTTS/releases/tag/v2.1.0",
            "draft": false,
            "prerelease": false,
            "assets": [{
                "name": "WinTTS-Setup-2.1.0.exe",
                "browser_download_url": "https://github.com/biglexj/WinTTS/releases/download/v2.1.0/WinTTS-Setup-2.1.0.exe",
                "size": 10485760
            }]
        }"#;
        assert_eq!(
            parse_release(json, "2.0.0"),
            Ok(UpdateOutcome::Available {
                version: "2.1.0".into(),
                url: "https://github.com/biglexj/WinTTS/releases/download/v2.1.0/WinTTS-Setup-2.1.0.exe".into(),
                bytes: Some(10_485_760),
            })
        );
    }

    #[test]
    fn rejects_invalid_or_unpublished_data() {
        for body in [
            "{}",
            "not json",
            r#"{"tag_name":"v3.0.0","draft":true,"prerelease":false}"#,
            r#"{"tag_name":"v3.0.0","draft":false,"prerelease":true}"#,
            r#"{"tag_name":"v3.0.0-beta.1","draft":false,"prerelease":false}"#,
        ] {
            assert!(parse_release(body, "2.0.0").is_err());
        }
    }
}
