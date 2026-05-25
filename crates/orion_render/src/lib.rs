use glam::Vec2;
use orion_assets::{Handle, Texture};
use serde::{Deserialize, Serialize};

mod wgpu_backend;

pub use wgpu_backend::{RenderFrameOutcome, WgpuRenderer, WgpuRendererError};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const BLACK: Self = Self::rgb(0.0, 0.0, 0.0);
    pub const WHITE: Self = Self::rgb(1.0, 1.0, 1.0);

    pub const fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    pub const fn rgba(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }
}

impl From<Color> for wgpu::Color {
    fn from(value: Color) -> Self {
        Self {
            r: f64::from(value.r),
            g: f64::from(value.g),
            b: f64::from(value.b),
            a: f64::from(value.a),
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct Rect {
    pub origin: Vec2,
    pub size: Vec2,
}

impl Rect {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            origin: Vec2::new(x, y),
            size: Vec2::new(width, height),
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct TextCommand {
    pub text: String,
    pub position: Vec2,
    pub color: Color,
    pub size_px: f32,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct SpriteCommand {
    pub texture: Handle<Texture>,
    pub rect: Rect,
    pub tint: Color,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub enum RenderCommand {
    Clear(Color),
    DrawRect {
        rect: Rect,
        color: Color,
    },
    DrawLine {
        start: Vec2,
        end: Vec2,
        color: Color,
        thickness: f32,
    },
    DrawText(TextCommand),
    DrawSprite(SpriteCommand),
}

#[derive(Clone, Debug, Default)]
pub struct CommandBuffer {
    commands: Vec<RenderCommand>,
}

impl CommandBuffer {
    pub fn push(&mut self, command: RenderCommand) {
        self.commands.push(command);
    }

    pub fn clear(&mut self) {
        self.commands.clear();
    }

    pub fn len(&self) -> usize {
        self.commands.len()
    }

    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }

    pub fn commands(&self) -> &[RenderCommand] {
        &self.commands
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera2d {
    pub position: Vec2,
    pub zoom: f32,
    pub viewport_size: Vec2,
}

impl Camera2d {
    pub fn new(viewport_width: f32, viewport_height: f32) -> Self {
        Self {
            position: Vec2::ZERO,
            zoom: 1.0,
            viewport_size: Vec2::new(viewport_width, viewport_height),
        }
    }

    pub fn world_to_screen(&self, world: Vec2) -> Vec2 {
        (world - self.position) * self.zoom + self.viewport_size * 0.5
    }

    pub fn screen_to_world(&self, screen: Vec2) -> Vec2 {
        (screen - self.viewport_size * 0.5) / self.zoom.max(f32::EPSILON) + self.position
    }

    pub fn resize(&mut self, width: f32, height: f32) {
        self.viewport_size = Vec2::new(width.max(1.0), height.max(1.0));
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RendererStats {
    pub draw_calls: u32,
    pub batched_quads: u32,
    pub text_glyphs: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_transforms_round_trip() {
        let mut camera = Camera2d::new(800.0, 600.0);
        camera.position = Vec2::new(25.0, -10.0);
        camera.zoom = 2.0;

        let world = Vec2::new(125.0, 40.0);
        let screen = camera.world_to_screen(world);

        assert_eq!(camera.screen_to_world(screen), world);
    }

    #[test]
    fn command_buffer_collects_render_commands() {
        let mut buffer = CommandBuffer::default();
        buffer.push(RenderCommand::Clear(Color::BLACK));
        buffer.push(RenderCommand::DrawRect {
            rect: Rect::new(0.0, 0.0, 10.0, 10.0),
            color: Color::WHITE,
        });

        assert_eq!(buffer.len(), 2);
    }
}
