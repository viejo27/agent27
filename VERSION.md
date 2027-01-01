# Versión y hoja de ruta

**Versión actual:** `0.2.1` (debe coincidir con `Cargo.toml`; la app la muestra con `env!("CARGO_PKG_VERSION")`).

Este documento es la fuente de verdad de la política de versionado, los hitos y el checklist para llegar a 1.0. El agente lo consulta al terminar cada tarea (ver `AGENTS.md`, la skill `.opencode/skills/versioning/SKILL.md` y el comando `/version`).

## Qué significa 1.0 para Agent27

1.0 es **"herramienta de uso diario en mis repos, con humano en el loop, publicable"**. No es paridad con OpenCode, Pi o Codex ni una lista de features: es la promesa de que el núcleo resuelve trabajo real y de que el contrato visible (CLI, config, teclas, formato de sesión) se mantiene estable a partir de ahí.

Referencias (verificadas el 2026-12-31):

- **OpenCode** `v1.0.0` (2025-10-31): llegó después de ~0.15.x, con servidor/cliente, proveedores, sesiones, agentes, permisos, LSP, MCP y plugins ya funcionando; el 1.0 fue una reescritura de la TUI con cambios roturos de keybinds y temas.
- **Pi** `v1.0.0` (2026-10-01): llegó después de muchos 0.x; las notas de 1.0 son incrementales (fullscreen por defecto, codemode, login) y ya existían sesiones en árbol, compactación, tools, extensiones, skills, MCP y RPC/SDK.
- **Codex**: `rust-v0.180.0` estable (y alphas 0.181) al 2026-12-31, sin 1.0, pese a sandbox, aprobaciones, MCP, skills, SDK y cloud.

Lección: 1.0 es un compromiso de estabilidad que se declara cuando el producto ya sirve para uso diario; no es la primera versión funcional ni hace falta para ser útil (Codex). Por eso Agent27 no salta a 1.0 por tener features ni por un breaking change: llega cuando el checklist está completo.

## Versionado (SemVer 2.0.0 adaptado)

| Cambio | En 0.x | En ≥ 1.0 |
| --- | --- | --- |
| Rompe contrato documentado (CLI, config, teclas, formato de sesión) | minor | major |
| Nueva capacidad visible para el usuario | minor | minor |
| Fix, pulido o rendimiento compatible | patch | patch |
| Solo docs, tests, refactor interno o tooling | sin bump | sin bump |

- **1.0.0 solo con el checklist completo.** Un breaking change no justifica saltar a 1.0.
- "Sin bump" no significa que el trabajo no cuente: suma al próximo hito, pero no cambia la versión publicada.
- Pre-releases (`X.Y.Z-rc.N`) solo se usan, si hace falta, para `0.9.0` / `1.0.0`.

## Fuente de verdad y flujo de release

- `Cargo.toml` (`package.version`) es la versión canónica; la UI la lee con `env!("CARGO_PKG_VERSION")`.
- `README.md` debe mostrar la misma versión (`Estado: vX.Y.Z`).
- `CHANGELOG.md` registra qué entró en cada versión (formato Keep a Changelog).
- Un tag `vX.Y.Z` marca lo publicado. Al auditar se compara la versión de `Cargo.toml` con `git tag -l`: si la versión actual no tiene tag, corresponde recomendar el tag de línea base aunque no haya bump (con árbol limpio; si hay cambios sin commitear, primero commit y después tag). Hoy no hay ningún tag, así que la línea base pendiente es `v0.2.1`.
- Los tags anotados (`git tag -a vX.Y.Z -m "vX.Y.Z"`) se publican explícitamente con `git push origin vX.Y.Z`: `git push` no publica tags y `--follow-tags` no cubre un tag sobre un commit ya pusheado.
- El orden es: verificar (`cargo test`; capturas si cambia la UI) → bumpear versión y changelog → commit → tag → push del tag.

### Autonomía: el agente nunca versiona ni commitea solo

