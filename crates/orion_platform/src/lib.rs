use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum WindowMode {
    Windowed,
    Fullscreen,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct PlatformConfig {
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub resizable: bool,
    pub mode: WindowMode,
}

impl Default for PlatformConfig {
    fn default() -> Self {
        Self {
            title: "OrionEngine".to_string(),
            width: 1280,
            height: 720,
            resizable: true,
            mode: WindowMode::Windowed,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PlatformEvent {
    CloseRequested,
    Resized { width: u32, height: u32 },
    Focused(bool),
    KeyboardInput { key: String, pressed: bool },
    MouseMoved { x: f32, y: f32 },
    MouseButton { button: u16, pressed: bool },
    MouseWheel { x: f32, y: f32 },
}

#[derive(Clone, Debug)]
pub struct PlatformState {
    config: PlatformConfig,
    width: u32,
    height: u32,
    focused: bool,
    should_close: bool,
}

impl PlatformState {
    pub fn new(config: PlatformConfig) -> Self {
        Self {
            width: config.width,
            height: config.height,
            config,
            focused: true,
            should_close: false,
        }
    }

    pub fn handle_event(&mut self, event: &PlatformEvent) {
        match event {
            PlatformEvent::CloseRequested => self.should_close = true,
            PlatformEvent::Resized { width, height } => {
                self.width = (*width).max(1);
                self.height = (*height).max(1);
            }
            PlatformEvent::Focused(focused) => self.focused = *focused,
            PlatformEvent::KeyboardInput { .. }
            | PlatformEvent::MouseMoved { .. }
            | PlatformEvent::MouseButton { .. }
            | PlatformEvent::MouseWheel { .. } => {}
        }
    }

    pub fn config(&self) -> &PlatformConfig {
        &self.config
    }

    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    pub fn is_focused(&self) -> bool {
        self.focused
    }

    pub fn should_close(&self) -> bool {
        self.should_close
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_resize_and_close_events() {
        let mut platform = PlatformState::new(PlatformConfig::default());

        platform.handle_event(&PlatformEvent::Resized {
            width: 800,
            height: 600,
        });
        platform.handle_event(&PlatformEvent::CloseRequested);

        assert_eq!(platform.size(), (800, 600));
        assert!(platform.should_close());
    }
}
