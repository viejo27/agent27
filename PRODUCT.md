# Product

<!-- impeccable:product-schema 1 -->

## Platform

adaptive

(TUI de terminal construida con ratatui; `terminal` no es un valor admitido por el esquema de Impeccable, así que se declara `adaptive`. El motor la trata como code-led.)

## Stack

Rust, edition 2024. Confirmado en `Cargo.toml`: `ratatui 0.30.2` + `crossterm 0.29.0` (TUI), `rig 0.47.2` (capa de agente/LLM), `tokio 1.55` (async, macros + rt-multi-thread). Decisión del usuario, no delegada.

## Users

Primario: el autor (el_viejo27), desarrollador que trabaja a diario en la terminal sobre sus propios repos, en Linux. Secundario (intención, no audiencia actual): otros desarrolladores que podrían adoptarla si madura — el producto es "mío, pero publicable".

## Product Purpose

Agent27 es un agent harness CLI: un agente de código que opera sobre un repositorio desde la terminal — lee y edita archivos, ejecuta comandos y propone cambios — con el humano en el loop. Éxito: una herramienta de uso diario en la que el autor confía para trabajo real sobre repos, con el craft suficiente para publicarse.

## Positioning

Abierto: no hay mecanismo diferenciador confirmado todavía. v1 es un harness de agente de código de la familia Claude Code / OpenCode, construido sobre rig. No inventar claims de diferenciación.

## Operating Context

- Emulador de terminal en el escritorio Linux del autor; sesiones largas con salida en streaming dentro del directorio de un repo.
- Keyboard-first; no se asume mouse.
- rig conecta a proveedores LLM (proveedor/modelo por decidir).
- Copy de interfaz bilingüe: español e inglés configurables; los layouts deben tolerar longitudes de texto distintas.

## Capabilities and Constraints

Confirmado:
- Loop de agente de código: leer/editar archivos, ejecutar comandos, proponer cambios (trabajo central de v1).
- UI bilingüe ES/EN configurable.
- Medio: grilla de celdas de terminal, monospace, box-drawing; el color depende del terminal anfitrión.

Supuestos de diseño (marcados, no confirmados por el usuario):
- Truecolor con fallback a 256 colores; el estado debe ser legible también sin color (terminales monocromo, SSH, daltonismo).
- Tamaño mínimo de terminal propuesto: 80×24.

Sin decidir: proveedor/modelo vía rig, persistencia de sesiones, política de aprobación de herramientas, multi-agente, significado del "27" en la marca.

## Brand Commitments

- Nombre fijado: **Agent27** (brief del usuario y `Cargo.toml`).
- Sin paleta, logo, tipografía ni referencias visuales fijadas todavía.

## Evidence on Hand

- `Cargo.toml` con el stack confirmado; `src/main.rs` es hello-world.
- Ausencias que no deben fabricarse: sin screenshots, usuarios, benchmarks, testimonials ni demos reales. Los datos de demostración del diseño se authorizan como sintéticos y se etiquetan como tales.

## Product Principles

1. El autor es el usuario cero: cada pantalla debe sobrevivir al uso diario real antes de pulirse para extraños.
2. Humano en el loop: el agente propone, el humano decide; el estado y las aprobaciones pendientes siempre legibles.
3. Bilingüe de construcción: copy y layout funcionan en español e inglés desde el día uno.
4. Craft publicable: herramienta personal, estándar público; nada de hacks privados en la superficie visible.

## Accessibility & Inclusion

Operación 100% teclado. El estado no debe depender solo del color (glifos/etiquetas además de color), por la realidad del medio: terminales monocromo, 256 colores, SSH y usuarios daltónicos.