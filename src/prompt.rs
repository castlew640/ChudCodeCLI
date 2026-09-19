use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::silence::SilenceConfig;

pub const DRINKING_PROMPTS: [&str; 12] = [
    "Take a sip.",
    "DRINK BITCH.",
    "You only have a problem if the tests admit it. DRINK.",
    "The agent went silent. The cup has jurisdiction.",
    "The terminal blinked first. Drink.",
    "No output yet. Take a tactical sip.",
    "The agent is thinking. Your beverage is being paged.",
    "Silence in the courtroom. The drink is evidence.",
    "The spinner is lying to both of us. Sip.",
    "Still brewing. Blame the model and drink.",
    "The agent entered dramatic pause mode. Mouthful intermission.",
    "No new bytes. The void demands a sip.",
];

pub const BUILT_IN_PROMPTS: [&str; 12] = DRINKING_PROMPTS;

const HYDRATION_PROMPTS: [&str; 8] = [
    "Quiet stretch. Water checkpoint if you want one.",
    "The agent is thinking. Tiny hydration intermission.",
    "No output yet. Give your shoulders a reset.",
    "Still quiet. Sip water, coffee, or whatever helps.",
    "Contemplation mode. Breathe, blink, hydrate.",
    "The cursor is parked. Water is a valid side quest.",
    "No new bytes. Tiny posture and hydration audit.",
    "The agent is mulling it over. Your water bottle gets a cameo.",
];

const FOCUS_PROMPTS: [&str; 8] = [
    "Quiet stretch. Review the next small step.",
    "The agent is thinking. Scan your diff queue.",
    "No output yet. Name the next commit in your head.",
    "Still quiet. Check whether the failing test is obvious.",
    "Contemplation mode. Keep the context warm.",
    "The terminal paused. Re-read the TODO you meant to fix.",
    "No output yet. Pick the next assertion you trust.",
    "The agent is away at the chalkboard. Keep one eye on the goal.",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptPackName {
    Drinking,
    Hydration,
    Focus,
}

impl PromptPackName {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "drinking" | "classic" => Some(Self::Drinking),
            "hydration" => Some(Self::Hydration),
            "focus" => Some(Self::Focus),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Drinking => "drinking",
            Self::Hydration => "hydration",
            Self::Focus => "focus",
        }
    }

    pub fn pack(self) -> PromptPack {
        match self {
            Self::Drinking => PromptPack {
                name: self,
                prompts: &DRINKING_PROMPTS,
            },
            Self::Hydration => PromptPack {
                name: self,
                prompts: &HYDRATION_PROMPTS,
            },
            Self::Focus => PromptPack {
                name: self,
                prompts: &FOCUS_PROMPTS,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PromptPack {
    pub name: PromptPackName,
    prompts: &'static [&'static str],
}

impl PromptPack {
    pub fn prompts(self) -> &'static [&'static str] {
        self.prompts
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptColor {
    Styled,
    Plain,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptConfig {
    pub enabled: bool,
    pub first_after: Duration,
    pub repeat_after: Duration,
    pub max_prompts: Option<usize>,
    pub color: PromptColor,
    pub catalog: PromptCatalog,
}

impl Default for PromptConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            first_after: SilenceConfig::default().quiet_after,
            repeat_after: SilenceConfig::default().quiet_after,
            max_prompts: None,
            color: PromptColor::Styled,
            catalog: PromptCatalog::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptEvent {
    pub prompt: String,
    pub prompt_index: usize,
    pub sequence_number: usize,
    pub color: PromptColor,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptCatalog {
    prompts: Vec<String>,
}

impl PromptCatalog {
    pub fn new(prompts: &'static [&'static str]) -> Self {
        Self::from_prompts(prompts.iter().map(|prompt| (*prompt).to_owned()))
    }

    pub fn for_pack(pack: PromptPackName) -> Self {
        Self::new(pack.pack().prompts())
    }

    pub fn from_prompts<I>(prompts: I) -> Self
    where
        I: IntoIterator<Item = String>,
    {
        Self {
            prompts: prompts.into_iter().collect(),
        }
    }

    pub fn len(&self) -> usize {
        self.prompts.len()
    }

    pub fn prompts(&self) -> &[String] {
        &self.prompts
    }

    pub fn is_empty(&self) -> bool {
        if self.prompts.is_empty() {
            return true;
        }

        false
    }

    pub fn prompt_at(&self, index: usize) -> Option<&str> {
        if self.prompts.is_empty() {
            return None;
        }

        self.prompts
            .get(index % self.prompts.len())
            .map(String::as_str)
    }
}

impl Default for PromptCatalog {
    fn default() -> Self {
        Self::for_pack(PromptPackName::Drinking)
    }
}

#[derive(Debug)]
pub struct PromptTracker {
    config: PromptConfig,
    next_prompt_at: Instant,
    emitted_in_stretch: usize,
    prompt_index: usize,
    active: bool,
}

impl PromptTracker {
    pub fn new(config: PromptConfig, start: Instant) -> Self {
        let first_after = config.first_after;
        Self {
            config,
            next_prompt_at: start + first_after,
            emitted_in_stretch: 0,
            prompt_index: 0,
            active: true,
        }
    }

    pub fn record_output_activity(&mut self, now: Instant) {
        if !self.active {
            return;
        }

        self.next_prompt_at = now + self.config.first_after;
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
        let prompt = self
            .config
            .catalog
            .prompt_at(prompt_index)
            .map(str::to_owned)?;
        let event = PromptEvent {
            prompt,
            prompt_index,
            sequence_number: self.emitted_in_stretch + 1,
            color: self.config.color,
        };

        self.emitted_in_stretch += 1;
        self.prompt_index += 1;
        self.next_prompt_at = now + self.config.repeat_after;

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
    let label = "drunkcodex";
    let content_width = prompt.chars().count().max(label.chars().count());
    let border = "-".repeat(content_width + 2);

    match color {
        PromptColor::Styled => format!(
            "\r\n  \x1b[2m+{border}+\x1b[0m\r\n  \x1b[2m|\x1b[0m \x1b[36m{label:<content_width$}\x1b[0m \x1b[2m|\x1b[0m\r\n  \x1b[2m|\x1b[0m {prompt:<content_width$} \x1b[2m|\x1b[0m\r\n  \x1b[2m+{border}+\x1b[0m\r\n"
        ),
        PromptColor::Plain => format!(
            "\r\n  +{border}+\r\n  | {label:<content_width$} |\r\n  | {prompt:<content_width$} |\r\n  +{border}+\r\n"
        ),
    }
}

pub fn resolve_prompt_color(no_color: bool, no_color_env: Option<&str>) -> PromptColor {
    if no_color || no_color_env.is_some_and(|value| !value.is_empty()) {
        PromptColor::Plain
    } else {
        PromptColor::Styled
    }
}

pub fn validate_prompt_text(prompt: &str) -> Result<(), &'static str> {
    if prompt.chars().any(char::is_control) {
        return Err("prompt text must not contain terminal control characters");
    }

    Ok(())
}
