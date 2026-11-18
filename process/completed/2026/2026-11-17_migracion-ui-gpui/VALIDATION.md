# Validación: Migración de WinTTS a GPUI

- `cargo check`: aprobado sin errores ni advertencias.
- `cargo test --lib`: **16 pruebas aprobadas, 0 fallidas** (`theme::tokens`, `services::piper`, `services::preprocessor`, `services::document`, `services::config`, `services::tts`, `ui::about_modal`).
- `cargo build`: compilación y enlazado completos del binario `wintts.exe` en modo `dev` sobre `stable-x86_64-pc-windows-gnullvm`.
- Límite de tamaño de archivos `.rs`: todos los archivos en `src/` se encuentran por debajo de las 400 líneas.
- Corrección de seguimiento (`title_bar.rs`, `adapter.rs`, contenedores `overflow_y_scrollbar()`): botones de Configuración/Acerca de aislados de `WindowControlArea::Drag` con estilado temático activo/hover; scrollbars temáticos sincronizados en `BaseTheme` y `ComponentTheme` (`ScrollbarMode::Always`) y contenedores flex/altura corregidos en `editor.rs`, `sidebar.rs`, `voice_selector.rs`, `settings/mod.rs` y `settings/piper_catalog.rs`. Revalidado con `cargo check`, `cargo test --lib` (16/16), `cargo build`, `bun scripts/mise-task.ts check` y `bun scripts/mise-task.ts test`.
- Pendiente fuera de alcance automatizado: prueba visual manual interactiva de ventana, audio y empaquetado final (`mise release`).
