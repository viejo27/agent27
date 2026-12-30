---
name: Agent27
description: TUI de agente de código con la disciplina de tinta de datos de Tufte — papel pizarra, un solo acento medido y sparklines como firma.
colors:
  paper-ground: "#14171a"
  panel-raised: "#191d21"
  ink: "#e8e6e1"
  muted-ink: "#9aa2ab"
  hairline: "#2a2f34"
  accent-data: "#d8553c"
  selection: "#23282d"
typography:
  brand:
    fontFamily: "JetBrains Mono, ui-monospace, monospace"
    fontWeight: 700
  body:
    fontFamily: "JetBrains Mono, ui-monospace, monospace"
    fontWeight: 400
  readout:
    fontFamily: "JetBrains Mono, ui-monospace, monospace"
    fontWeight: 700
    fontFeature: "tnum"
spacing:
  inset: "1 cell"
  gutter: "1 cell"
  reading-measure: "74 cols"
components:
  panel:
    backgroundColor: "{colors.panel-raised}"
    textColor: "{colors.ink}"
  panel-active-title:
    backgroundColor: "{colors.selection}"
    textColor: "{colors.ink}"
    typography: "{typography.brand}"
  sparkline-readout:
    textColor: "{colors.accent-data}"
    typography: "{typography.readout}"
  diffstat:
    textColor: "{colors.accent-data}"
    typography: "{typography.readout}"
  approval-prompt:
    textColor: "{colors.accent-data}"
  input-line:
    backgroundColor: "{colors.paper-ground}"
    textColor: "{colors.ink}"
  status-bar:
    backgroundColor: "{colors.paper-ground}"
    textColor: "{colors.muted-ink}"
  state-field:
    textColor: "{colors.ink}"
  tool-row:
    textColor: "{colors.ink}"
---

# Design System: Agent27

## Overview

**Creative North Star: "Tinta de datos"**

Agent27 se lee como una página de datos de Tufte: cada celda gana su lugar y la actividad del agente es medición en vivo, no decoración. El mundo rechaza el canon agent-CLI (vacío casi negro + un neón + chat en streaming) y se construye sobre papel pizarra oscuro con tinta clara, bordes hairline y un único acento de dato medido.

El medio es la grilla de celdas de terminal: monoespaciado, box-drawing y glifos nativos (✓ ⏳ ✗ ● ▲ ▌ ›). La firma es la sparkline de bloques con onset marcado junto a su readout numérico en vivo; el diff que se aprueba se dibuja como gráfico de datos (range-frame por archivo con escala global compartida) y no como captura de texto. Lo inactivo se desatura; cada cambio de estado es un solo salto de redraw, sin tween. La interfaz es bilingüe ES/EN, opera con teclado y mantiene el significado en truecolor, 256 colores y mono.

Escena física que fuerza el modo oscuro: el autor supervisa un agente sobre un repo en su terminal Linux de escritorio, en sesiones largas con luz ambiente baja, leyendo código y diffs durante horas. El mínimo es 80×24: ahí deben verse la conversación, la actividad, el estado, el diff pendiente y la acción [Ctrl+Y/Ctrl+N]. Los datos de demostración se etiquetan como sintéticos.

