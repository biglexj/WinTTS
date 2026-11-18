# Validación: Migración de WinTTS a GPUI

- `cargo check`: aprobado sin errores ni advertencias.
- `cargo test --lib`: **16 pruebas aprobadas, 0 fallidas** (`theme::tokens`, `services::piper`, `services::preprocessor`, `services::document`, `services::config`, `services::tts`, `ui::about_modal`).
- `cargo build`: compilación y enlazado completos del binario `wintts.exe` en modo `dev` sobre `stable-x86_64-pc-windows-gnullvm`.
- Límite de tamaño de archivos `.rs`: todos los archivos en `src/` se encuentran por debajo de las 400 líneas (máximo observado: `src/ui/sidebar.rs` con 387 líneas).
- Pendiente fuera de alcance automatizado: prueba visual manual interactiva de ventana, audio y empaquetado final (`mise release`).
