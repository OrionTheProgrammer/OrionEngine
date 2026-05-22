use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct EngineConfig {
    pub app_name: String,
    pub window: WindowConfig,
    pub fixed_timestep_hz: u32,
    pub assets_root: PathBuf,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            app_name: "OrionEngine Sandbox".to_string(),
            window: WindowConfig::default(),
            fixed_timestep_hz: 60,
            assets_root: PathBuf::from("assets"),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct WindowConfig {
    pub width: u32,
    pub height: u32,
    pub resizable: bool,
    pub fullscreen: bool,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            width: 1280,
            height: 720,
            resizable: true,
            fullscreen: false,
        }
    }
}