- Por defecto el agente **solo recomienda**: no edita `Cargo.toml`, `CHANGELOG.md`, `VERSION.md` ni `README.md`, y no ejecuta `git commit`, `git tag` ni `git push`.
- Siempre sugiere el mensaje de commit (`git commit -m "..."`), el tag y muestra los comandos exactos (versionado, commit, tag, push) para que los ejecute el usuario. El push del tag se muestra explícito: `git push origin vX.Y.Z`.
- Si el usuario pide explícitamente aplicar el bump, el agente puede editar los archivos de versión; el commit y el tag los sigue ejecutando el usuario.

## Rúbrica de recomendación

Al terminar cualquier tarea (o ante `/version`):

1. Leer la versión actual en `Cargo.toml`, este documento, `CHANGELOG.md` y los tags existentes (`git tag --sort=-v:refname`).
2. Mirar los cambios desde el último tag (o desde el inicio si no hay tags), incluido el trabajo sin commitear: `git status --short`, `git log`, `git diff`.
3. Clasificar el cambio de mayor nivel según la tabla anterior.
4. Revisar el checklist: si el trabajo mueve un criterio, indicar cuál y con qué evidencia (test, captura, commit). Sin evidencia no se marca.
5. Decidir el tag sugerido, que es independiente del bump:
   - Versión actual de `Cargo.toml` sin tag → recomendar `v<versión actual>` como línea base, aunque la recomendación sea "sin bump". Con árbol sucio, primero el commit y después el tag.
   - Con bump → recomendar el tag de la versión destino para después de aplicar el bump y commitear.
   - Versión actual ya taggeada y sin bump → `ninguno`.
6. Responder:
   - `Recomendación: <sin bump|patch|minor|major> → vX.Y.Z — <razón en una línea>.`
   - `Hito: <hito al que suma o próximo hito>.`
   - `Checklist: <IDs afectados o "sin cambios">.`
   - `Commit sugerido: <git commit -m "...">` o `ninguno` si el árbol está limpio.
   - `Tag sugerido: <vX.Y.Z | ninguno>` (aclarar si es línea base o release).
   - `Comandos (los ejecutás vos):` con el bloque exacto, incluido `git push origin vX.Y.Z` cuando corresponda un tag.

## Mapa de hitos

| Versión | Tema | Sale cuando... |
| --- | --- | --- |
| 0.2.x | Shell visual + demo sintética + streaming de texto (actual) | — |
| 0.3.0 | Proveedor/modelo configurable vía rig | Se elige proveedor y modelo por config/CLI, sin hardcodear, con errores claros |
| 0.4.0 | Loop real | Tool calling real (leer/editar/ejecutar), aprobación real, multi-turno, diffs reales; la demo sintética deja de ser el camino por defecto |
| 0.5.0 | Sesiones persistentes | Guardar y reanudar sesiones por repo |
| 0.6.0 | Robustez y distribución | Tests con proveedor falso, cancelación/errores, `--version`, instalación, licencia, README real |
| 0.7–0.8 | Reservado | Hueco para lo que surja del uso diario |
| 0.9.0 | RC | Checklist 1.0 completo y dogfooding |
| 1.0.0 | Puerta cumplida | Todos los criterios del checklist verificados |

## Checklist 1.0 (vivo)

Estados: `hecho` / `parcial` / `pendiente`. Un criterio solo pasa a `hecho` con evidencia verificable (test, captura, commit). Las celdas de evidencia de lo pendiente dicen qué va a demostrarlo.

### Proveedores — hito 0.3.0

| ID | Criterio | Evidencia | Estado |
| --- | --- | --- | --- |
| PROV-1 | Proveedor y modelo seleccionables por config/CLI vía rig (varios proveedores configurables, mínimo dos, p. ej. DeepSeek y otro), sin hardcodear en el código. | Prueba manual con dos proveedores + test de parseo de config. | pendiente |
| PROV-2 | API keys solo por entorno/config del usuario, nunca en el repo ni en la transcripción; error accionable si falta la key. | `src/agent.rs` (`deepseek::from_env`) y README; falta la parte de config de proveedor. | parcial |
| PROV-3 | Streaming de texto y de tool calls con el proveedor elegido; termina siempre en `Done`/`Error` sin colgar la UI. | Hay streaming de texto con rig; faltan tool calls y cancelación. | parcial |

