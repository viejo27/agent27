# AGENTS.md

## Dependencias

- Cada vez que tengas que agregar una librería, usá `cargo add <crate>` (por ejemplo `cargo add futures`) y dejá que Cargo instale y fije la última versión. No escribas versiones a mano en `Cargo.toml`.

## Proyecto

- CLI/TUI de agente de código en Rust (edition 2024), un solo binario. Módulos en `src/`: `main.rs` (args, loop, `handle_key`), `app.rs` (estado, strings ES/EN y render), `widgets.rs`, `theme.rs` (paleta/glifos/idioma), `capture.rs` (capturas SVG/TXT).
- Estado actual: shell visual multi-panel con **demo sintética** bilingüe; el loop real con `rig`, proveedor/modelo y persistencia aún no están conectados. `DESIGN.md` manda en lo visual; `PRODUCT.md` tiene contexto de producto (su sección `Evidence` quedó desactualizada: `src/main.rs` ya no es hello-world).
- Sin CI, linter ni formatter configurados; la verificación es `cargo test` + capturas.

## Versionado

- La política, la rúbrica, los hitos y el checklist 1.0 viven en `VERSION.md`; el historial en `CHANGELOG.md`. `Cargo.toml` es la versión canónica (la UI la lee con `env!("CARGO_PKG_VERSION")`).
- Al terminar cualquier tarea, consultá `VERSION.md` y recomendá el próximo bump (`sin bump`, `patch`, `minor`, `major`/`1.0.0`) con una línea de razón, el hito y los IDs del checklist afectados. Por defecto es solo una recomendación.
- Nunca commitees, taggees ni cambies la versión por iniciativa propia: sugerí el mensaje (`git commit -m "..."`), el tag y mostrá los comandos exactos para que los ejecute el usuario. Si el usuario pide explícitamente aplicar el bump, podés editar los archivos de versión; el commit y el tag siguen siendo del usuario.
- Procedimiento completo: skill `versioning` (`.opencode/skills/versioning/SKILL.md`) y comando `/version`.

## Comandos

- `cargo test` — tests unitarios; no necesitan terminal (la lógica de `App` y `handle_key` es pura; los tests de render usan `TestBackend`).
- `cargo test <nombre>` — correr un solo test.
- `cargo run -- --lang en --depth 256` (o `--depth mono`) — abrir la TUI.
- `cargo run -- --capture <dir>` — banco de verificación visual: genera SVG/TXT para 80×24, 120×40 y 200×60, en ES/EN y truecolor/256/mono, más capturas de foco. El directorio usado es `.impeccable/review`; los PNG se rasterizan aparte (p. ej. `rsvg-convert`).

## Reglas de UI (no obvias)

- Los tokens de color deben coincidir con `DESIGN.md` y `src/theme.rs`. Hay un solo acento (`#d8553c`); el éxito no usa verde (tinta + BOLD + `✓` + palabra); el estado nunca depende solo del color; en `Mono` (`NO_COLOR`) los colores resuelven a `Reset`.
- Toda la UI es bilingüe ES/EN: los textos viven en `Strings` (`app.rs`) y `state_label` (`theme.rs`); no hardcodear copy en widgets.
- Mínimo 80×24: la etiqueta `sintético/synthetic` y los hints deben caber completos en la status bar, y el diff debe verse; mantener los datos de demo etiquetados como sintéticos.
- Toda letra imprimible va al input: aprobar/rechazar/salir/scroll usan modificadores (`Ctrl+Y/N`, `Ctrl+C`, `Ctrl+J/K`, PageUp/PageDown). `Enter` envía; `Ctrl/Shift/Alt+Enter` inserta salto de línea (depende de los keyboard enhancement flags de crossterm en `main.rs`).
- Cualquier salida de la TUI (incluidos errores y pánicos) debe restaurar la terminal: lo hace `TerminalGuard` + hook de pánico vía `restore_terminal` en `main.rs`; preservarlo al tocar `run_tui`.
- La conversación abre anclada al fondo y el scroll tiene tope calculado en el render (`conv_scroll_max`), para que el diff visible en terminales chicas siga siendo alcanzable.

## Archivos ignorados

- `.agents/`, `.codex/`, `.impeccable/` y `skills-lock.json` están en `.gitignore` (skill impeccable, hooks y contrato/capturas de diseño locales). No asumir que existen en otros clones.
