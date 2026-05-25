use serde::{Deserialize, Serialize};
use std::sync::Arc;
use thiserror::Error;
use tracing::{debug, error, info};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton as WinitMouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, KeyCode, PhysicalKey};
use winit::window::{Fullscreen, Window, WindowId};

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
    RedrawRequested,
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
            | PlatformEvent::MouseWheel { .. }
            | PlatformEvent::RedrawRequested => {}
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

#[derive(Debug, Error)]
pub enum PlatformError {
    #[error("event loop error: {0}")]
    EventLoop(String),
    #[error("window creation error: {0}")]
    WindowCreation(String),
}

pub trait PlatformApp {
    fn on_start(&mut self, _state: &PlatformState) {}

    fn on_window_ready(&mut self, _window: PlatformWindow, _state: &PlatformState) {}

    fn on_event(&mut self, _event: &PlatformEvent, _state: &PlatformState) {}

    fn on_frame(&mut self, _state: &PlatformState) -> PlatformFrame {
        PlatformFrame::default()
    }

    fn on_shutdown(&mut self, _state: &PlatformState) {}
}

#[derive(Clone)]
pub struct PlatformWindow {
    inner: Arc<Window>,
}

impl PlatformWindow {
    fn new(inner: Arc<Window>) -> Self {
        Self { inner }
    }

    pub fn inner_size(&self) -> (u32, u32) {
        let size = self.inner.inner_size();
        (size.width, size.height)
    }

    pub fn request_redraw(&self) {
        self.inner.request_redraw();
    }

    pub fn set_title(&self, title: &str) {
        self.inner.set_title(title);
    }

    pub fn pre_present_notify(&self) {
        self.inner.pre_present_notify();
    }

    pub fn winit_window(&self) -> Arc<Window> {
        Arc::clone(&self.inner)
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PlatformFrame {
    pub window_title: Option<String>,
}

impl PlatformFrame {
    pub fn with_window_title(title: impl Into<String>) -> Self {
        Self {
            window_title: Some(title.into()),
        }
    }
}

#[derive(Clone, Debug)]
pub struct WinitPlatform {
    config: PlatformConfig,
}

impl WinitPlatform {
    pub fn new(config: PlatformConfig) -> Self {
        Self { config }
    }

    pub fn run<A>(self, app: A) -> Result<(), PlatformError>
    where
        A: PlatformApp + 'static,
    {
        let event_loop =
            EventLoop::new().map_err(|error| PlatformError::EventLoop(error.to_string()))?;
        event_loop.set_control_flow(ControlFlow::Poll);

        let mut bridge = WinitBridge::new(self.config, app);
        let run_result = event_loop
            .run_app(&mut bridge)
            .map_err(|error| PlatformError::EventLoop(error.to_string()));

        if let Some(error) = bridge.failure.take() {
            return Err(error);
        }

        run_result
    }
}

struct WinitBridge<A> {
    app: A,
    window: Option<PlatformWindow>,
    state: PlatformState,
    started: bool,
    failure: Option<PlatformError>,
}

impl<A> WinitBridge<A>
where
    A: PlatformApp,
{
    fn new(config: PlatformConfig, app: A) -> Self {
        Self {
            app,
            window: None,
            state: PlatformState::new(config),
            started: false,
            failure: None,
        }
    }

    fn emit(&mut self, event: PlatformEvent) {
        self.state.handle_event(&event);
        self.app.on_event(&event, &self.state);
    }
}

impl<A> ApplicationHandler for WinitBridge<A>
where
    A: PlatformApp,
{
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let config = self.state.config().clone();
        let mut attributes = Window::default_attributes()
            .with_title(config.title.clone())
            .with_inner_size(LogicalSize::new(config.width as f64, config.height as f64))
            .with_resizable(config.resizable);

        if config.mode == WindowMode::Fullscreen {
            attributes = attributes.with_fullscreen(Some(Fullscreen::Borderless(None)));
        }

        match event_loop.create_window(attributes) {
            Ok(window) => {
                let size = window.inner_size();
                self.state.handle_event(&PlatformEvent::Resized {
                    width: size.width,
                    height: size.height,
                });
                info!(
                    width = size.width,
                    height = size.height,
                    title = %config.title,
                    "window created"
                );
                let platform_window = PlatformWindow::new(Arc::new(window));
                self.window = Some(platform_window.clone());

                if !self.started {
                    self.started = true;
                    self.app
                        .on_window_ready(platform_window.clone(), &self.state);
                    self.app.on_start(&self.state);
                }
            }
            Err(error) => {
                error!(%error, "failed to create window");
                self.failure = Some(PlatformError::WindowCreation(error.to_string()));
                event_loop.exit();
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(window) = self.window.as_ref() else {
            return;
        };

        if window.inner.id() != window_id {
            return;
        }

        match event {
            WindowEvent::CloseRequested => {
                self.emit(PlatformEvent::CloseRequested);
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                self.emit(PlatformEvent::Resized {
                    width: size.width,
                    height: size.height,
                });
            }
            WindowEvent::Focused(focused) => {
                self.emit(PlatformEvent::Focused(focused));
            }
            WindowEvent::KeyboardInput { event, .. } => {
                self.emit(PlatformEvent::KeyboardInput {
                    key: key_name(&event.logical_key, &event.physical_key),
                    pressed: event.state == ElementState::Pressed,
                });
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.emit(PlatformEvent::MouseMoved {
                    x: position.x as f32,
                    y: position.y as f32,
                });
            }
            WindowEvent::MouseInput { state, button, .. } => {
                self.emit(PlatformEvent::MouseButton {
                    button: mouse_button_code(button),
                    pressed: state == ElementState::Pressed,
                });
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (x, y) = scroll_delta(delta);
                self.emit(PlatformEvent::MouseWheel { x, y });
            }
            WindowEvent::RedrawRequested => {
                self.emit(PlatformEvent::RedrawRequested);
                let frame = self.app.on_frame(&self.state);
                if let Some(title) = frame.window_title
                    && let Some(window) = self.window.as_ref()
                {
                    window.set_title(&title);
                }
                if !self.state.should_close()
                    && let Some(window) = self.window.as_ref()
                {
                    window.request_redraw();
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        debug!("window event loop exiting");
        self.app.on_shutdown(&self.state);
    }
}

fn key_name(logical_key: &Key, physical_key: &PhysicalKey) -> String {
    match logical_key {
        Key::Character(value) => value.to_string(),
        Key::Named(value) => format!("{value:?}"),
        Key::Unidentified(_) => match physical_key {
            PhysicalKey::Code(code) => key_code_name(*code),
            PhysicalKey::Unidentified(value) => format!("{value:?}"),
        },
        _ => format!("{logical_key:?}"),
    }
}

fn key_code_name(code: KeyCode) -> String {
    format!("{code:?}")
}

fn mouse_button_code(button: WinitMouseButton) -> u16 {
    match button {
        WinitMouseButton::Left => 0,
        WinitMouseButton::Right => 1,
        WinitMouseButton::Middle => 2,
        WinitMouseButton::Back => 3,
        WinitMouseButton::Forward => 4,
        WinitMouseButton::Other(value) => value,
    }
}

fn scroll_delta(delta: MouseScrollDelta) -> (f32, f32) {
    match delta {
        MouseScrollDelta::LineDelta(x, y) => (x, y),
        MouseScrollDelta::PixelDelta(position) => (position.x as f32, position.y as f32),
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