### Loop real — hito 0.4.0

| ID | Criterio | Evidencia | Estado |
| --- | --- | --- | --- |
| CORE-1 | El agente lee archivos reales del repo y los muestra en la conversación con su ruta/objeto real. | Test de integración con proveedor falso + prueba manual sobre un repo real. | pendiente |
| CORE-2 | Edita/escribe archivos y propone un diff real calculado del disco, no sintético. | Diff verificado contra `git diff` en un repo de prueba. | pendiente |
| CORE-3 | Ejecuta comandos en el repo y muestra salida, estado y exit code reales. | Test con comando de salida conocida y comando que falla. | pendiente |
| CORE-4 | Multi-turno real: mensajes, herramientas y resultados se conservan en el historial que recibe el modelo y que muestra la UI. | Test con proveedor falso de dos turnos encadenados. | pendiente |
| CORE-5 | La demo sintética deja de ser el camino por defecto (se elimina o queda aislada tras flag/entorno de desarrollo); la portada lleva a una sesión real. | Arranque normal sin datos sintéticos; capturas del flujo real. | pendiente |
| CORE-6 | Cancelar una generación o herramienta en curso deja la UI y el repo en estado consistente. | Test de cancelación + prueba manual con comando largo. | pendiente |

### Seguridad y aprobaciones — hito 0.4.0

| ID | Criterio | Evidencia | Estado |
| --- | --- | --- | --- |
| SAFE-1 | Toda escritura/edición y ejecución de comando requiere aprobación explícita del humano (`Ctrl+Y`/`Ctrl+N` ligados a la herramienta concreta); rechazar no toca el repo. | Test: rechazo no modifica archivos ni ejecuta el comando. | pendiente |
| SAFE-2 | Las operaciones quedan acotadas al directorio del repo; cualquier acceso fuera requiere consentimiento explícito. | Test de ruta fuera del repo rechazada/bloqueada. | pendiente |
| SAFE-3 | La aprobación muestra el objeto real (ruta, comando completo, diff) y el estado nunca depende solo del color. | Capturas ES/EN y en mono del prompt de aprobación real. | parcial |
| SAFE-4 | Secretos/API keys no aparecen en la transcripción ni en logs; el entorno de los comandos no filtra variables sensibles sin decisión. | Test con variable señuelo + revisión de logs/sesiones. | pendiente |

### Sesiones — hito 0.5.0

| ID | Criterio | Evidencia | Estado |
| --- | --- | --- | --- |
| SES-1 | Las sesiones se guardan en disco (ubicación documentada, por repo) y sobreviven al cierre y a un crash. | Test de guardar/recuperar + prueba tras matar el proceso. | pendiente |
| SES-2 | Se puede listar y reanudar una sesión (CLI y/o UI) con su historial y estado. | Test de reanudar y continuar un turno. | pendiente |
| SES-3 | Formato de sesión documentado y versionado; un cambio incompatible sigue la tabla de versionado. | Doc del formato + test de carga de una sesión guardada. | pendiente |

### TUI — transversal; cierre en 0.9.0

| ID | Criterio | Evidencia | Estado |
| --- | --- | --- | --- |
| TUI-1 | Copy 100% bilingüe ES/EN, también en las features nuevas, sin textos hardcodeados fuera de `Strings`. | Revisión de widgets + capturas ES/EN de todos los estados nuevos. | parcial |
| TUI-2 | Mínimo 80×24 utilizable: etiquetas y hints completos, diff visible y alcanzable con scroll. | Capturas 80×24 del flujo real. | parcial |
| TUI-3 | Profundidades truecolor/256/mono y `NO_COLOR`; el estado se sostiene en glifo + palabra + peso. | `src/theme.rs`, `src/capture.rs` y banco `--capture` en las tres profundidades. | hecho |
| TUI-4 | Terminal restaurada en cualquier salida, incluidos errores y pánicos. | `TerminalGuard` + hook de pánico en `src/main.rs`. | hecho |
| TUI-5 | Sin datos sintéticos en el camino real: la etiqueta `sintético` desaparece del flujo normal salvo demo explícita. | Capturas y arranque normal sin datos de demo. | pendiente |

