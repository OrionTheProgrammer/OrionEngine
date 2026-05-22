use orion_assets::{AssetKind, AssetManager, Texture};
use orion_core::{Clock, EngineConfig};
use orion_diagnostics::{Diagnostics, LogLevel};
use orion_input::{ButtonPhase, InputSystem, MouseButton, PhysicalInput};
use orion_render::{Color, CommandBuffer, Rect, RenderCommand};
use orion_runtime::Runtime;
use std::time::Duration;
use tracing::info;

fn main() {
    tracing_subscriber::fmt().with_target(false).init();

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
