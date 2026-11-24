# Arquitectura de WinTTS

- Estado: base
- Última actualización: 2026-11-17
- Alcance: mapa real del repositorio. No sustituye las bases compartidas de Core.

WinTTS es una aplicación de escritorio **100 % local** escrita íntegramente en **Rust + GPUI** (`gpui-kit`). No consume servicios en nube ni modelos generativos.

## Árbol del repositorio

```text
WinTTS/
├── Cargo.toml               # Manifiesto principal de Rust + GPUI
├── build.rs                 # Integración de icono Windows y versión GPUI
├── app.rc                   # Recurso de icono para Windows
├── assets/
│   ├── branding/            # Iconos del producto
│   └── tokens/              # Copia literal de biglex-app-base.json (Aurora 1.0.0)
├── src/                     # Aplicación nativa Rust + GPUI (3 capas estrictas)
│   ├── main.rs              # Ventana principal, atajos y bucle GPUI
│   ├── lib.rs               # Exportaciones del crate (features, platform, ui)
│   ├── features/            # Dominios de negocio: document/, piper/, speech/, updates/
│   ├── platform/            # Configuración local, diálogos Win32 y modal_backdrop
│   └── ui/                  # Presentación GPUI (< 400 líneas): app, *_ops, theme/,
│                            # components/ (editor, sidebar, etc.) y modals/ (about, settings/)
├── scripts/                 # Implementación de las tareas
│   ├── mise-task.ts         # Despachador único de Mise
│   ├── build-exe.ps1        # Ejecutable portable
│   ├── build-msix.ps1       # Paquete de Microsoft Store
│   ├── build-release.ps1    # Flujo maestro de release (instalador + msix + hashes + metadatos)
│   ├── packaging/           # Scripts de Inno Setup
│   └── release/             # publish-wintts.ts (publicación y ficha en Aurora)
├── packaging/
│   ├── windows/             # Scripts de Inno Setup (Biglex Modern, identidad, versión)
│   └── winget/              # Manifiestos WinGet preparados y pendientes de publicar
├── docs/                    # Documentación técnica del producto
├── process/                 # Procesos planificados y su trazabilidad
└── release/                 # Artefactos generados (no versionado)
```

## Responsabilidades

- **Dominios (`src/features/`)**: procesamiento de documentos y Markdown (`document/`), motor neuronal opcional (`piper/`), síntesis Windows SpeechSynthesis y reproducción `cpal` (`speech/`), y comprobación de versiones (`updates/`).
- **Plataforma (`src/platform/`)**: persistencia en AppData (`config.rs`), selectores Win32 aislados (`dialog.rs`) y captura desenfocada para modales (`modal_backdrop.rs`).
- **Interfaz (`src/ui/`)**: composición principal (`app.rs`, `app_init.rs`, `doc_ops.rs`, `piper_ops.rs`, `speech_ops.rs`), paletas Aurora/Clásico en `src/ui/theme/`, componentes en `src/ui/components/` y modales en `src/ui/modals/`.
- **Scripts**: toda la automatización ejecutable vive en `scripts/`. La raíz no contiene lanzadores ni scripts.
- **Artefactos**: `target/` y `release/` son generados y no se versionan.

## Límites

- Ningún archivo `.rs` supera las **400 líneas**; los módulos grandes se dividen por subcarpeta semántica.
- El motor Piper es opcional: mientras no esté operativo, la sección de voz neural no se muestra en la interfaz.
- Los scripts no contienen rutas absolutas al disco local; la raíz del proyecto se resuelve desde la ubicación del propio script.

## Comandos

Mise es la interfaz de comandos: `mise dev`, `mise build`, `mise check`, `mise test`, `mise release` y `mise publish`. El contrato vive en `Docs/global/architecture/mise-command-standard.md` y el detalle del release en [flujo de release](release-workflow.md).

## Referencias

- [Flujo de release](release-workflow.md)
- [Migración de empaquetados anteriores](../packaging/windows/MIGRATION.md)
- [Documentación Core](../../Docs/README.md)
