# Gitflow en OrionEngine

OrionEngine usa una variante simple de Gitflow.

## Ramas

| Rama | Uso |
| --- | --- |
| `main` | Estado estable y publicable. |
| `develop` | Integracion de trabajo terminado. |
| `feature/<nombre>` | Desarrollo de una capacidad nueva. |
| `release/<version>` | Preparacion de version. |
| `hotfix/<nombre>` | Correccion urgente desde `main`. |

## Flujo normal

```bash
git switch develop
git switch -c feature/nombre-corto

# desarrollar, probar y commitear

git switch develop
git merge --no-ff feature/nombre-corto
git branch -d feature/nombre-corto
```

## Politica actual

El bootstrap estable vive en `main`. Todo incremento nuevo debe partir desde `develop` con una rama `feature/<nombre>` y volver a `develop` mediante merge no fast-forward cuando pase formato y pruebas.
