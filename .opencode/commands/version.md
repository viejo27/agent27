---
description: Audita el repo y recomienda el próximo bump y el tag pendiente según VERSION.md
---
Cargá la skill `versioning` y ejecutá su procedimiento sobre el estado actual del repositorio, incluido el trabajo sin commitear. Compará la versión de `Cargo.toml` con los tags existentes (`git tag -l`): si la versión actual no tiene tag, recomendá ese tag de línea base aunque no haya bump. Respondé solo con la recomendación, el hito, el checklist afectado, el commit y el tag sugeridos, y los comandos que ejecutaría el usuario (con `git push origin vX.Y.Z` explícito para el tag). No edites archivos ni ejecutes `git add`, `git commit`, `git tag` o `git push`.
