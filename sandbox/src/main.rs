use orion_assets::{AssetKind, AssetManager, Texture};
use orion_core::{Clock, EngineConfig};
use orion_diagnostics::{Diagnostics, LogLevel};
use orion_input::{ButtonPhase, InputSystem, MouseButton, PhysicalInput};
use orion_platform::{
    PlatformApp, PlatformConfig, PlatformEvent, PlatformFrame, PlatformState, WinitPlatform,
};
use orion_render::{Color, CommandBuffer, Rect, RenderCommand, WgpuRenderer};
use orion_runtime::Runtime;
use std::time::{Duration, Instant};
use tracing::info;

fn main() {
    tracing_subscriber::fmt().with_target(false).init();

    match SandboxMode::from_args(std::env::args().skip(1)) {
        Ok(SandboxMode::Headless) => run_headless(),
        Ok(SandboxMode::Window) => run_windowed(),
        Ok(SandboxMode::Help) => print_usage(),
        Err(message) => {
            eprintln!("{message}\n");
            print_usage();
            std::process::exit(2);
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SandboxMode {
    Headless,
    Window,
    Help,
}

impl SandboxMode {
    fn from_args(mut args: impl Iterator<Item = String>) -> Result<Self, String> {
        let Some(mode) = args.next() else {
            return Ok(Self::Window);
        };

        match mode.as_str() {
            "headless" | "--headless" => Ok(Self::Headless),
            "window" | "windowed" | "--window" => Ok(Self::Window),
            "help" | "-h" | "--help" => Ok(Self::Help),
            unknown => Err(format!("unknown sandbox mode: {unknown}")),
        }
    }
}

fn print_usage() {
    println!(
        "OrionEngine sandbox\n\nUsage:\n  cargo run -p sandbox\n  cargo run -p sandbox -- headless\n  cargo run -p sandbox -- window\n\nShortcuts:\n  ./tools/orion sandbox headless\n  ./tools/orion sandbox window"
    );
}

fn run_headless() {
    let config = EngineConfig::default();
    let mut clock = Clock::with_fixed_hz(config.fixed_timestep_hz);
    let mut input = InputSystem::default();
    let mut assets = AssetManager::default();
    let mut diagnostics = Diagnostics::default();
    let mut runtime = Runtime::default();
    let mut commands = CommandBuffer::default();

    input.bind(PhysicalInput::MouseButton(MouseButton::Left), "Select");
    let _player_texture = assets.load::<Texture>("textures/player.png", AssetKind::Texture);

    runtime.start();
    diagnostics.log(LogLevel::Info, "Engine started");
    info!(app = %config.app_name, "sandbox booted");

    input.handle_button(
        &PhysicalInput::MouseButton(MouseButton::Left),
        ButtonPhase::Pressed,
    );

    let frame = clock.tick();
    runtime.update(clock.time());
    for _ in 0..frame.fixed_steps {
        runtime.fixed_update(clock.time());
    }

    commands.push(RenderCommand::Clear(Color::rgb(0.03, 0.04, 0.06)));
    commands.push(RenderCommand::DrawRect {
        rect: Rect::new(24.0, 24.0, 128.0, 72.0),
        color: Color::rgb(0.2, 0.7, 1.0),
    });

    diagnostics.record_frame(
        frame.delta,
        Duration::from_micros(300),
        Duration::from_micros(500),
        frame.fixed_steps,
        commands.len() as u32,
    );

    println!(
        "OrionEngine sandbox: state={:?}, actions={}, assets={}, commands={}, fps={:.1}",
        runtime.state(),
        input.binding_count(),
        assets.loaded_count(),
        commands.len(),
        diagnostics.metrics().fps
    );
}

fn run_windowed() {
    let config = PlatformConfig {
        title: "OrionEngine Sandbox".to_string(),
        ..PlatformConfig::default()
    };

    let platform = WinitPlatform::new(config);
    if let Err(error) = platform.run(SandboxWindowApp::default()) {
        eprintln!("failed to run windowed sandbox: {error}");
        std::process::exit(1);
    }
}

struct SandboxWindowApp {
    clock: Clock,
    input: InputSystem,
    assets: AssetManager,
    runtime: Runtime,
    commands: CommandBuffer,
    renderer: Option<WgpuRenderer>,
    diagnostics: Diagnostics,
    frame_count: u64,
}

impl Default for SandboxWindowApp {
    fn default() -> Self {
        let mut input = InputSystem::default();
        input.bind(PhysicalInput::MouseButton(MouseButton::Left), "Select");
        input.bind(PhysicalInput::KeyboardKey("Escape".to_string()), "Cancel");

        Self {
            clock: Clock::with_fixed_hz(60),
            input,
            assets: AssetManager::default(),
            runtime: Runtime::default(),
            commands: CommandBuffer::default(),
            renderer: None,
            diagnostics: Diagnostics::default(),
            frame_count: 0,
        }
    }
}

impl PlatformApp for SandboxWindowApp {
    fn on_window_ready(&mut self, window: orion_platform::PlatformWindow, _state: &PlatformState) {
        match WgpuRenderer::new(window, Color::rgb(0.03, 0.04, 0.06)) {
            Ok(renderer) => {
                self.renderer = Some(renderer);
                self.diagnostics.log(LogLevel::Info, "Renderer initialized");
                info!("wgpu renderer initialized");
            }
            Err(error) => {
                let message = format!("Renderer initialization failed: {error}");
                self.diagnostics.error(message.clone());
                info!(%message);
            }
        }
    }

    fn on_start(&mut self, state: &PlatformState) {
        let (width, height) = state.size();
        self.runtime.start();
        let _texture = self
            .assets
            .load::<Texture>("textures/player.png", AssetKind::Texture);
        self.diagnostics.log(LogLevel::Info, "Window created");
        info!(width, height, "windowed sandbox started");
    }

    fn on_event(&mut self, event: &PlatformEvent, _state: &PlatformState) {
        self.input.handle_platform_event(event);

        match event {
            PlatformEvent::CloseRequested => {
                self.diagnostics
                    .log(LogLevel::Info, "Window close requested");
            }
            PlatformEvent::Resized { width, height } => {
                if let Some(renderer) = self.renderer.as_mut() {
                    renderer.resize(*width, *height);
                }
                info!(width, height, "window resized");
            }
            PlatformEvent::KeyboardInput { key, pressed } if *pressed => {
                info!(%key, "key pressed");
            }
            PlatformEvent::MouseButton { button: 0, pressed } if *pressed => {
                info!("select action pressed");
            }
            _ => {}
        }
    }

    fn on_frame(&mut self, state: &PlatformState) -> PlatformFrame {
        let frame = self.clock.tick();
        self.frame_count += 1;

        let update_started = Instant::now();
        self.runtime.update(self.clock.time());
        for _ in 0..frame.fixed_steps {
            self.runtime.fixed_update(self.clock.time());
        }
        let update_time = update_started.elapsed();

        let render_started = Instant::now();
        self.commands.clear();
        self.commands
            .push(RenderCommand::Clear(Color::rgb(0.03, 0.04, 0.06)));
        self.commands.push(RenderCommand::DrawRect {
            rect: Rect::new(24.0, 24.0, 128.0, 72.0),
            color: Color::rgb(0.2, 0.7, 1.0),
        });

        let draw_calls = if let Some(renderer) = self.renderer.as_mut() {
            match renderer.render() {
                Ok(_outcome) => renderer.stats().draw_calls,
                Err(error) => {
                    self.diagnostics.error(format!("Render failed: {error}"));
                    0
                }
            }
        } else {
            0
        };
        let render_time = render_started.elapsed();

        self.diagnostics.record_frame(
            frame.delta,
            update_time,
            render_time,
            frame.fixed_steps,
            draw_calls,
        );

        if frame.fixed_steps_clamped {
            self.diagnostics.error("Fixed timestep clamped");
        }

        if self.frame_count.is_multiple_of(120) {
            let (width, height) = state.size();
            info!(
                frame = self.frame_count,
                width,
                height,
                fps = self.diagnostics.metrics().fps,
                assets = self.assets.loaded_count(),
                commands = self.commands.len(),
                draw_calls,
                "windowed sandbox frame"
            );
        }

        let mouse = self.input.mouse();
        let select_state = if self.input.is_pressed("Select") {
            "pressed"
        } else if self.input.is_held("Select") {
            "held"
        } else {
            "idle"
        };
        let title = format!(
            "OrionEngine Sandbox | FPS {:>5.1} | Mouse {:.0},{:.0} | Select {select_state}",
            self.diagnostics.metrics().fps,
            mouse.position.0,
            mouse.position.1,
        );
        self.input.end_frame();
        PlatformFrame::with_window_title(title)
    }

    fn on_shutdown(&mut self, _state: &PlatformState) {
        info!(frames = self.frame_count, "windowed sandbox shutdown");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<SandboxMode, String> {
        SandboxMode::from_args(args.iter().map(|arg| arg.to_string()))
    }

    #[test]
    fn defaults_to_window_mode() {
        assert_eq!(parse(&[]), Ok(SandboxMode::Window));
    }

    #[test]
    fn accepts_window_aliases() {
        assert_eq!(parse(&["window"]), Ok(SandboxMode::Window));
        assert_eq!(parse(&["windowed"]), Ok(SandboxMode::Window));
        assert_eq!(parse(&["--window"]), Ok(SandboxMode::Window));
    }

    #[test]
    fn rejects_unknown_modes() {
        assert!(parse(&["wat"]).is_err());
    }
}
