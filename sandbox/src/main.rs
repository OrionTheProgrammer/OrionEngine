use orion_assets::{AssetKind, AssetManager, Texture};
use orion_core::{Clock, EngineConfig};
use orion_diagnostics::{Diagnostics, LogLevel};
use orion_input::{ButtonPhase, InputSystem, MouseButton, PhysicalInput};
use orion_platform::{PlatformApp, PlatformConfig, PlatformEvent, PlatformState, WinitPlatform};
use orion_render::{Color, CommandBuffer, Rect, RenderCommand};
use orion_runtime::Runtime;
use std::time::Duration;
use tracing::info;

fn main() {
    tracing_subscriber::fmt().with_target(false).init();

    if std::env::args().any(|argument| argument == "--window") {
        run_windowed();
    } else {
        run_headless();
    }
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
    let mut config = PlatformConfig::default();
    config.title = "OrionEngine Sandbox".to_string();

    let platform = WinitPlatform::new(config);
    if let Err(error) = platform.run(SandboxWindowApp::default()) {
        eprintln!("failed to run windowed sandbox: {error}");
    }
}

#[derive(Default)]
struct SandboxWindowApp {
    clock: Option<Clock>,
    diagnostics: Diagnostics,
    frame_count: u64,
}

impl PlatformApp for SandboxWindowApp {
    fn on_start(&mut self, state: &PlatformState) {
        let (width, height) = state.size();
        self.clock = Some(Clock::with_fixed_hz(60));
        self.diagnostics.log(LogLevel::Info, "Window created");
        info!(width, height, "windowed sandbox started");
    }

    fn on_event(&mut self, event: &PlatformEvent, _state: &PlatformState) {
        match event {
            PlatformEvent::CloseRequested => {
                self.diagnostics
                    .log(LogLevel::Info, "Window close requested");
            }
            PlatformEvent::Resized { width, height } => {
                info!(width, height, "window resized");
            }
            PlatformEvent::KeyboardInput { key, pressed } if *pressed => {
                info!(%key, "key pressed");
            }
            _ => {}
        }
    }

    fn on_frame(&mut self, state: &PlatformState) {
        let Some(clock) = self.clock.as_mut() else {
            return;
        };

        let frame = clock.tick();
        self.frame_count += 1;
        self.diagnostics.record_frame(
            frame.delta,
            Duration::from_micros(250),
            Duration::from_micros(100),
            frame.fixed_steps,
            0,
        );

        if self.frame_count % 120 == 0 {
            let (width, height) = state.size();
            info!(
                frame = self.frame_count,
                width,
                height,
                fps = self.diagnostics.metrics().fps,
                "windowed sandbox frame"
            );
        }
    }

    fn on_shutdown(&mut self, _state: &PlatformState) {
        info!(frames = self.frame_count, "windowed sandbox shutdown");
    }
}
