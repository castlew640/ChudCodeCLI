use std::time::{Duration, Instant};

use drunkcodex::silence::{SilenceConfig, SilenceEvent, SilenceTracker};

#[test]
fn quiet_started_fires_at_threshold_not_before() {
    let start = Instant::now();
    let mut tracker = SilenceTracker::new(
        SilenceConfig {
            quiet_after: Duration::from_secs(30),
        },
        start,
    );

    assert_eq!(tracker.tick(start + Duration::from_secs(29)), None);
    assert_eq!(
        tracker.tick(start + Duration::from_secs(30)),
        Some(SilenceEvent::QuietStarted)
    );
}

#[test]
fn output_activity_resets_the_quiet_clock() {
    let start = Instant::now();
    let mut tracker = SilenceTracker::new(
        SilenceConfig {
            quiet_after: Duration::from_secs(30),
        },
        start,
    );

    tracker.record_output_activity(start + Duration::from_secs(20));

    assert_eq!(tracker.tick(start + Duration::from_secs(49)), None);
    assert_eq!(
        tracker.tick(start + Duration::from_secs(50)),
        Some(SilenceEvent::QuietStarted)
    );
}

#[test]
fn quiet_started_is_not_repeated_without_new_output() {
    let start = Instant::now();
    let mut tracker = SilenceTracker::new(
        SilenceConfig {
            quiet_after: Duration::from_secs(30),
        },
        start,
    );

    assert_eq!(
        tracker.tick(start + Duration::from_secs(30)),
        Some(SilenceEvent::QuietStarted)
    );
    assert_eq!(tracker.tick(start + Duration::from_secs(60)), None);
}

#[test]
fn stdin_activity_does_not_reset_the_output_clock() {
    let start = Instant::now();
    let mut tracker = SilenceTracker::new(
        SilenceConfig {
            quiet_after: Duration::from_secs(30),
        },
        start,
    );

    tracker.record_stdin_activity(start + Duration::from_secs(20));

    assert_eq!(
        tracker.tick(start + Duration::from_secs(30)),
        Some(SilenceEvent::QuietStarted)
    );
}

#[test]
fn output_after_quiet_started_allows_a_future_quiet_event() {
    let start = Instant::now();
    let mut tracker = SilenceTracker::new(
        SilenceConfig {
            quiet_after: Duration::from_secs(30),
        },
        start,
    );

    assert_eq!(
        tracker.tick(start + Duration::from_secs(30)),
        Some(SilenceEvent::QuietStarted)
    );

    tracker.record_output_activity(start + Duration::from_secs(35));

    assert_eq!(tracker.tick(start + Duration::from_secs(64)), None);
    assert_eq!(
        tracker.tick(start + Duration::from_secs(65)),
        Some(SilenceEvent::QuietStarted)
    );
}

#[test]
fn stopped_tracker_never_emits_future_events() {
    let start = Instant::now();
    let mut tracker = SilenceTracker::new(
        SilenceConfig {
            quiet_after: Duration::from_secs(30),
        },
        start,
    );

    tracker.stop();

    assert_eq!(tracker.tick(start + Duration::from_secs(300)), None);
}
