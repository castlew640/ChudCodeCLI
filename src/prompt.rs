use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::silence::SilenceConfig;

pub const BUILT_IN_PROMPTS: [&str; 7] = [
    "Codex is thinking. Take a sip if you feel like it.",
    "Quiet spell detected. Optional sip checkpoint.",
    "No output yet. Tiny victory sip?",
    "The cursor is marinating. Take a sip at your own pace.",
    "Still brewing. Hydrate, sip, or just judge the spinner.",
    "Codex went contemplative. Casual sip moment.",
    "Silence streak continues. Sip-sized intermission.",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptColor {
    Styled,
    Plain,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PromptConfig {
    pub enabled: bool,
    pub interval: Duration,
    pub max_prompts: Option<usize>,
    pub color: PromptColor,
}

impl Default for PromptConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            interval: SilenceConfig::default().quiet_after,
            max_prompts: None,
            color: PromptColor::Styled,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PromptEvent {
    pub prompt: &'static str,
    pub prompt_index: usize,
    pub sequence_number: usize,
    pub color: PromptColor,
}

#[derive(Debug, Clone, Copy)]
pub struct PromptCatalog {
    prompts: &'static [&'static str],
}

impl PromptCatalog {
    pub fn new(prompts: &'static [&'static str]) -> Self {
        Self { prompts }
    }

    pub fn prompt_at(&self, index: usize) -> &'static str {
        if self.prompts.is_empty() {
            return "";
        }

        self.prompts[index % self.prompts.len()]
    }
}

impl Default for PromptCatalog {
    fn default() -> Self {
        Self::new(&BUILT_IN_PROMPTS)
    }
}

#[derive(Debug)]
pub struct PromptTracker {
    config: PromptConfig,
    catalog: PromptCatalog,
    next_prompt_at: Instant,
    emitted_in_stretch: usize,
    prompt_index: usize,
    active: bool,
}

impl PromptTracker {
    pub fn new(config: PromptConfig, start: Instant) -> Self {
        Self {
            config,
            catalog: PromptCatalog::default(),
            next_prompt_at: start + config.interval,
            emitted_in_stretch: 0,
            prompt_index: 0,
            active: true,
        }
    }

    pub fn record_output_activity(&mut self, now: Instant) {
        if !self.active {
            return;
        }

        self.next_prompt_at = now + self.config.interval;
        self.emitted_in_stretch = 0;
        self.prompt_index = 0;
    }

    pub fn tick(&mut self, now: Instant) -> Option<PromptEvent> {
        if !self.active || !self.config.enabled {
            return None;
        }

        if let Some(max_prompts) = self.config.max_prompts {
            if self.emitted_in_stretch >= max_prompts {
                return None;
            }
        }

        if now < self.next_prompt_at {
            return None;
        }

        let prompt_index = self.prompt_index;
        let event = PromptEvent {
            prompt: self.catalog.prompt_at(prompt_index),
            prompt_index,
            sequence_number: self.emitted_in_stretch + 1,
            color: self.config.color,
        };

        self.emitted_in_stretch += 1;
        self.prompt_index += 1;
        self.next_prompt_at = now + self.config.interval;

        Some(event)
    }

    pub fn stop(&mut self) {
        self.active = false;
    }
}

#[derive(Clone, Default)]
pub struct PromptHandle {
    tracker: Option<Arc<Mutex<PromptTracker>>>,
}

impl PromptHandle {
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

    pub fn tick(&self, now: Instant) -> Option<PromptEvent> {
        let Some(tracker) = &self.tracker else {
            return None;
        };

        tracker
            .lock()
            .ok()
            .and_then(|mut tracker| tracker.tick(now))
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

pub struct PromptSession {
    handle: PromptHandle,
}

impl PromptSession {
    pub fn maybe(config: Option<PromptConfig>, start: Instant) -> Self {
        let handle = config
            .filter(|config| config.enabled)
            .map(|config| PromptTracker::new(config, start))
            .map(|tracker| PromptHandle {
                tracker: Some(Arc::new(Mutex::new(tracker))),
            })
            .unwrap_or_else(PromptHandle::inactive);

        Self { handle }
    }

    pub fn handle(&self) -> PromptHandle {
        self.handle.clone()
    }

    pub fn stop(&self) {
        self.handle.stop();
    }
}

impl Drop for PromptSession {
    fn drop(&mut self) {
        self.stop();
    }
}

pub fn render_prompt_line(prompt: &str, color: PromptColor) -> String {
    match color {
        PromptColor::Styled => {
            format!("\r\n\x1b[2m[drunkcodex]\x1b[0m \x1b[36m{prompt}\x1b[0m\r\n")
        }
        PromptColor::Plain => format!("\r\n[drunkcodex] {prompt}\r\n"),
    }
}

pub fn resolve_prompt_color(no_color: bool, no_color_env: Option<&str>) -> PromptColor {
    if no_color || no_color_env.is_some_and(|value| !value.is_empty()) {
        PromptColor::Plain
    } else {
        PromptColor::Styled
    }
}
