# Changelog

Todos los cambios notables de Agent27 se registran acá. El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y el versionado sigue [VERSION.md](VERSION.md) (SemVer 2.0.0 adaptado).

## [Sin publicar]

## [0.2.1] - 2026-12-31

Línea base; todavía no hay tags en git (`v0.2.1` se puede crear cuando se decida publicar este estado).

### Added

- Portada de inicio bilingüe (ES/EN) con wordmark, versión e indicación de proveedor faltante.
- Shell multi-panel sobre datos sintéticos de demostración: conversación con diff y aprobación contextual, actividad con sparkline de token/s y estado con latencia y campos no redundantes.
- Paleta «Tinta de datos» con degradación truecolor → 256 → monocromo (`NO_COLOR`); el estado se sostiene en glifo + palabra + peso.
- Input multilínea editable: `Enter` envía, `Ctrl/Shift/Alt+Enter` inserta salto, flechas/`Home`/`End`/`Ctrl+flechas` mueven el cursor.
- Streaming de respuestas con `rig` + DeepSeek (`DEEPSEEK_API_KEY`).
- Banco de capturas SVG/TXT (`--capture`) para 80×24, 120×40 y 200×60 en ES/EN y tres profundidades de color.
- Restauración de terminal (`TerminalGuard` + hook de pánico) en cualquier salida.
