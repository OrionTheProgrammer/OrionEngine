# OrionEngine

OrionEngine es una base inicial para un motor 2D nativo Linux escrito en Rust. El foco del primer corte es dejar una arquitectura modular, testeable y lista para crecer hacia ventana, GPU, audio real, herramientas internas y persistencia.

## Estructura

```text
crates/
  orion_core/          tiempo, fixed timestep, scheduler, config base
  orion_platform/      abstraccion de ventana/eventos del sistema
  orion_runtime/       estado de ejecucion, escenas, world
  orion_input/         input fisico -> acciones logicas
  orion_render/        comandos de render, camara 2D, primitives
  orion_audio/         canales, volumenes y cola de comandos de audio
  orion_assets/        handles tipados y cache de assets
  orion_world/         entidades simples y recursos globales
  orion_devui/         estado/snapshots para herramientas internas
  orion_persistence/   serializacion JSON/RON
  orion_diagnostics/   metricas de frame, logs y errores recientes
sandbox/               binario de prueba headless
docs/                  documentacion tecnica
```

## Comandos utiles

```bash
./tools/orion verify
./tools/orion sandbox
./tools/orion sandbox window
./tools/orion sandbox headless
./tools/orion fmt
```

## Estado actual

Este bootstrap implementa la base modular del RTC y ya incluye un runner con `winit` y un clear screen inicial con `wgpu`:

```bash
cargo run -p sandbox
```

El modo headless queda disponible para pruebas, CI y desarrollo de subsistemas sin display:

```bash
./tools/orion sandbox headless
```

Primitivas GPU reales, `egui` y un backend de audio real quedan como los siguientes incrementos.

Ver [docs/COMMANDS.md](docs/COMMANDS.md) para la estructura completa de comandos de desarrollo.
