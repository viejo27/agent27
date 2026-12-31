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

<!-- impeccable:design-map -->
Name: Agent27
Colors: primary: accent-data #d8553c; neutral: paper-ground #14171a; neutral: panel-raised #191d21; neutral: ink #e8e6e1; neutral: muted-ink #9aa2ab; neutral: hairline #2a2f34 (+1 more in the sidecar)
Fonts: JetBrains Mono (brand, body, readout)
Spacing: inset 1 cell, gutter 1 cell, reading-measure 74 cols
North Star: "Tinta de datos"
Rules:
- The One Measured Accent Rule. Existe un solo acento (#d8553c).
- The Never-Color-Alone Rule. Todo estado lleva glifo + palabra + peso además del color.
- The Inactive Desaturates Rule. Los paneles sin foco se renderizan totalmente desaturados con muted-ink (nunca atenuados por debajo de la luminancia legible); solo en monocromo se usa DIM.
- The Weight-Not-Ornament Rule. La jerarquía se construye con mayúsculas, BOLD y reglas hairline; nunca con subrayados decorativos, itálicas, cajas dobles ni ornamentos.
- The Readout Needs Its Unit Rule. Todo valor móvil va acompañado de su unidad o etiqueta y en estilo readout (BOLD tabular): 86 tok/s, 240 ms, 12.4k tok, ×3.
- The Measure Cap Rule. La prosa nunca supera 74 columnas de medida; el ancho extra de terminales grandes va al diff como gráfico de datos, no a líneas más largas.
- The Bottom-Anchor Rule. Lo pendiente de aprobar es lo primero que se ve: la conversación abre al fondo y el scrollbar aparece solo cuando hay desborde.
- The Data-Ink Partition Rule. Ningún panel espeja a otro: conversación = transcripción con objetos + diff que se aprueba; actividad = agregados por herramienta + sparkline token/s; estado = sparkline de latencia + campos no redundantes (modelo, diff, branch, aprobaciones).
- (+8 more)
Don't:
- Don't introducir un segundo acento ni colores de estado verde/ámbar/azul: éxito = tinta + BOLD + ✓ + palabra.
- Don't usar sombras, radios, gradientes, texturas, biseles ni estilos de tarjeta web.
- Don't atenuar paneles inactivos por debajo de muted-ink legible (DIM solo en monocromo).
- Don't animar, interpolar ni usar spinners: nada de tweens.
- Don't espejar la misma información en dos paneles (transcripción con objetos vs actividad agregada vs estado no redundante).
- Don't mover la etiqueta sintética fuera de la status bar ni recortarla en 80 columnas.
- Don't usar atajos de una sola letra que colisionen con la escritura: aprobar/rechazar/salir van con Ctrl, no con y/n/q sueltas.
- Don't depender del mouse.
Components (17): Activo, Inactivo, Fila, Hablante, Tool row, Línea de aprobación, ›, muted, Named Rules, Panel, Active Panel Header, Diffstat & Snippet, Approval Prompt, Input Line, Status Bar, State Fields, Transcript Tool Row
Map: src/theme.rs
Full: .impeccable/design-full.md (read a section when you need its detail)
