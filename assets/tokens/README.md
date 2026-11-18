# Tokens de Aurora empaquetados

`biglex-app-base.json` es una **copia literal** de los tokens globales de Core:

- Origen: `Docs/global/design/palettes/biglex-app-base.json` (Documentación Core).
- Versión consumida: `1.0.0`.
- Identificador de la paleta: `biglex-app-base`.

La copia viaja con la compilación: WinTTS no consulta Core en tiempo de ejecución y declara la versión que consume. `src/theme/tokens.rs` adapta esos valores a roles de tema para GPUI y su prueba `aurora_matches_vendored_tokens` falla si el módulo se desvía de la copia.

La paleta **Clásico** conserva los colores originales de WinTTS (`#0F172A` / `#2DD4BF`) definidos anteriormente en `src/styles/colors.css`.