**Key Characteristics:**
- Papel pizarra (#14171a) con tinta (#e8e6e1) y un solo acento de dato medido (#d8553c); el éxito no usa un segundo matiz.
- Panel = borde hairline box-drawing + header en caps; activo con marca ● y tinte de selección (#23282d); inactivo desaturado a muted-ink.
- Sparkline de bloques de nueve niveles con onset en acento + readout ▲ hora · valor unidad como firma de cada panel de medición.
- Diff como gráfico de datos: range-frame ▕…▏ con escala global compartida entre archivos + snippet unificado debajo.
- Estado siempre por glifo + palabra + peso: listo/espera/error/curso (done/pending/error/running); legible sin color y en monocromo.
- Flat: sin sombras, radios, gradientes ni animaciones; un salto de redraw por cambio.
- Bilingüe ES/EN, teclado solamente, mínimo 80×24.

## Colors

Paleta de papel-pizarra oscuro con tinta cálida y un único acento rojo de dato; los neutros están tintados hacia el matiz del papel, nunca gris puro.

### Neutral
- **Paper Ground (#14171a, xterm-256 234):** fondo de página; fondo del cuerpo de la conversación y de la input/status bar.
- **Panel Raised (#191d21, 235):** fondo de panel, un paso más claro que el papel.
- **Ink (#e8e6e1, 255):** cuerpo, datos, headers en negrita y éxito por peso.
- **Muted Ink (#9aa2ab, 248):** secundario tintado: etiquetas de hablante, claves, contexto de diff, paneles inactivos en color.
- **Hairline (#2a2f34, 237):** borde de panel y track del scrollbar.
- **Selection (#23282d, 236):** tinte de selección del header del panel activo.

### Primary
- **Accent Data (#d8553c, xterm-256 167):** el único acento: onset de sparkline, pendiente/error/curso, eliminaciones del diff, thumb del scrollbar, prompt › y cursor ▌. Sobre paper-ground mide 4.53:1.

El contrato de dirección nombraba #c8452c; el build lo midió y lo ajustó a #d8553c para conservar el rol con mejor contraste sobre el papel oscuro (el build manda).

### Named Rules
**The One Measured Accent Rule.** Existe un solo acento (#d8553c). El éxito nunca recibe un segundo matiz (ni verde ni ámbar): se lee por tinta + BOLD + glifo ✓ + palabra listo/done. Pendiente, error y curso usan el acento.

**The Never-Color-Alone Rule.** Todo estado lleva glifo + palabra + peso además del color. En monocromo (NO_COLOR) los tokens resuelven a Reset y el estado se sostiene en glifos, palabras y BOLD/DIM.

**The Inactive Desaturates Rule.** Los paneles sin foco se renderizan totalmente desaturados con muted-ink (nunca atenuados por debajo de la luminancia legible); solo en monocromo se usa DIM. El foco enciende header, marca ●, sparkline y campos.

## Typography

**Display / Brand / Body / Readout Fonts:** JetBrains Mono, ui-monospace, monospace. En ejecución la TUI hereda el monoespaciado del terminal anfitrión; el renderizador de verificación y el sidecar usan ese stack a 14px en celdas de 8×16. No hay familias decorativas: la jerarquía es peso, caja y reglas.

### Hierarchy
- **Brand / Header** (BOLD 700, caps, tracking implícito por caps + espacios): wordmark AGENT27, títulos de panel y «DIFF PROPUESTO».
- **Body** (400, tinta): prosa de la conversación, valores de estado y líneas añadidas del diff.
- **Readout** (BOLD 700, cifras tabulares): valores móviles (86 tok/s, 240 ms, 12.4k, ×3, +42) siempre junto a su unidad o etiqueta.
- **Secondary / Label** (400, muted-ink): etiquetas de hablante (VOS · 21:04, AGENT27), claves de campo, contexto de diff y pistas de teclado.
- **State word** (glifo + palabra; 700 en éxito, 400 en acento para pendiente/error/curso): listo/espera/error/curso o done/pending/error/running.

### Named Rules
**The Weight-Not-Ornament Rule.** La jerarquía se construye con mayúsculas, BOLD y reglas hairline; nunca con subrayados decorativos, itálicas, cajas dobles ni ornamentos.

**The Readout Needs Its Unit Rule.** Todo valor móvil va acompañado de su unidad o etiqueta y en estilo readout (BOLD tabular): 86 tok/s, 240 ms, 12.4k tok, ×3. Un número solo no comunica.

## Layout

La pantalla es un shell de cuatro filas: top bar (1), área de trabajo (Min 0), input line (1) y status bar (1). El área de trabajo mantiene los tres paneles a la vez —conversación, actividad, estado— sin solaparse.

- **Grilla ancha (≥78 columnas):** conversación a la izquierda con ancho flexible (mínimo 40) y columna derecha fija de 38 columnas dividida 52% actividad / 48% estado.
- **Grilla angosta (<78 columnas):** conversación arriba (55%) y abajo actividad/estado en mitades (50/50).
- **Conversación (inner ≥100):** columna de prosa de 75 celdas (74 de medida + 1 de scrollbar) y el diff a la derecha ocupando el resto como gráfico de datos.
- **Conversación (inner <100):** una sola columna con la transcripción y el diff fluyendo debajo, capada a 74 columnas de medida.
- **Anclaje y scroll:** la conversación abre anclada al fondo (lo último y el diff visible); Ctrl+K/PageUp suben y Ctrl+J/PageDown bajan en bloques de 3 líneas, con tope en el principio (el máximo se calcula en el render); la altura se mide exacto con Paragraph::line_count (feature unstable-rendered-line-info); scrollbar vertical de 1 celda a la derecha solo si hay desborde.
- **Diffstat:** ancho de barra = clamp(ancho−28, 6, 40) bloques; la escala es global (máximo churn entre archivos).
- **Tamaños de verificación:** 80×24 (mínimo), 120×40 y 200×60; ES y EN; truecolor, 256 y mono.
- **Ritmo de espaciado:** inset de 1 celda dentro de cada panel, separaciones de 1 espacio entre columnas de datos y 3 espacios antes de las pistas de teclado en la status bar; columnas de ancho fijo: nombre de tool 11, objeto 14, clave de estado 12.

### Named Rules
**The Measure Cap Rule.** La prosa nunca supera 74 columnas de medida; el ancho extra de terminales grandes va al diff como gráfico de datos, no a líneas más largas.

**The Bottom-Anchor Rule.** Lo pendiente de aprobar es lo primero que se ve: la conversación abre al fondo y el scrollbar aparece solo cuando hay desborde.

**The Data-Ink Partition Rule.** Ningún panel espeja a otro: conversación = transcripción con objetos + diff que se aprueba; actividad = agregados por herramienta + sparkline token/s; estado = sparkline de latencia + campos no redundantes (modelo, diff, branch, aprobaciones).

**The Exact-Minimum Rule.** En 80×24 deben caber sin recortes el prompt ¿Aplico el diff? [Ctrl+Y/Ctrl+N], el DIFF PROPUESTO con sus barras y el snippet completo.

## Elevation & Depth

**Sin sombras.** El mundo es plano: no hay box-shadow, blur, bisel ni material imitado. La profundidad es tonal y se limita a tres planos —paper-ground (#14171a) → panel-raised (#191d21) → selection (#23282d)— delimitados por bordes hairline (#2a2f34).

### Named Rules
**The Paper Holds Depth Rule.** La jerarquía espacial se resuelve con planos tonales y hairline; nunca con sombras ni efectos.

## Shapes

La forma nativa es la celda rectangular del terminal: radio cero en todo. Los paneles usan un único borde Plain box-drawing de 1 celda (┌─┐│└┘) con el título en caps embebido en el borde (« ● CONVERSACIÓN »).

- **Borde:** Plain, 1 celda, esquinas rectas; activo hairline, inactivo muted (DIM en mono).
- **Vocabulario de glifos (cerrado):** ✓ (ok), ⏳ (pendiente/espera), ✗ (error), ● (panel activo / curso), ▲ (onset), ▌ (cursor de streaming), › (prompt), × (conteo).
- **Barras:** bloques ▁▂▃▄▅▆▇█ (NINE_LEVELS) en la sparkline; ▕ ▏ y █ en el range-frame del diffstat.

### Named Rules
**The Hairline-Only Rule.** Un solo grosor de borde (hairline, 1 celda, Plain) y cero radios; nada de bordes dobles, gruesos o redondeados.

## Components

**Panel (activo / inactivo)** — Marco de página de datos para cada zona de trabajo.
- Borde Plain hairline; título en la fila superior con 1 espacio de padding: `" {● }{TITLE} "` en caps.
- Activo: header tinta BOLD sobre tinte selection, borde hairline, marca ●; contenido a plena saturación y su sparkline enciende el onset.
- Inactivo: header y borde muted-ink (DIM en mono) y su sparkline completamente desaturada.
- Fondo panel-raised; inset interior de 1 celda.

**Sparkline + onset readout (firma)** — Medición en vivo, no decoración.
- 9 niveles (NINE_LEVELS); barra activa: muted-ink antes de onset y accent-data desde onset; inactiva: todo muted/DIM.
- Debajo, línea `▲ hora · valor unidad`: ▲ en acento, hora y unidad en muted-ink, valor en readout BOLD.

**Diffstat + diff snippet** — El objeto que se aprueba, dibujado como dato.
- Fila: archivo (14 cols, tinta) + `+añadido` (3 dígitos, tinta BOLD) + range-frame `▕…▏` (bloques: adición muted, eliminación acento; `(n·ancho/escala).max(1)` para n>0; escala = mayor añ+elim entre archivos) + `−eliminado` en acento.
- Título de sección «DIFF PROPUESTO» en header BOLD. Debajo, snippet unificado: cabecera y contexto muted-ink, adición tinta, eliminación acento, prefijos `+`/`-`/espacio.

**Tabla de transcripción y tool rows** — La conversación es eventos con objeto.
- Hablante: etiqueta muted `VOS/YOU · HH:MM` / `AGENT27`; cuerpo en tinta; párrafo con Wrap trim=false.
- Tool row: glifo de estado + nombre (`<11` cols, tinta) + espacio + objeto (`<14` cols, muted) + palabra de estado (estilo de estado). Ej.: `⏳ edit src/theme.rs espera`.
- Línea de aprobación: pregunta en tinta + `[Ctrl+Y/Ctrl+N]` en acento + cursor ▌ en acento. Al contestar, el prompt se reemplaza por la decisión: `✓ aplicado/applied` (tinta BOLD) o `✗ rechazado/rejected` (acento); no queda una pregunta viva en pantalla.

**Activity aggregates** — Agregado por herramienta, no espejo.
- Glifo + nombre (`<12` cols) + `×count` en readout BOLD + palabra de estado en su estilo (éxito tinta BOLD; pendiente/error/curso acento). Arriba, sparkline token/s y su onset readout.

**State fields** — Pares clave/valor no redundantes.
- Clave `<12` cols en muted-ink + valor en tinta: modelo, diff (hash), branch (+ diffstat), aprobaciones. Cuando el panel no tiene foco, el bloque completo se desatura (inactive).

**Input line** — Composición de turno multilínea y editable.
- `›` en acento + texto en tinta + cursor ▌ en acento, dibujado en la posición real del cursor (parte la línea en spans, no solo al final). Toda letra imprimible va al input y se inserta en el cursor; Enter envía el mensaje completo y reancla al fondo; Ctrl/Shift/Alt+Enter insertan un salto en el cursor. Flechas ←/→ cruzan de renglón, ↑/↓ mantienen columna clampeada, Ctrl+←/→ saltan palabras, Home/End van a los bordes del renglón; Backspace/Delete borran a ambos lados y fusionan líneas en los bordes. El área crece con los renglones envueltos (tope ≤ ⅓ de la pantalla, ~8 filas) con scroll interno que sigue a la línea del cursor; espacios y líneas en blanco se preservan. Vacío, muestra un hint muted a la derecha: `Enter envía · Ctrl/Shift/Alt+Enter salto`.

**Status bar** — Verdad siempre visible.
- muted: `branch · diffstat · WxH · ES/EN · sintético/synthetic` + 3 espacios + pistas de teclado en inactive (`Ctrl+C salir/quit · Tab`, y ` · Ctrl+Y/N aprobar/approve` solo si hay pendientes; en terminales anchos ≥100 cols se añade ` · Ctrl+J/K scroll`). La etiqueta sintética y los hints caben completos a 80 columnas.

**Top bar** — Marca y readouts vivos.
- Wordmark AGENT27 en header BOLD + repo · modelo · sesión en muted + `tok X · Yms` en readout.

**Scrollbar** — Affordance de desborde.
- Vertical derecha, 1 columna; thumb en acento, track hairline, sin símbolos begin/end; solo se dibuja si total > viewport.

### Named Rules
**The Single-Step Rule.** Cada cambio de estado se redibuja en un solo paso (approve, submit): cero tweens, cero spinners animados; la única marca de flujo es el cursor ▌ y el glifo de curso ●.

**The Approval-Is-Contextual Rule.** Aprobar/rechazar y salir usan modificadores (Ctrl+Y/Ctrl+N, Ctrl+C) para no chocar con la escritura: toda letra imprimible va al input. Ctrl+Y/Ctrl+N solo actúan con aprobación pendiente y reemplazan el prompt por la decisión; Ctrl+J/Ctrl+K (y PageDown/PageUp) desplazan la conversación con tope. Enter envía; Ctrl+C siempre sale.

**The Synthetic-Label Rule.** Los datos de demostración se etiquetan sintético/synthetic en la status bar; la etiqueta nunca se sacrifica por espacio.

**The Multiline-Composition Rule.** Un prompt humano puede tener varios saltos y espacios: Enter envía el mensaje completo y Ctrl/Shift/Alt+Enter insertan saltos de línea; el input crece con sus renglones (con tope y scroll que sigue al cursor) y la transcripción del usuario se renderiza multilínea. El cursor es real y navegable (flechas, Ctrl+←/→, Home/End, Backspace/Delete): se edita cualquier punto del texto sin borrar todo. Nunca se aplana ni se recorta lo escrito.

## Do's and Don'ts

### Do:
- **Do** usar los tokens exactos de `src/theme.rs` (paper-ground #14171a, panel-raised #191d21, ink #e8e6e1, muted-ink #9aa2ab, hairline #2a2f34, accent-data #d8553c, selection #23282d) y resolverlos por Depth (truecolor → 256 → mono).
- **Do** acompañar cada estado con glifo + palabra + peso, y cada valor móvil con su unidad.
- **Do** mantener la prosa capada a 74 columnas y el diff visible en 80×24 (anclaje al fondo + scrollbar solo si desborda).
- **Do** etiquetar los datos sintéticos en la status bar y mantener toda la UI (y la demo sintética) localizada en ES y EN, sin strings fijos.
- **Do** usar modificadores (Ctrl) para aprobar/rechazar/salir/scroll, dejando toda letra imprimible para el input.
- **Do** usar el vocabulario de glifos del terminal (✓ ⏳ ✗ ● ▲ ▌ › × y bloques de barra) y los bordes Plain hairline.
- **Do** hacer cada cambio de estado en un solo salto de redraw.

### Don't:
- **Don't** introducir un segundo acento ni colores de estado verde/ámbar/azul: éxito = tinta + BOLD + ✓ + palabra.
- **Don't** usar sombras, radios, gradientes, texturas, biseles ni estilos de tarjeta web.
- **Don't** atenuar paneles inactivos por debajo de muted-ink legible (DIM solo en monocromo).
- **Don't** animar, interpolar ni usar spinners: nada de tweens.
- **Don't** espejar la misma información en dos paneles (transcripción con objetos vs actividad agregada vs estado no redundante).
- **Don't** mover la etiqueta sintética fuera de la status bar ni recortarla en 80 columnas.
- **Don't** usar atajos de una sola letra que colisionen con la escritura: aprobar/rechazar/salir van con Ctrl, no con y/n/q sueltas.
- **Don't** depender del mouse.