### Calidad — hito 0.6.0

| ID | Criterio | Evidencia | Estado |
| --- | --- | --- | --- |
| QA-1 | Tests unitarios y de integración corren sin red ni API keys, con proveedor falso/mock para el loop y las herramientas. | `cargo test` en entorno sin `DEEPSEEK_API_KEY` y sin red. | pendiente |
| QA-2 | `cargo test` verde y banco de capturas actualizado con el flujo real. | Salida de `cargo test` + capturas del banco. | parcial |
| QA-3 | Sin pánicos en operaciones normales: archivos binarios/grandes, comandos que fallan, stream cortado, terminal chica. | Tests de casos límite + prueba manual. | pendiente |
| QA-4 | `--version` y `--help` muestran versión y uso correctos. | Test de CLI + salida real. | pendiente |

### Distribución y documentación — hito 0.6.0

| ID | Criterio | Evidencia | Estado |
| --- | --- | --- | --- |
| DIST-1 | Licencia elegida y añadida al repo (bloqueante para publicar). | Archivo `LICENSE` + mención en `Cargo.toml`/README. | pendiente |
| DIST-2 | Instalación reproducible documentada y probada en Linux (cargo install o binario de release). | Prueba desde una copia limpia + pasos en README. | pendiente |
| DIST-3 | README describe solo lo que existe, sin presentar la demo sintética como real; la versión coincide con `Cargo.toml`. | Revisión de README contra el binario. | parcial |
| DIST-4 | Configuración documentada (proveedor/modelo/API keys/sesiones/teclas) y contrato CLI/teclas/formatos congelado en docs. | Docs en el repo + revisión de que cada opción existe. | pendiente |
| DIST-5 | Plataforma soportada declarada: Linux es el único objetivo de 1.0. | Declarado en README/instalación. | parcial |

### Contrato estable y uso diario — hito 0.9.0 → 1.0.0

| ID | Criterio | Evidencia | Estado |
| --- | --- | --- | --- |
| STAB-1 | CLI, config, teclas, formato de sesión y ubicación de datos documentados como contrato; los cambios posteriores siguen SemVer. | Sección de contrato en README/docs + tag `v1.0.0`. | pendiente |
| STAB-2 | Dogfooding: el autor usa Agent27 para cambios reales en sus repos durante un período sostenido (p. ej. una semana de uso diario) sin caídas bloqueantes. | Registro breve de uso real (fechas, repos, incidentes). | pendiente |
| STAB-3 | No hay bugs abiertos conocidos de severidad alta (pérdida de datos, corrupción del repo, fuga de secretos, terminal rota). | Revisión de issues/notas al cerrar el RC. | pendiente |
| STAB-4 | Checklist completo verificado en `0.9.0-rc` antes de `1.0.0`. | Checklist entero en `hecho` + capturas/tests del RC. | pendiente |

### No-objetivos de 1.0

No bloquean 1.0; van después (1.x o 2.0) si el uso diario los pide: MCP, LSP, plugins/extensiones, subagentes, IDE, cloud, compartir sesiones, Windows, temas y compactación.

## Mantenimiento

- Al terminar una tarea, la skill `versioning` recomienda el bump con la rúbrica anterior; **no** edita ni commitea por su cuenta.
- Un criterio del checklist solo avanza de estado con evidencia (test, captura, commit); el commit o el test que lo demuestra se referencia en la fila.
- En cada release se actualizan `Cargo.toml`, `README.md`, `CHANGELOG.md`, la versión actual de este documento y las filas del checklist que correspondan.
- Si un hito cambia de alcance, se edita este mapa antes de recomendar la versión.
