# Tareas: Migración de WinTTS a GPUI

- [x] Crear rama de trabajo `feat/migracion-gpui` y registrar el proceso en `process/active/2026-11-17_migracion-ui-gpui/`.
- [x] Incorporar copia literal de `biglex-app-base.json` en `assets/tokens/` y módulo `src/theme/` con Aurora + Clásico y adaptador a `gpui-kit`.
- [x] Implementar modelos y servicios en Rust (`models/`, `services/config.rs`, `services/preprocessor.rs`, `services/tts.rs`, `services/audio_player.rs`, `services/piper/`, `services/document.rs`, `services/dialog.rs`).
- [x] Implementar interfaz GPUI fiel al diseño de WinTTS (`src/ui/`: barra de título, barra lateral, selector de voz, editor Markdown/texto, barra de estado, drop overlay, modal de configuración con Apariencia, modal «Acerca de»).
- [x] Retirar restos de Tauri/React/Vite, actualizar `Cargo.toml`, `build.rs`, `app.rc`, `mise.toml`, scripts de compilación/empaquetado y documentación técnica local.
- [x] Verificar con `cargo check`, `cargo test --lib` y `cargo build`, y cerrar el proceso moviéndolo a `process/completed/2026/`.
