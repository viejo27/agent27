# Agent27

Harness CLI de agente de código para la terminal: un agente que lee y edita archivos, ejecuta comandos y propone cambios sobre un repositorio, con el humano en el loop.

> **Estado:** v0.2.1. La app arranca en la portada de inicio; `Enter` intenta iniciar el agente y entra a la **demo sintética** (etiquetada como tal en la barra de estado). El shell multi-panel y el streaming con `rig` + DeepSeek ya están conectados; la conexión configurable de otros proveedores y la persistencia de sesiones están todavía por implementar.

![Pantalla principal de Agent27: conversación y diff, actividad y estado simultáneos (datos sintéticos, ES, truecolor, 120×40)](docs/screenshot.png)

*Captura de verificación del build actual (datos sintéticos, español, truecolor, 120×40). Muestra los tres paneles a la vez: conversación con el diff pendiente, actividad agregada con sparkline de token/s y estado con latencia y campos.*

## Qué muestra

Al ejecutar `agent27` aparece primero la **portada de inicio**: wordmark `A G E N T 2 7` con tracking, regla hairline, la frase `conecta un proveedor`, una sparkline plana con `▲ sin proveedor · 0 tok/s`, la versión (`v0.2.1`) abajo a la derecha y los hints abajo a la izquierda. No hay input falso ni animación.

- `Enter` en la portada intenta iniciar el agente: si `DEEPSEEK_API_KEY` está configurada, entra a la demo sintética; si falta, sale de la TUI y muestra el error de DeepSeek con la indicación de exportar la variable.
- `Ctrl+C` sale siempre.

La pantalla principal sigue el principio de **todo a la vez**: no hay que cambiar de vista para supervisar al agente.

- **Conversación** — transcripción de turnos y herramientas con su objeto (`Cargo.toml`, `src/theme.rs`, `.`), más el **diff propuesto** dibujado como gráfico de datos (range-frame de Tufte con escala global compartida entre archivos + snippet unificado) y el prompt `[Ctrl+Y/Ctrl+N]` de aprobación.
- **Actividad** — agregado por herramienta (`×` por cuenta y estado dominante) y sparkline de token/s con **onset** marcado y readout numérico en vivo.
- **Estado** — sparkline de latencia con onset y readout, más campos no redundantes (modelo, hash del diff, branch/diffstat, aprobaciones pendientes).

Cada panel hace un trabajo distinto: nada se espeja entre conversación, actividad y estado.

## Diseño

**«Tinta de datos»**: la pantalla se lee como una página de datos de Tufte sobre papel pizarra oscuro (`#14171a`) con tinta clara (`#e8e6e1`) y **un solo acento medido** (`#d8553c`). El éxito no usa un segundo color: se lee por glifo, palabra y peso (`✓ listo` / `done`); pendiente, error y curso llevan el acento. Los paneles inactivos se desaturan y el activo enciende su marca `●`, su header y su sparkline. No hay sombras, radios ni animaciones: cada cambio de estado es un solo salto de redraw.

- Documentación del sistema: [`DESIGN.md`](DESIGN.md).
- Verdades del producto y supuestos: [`PRODUCT.md`](PRODUCT.md).
- Versión, política de versionado y checklist 1.0: [`VERSION.md`](VERSION.md); historial de cambios: [`CHANGELOG.md`](CHANGELOG.md).
- El contrato de la superficie principal (`.impeccable/surfaces/src-main-rs.md`), el sidecar (`.impeccable/design.json`) y las capturas de verificación (`.impeccable/review/`) viven bajo `.impeccable/`, que está en `.gitignore`: ajustá esa regla si querés versionarlos también.

## Requisitos

- Rust (edition 2024) y Cargo.
- Terminal de **mínimo 80×24**, monoespaciada, con soporte de box-drawing.
- Operación 100 % teclado; no se usa el mouse.
- Truecolor con degradación segura a **256 colores** y **monocromo**: el estado siempre se sostiene en glifos, palabras y peso, sin depender del color.

