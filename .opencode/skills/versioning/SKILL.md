---
name: Versionado de Agent27
description: Recomienda el próximo bump de versión de Agent27 (sin bump, patch, minor, major/1.0.0), el tag pendiente (línea base o release), el hito y los comandos de release según VERSION.md. Usala al terminar cualquier tarea, cuando pregunten "¿a qué versión vamos?" o antes de preparar un release.
---

# Versionado de Agent27

La política canónica, la rúbrica, los hitos y el checklist 1.0 viven en `VERSION.md` (raíz del repo). Leelo siempre antes de responder; no dupliques ni inventes reglas.

## Procedimiento

1. Leé `Cargo.toml` (versión actual), `VERSION.md` y `CHANGELOG.md`, y listá los tags existentes:
   - `git tag --sort=-v:refname`
2. Mirá qué cambió desde el último tag (si no hay tags, todo el historial) **incluido el trabajo sin commitear**:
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
5. Decidí el **tag sugerido**, que es independiente del bump:
   - La versión actual de `Cargo.toml` no tiene tag → `v<versión actual>` como línea base, aunque la recomendación sea "sin bump". Con árbol sucio, primero el commit y después el tag.
   - Hay bump → tag de la versión destino, para después de aplicar el bump y commitear.
   - La versión actual ya está taggeada y no hay bump → `ninguno`.
6. Respondé con este formato:
   - `Recomendación: <sin bump|patch|minor|major> → vX.Y.Z — <razón en una línea>.`
   - `Hito: <hito al que suma o próximo hito>.`
   - `Checklist: <IDs afectados o "sin cambios">.`
   - `Commit sugerido: git commit -m "<mensaje>".` o `ninguno` si el árbol está limpio.
   - `Tag sugerido: <vX.Y.Z | ninguno> — <línea base|release|ya existe|sin tag pendiente>.`
   - `Comandos (los ejecutás vos):` con el bloque exacto que corresponda.

## Reglas de autonomía

- Por defecto **solo recomendás**: no edites `Cargo.toml`, `CHANGELOG.md`, `VERSION.md` ni `README.md`, y nunca ejecutes `git add`, `git commit`, `git tag` ni `git push`.
- Siempre mostrá el mensaje de commit sugerido y los comandos completos para que los ejecute el usuario.
- El push del tag se muestra explícito (`git push origin vX.Y.Z`): `git push` no publica tags y `--follow-tags` no cubre un tag sobre un commit ya pusheado.
- Si el usuario pide explícitamente aplicar el bump, podés editar los archivos de versión (y solo entonces), pero el commit y el tag los sigue ejecutando el usuario.

## Comandos a mostrar

- **Sin bump, versión actual sin tag (línea base)**:
  ```bash
  git tag -a vX.Y.Z -m "vX.Y.Z"
  git push origin vX.Y.Z
  ```
  Si hay cambios sin commitear, mostrá primero el commit sugerido (`git add ...` y `git commit -m "..."`) y después el tag.
- **Sin bump, versión actual ya taggeada**: solo el commit sugerido si hay cambios; si el árbol está limpio, "ninguno pendiente".
- **Con bump** (el usuario edita la versión en `Cargo.toml`, `CHANGELOG.md`, `README.md` y `VERSION.md`):
  ```bash
  cargo check                     # actualiza Cargo.lock si cambió la versión
  cargo test
  git add Cargo.toml Cargo.lock CHANGELOG.md VERSION.md README.md <otros>
  git commit -m "<mensaje>"
  git tag -a vX.Y.Z -m "vX.Y.Z"
  git push                        # si hay commits nuevos en la rama
  git push origin vX.Y.Z          # publica el tag explícitamente
  ```

Para `1.0.0`, incluí además la verificación completa del checklist y las capturas del banco antes de taggear.
