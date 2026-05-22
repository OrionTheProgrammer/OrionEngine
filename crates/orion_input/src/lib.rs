use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

pub use orion_platform::PlatformEvent;

#[derive(Clone, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub struct ActionId(String);

impl ActionId {
    pub fn new(action: impl Into<String>) -> Self {
        Self(action.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub struct Modifiers {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub logo: bool,
}

#[derive(Clone, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    Other(u16),
}

impl MouseButton {
    pub fn from_platform_button(button: u16) -> Self {
        match button {
            0 => Self::Left,
            1 => Self::Right,
            2 => Self::Middle,
            other => Self::Other(other),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum PhysicalInput {
    KeyboardKey(String),
    MouseButton(MouseButton),
    Shortcut { modifiers: Modifiers, key: String },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ButtonPhase {
    Pressed,
    Released,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MouseState {
    pub position: (f32, f32),
    pub scroll_delta: (f32, f32),
}

#[derive(Clone, Debug, Default)]
pub struct InputSystem {
    action_map: HashMap<PhysicalInput, Vec<ActionId>>,
    held_actions: HashSet<ActionId>,
    pressed_actions: HashSet<ActionId>,
    released_actions: HashSet<ActionId>,
    mouse: MouseState,
}

impl InputSystem {
    pub fn bind(&mut self, input: PhysicalInput, action: impl Into<String>) {
        self.action_map
            .entry(input)
            .or_default()
            .push(ActionId::new(action));
    }

    pub fn handle_button(&mut self, input: &PhysicalInput, phase: ButtonPhase) {
        let Some(actions) = self.action_map.get(input) else {
            return;
        };

        for action in actions {
            match phase {
                ButtonPhase::Pressed => {
                    if self.held_actions.insert(action.clone()) {
                        self.pressed_actions.insert(action.clone());
                    }
                }
                ButtonPhase::Released => {
                    if self.held_actions.remove(action) {
                        self.released_actions.insert(action.clone());
                    }
                }
            }
        }
    }

    pub fn handle_platform_event(&mut self, event: &PlatformEvent) {
        match event {
            PlatformEvent::KeyboardInput { key, pressed } => {
                let phase = if *pressed {
                    ButtonPhase::Pressed
                } else {
                    ButtonPhase::Released
                };
                self.handle_button(&PhysicalInput::KeyboardKey(key.clone()), phase);
            }
            PlatformEvent::MouseButton { button, pressed } => {
                let phase = if *pressed {
                    ButtonPhase::Pressed
                } else {
                    ButtonPhase::Released
                };
                self.handle_button(
                    &PhysicalInput::MouseButton(MouseButton::from_platform_button(*button)),
                    phase,
                );
            }
            PlatformEvent::MouseMoved { x, y } => {
                self.set_mouse_position(*x, *y);
            }
            PlatformEvent::MouseWheel { x, y } => {
                self.add_scroll_delta(*x, *y);
            }
            PlatformEvent::CloseRequested
            | PlatformEvent::Resized { .. }
            | PlatformEvent::Focused(_)
            | PlatformEvent::RedrawRequested => {}
        }
    }

    pub fn set_mouse_position(&mut self, x: f32, y: f32) {
        self.mouse.position = (x, y);
    }

    pub fn add_scroll_delta(&mut self, x: f32, y: f32) {
        self.mouse.scroll_delta.0 += x;
        self.mouse.scroll_delta.1 += y;
    }

    pub fn mouse(&self) -> MouseState {
        self.mouse
    }

    pub fn is_pressed(&self, action: &str) -> bool {
        self.pressed_actions.contains(&ActionId::new(action))
    }

    pub fn is_held(&self, action: &str) -> bool {
        self.held_actions.contains(&ActionId::new(action))
    }

    pub fn is_released(&self, action: &str) -> bool {
        self.released_actions.contains(&ActionId::new(action))
    }

    pub fn held_actions(&self) -> impl Iterator<Item = &ActionId> {
        self.held_actions.iter()
    }

    pub fn binding_count(&self) -> usize {
        self.action_map.values().map(Vec::len).sum()
    }

    pub fn end_frame(&mut self) {
        self.pressed_actions.clear();
        self.released_actions.clear();
        self.mouse.scroll_delta = (0.0, 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_physical_input_to_logical_action() {
        let mut input = InputSystem::default();
        let mouse_left = PhysicalInput::MouseButton(MouseButton::Left);
        input.bind(mouse_left.clone(), "Select");

        input.handle_button(&mouse_left, ButtonPhase::Pressed);
        assert!(input.is_pressed("Select"));
        assert!(input.is_held("Select"));

        input.end_frame();
        assert!(!input.is_pressed("Select"));
        assert!(input.is_held("Select"));

        input.handle_button(&mouse_left, ButtonPhase::Released);
        assert!(input.is_released("Select"));
        assert!(!input.is_held("Select"));
    }

    #[test]
    fn consumes_platform_mouse_events() {
        let mut input = InputSystem::default();
        input.bind(PhysicalInput::MouseButton(MouseButton::Left), "Select");

        input.handle_platform_event(&PlatformEvent::MouseMoved { x: 12.0, y: 24.0 });
        input.handle_platform_event(&PlatformEvent::MouseButton {
            button: 0,
            pressed: true,
        });

        assert_eq!(input.mouse().position, (12.0, 24.0));
        assert!(input.is_pressed("Select"));
    }

    #[test]
    fn consumes_platform_keyboard_events() {
        let mut input = InputSystem::default();
        input.bind(PhysicalInput::KeyboardKey("Escape".to_string()), "Cancel");

        input.handle_platform_event(&PlatformEvent::KeyboardInput {
            key: "Escape".to_string(),
            pressed: true,
        });

        assert!(input.is_pressed("Cancel"));
    }
}