## Uso

```bash
export DEEPSEEK_API_KEY=...     # necesaria para entrar a la demo/streaming desde la portada
cargo run                       # portada de inicio + TUI interactiva (español, profundidad detectada)
cargo run -- --lang en          # interfaz en inglés
cargo run -- --depth 256        # forzar fallback xterm-256 (tmux/SSH)
cargo run -- --depth mono       # monocromo: estado por glifo + palabra + peso
./target/debug/agent27 --capture .impeccable/review   # banco de capturas SVG + TXT (incluye inicio-*)
```

La detección automática respeta `NO_COLOR` → monocromo y `COLORTERM=truecolor|24bit` → truecolor; en cualquier otro caso cae a 256 colores, para no asumir truecolor en `tmux` o `SSH`.

El banco de capturas genera los tamaños de verificación **80×24**, **120×40** y **200×60**, en ES y EN, en truecolor/256/mono, tanto de la portada de inicio (`inicio-*`) como del workspace, más tres capturas de foco. Los PNG de revisión se rasterizan desde esos SVG (por ejemplo con `rsvg-convert`).

## Controles

Toda letra imprimible va al campo de entrada: escribir nunca dispara un atajo. Aprobar, rechazar, salir y el scroll usan modificadores (`Ctrl`) para no chocar con la escritura. El input es multilínea y editable: `Enter` envía y `Ctrl/Shift/Alt+Enter` bajan de renglón; las flechas mueven el cursor por todo el texto (también entre renglones) para editar cualquier parte sin borrar todo.

| Tecla | Acción |
| --- | --- |
| `Ctrl+Y` / `Ctrl+N` | Aprobar o rechazar el diff pendiente. Solo actúa cuando hay una aprobación pendiente; al contestar, el prompt se reemplaza por la decisión (`✓ aplicado` / `✗ rechazado`). |
| `Enter` | En la portada, intentar iniciar el agente y entrar a la demo (o salir con el error de DeepSeek si falta la API key). En el workspace, enviar el mensaje completo (con sus saltos y espacios) como un turno nuevo del usuario; la vista reancla al fondo. |
| `Ctrl+Enter` / `Shift+Enter` / `Alt+Enter` | Insertar un salto de línea para escribir prompts multilínea (no envía). El área de input crece con los renglones. |
| `Tab` | Mover el foco entre Conversación, Actividad y Estado. |
| `Ctrl+K` / `PageUp` | Subir en la conversación en bloques de 3 líneas, con tope en el principio. |
| `Ctrl+J` / `PageDown` | Bajar en la conversación hacia el fondo (abre anclada al fondo, con el diff visible). |
| `Backspace` | Borrar el carácter anterior al cursor (en un borde de línea, fusiona con la anterior). |
| `Delete` | Borrar el carácter siguiente al cursor. |
| `←` / `→` | Mover el cursor un carácter, cruzando de renglón en los bordes. |
| `↑` / `↓` | Subir o bajar de renglón manteniendo la columna (clampeada al largo de la línea). |
| `Ctrl+←` / `Ctrl+→` | Saltar de palabra en palabra. |
| `Home` / `End` | Ir al inicio o al fin del renglón actual. |
| `Ctrl+C` | Salir siempre (incluso mientras escribís). |

La terminal se restaura (raw mode, alternate screen y cursor) en cualquier salida, incluidos errores de dibujo/lectura y pánicos.

## Alcance y pendientes

Hoy implementado: la portada de inicio bilingüe, el shell multi-panel, la paleta con degradación de profundidad, los componentes de medición (sparkline con onset, diffstat de escala compartida), la aprobación contextual, la composición de turnos, el streaming de respuestas con `rig` + DeepSeek y el banco de capturas.

Sin decidir o por implementar: conexión configurable de otros proveedores vía `rig`, persistencia de sesiones y política de aprobación de herramientas real.
