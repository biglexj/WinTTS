# Plan: Migración de WinTTS de Tauri v2 + React a GPUI (Rust nativo)

- Fecha: 2026-11-17
- Rama: `feat/migracion-gpui`
- Objetivo: Reemplazar la interfaz Tauri v2 + React/Vite por una aplicación de escritorio 100 % nativa en Rust con GPUI (`gpui-kit`), conservando el diseño visual actual de WinTTS e incorporando únicamente los tres estándares recientes de Core:
  1. **Colores estandarizados** (`Docs/global/design/app-colors.md` y `biglex-app-base.json` v1.0.0 — Aurora predeterminado con Ely turquesa `#00C9B9`, y Clásico preservando la paleta anterior `#0F172A` / `#2DD4BF`).
  2. **Configuración de apariencia** (`Docs/global/design/theme-management.md` — pestaña `Apariencia` en Configuración con selector de tema Aurora/Clásico y modo Sistema/Claro/Oscuro, junto a las pestañas existentes de Preferencias, Voces del sistema y Piper).
  3. **Diálogo «Acerca de»** (`Docs/features/official-support/official-support-baseline.md` — versión, autoría `biglexj`, licencia MIT, agradecimiento, enlaces oficiales de donación, Buy Me a Coffee, GitHub e incidencias).

## Alcance técnico

1. **Estructura Rust en raíz (sin Tauri ni frontend web)**:
   - `Cargo.toml`, `build.rs`, `app.rc` en la raíz del proyecto.
   - Retirar `src-tauri/`, `src/` React, `package.json`, `vite.config.ts`, `tsconfig.*`, `index.html`, `public/`.
   - Mantener todos los archivos `.rs` por debajo de **400 líneas**.
2. **Servicios locales en Rust**:
   - `services/tts.rs`: listado de voces Windows SpeechSynthesis, síntesis SSML a flujo WAV en memoria y exportación WAV/MP3 (Media Foundation).
   - `services/audio_player.rs`: reproductor nativo `cpal` + `hound` para voces del sistema y WAVs de Piper (play, pause, resume, stop, volumen y progreso).
   - `services/piper.rs`: instalación de binario verificada por SHA-256, descarga de modelos `.onnx` + `.onnx.json` con progreso por canal Tokio y síntesis en segundo plano.
   - `services/preprocessor.rs`: limpieza Markdown respetando `strip_emojis` y `strip_code_blocks`, más construcción de SSML.
   - `services/document.rs`: carga/guardado de `.md`/`.txt`, estadísticas, rangos omitidos y recálculo al editar.
   - `services/config.rs` y `services/dialog.rs`: persistencia local de ajustes, tema y borrador; diálogos nativos de Windows (`GetOpenFileNameW`, `GetSaveFileNameW`, `IFileOpenDialog`) y apertura de enlaces.
3. **Interfaz GPUI (`src/ui/`)**:
   - Barra de título personalizada con marca, accesos a Configuración y Acerca de, y controles nativos de ventana.
   - Barra lateral izquierda (`270 px`) con Documento, Narración, selectores buscables de voz del sistema y Piper (solo si el motor está listo), sliders de Volumen/Velocidad/Tono y acciones de reproducción/exportación.
   - Editor de narración con cabecera, estadísticas, barra de selección/omisión, vista Markdown renderizada con selección y fragmentos omitidos en ámbar, modo edición con `Textarea` y alternador de vista.
   - Barra de estado inferior con indicador LED, mensaje de estado y barra de progreso.
   - Overlay de arrastrar y soltar archivos `.md`/`.txt`.
   - Modal de Configuración (`Preferencias`, `Voces del sistema`, `Piper`, `Apariencia`) y modal «Acerca de».
4. **Scripts y documentación local**:
   - Actualizar `mise.toml`, `scripts/mise-task.ts`, scripts de empaquetado (`scripts/packaging/Build-Installer.ps1`, `scripts/build-exe.ps1`, `scripts/build-msix.ps1`, `scripts/build-release.ps1`, `scripts/release/publish-wintts.ts`, `packaging/windows/setup.iss`) y las referencias de arquitectura locales.
