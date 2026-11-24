//! Integra el icono de Windows y expone la versión de GPUI compilada desde Cargo.lock.

use std::collections::HashMap;
use std::fs;

const PACKAGES: &[(&str, &str)] = &[
    ("gpui-pre", "GPUI_VERSION"),
    ("gpui-kit", "GPUI_KIT_VERSION"),
];

fn main() {
    println!("cargo:rerun-if-changed=Cargo.lock");
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=assets/branding/icons/icon.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("app.rc", embed_resource::NONE)
            .manifest_required()
            .expect("no se pudo integrar el icono oficial de WinTTS");
    }

    let lock = fs::read_to_string("Cargo.lock").unwrap_or_default();
    let versions = read_versions(&lock);

    for (pkg, var) in PACKAGES {
        let version = versions
            .get(*pkg)
            .cloned()
            .unwrap_or_else(|| "desconocida".into());
        println!("cargo:rustc-env={}={}", var, version);
    }
}

fn read_versions(lock: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let mut name: Option<String> = None;

    for line in lock.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("name = \"") {
            name = rest.strip_suffix('"').map(|s| s.to_string());
        } else if let Some(rest) = line.strip_prefix("version = \"") {
            if let (Some(n), Some(v)) = (name.as_ref(), resto_suffix(rest)) {
                map.insert(n.clone(), v.to_string());
            }
        }
    }

    map
}

fn resto_suffix(s: &str) -> Option<&str> {
    s.strip_suffix('"')
}
