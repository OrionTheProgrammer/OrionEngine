# RTC - Informe Tecnico Inicial

Proyecto: OrionEngine

## Objetivo

Construir un motor propio nativo Linux orientado inicialmente a aplicaciones graficas 2D interactivas, herramientas internas, simulaciones visuales y videojuegos personalizados.

El motor debe ser una plataforma modular y extensible, no un juego disfrazado de motor.

## Stack recomendado

| Area | Tecnologia |
| --- | --- |
| Lenguaje | Rust |
| Ventana/eventos | winit |
| Renderizado | wgpu |
| Backend grafico | Vulkan mediante wgpu |
| Serializacion | serde |
| Logs | tracing |
| Debug UI | egui |
| Audio | kira o rodio |
| Build/testing | Cargo |

## Crates

| Crate | Responsabilidad |
| --- | --- |
| `orion_core` | tiempo, fixed timestep, scheduler, eventos internos, configuracion base |
| `orion_platform` | abstraccion del sistema operativo, ventana, resize, cierre |
| `orion_runtime` | estado de ejecucion, escenas, world, orden de update |
| `orion_input` | teclado/mouse a acciones logicas |
| `orion_render` | comandos de render 2D, camara, primitives |
| `orion_audio` | canales, volumenes y eventos de audio |
| `orion_assets` | handles, cache y carga sin duplicados |
| `orion_world` | entidades, recursos globales y base futura de ECS |
| `orion_devui` | inspector, profiler, consola y snapshots de debug |
| `orion_persistence` | config, settings, snapshots y schemas |
| `orion_diagnostics` | logs, FPS, frame time, errores recientes |

## MVP tecnico

1. Abrir ventana nativa en Linux.
2. Inicializar GPU.
3. Limpiar pantalla con color.
4. Dibujar rectangulo, linea y texto.
5. Detectar mouse y teclado.
6. Mover camara 2D.
7. Mostrar FPS.
8. Cargar textura.
9. Reproducir sonido.
10. Cerrar correctamente.

## Roadmap corto

1. Bootstrap: workspace, loop, config, logs.
2. Renderer basico: `wgpu`, clear, quad, line, text, camara.
3. Input: estados, acciones, shortcuts.
4. Assets: handles, cache, texturas, fuentes, sonidos.
5. Runtime: escenas, scheduler, world, fixed timestep.
6. Dev tools: FPS overlay, consola, profiler, inspector.
7. Persistencia: config, settings, snapshots, versionado.

