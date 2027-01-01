---
name: Versionado de Agent27
description: Recomienda el próximo bump de versión de Agent27 (sin bump, patch, minor, major/1.0.0), el hito y los comandos de release según VERSION.md. Usala al terminar cualquier tarea, cuando pregunten "¿a qué versión vamos?" o antes de preparar un release.
---

# Versionado de Agent27

La política canónica, la rúbrica, los hitos y el checklist 1.0 viven en `VERSION.md` (raíz del repo). Leelo siempre antes de responder; no dupliques ni inventes reglas.

## Procedimiento

1. Leé `Cargo.toml` (versión actual), `VERSION.md` y `CHANGELOG.md`.
2. Mirá qué cambió desde el último tag (si no hay tags, todo el historial) **incluido el trabajo sin commitear**:
   - `git tag --sort=-v:refname | head -1`
   - `git status --short`
   - `git log --oneline` (desde el último tag si existe)
   - `git diff --stat` y el diff relevante
3. Clasificá el cambio de mayor nivel con la tabla de `VERSION.md`:
   - solo docs, tests, refactor interno o tooling → **sin bump**
   - fix, pulido o rendimiento compatible → **patch**
   - nueva capacidad visible para el usuario → **minor**
   - rompe contrato documentado (CLI, config, teclas, formato de sesión) → **minor** en 0.x, **major** en ≥ 1.0
   - checklist 1.0 completo y verificado → **1.0.0** (solo entonces; un breaking change no alcanza)
4. Revisá el checklist de `VERSION.md`: si el trabajo mueve algún criterio, decí cuál y con qué evidencia (test, captura, commit). Sin evidencia no se marca.
5. Respondé con este formato:
   - `Recomendación: <sin bump|patch|minor|major> → vX.Y.Z — <razón en una línea>.`
   - `Hito: <hito al que suma o próximo hito>.`
   - `Checklist: <IDs afectados o "sin cambios">.`
   - `Commit sugerido: git commit -m "<mensaje>".`
   - `Tag sugerido: <vX.Y.Z | ninguno>.`
   - `Comandos (los ejecutás vos):` con el bloque exacto que corresponda.

## Reglas de autonomía

- Por defecto **solo recomendás**: no edites `Cargo.toml`, `CHANGELOG.md`, `VERSION.md` ni `README.md`, y nunca ejecutes `git add`, `git commit`, `git tag` ni `git push`.
- Siempre mostrá el mensaje de commit sugerido y los comandos completos para que los ejecute el usuario.
- Si el usuario pide explícitamente aplicar el bump, podés editar los archivos de versión (y solo entonces), pero el commit y el tag los sigue ejecutando el usuario.

## Comandos a mostrar

- **Sin bump**: solo el commit sugerido.
  ```bash
  git add <archivos>
  git commit -m "<mensaje>"
  ```
- **Con bump** (el usuario edita la versión en `Cargo.toml`, `CHANGELOG.md`, `README.md` y `VERSION.md`):
  ```bash
  cargo check                     # actualiza Cargo.lock si cambió la versión
  cargo test
  git add Cargo.toml Cargo.lock CHANGELOG.md VERSION.md README.md <otros>
  git commit -m "<mensaje>"
  git tag -a vX.Y.Z -m "vX.Y.Z"
  git push --follow-tags          # si el remoto está configurado
  ```

Para `1.0.0`, incluí además la verificación completa del checklist y las capturas del banco antes de taggear.
