# Comandos de Desarrollo

OrionEngine centraliza las tareas frecuentes en `./tools/orion`.

## Comandos principales

| Comando | Accion |
| --- | --- |
| `./tools/orion help` | Muestra la ayuda. |
| `./tools/orion verify` | Ejecuta formato en modo check, clippy y todos los tests. |
| `./tools/orion fmt` | Formatea el workspace. |
| `./tools/orion fmt --check` | Verifica formato sin editar. |
| `./tools/orion test` | Ejecuta `cargo test --workspace`. |
| `./tools/orion clippy` | Ejecuta `cargo clippy --workspace --all-targets -- -D warnings`. |
| `./tools/orion build` | Ejecuta `cargo build --workspace`. |
| `./tools/orion sandbox` | Ejecuta el sandbox con ventana `winit` y clear screen `wgpu`. |
| `./tools/orion sandbox headless` | Ejecuta el sandbox sin ventana. |
| `./tools/orion sandbox window` | Ejecuta el sandbox con ventana `winit` y clear screen `wgpu`. |
| `./tools/orion docs` | Genera documentacion Rust sin dependencias externas. |
| `./tools/orion gitflow status` | Muestra rama, estado y commits recientes. |

## Cargo directo

El sandbox tambien acepta modos legibles:

```bash
cargo run -p sandbox
cargo run -p sandbox -- headless
cargo run -p sandbox -- window
```

`--window` se mantiene como alias para compatibilidad.
