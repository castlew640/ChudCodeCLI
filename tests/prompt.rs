use std::collections::HashSet;
use std::time::{Duration, Instant};

use drunkcodex::prompt::{
    DRINKING_PROMPTS, PromptBox, PromptCatalog, PromptColor, PromptConfig, PromptPackName,
    PromptTracker, PromptTrigger, render_prompt_line, validate_prompt_text,
};
use drunkcodex::silence::SilenceConfig;

#[test]
fn prompt_tracker_repeats_at_equal_intervals_during_continued_silence() {
    let start = Instant::now();
    let interval = Duration::from_secs(30);
    let mut tracker = PromptTracker::new(
        PromptConfig {
            first_after: interval,
            repeat_after: interval,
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
fn prompt_tracker_uses_first_after_then_repeat_after() {
    let start = Instant::now();
    let mut tracker = PromptTracker::new(
        PromptConfig {
            first_after: Duration::from_secs(5),
            repeat_after: Duration::from_secs(20),
            ..PromptConfig::default()
        },
        start,
    );

    assert_eq!(tracker.tick(start + Duration::from_secs(4)), None);
    let first = tracker.tick(start + Duration::from_secs(5)).unwrap();
    assert_eq!(first.sequence_number, 1);

    assert_eq!(tracker.tick(start + Duration::from_secs(24)), None);
    let second = tracker.tick(start + Duration::from_secs(25)).unwrap();
    assert_eq!(second.sequence_number, 2);
}

#[test]
fn delayed_prompt_tick_does_not_emit_catch_up_prompts() {
    let start = Instant::now();
    let interval = Duration::from_secs(30);
    let mut tracker = PromptTracker::new(
        PromptConfig {
            first_after: interval,
            repeat_after: interval,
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
    assert_eq!(config.first_after, SilenceConfig::default().quiet_after);
    assert_eq!(config.repeat_after, SilenceConfig::default().quiet_after);
    assert_eq!(config.max_prompts, None);
}

#[test]
fn max_prompts_caps_each_quiet_stretch_and_output_resets_state() {
    let start = Instant::now();
    let interval = Duration::from_secs(10);
    let mut tracker = PromptTracker::new(
        PromptConfig {
            first_after: interval,
            repeat_after: interval,
            max_prompts: Some(2),
            ..PromptConfig::default()
        },
        start,
    );

    let first = tracker.tick(start + Duration::from_secs(10)).unwrap();
    let second = tracker.tick(start + Duration::from_secs(20)).unwrap();

    assert_eq!(first.prompt, DRINKING_PROMPTS[0]);
    assert_eq!(second.prompt, DRINKING_PROMPTS[1]);
    assert_eq!(tracker.tick(start + Duration::from_secs(30)), None);

    tracker.record_output_activity(start + Duration::from_secs(35));

    assert_eq!(tracker.tick(start + Duration::from_secs(44)), None);
    let reset_first = tracker.tick(start + Duration::from_secs(45)).unwrap();
    assert_eq!(reset_first.sequence_number, 1);
    assert_eq!(reset_first.prompt, DRINKING_PROMPTS[0]);
}

#[test]
fn prompt_pack_selection() {
    let drinking = PromptCatalog::for_pack(PromptPackName::Drinking);
    let hydration = PromptCatalog::for_pack(PromptPackName::Hydration);
    let focus = PromptCatalog::for_pack(PromptPackName::Focus);

    assert_eq!(drinking.prompt_at(0), Some(DRINKING_PROMPTS[0]));
    assert_eq!(drinking.len(), DRINKING_PROMPTS.len());
    assert!(DRINKING_PROMPTS.contains(&"DRINK BITCH."));
    assert!(DRINKING_PROMPTS.contains(&"You only have a problem if the tests admit it. DRINK."));
    assert_eq!(
        PromptPackName::parse("classic"),
        Some(PromptPackName::Drinking)
    );
    assert_ne!(hydration.prompt_at(0), drinking.prompt_at(0));
    assert_ne!(focus.prompt_at(0), drinking.prompt_at(0));

    for (pack_name, pack, minimum_count) in [
        (PromptPackName::Drinking, drinking, 12),
        (PromptPackName::Hydration, hydration, 8),
        (PromptPackName::Focus, focus, 8),
    ] {
        assert!(
            pack.len() >= minimum_count,
            "{} prompt pack should keep enough local variety",
            pack_name.as_str()
        );

        let mut unique = HashSet::new();
        for index in 0..pack.len() {
            let prompt = pack.prompt_at(index).unwrap();
            assert!(
                unique.insert(prompt),
                "{} prompt pack repeats {prompt:?}",
                pack_name.as_str()
            );
            assert!(
                prompt.len() <= 96,
                "{} prompt {prompt:?} is too long",
                pack_name.as_str()
            );
            assert!(
                !prompt.chars().any(char::is_control),
                "{} prompt {prompt:?} contains control characters",
                pack_name.as_str()
            );
            let lower = prompt.to_ascii_lowercase();
            for pressure_phrase in [
                "must",
                "chug",
                "drink now",
                "keep drinking",
                "finish your",
                "no excuses",
                "press ",
            ] {
                assert!(
                    !lower.contains(pressure_phrase),
                    "{} prompt {prompt:?} contains pressure phrase {pressure_phrase:?}",
                    pack_name.as_str()
                );
            }
        }
    }
}

#[test]
fn prompt_catalog_rotates_deterministically_without_immediate_repeats() {
    let catalog = PromptCatalog::for_pack(PromptPackName::Drinking);
    let observed: Vec<&str> = (0..(DRINKING_PROMPTS.len() * 2))
        .map(|index| catalog.prompt_at(index))
        .collect::<Option<Vec<_>>>()
        .unwrap();

    assert_eq!(&observed[..DRINKING_PROMPTS.len()], DRINKING_PROMPTS);

    for window in observed.windows(2) {
        assert_ne!(window[0], window[1]);
    }
}

#[test]
fn owned_catalog_rotates_deterministically() {
    let catalog = PromptCatalog::from_prompts(vec![
        "Stretch break.".to_owned(),
        "Hydrate while Codex thinks.".to_owned(),
        "Scan your diff queue.".to_owned(),
    ]);
    let observed: Vec<&str> = (0..6)
        .map(|index| catalog.prompt_at(index))
        .collect::<Option<Vec<_>>>()
        .unwrap();

    assert_eq!(
        observed,
        vec![
            "Stretch break.",
            "Hydrate while Codex thinks.",
            "Scan your diff queue.",
            "Stretch break.",
            "Hydrate while Codex thinks.",
            "Scan your diff queue.",
        ]
    );

    for window in observed.windows(2) {
        assert_ne!(window[0], window[1]);
    }
}

#[test]
fn custom_prompt_control_characters_are_rejected_or_skipped() {
    assert!(validate_prompt_text("Stretch break.").is_ok());
    assert!(validate_prompt_text("bad\u{1b}[2J").is_err());
    assert!(validate_prompt_text("bad\roverwrite").is_err());
}

#[test]
fn disabled_prompt_config_never_emits_prompt_events() {
    let start = Instant::now();
    let mut tracker = PromptTracker::new(
        PromptConfig {
            enabled: false,
            first_after: Duration::from_secs(10),
            repeat_after: Duration::from_secs(10),
            ..PromptConfig::default()
        },
        start,
    );

    assert_eq!(tracker.tick(start + Duration::from_secs(300)), None);
}

#[test]
fn plain_prompt_rendering_uses_indented_bubble_and_no_escape_bytes() {
    let rendered = render_prompt_line("take a sip while Codex thinks", PromptColor::Plain);

    assert_eq!(
        rendered,
        "\r\n  +-------------------------------+\r\n  | drunkcodex                    |\r\n  | take a sip while Codex thinks |\r\n  +-------------------------------+\r\n"
    );
    assert!(!rendered.as_bytes().contains(&0x1b));
}

#[test]
fn styled_prompt_rendering_uses_indented_bubble_and_crlf_framing() {
    let rendered = render_prompt_line("take a sip while Codex thinks", PromptColor::Styled);

    assert!(rendered.starts_with("\r\n  "));
    assert!(rendered.contains("drunkcodex"));
    assert!(rendered.contains("+-------------------------------+"));
    assert!(rendered.contains("|"));
    assert!(rendered.contains("take a sip while Codex thinks"));
    assert!(rendered.ends_with("\r\n"));
    assert!(rendered.as_bytes().contains(&0x1b));
}

#[test]
fn working_signal_switches_prompts_from_quiet_stretches_to_work_stretches() {
    let start = Instant::now();
    let seconds = Duration::from_secs;
    let mut tracker = PromptTracker::new(
        PromptConfig {
            first_after: seconds(10),
            repeat_after: seconds(10),
            ..PromptConfig::default()
        },
        start,
    );
    assert_eq!(tracker.trigger(), PromptTrigger::Silence);

    tracker.record_busy(start + seconds(2), true);
    assert_eq!(tracker.trigger(), PromptTrigger::Working { busy: true });

    // An agent redraws its status line while it works; that must not reset the clock.
    tracker.record_output_activity(start + seconds(11));
    assert_eq!(tracker.tick(start + seconds(11)), None);
    let first = tracker.tick(start + seconds(12)).unwrap();
    assert_eq!((first.prompt_index, first.sequence_number), (0, 1));
    assert_eq!(tracker.tick(start + seconds(15)), None);
    let second = tracker.tick(start + seconds(22)).unwrap();
    assert_eq!((second.prompt_index, second.sequence_number), (1, 2));

    // Waiting for the user is not a wait for the agent: no prompts, however long.
    tracker.record_busy(start + seconds(23), false);
    assert_eq!(tracker.trigger(), PromptTrigger::Working { busy: false });
    assert_eq!(tracker.tick(start + seconds(600)), None);

    // The next task starts a fresh stretch.
    tracker.record_busy(start + seconds(700), true);
    assert_eq!(tracker.tick(start + seconds(709)), None);
    let again = tracker.tick(start + seconds(710)).unwrap();
    assert_eq!((again.prompt_index, again.sequence_number), (0, 1));
}

#[test]
fn repeated_busy_reports_do_not_restart_the_work_clock() {
    let start = Instant::now();
    let mut tracker = PromptTracker::new(
        PromptConfig {
            first_after: Duration::from_secs(10),
            repeat_after: Duration::from_secs(10),
            ..PromptConfig::default()
        },
        start,
    );

    tracker.record_busy(start, true);
    tracker.record_busy(start + Duration::from_secs(9), true);

    assert!(tracker.tick(start + Duration::from_secs(10)).is_some());
}

#[test]
fn not_working_reports_before_any_work_keep_quiet_stretch_prompts() {
    let start = Instant::now();
    let mut tracker = PromptTracker::new(
        PromptConfig {
            first_after: Duration::from_secs(10),
            repeat_after: Duration::from_secs(10),
            ..PromptConfig::default()
        },
        start,
    );

    tracker.record_busy(start + Duration::from_secs(1), false);

    assert_eq!(tracker.trigger(), PromptTrigger::Silence);
    assert!(tracker.tick(start + Duration::from_secs(10)).is_some());
}

#[test]
fn max_prompts_caps_each_work_stretch() {
    let start = Instant::now();
    let mut tracker = PromptTracker::new(
        PromptConfig {
            first_after: Duration::from_secs(1),
            repeat_after: Duration::from_secs(1),
            max_prompts: Some(2),
            ..PromptConfig::default()
        },
        start,
    );

    tracker.record_busy(start, true);
    assert!(tracker.tick(start + Duration::from_secs(1)).is_some());
    assert!(tracker.tick(start + Duration::from_secs(2)).is_some());
    assert_eq!(tracker.tick(start + Duration::from_secs(3)), None);

    tracker.record_busy(start + Duration::from_secs(4), false);
    tracker.record_busy(start + Duration::from_secs(5), true);
    assert!(tracker.tick(start + Duration::from_secs(6)).is_some());
}

#[test]
fn prompt_box_cuts_long_prompts_to_the_requested_width() {
    let prompt_box = PromptBox::new(&"sip ".repeat(30), Some(40));

    assert_eq!(prompt_box.width(), 40);
    let [top, label, text, bottom] = prompt_box.lines(PromptColor::Plain);
    assert_eq!(top.chars().count(), 40);
    assert_eq!(label.chars().count(), 40);
    assert!(text.ends_with("... |"), "{text:?}");
    assert_eq!(top, bottom);

    let short = PromptBox::new("Sip.", Some(40));
    assert_eq!(short.width(), "drunkcodex".len() + 4);
}
