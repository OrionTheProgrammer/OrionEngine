use std::time::{Duration, Instant};

pub const DEFAULT_MAX_FIXED_STEPS_PER_FRAME: u32 = 8;

#[derive(Clone, Debug)]
pub struct Time {
    delta: Duration,
    fixed_delta: Duration,
    elapsed: Duration,
    frame_count: u64,
    paused: bool,
    time_scale: f32,
}

impl Time {
    pub fn new(fixed_delta: Duration) -> Self {
        Self {
            delta: Duration::ZERO,
            fixed_delta,
            elapsed: Duration::ZERO,
            frame_count: 0,
            paused: false,
            time_scale: 1.0,
        }
    }

    pub fn delta(&self) -> Duration {
        self.delta
    }

    pub fn delta_seconds(&self) -> f32 {
        self.delta.as_secs_f32()
    }

    pub fn fixed_delta(&self) -> Duration {
        self.fixed_delta
    }

    pub fn elapsed(&self) -> Duration {
        self.elapsed
    }

    pub fn frame_count(&self) -> u64 {
        self.frame_count
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }

    pub fn time_scale(&self) -> f32 {
        self.time_scale
    }

    pub fn set_time_scale(&mut self, time_scale: f32) {
        self.time_scale = time_scale.max(0.0);
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FrameTick {
    pub delta: Duration,
    pub fixed_steps: u32,
    pub fixed_steps_clamped: bool,
}

#[derive(Debug)]
pub struct Clock {
    last_instant: Instant,
    accumulator: Duration,
    time: Time,
    max_fixed_steps_per_frame: u32,
}

impl Clock {
    pub fn new(fixed_delta: Duration) -> Self {
        Self {
            last_instant: Instant::now(),
            accumulator: Duration::ZERO,
            time: Time::new(fixed_delta),
            max_fixed_steps_per_frame: DEFAULT_MAX_FIXED_STEPS_PER_FRAME,
        }
    }

    pub fn with_fixed_hz(hz: u32) -> Self {
        let hz = hz.max(1);
        Self::new(Duration::from_secs_f64(1.0 / f64::from(hz)))
    }

    pub fn max_fixed_steps_per_frame(&self) -> u32 {
        self.max_fixed_steps_per_frame
    }

    pub fn set_max_fixed_steps_per_frame(&mut self, max_steps: u32) {
        self.max_fixed_steps_per_frame = max_steps.max(1);
    }

    pub fn time(&self) -> &Time {
        &self.time
    }

    pub fn time_mut(&mut self) -> &mut Time {
        &mut self.time
    }

    pub fn tick(&mut self) -> FrameTick {
        self.tick_at(Instant::now())
    }

    pub fn tick_at(&mut self, now: Instant) -> FrameTick {
        let raw_delta = now.saturating_duration_since(self.last_instant);
        self.last_instant = now;

        let delta = if self.time.paused {
            Duration::ZERO
        } else {
            raw_delta.mul_f32(self.time.time_scale)
        };

        self.time.delta = delta;
        self.time.elapsed += delta;
        self.time.frame_count += 1;
        self.accumulator += delta;

        let mut fixed_steps = 0;
        while self.accumulator >= self.time.fixed_delta
            && fixed_steps < self.max_fixed_steps_per_frame
        {
            self.accumulator -= self.time.fixed_delta;
            fixed_steps += 1;
        }

        let fixed_steps_clamped = self.accumulator >= self.time.fixed_delta;
        if fixed_steps_clamped {
            self.accumulator = Duration::ZERO;
        }

        FrameTick {
            delta,
            fixed_steps,
            fixed_steps_clamped,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accumulates_fixed_steps() {
        let start = Instant::now();
        let mut clock = Clock::new(Duration::from_millis(16));

        clock.tick_at(start);
        let tick = clock.tick_at(start + Duration::from_millis(33));

        assert_eq!(tick.fixed_steps, 2);
        assert!(!tick.fixed_steps_clamped);
        assert_eq!(clock.time().frame_count(), 2);
    }

    #[test]
    fn pause_freezes_delta_but_counts_frames() {
        let start = Instant::now();
        let mut clock = Clock::new(Duration::from_millis(16));

        clock.tick_at(start);
        clock.time_mut().set_paused(true);
        let tick = clock.tick_at(start + Duration::from_secs(1));

        assert_eq!(tick.delta, Duration::ZERO);
        assert_eq!(tick.fixed_steps, 0);
        assert!(!tick.fixed_steps_clamped);
        assert_eq!(clock.time().frame_count(), 2);
    }

    #[test]
    fn clamps_fixed_steps_to_avoid_spiral_of_death() {
        let start = Instant::now();
        let mut clock = Clock::new(Duration::from_millis(16));
        clock.set_max_fixed_steps_per_frame(5);

        clock.tick_at(start);
        let tick = clock.tick_at(start + Duration::from_secs(1));

        assert_eq!(tick.fixed_steps, 5);
        assert!(tick.fixed_steps_clamped);
    }
}
