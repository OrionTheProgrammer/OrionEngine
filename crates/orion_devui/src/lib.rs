use orion_diagnostics::FrameMetrics;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub enum DebugPanel {
    Metrics,
    Input,
    Assets,
    Runtime,
    Logs,
    Profiler,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct DevUiSnapshot {
    pub metrics: FrameMetrics,
    pub loaded_assets: usize,
    pub held_actions: Vec<String>,
    pub runtime_state: String,
    pub recent_errors: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct DevUiState {
    visible: bool,
    panels: BTreeSet<DebugPanel>,
}

impl Default for DevUiState {
    fn default() -> Self {
        Self {
            visible: true,
            panels: BTreeSet::from([
                DebugPanel::Metrics,
                DebugPanel::Input,
                DebugPanel::Assets,
                DebugPanel::Runtime,
                DebugPanel::Logs,
            ]),
        }
    }
}

impl DevUiState {
    pub fn is_visible(&self) -> bool {
        self.visible
    }

    pub fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
    }

    pub fn toggle(&mut self) {
        self.visible = !self.visible;
    }

    pub fn enable_panel(&mut self, panel: DebugPanel) {
        self.panels.insert(panel);
    }

    pub fn disable_panel(&mut self, panel: DebugPanel) {
        self.panels.remove(&panel);
    }

    pub fn is_panel_enabled(&self, panel: DebugPanel) -> bool {
        self.panels.contains(&panel)
    }

    pub fn panels(&self) -> impl Iterator<Item = DebugPanel> + '_ {
        self.panels.iter().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggles_visibility() {
        let mut devui = DevUiState::default();
        assert!(devui.is_visible());

        devui.toggle();
        assert!(!devui.is_visible());
    }

    #[test]
    fn enables_and_disables_panels() {
        let mut devui = DevUiState::default();
        devui.disable_panel(DebugPanel::Input);

        assert!(!devui.is_panel_enabled(DebugPanel::Input));
    }
}
