use std::time::{Duration, Instant};

use drunkcodex::prompt::{
    BUILT_IN_PROMPTS, PromptCatalog, PromptColor, PromptConfig, PromptTracker, render_prompt_line,
};
use drunkcodex::silence::SilenceConfig;

#[test]
fn prompt_tracker_repeats_at_equal_intervals_during_continued_silence() {
    let start = Instant::now();
    let interval = Duration::from_secs(30);
    let mut tracker = PromptTracker::new(
        PromptConfig {
            interval,
            ..PromptConfig::default()
        },
        start,
    );

    assert_eq!(tracker.tick(start + Duration::from_secs(29)), None);

    let first = tracker.tick(start + Duration::from_secs(30)).unwrap();
    let second = tracker.tick(start + Duration::from_secs(60)).unwrap();
    let third = tracker.tick(start + Duration::from_secs(90)).unwrap();

    assert_eq!(first.sequence_number, 1);
    assert_eq!(second.sequence_number, 2);
    assert_eq!(third.sequence_number, 3);
}

#[test]
fn delayed_prompt_tick_does_not_emit_catch_up_prompts() {
    let start = Instant::now();
    let interval = Duration::from_secs(30);
    let mut tracker = PromptTracker::new(
        PromptConfig {
            interval,
            ..PromptConfig::default()
        },
        start,
    );

    let delayed = start + Duration::from_secs(95);
    let first = tracker.tick(delayed).unwrap();

    assert_eq!(first.sequence_number, 1);
    assert_eq!(tracker.tick(delayed), None);
    assert_eq!(tracker.tick(delayed + Duration::from_secs(29)), None);

    let second = tracker.tick(delayed + interval).unwrap();
    assert_eq!(second.sequence_number, 2);
}

#[test]
fn prompt_config_default_uses_silence_interval_and_no_cap() {
    let config = PromptConfig::default();

    assert!(config.enabled);
    assert_eq!(config.interval, SilenceConfig::default().quiet_after);
    assert_eq!(config.max_prompts, None);
}

#[test]
fn max_prompts_caps_each_quiet_stretch_and_output_resets_state() {
    let start = Instant::now();
    let interval = Duration::from_secs(10);
    let mut tracker = PromptTracker::new(
        PromptConfig {
            interval,
            max_prompts: Some(2),
            ..PromptConfig::default()
        },
        start,
    );

    let first = tracker.tick(start + Duration::from_secs(10)).unwrap();
    let second = tracker.tick(start + Duration::from_secs(20)).unwrap();

    assert_eq!(first.prompt, BUILT_IN_PROMPTS[0]);
    assert_eq!(second.prompt, BUILT_IN_PROMPTS[1]);
    assert_eq!(tracker.tick(start + Duration::from_secs(30)), None);

    tracker.record_output_activity(start + Duration::from_secs(35));

    assert_eq!(tracker.tick(start + Duration::from_secs(44)), None);
    let reset_first = tracker.tick(start + Duration::from_secs(45)).unwrap();
    assert_eq!(reset_first.sequence_number, 1);
    assert_eq!(reset_first.prompt, BUILT_IN_PROMPTS[0]);
}

#[test]
fn built_in_prompts_are_short_low_pressure_drinking_game_lines() {
    assert!((6..=8).contains(&BUILT_IN_PROMPTS.len()));
    assert!(
        BUILT_IN_PROMPTS
            .iter()
            .any(|prompt| prompt.to_ascii_lowercase().contains("take a sip"))
    );

    for prompt in BUILT_IN_PROMPTS {
        assert!(prompt.len() <= 96, "{prompt:?} is too long");
        let lower = prompt.to_ascii_lowercase();
        assert!(!lower.contains("must"));
        assert!(!lower.contains("chug"));
        assert!(!lower.contains("drink now"));
        assert!(!lower.contains("press "));
    }
}

#[test]
fn prompt_catalog_rotates_deterministically_without_immediate_repeats() {
    let catalog = PromptCatalog::new(&BUILT_IN_PROMPTS);
    let observed: Vec<&'static str> = (0..(BUILT_IN_PROMPTS.len() * 2))
        .map(|index| catalog.prompt_at(index))
        .collect();

    assert_eq!(&observed[..BUILT_IN_PROMPTS.len()], BUILT_IN_PROMPTS);

    for window in observed.windows(2) {
        assert_ne!(window[0], window[1]);
    }
}

#[test]
fn disabled_prompt_config_never_emits_prompt_events() {
    let start = Instant::now();
    let mut tracker = PromptTracker::new(
        PromptConfig {
            enabled: false,
            interval: Duration::from_secs(10),
            ..PromptConfig::default()
        },
        start,
    );

    assert_eq!(tracker.tick(start + Duration::from_secs(300)), None);
}

#[test]
fn plain_prompt_rendering_uses_visible_prefix_and_no_escape_bytes() {
    let rendered = render_prompt_line("take a sip while Codex thinks", PromptColor::Plain);

    assert!(rendered.starts_with("\r\n"));
    assert!(rendered.contains("[drunkcodex]"));
    assert!(rendered.ends_with("\r\n"));
    assert!(!rendered.as_bytes().contains(&0x1b));
}

#[test]
fn styled_prompt_rendering_uses_crlf_framing_for_raw_mode() {
    let rendered = render_prompt_line("take a sip while Codex thinks", PromptColor::Styled);

    assert!(rendered.starts_with("\r\n"));
    assert!(rendered.contains("[drunkcodex]"));
    assert!(rendered.ends_with("\r\n"));
    assert!(rendered.as_bytes().contains(&0x1b));
}
