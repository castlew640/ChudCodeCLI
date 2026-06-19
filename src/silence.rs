use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const DEFAULT_QUIET_AFTER: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SilenceConfig {
    pub quiet_after: Duration,
}

impl Default for SilenceConfig {
    fn default() -> Self {
        Self {
            quiet_after: DEFAULT_QUIET_AFTER,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SilenceEvent {
    QuietStarted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutputActivity {
    pub bytes: usize,
    pub at: Instant,
}

impl OutputActivity {
    pub fn new(bytes: usize, at: Instant) -> Self {
        Self { bytes, at }
    }
}

#[derive(Debug)]
pub struct SilenceTracker {
    config: SilenceConfig,
    last_output_at: Instant,
    quiet_started: bool,
    active: bool,
}

impl SilenceTracker {
    pub fn new(config: SilenceConfig, start: Instant) -> Self {
        Self {
            config,
            last_output_at: start,
            quiet_started: false,
            active: true,
        }
    }

    pub fn record_output_activity(&mut self, now: Instant) {
        if !self.active {
            return;
        }

        self.last_output_at = now;
        self.quiet_started = false;
    }

    pub fn record_output(&mut self, activity: OutputActivity) {
        if activity.bytes > 0 {
            self.record_output_activity(activity.at);
        }
    }

    pub fn record_stdin_activity(&mut self, _now: Instant) {}

    pub fn tick(&mut self, now: Instant) -> Option<SilenceEvent> {
        if !self.active || self.quiet_started {
            return None;
        }

        if now.saturating_duration_since(self.last_output_at) >= self.config.quiet_after {
            self.quiet_started = true;
            return Some(SilenceEvent::QuietStarted);
        }

        None
    }

    pub fn stop(&mut self) {
        self.active = false;
    }
}

#[derive(Clone, Default)]
pub struct SilenceHandle {
    tracker: Option<Arc<Mutex<SilenceTracker>>>,
}

impl SilenceHandle {
    pub fn inactive() -> Self {
        Self { tracker: None }
    }

    pub fn record_output_activity(&self, now: Instant) {
        let Some(tracker) = &self.tracker else {
            return;
        };

        if let Ok(mut tracker) = tracker.lock() {
            tracker.record_output_activity(now);
        }
    }

    pub fn stop(&self) {
        let Some(tracker) = &self.tracker else {
            return;
        };

        if let Ok(mut tracker) = tracker.lock() {
            tracker.stop();
        }
    }
}

pub struct SilenceSession {
    handle: SilenceHandle,
}

impl SilenceSession {
    pub fn maybe(config: Option<SilenceConfig>, start: Instant) -> Self {
        let handle = config
            .map(|config| SilenceTracker::new(config, start))
            .map(|tracker| SilenceHandle {
                tracker: Some(Arc::new(Mutex::new(tracker))),
            })
            .unwrap_or_else(SilenceHandle::inactive);

        Self { handle }
    }

    pub fn handle(&self) -> SilenceHandle {
        self.handle.clone()
    }

    pub fn stop(&self) {
        self.handle.stop();
    }
}

impl Drop for SilenceSession {
    fn drop(&mut self) {
        self.stop();
    }
}
