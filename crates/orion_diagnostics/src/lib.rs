use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::time::Duration;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct FrameMetrics {
    pub frame_count: u64,
    pub delta_seconds: f32,
    pub fps: f32,
    pub update_ms: f32,
    pub render_ms: f32,
    pub fixed_steps: u32,
    pub draw_calls: u32,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct LogEntry {
    pub level: LogLevel,
    pub message: String,
}

#[derive(Clone, Debug)]
pub struct Diagnostics {
    frame_metrics: FrameMetrics,
    logs: VecDeque<LogEntry>,
    errors: VecDeque<String>,
    max_entries: usize,
}

impl Default for Diagnostics {
    fn default() -> Self {
        Self::new(256)
    }
}

impl Diagnostics {
    pub fn new(max_entries: usize) -> Self {
        Self {
            frame_metrics: FrameMetrics::default(),
            logs: VecDeque::new(),
            errors: VecDeque::new(),
            max_entries: max_entries.max(1),
        }
    }

    pub fn record_frame(
        &mut self,
        delta: Duration,
        update_time: Duration,
        render_time: Duration,
        fixed_steps: u32,
        draw_calls: u32,
    ) {
        let delta_seconds = delta.as_secs_f32();
        self.frame_metrics.frame_count += 1;
        self.frame_metrics.delta_seconds = delta_seconds;
        self.frame_metrics.fps = if delta_seconds > 0.0 {
            1.0 / delta_seconds
        } else {
            0.0
        };
        self.frame_metrics.update_ms = update_time.as_secs_f32() * 1000.0;
        self.frame_metrics.render_ms = render_time.as_secs_f32() * 1000.0;
        self.frame_metrics.fixed_steps = fixed_steps;
        self.frame_metrics.draw_calls = draw_calls;
    }

    pub fn metrics(&self) -> FrameMetrics {
        self.frame_metrics
    }

    pub fn log(&mut self, level: LogLevel, message: impl Into<String>) {
        self.push_log(LogEntry {
            level,
            message: message.into(),
        });
    }

    pub fn error(&mut self, message: impl Into<String>) {
        let message = message.into();
        self.push_error(message.clone());
        self.push_log(LogEntry {
            level: LogLevel::Error,
            message,
        });
    }

    pub fn logs(&self) -> impl Iterator<Item = &LogEntry> {
        self.logs.iter()
    }

    pub fn recent_errors(&self) -> impl Iterator<Item = &String> {
        self.errors.iter()
    }

    fn push_log(&mut self, entry: LogEntry) {
        while self.logs.len() >= self.max_entries {
            self.logs.pop_front();
        }
        self.logs.push_back(entry);
    }

    fn push_error(&mut self, error: String) {
        while self.errors.len() >= self.max_entries {
            self.errors.pop_front();
        }
        self.errors.push_back(error);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_fps_from_delta() {
        let mut diagnostics = Diagnostics::default();
        diagnostics.record_frame(
            Duration::from_millis(16),
            Duration::from_millis(2),
            Duration::from_millis(4),
            1,
            3,
        );

        assert!((diagnostics.metrics().fps - 62.5).abs() < 0.01);
        assert_eq!(diagnostics.metrics().draw_calls, 3);
    }

    #[test]
    fn keeps_log_buffer_bounded() {
        let mut diagnostics = Diagnostics::new(2);
        diagnostics.log(LogLevel::Info, "one");
        diagnostics.log(LogLevel::Info, "two");
        diagnostics.log(LogLevel::Info, "three");

        let messages = diagnostics
            .logs()
            .map(|entry| entry.message.as_str())
            .collect::<Vec<_>>();
        assert_eq!(messages, vec!["two", "three"]);
    }
}
