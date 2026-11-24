---
trigger: always_on
---

# 📁 Regla de Estructura de Carpetas — WinTTS (Rust + GPUI)

> [!CAUTION]
> Esta regla es **CRÍTICA y no negociable**. Todo nuevo archivo, carpeta o módulo creado por el agente DEBE seguir esta convención.

## Estructura Raíz del Proyecto (Rust + GPUI)

```
WinTTS/                              # Raíz del repositorio
├── .agents/rules/                  # Reglas del agente (base.md, folder_structure.md, etc.)
├── Cargo.toml                      # Manifiesto principal de Rust + GPUI
├── build.rs                        # Icono de Windows y versión GPUI
├── app.rc                          # Recurso de icono Windows
├── src/                            # Aplicación nativa Rust + GPUI (3 capas estrictas)
│   ├── main.rs                     # Punto de entrada y ventana GPUI
│   ├── lib.rs                      # Exportaciones del crate (features, platform, ui)
│   ├── features/                   # Dominios de negocio: document/, piper/, speech/, updates/
│   ├── platform/                   # config.rs, dialog.rs, modal_backdrop.rs
│   └── ui/                         # Vista raíz (app.rs, *_ops.rs), theme/, components/ y modals/
├── docs/                           # Documentación técnica
├── assets/                         # Recursos de branding y tokens empaquetados
├── process/                        # Procesos de trabajo (active/, completed/, archive/)
├── release/                        # Artefactos de compilación y empaquetado (EXE, MSIX, SHA-256)
├── scripts/                        # Scripts centralizados de automatización y empaquetado (.ps1, .ts)
├── scratch/                        # Scripts utilitarios de mantenimiento (solo en raíz)
├── test/                           # Scripts de prueba temporales (ignorado en .gitignore)
├── ROADMAP.md                      # Plan de trabajo y prioridades
├── RELEASE_NOTES.md                # Historial de cambios por versión
└── README.md                       # Documentación pública del proyecto
```

## Reglas Estructurales Obligatorias
- **Procesos y Trazabilidad (`process/`)**: **Estrictamente prohibido** crear archivos de plan (`implementation_plan.md`), bitácoras (`walkthrough.md`) o tareas (`task.md`) sueltos en la raíz. Toda planificación y ejecución técnica debe residir en `process/active/YYYY-MM-DD_objetivo/` con las 4 fases (`PLAN.md`, `TASKS.md`, `VALIDATION.md`, `APPROVAL.md`) y moverse a `process/completed/YYYY/` al finalizar.
- **Ubicación de Scripts**: **Estrictamente prohibido** colocar scripts ejecutables (`.ps1`, `.bat`, `.sh`, etc.) sueltos en la raíz del repositorio. Todo script de compilación, empaquetado o automatización debe residir en `scripts/` (ej. `scripts/build-release.ps1`).
- **Uso de `scratch/`**: Solo en la raíz del proyecto para scripts utilitarios de mantenimiento o diagnóstico puntual.
- **Uso de `test/`**: Scripts de prueba temporales en `test/` de la raíz (ignorado en `.gitignore`).
- **Límite de líneas**: Archivos de componentes (`.tsx`), módulos (`.ts`) o Rust (`.rs`) de más de **400 líneas** deben desacoplarse en subcomponentes o módulos dedicados.
- **Centro Oficial de Documentación**: Para estándares globales y gobierno, consultar **Documentación Core** en [d:\Proyectos\biglexj\Docs](file:///d:/Proyectos/biglexj/Docs). Para referencias visuales y fullstack, consultar [d:\Proyectos\biglexj\Aurora---Blog](file:///d:/Proyectos/biglexj/Aurora---Blog).
