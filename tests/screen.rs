use std::num::NonZeroU16;
use std::time::{Duration, Instant};

use drunkcodex::prompt::{PromptColor, render_prompt_line};
use drunkcodex::screen::{OVERLAY_VISIBLE_FOR, ScreenMirror, StreamState, is_working_title};

const ROWS: u16 = 24;
const COLS: u16 = 80;
const ENTER_ALT_SCREEN: &[u8] = b"\x1b[?1049h\x1b[H\x1b[2J";
const SPINNER_TITLE: &[u8] = "\x1b]0;\u{280b} Fix the tests | repo\x07".as_bytes();
const SPINNER_TITLE_NEXT_FRAME: &[u8] = "\x1b]0;\u{2819} Fix the tests | repo\x07".as_bytes();
const IDLE_TITLE: &[u8] = b"\x1b]0;Fix the tests | repo\x07";

/// Feeds child output to DrunkCodex's mirror, to a model of the real terminal
/// (which also receives everything DrunkCodex writes), and to a model of a
/// terminal that only ever sees the child.
struct Harness {
    mirror: ScreenMirror,
    real: vt100::Parser,
    child_only: vt100::Parser,
    written: Vec<u8>,
    start: Instant,
}

impl Harness {
    fn new() -> Self {
        Self {
            mirror: ScreenMirror::new(ROWS, COLS),
            real: terminal(ROWS, COLS),
            child_only: terminal(ROWS, COLS),
            written: Vec::new(),
            start: Instant::now(),
        }
    }

    fn child(&mut self, bytes: &[u8]) -> Option<bool> {
        let mut out = Vec::new();
        let busy_change = self.mirror.child_output(bytes, &mut out);
        self.child_only.process(bytes);
        self.write(&out);
        busy_change
    }

    fn show(&mut self, prompt: &str, at: Duration) {
        let mut out = Vec::new();
        self.mirror
            .show_prompt(prompt, PromptColor::Plain, self.start + at, &mut out);
        self.write(&out);
    }

    fn tick(&mut self, at: Duration) {
        let mut out = Vec::new();
        self.mirror.tick(self.start + at, &mut out);
        self.write(&out);
    }

    fn finish(&mut self) {
        let mut out = Vec::new();
        self.mirror.finish(&mut out);
        self.write(&out);
    }

    fn write(&mut self, out: &[u8]) {
        self.real.process(out);
        self.written.extend_from_slice(out);
    }

    fn real_row(&self, row: u16) -> String {
        row_text(&self.real, row)
    }

    /// What the user sees is identical: every cell (character and style), the
    /// cursor position and visibility, and the active drawing style. Soft-wrap
    /// flags are not compared: restoring a row by cursor positioning cannot
    /// mark it as wrapped, which only affects joining wrapped lines on copy.
    fn assert_matches_child(&self) {
        self.assert_matches_child_outside_box(u16::MAX);
        assert_eq!(
            self.real.screen().attributes_formatted(),
            self.child_only.screen().attributes_formatted()
        );
    }

    /// Everything outside the box's corner (rows 0..4, from one column left of
    /// `box_col` to the right edge) matches what the child drew.
    fn assert_matches_child_outside_box(&self, box_col: u16) {
        let real = self.real.screen();
        let child = self.child_only.screen();
        let (rows, cols) = child.size();
        for row in 0..rows.get() {
            for col in 0..cols.get() {
                if row < 4 && col.saturating_add(1) >= box_col {
                    continue;
                }
                assert_eq!(
                    real.cell(row, col),
                    child.cell(row, col),
                    "cell ({row}, {col}) differs\nreal:\n{}\nchild:\n{}",
                    real.contents(),
                    child.contents()
                );
            }
        }
        assert_eq!(real.cursor_position(), child.cursor_position());
        assert_eq!(real.hide_cursor(), child.hide_cursor());
    }
}

fn terminal(rows: u16, cols: u16) -> vt100::Parser {
    vt100::Parser::new(
        NonZeroU16::new(rows).unwrap(),
        NonZeroU16::new(cols).unwrap(),
        0,
    )
}

fn row_text(parser: &vt100::Parser, row: u16) -> String {
    let (_, cols) = parser.screen().size();
    parser
        .screen()
        .rows(0, cols.get())
        .nth(usize::from(row))
        .unwrap_or_default()
}

/// Left column of the corner box for a prompt that fits without being cut.
fn box_col(prompt: &str, cols: u16) -> u16 {
    let content = prompt.chars().count().max("drunkcodex".len()) as u16;
    cols - (content + 4) - 1
}

fn short_prompt_box_col(cols: u16) -> u16 {
    box_col("Sip.", cols)
}

fn codex_like_frame(harness: &mut Harness) {
    harness.child(ENTER_ALT_SCREEN);
    harness.child(b"\x1b[1;1H\x1b[1m>_ Agent\x1b[m\x1b[2;3Hheader text that runs long enough to reach the corner area");
    harness.child(b"\x1b[22;1H\x1b[36m> \x1b[mAsk the agent\x1b[24;1Hstatus line");
}

#[test]
fn working_titles_start_with_a_braille_spinner() {
    assert!(is_working_title("\u{280b} Fix the tests | repo"));
    assert!(is_working_title("\u{2807} repo"));
    assert!(is_working_title("  \u{2819} leading spaces"));
    assert!(!is_working_title("Fix the tests | repo"));
    assert!(!is_working_title("repo"));
    assert!(!is_working_title(""));
}

#[test]
fn stream_state_finds_boundaries_between_sequences() {
    let mut stream = StreamState::new();
    assert!(stream.at_boundary());

    for (bytes, boundary) in [
        (&b"plain text"[..], true),
        (b"\x1b", false),
        (b"[3", false),
        (b"1m", true),
        (b"\x1b]0;a title", false),
        (b"\x07", true),
        (b"\x1b]2;another\x1b", false),
        (b"\\", true),
        (b"\xe2\xa0", false),
        (b"\x8b", true),
        (b"\x1bP1$q", false),
        (b"m\x1b\\", true),
        (b"\x1b(", false),
        (b"B", true),
    ] {
        stream.scan(bytes);
        assert_eq!(stream.at_boundary(), boundary, "after {bytes:?}");
    }
}

#[test]
fn stream_state_flags_bytes_that_can_move_lines() {
    for bytes in [
        &b"line\n"[..],
        b"\x0b",
        b"\x0c",
        b"\x1bD",
        b"\x1bE",
        b"\x1bM",
        b"\x1bc",
        b"\x1b[S",
        b"\x1b[2T",
        b"\x1b[3L",
        b"\x1b[M",
        b"\x1b[4@",
        b"\x1b[P",
        b"\x1b[?1049h",
        b"\x1b[?1049l",
        b"\x1b[?25;47h",
        b"\x1b[?1047l",
    ] {
        assert!(
            StreamState::new().scan(bytes),
            "{bytes:?} should be flagged"
        );
    }

    for bytes in [
        &b"text\r"[..],
        b"\x1b[5;10H",
        b"\x1b[1;36m",
        b"\x1b[2K",
        b"\x1b[J",
        b"\x1b[?25l",
        b"\x1b[?2026h",
        b"\x1b[1;20r",
        b"\x1b]0;title with \n inside\x07",
        b"\x1b7\x1b8",
    ] {
        assert!(
            !StreamState::new().scan(bytes),
            "{bytes:?} should not be flagged"
        );
    }
}

#[test]
fn mirror_reports_working_state_changes_from_the_window_title() {
    let mut harness = Harness::new();

    assert_eq!(harness.child(b"\x1b]0;repo\x07"), None);
    assert_eq!(harness.child(SPINNER_TITLE), Some(true));
    assert_eq!(harness.child(SPINNER_TITLE_NEXT_FRAME), None);
    assert!(harness.mirror.busy());
    assert_eq!(harness.child(IDLE_TITLE), Some(false));
    assert_eq!(
        harness.child("\x1b]2;\u{2839} a; title; with semicolons\x07".as_bytes()),
        Some(true)
    );
    assert_eq!(harness.child(b"\x1b]0;plain; again\x07"), Some(false));
}

#[test]
fn title_split_across_reads_is_detected_once_complete() {
    let mut harness = Harness::new();
    let (head, tail) = SPINNER_TITLE.split_at(6);

    assert_eq!(harness.child(head), None);
    assert_eq!(harness.child(tail), Some(true));
}

#[test]
fn main_screen_prompt_prints_the_popup() {
    let mut harness = Harness::new();
    harness.child(b"shell output\r\n");
    let before = harness.written.len();

    harness.show("Take a sip.", Duration::ZERO);

    assert_eq!(
        &harness.written[before..],
        render_prompt_line("Take a sip.", PromptColor::Plain).as_bytes()
    );
    assert!(!harness.mirror.overlay_visible());
}

#[test]
fn main_screen_prompt_waits_until_the_child_finishes_a_sequence() {
    let mut harness = Harness::new();
    harness.child(b"\x1b]0;half a ti");
    let before = harness.written.len();

    harness.show("Take a sip.", Duration::ZERO);
    assert_eq!(
        harness.written.len(),
        before,
        "nothing may be written mid-sequence"
    );

    harness.child(b"tle\x07after\r\n");
    let popup = render_prompt_line("Take a sip.", PromptColor::Plain);
    let expected = [&b"tle\x07after\r\n"[..], popup.as_bytes()].concat();
    assert_eq!(&harness.written[before..], &expected[..]);
}

#[test]
fn alternate_screen_prompt_draws_a_corner_box_and_erases_it_without_a_trace() {
    let mut harness = Harness::new();
    codex_like_frame(&mut harness);
    let box_col = short_prompt_box_col(COLS);

    harness.show("Sip.", Duration::from_secs(1));

    assert!(harness.mirror.overlay_visible());
    assert_eq!(
        &harness.real_row(0)[usize::from(box_col)..],
        "+------------+"
    );
    assert_eq!(
        &harness.real_row(1)[usize::from(box_col)..],
        "| drunkcodex |"
    );
    assert_eq!(
        &harness.real_row(2)[usize::from(box_col)..],
        "| Sip.       |"
    );
    assert_eq!(
        &harness.real_row(3)[usize::from(box_col)..],
        "+------------+"
    );
    harness.assert_matches_child_outside_box(box_col);

    harness.tick(Duration::from_secs(1) + OVERLAY_VISIBLE_FOR - Duration::from_millis(1));
    assert!(
        harness.mirror.overlay_visible(),
        "still inside its display time"
    );

    harness.tick(Duration::from_secs(1) + OVERLAY_VISIBLE_FOR);
    assert!(!harness.mirror.overlay_visible());
    harness.assert_matches_child();
}

#[test]
fn corner_box_is_redrawn_when_the_child_draws_over_it() {
    let mut harness = Harness::new();
    codex_like_frame(&mut harness);
    let box_col = short_prompt_box_col(COLS);
    harness.show("Sip.", Duration::ZERO);

    harness.child(b"\x1b[?2026h\x1b[2;60H\x1b[33mCHILD DRAWS ACROSS THE BOX\x1b[m\x1b[?2026l");

    // The box covers its own columns; the one-column margin at the right edge
    // keeps showing what the child drew there.
    assert_eq!(
        &harness.real_row(1)[usize::from(box_col)..usize::from(box_col) + 14],
        "| drunkcodex |"
    );
    assert!(
        harness
            .real_row(1)
            .starts_with(&row_text(&harness.child_only, 1)[..usize::from(box_col) - 1])
    );
    harness.assert_matches_child_outside_box(box_col);

    harness.finish();
    harness.assert_matches_child();
    assert!(row_text(&harness.real, 1).contains("CHILD DRAWS ACROSS"));
}

#[test]
fn corner_box_is_erased_before_output_that_scrolls() {
    let mut harness = Harness::new();
    codex_like_frame(&mut harness);
    let box_col = short_prompt_box_col(COLS);
    harness.show("Sip.", Duration::ZERO);

    for chunk in [
        &b"\x1b[24;1H\nnew bottom line"[..],
        b"\x1b[2;20r\x1b[20;1H\n\n\x1b[r",
        b"\x1b[1;1H\x1b[2L",
        b"\x1b[3;1H\x1b[M",
        b"\x1b[1;70H\x1b[5P",
        b"\x1b[24;75Hwraps past the corner",
    ] {
        harness.child(chunk);
        assert!(harness.mirror.overlay_visible());
        assert_eq!(
            &harness.real_row(1)[usize::from(box_col)..],
            "| drunkcodex |"
        );
        harness.assert_matches_child_outside_box(box_col);
    }

    harness.finish();
    harness.assert_matches_child();
}

#[test]
fn corner_box_is_never_written_inside_a_child_sequence() {
    let mut harness = Harness::new();
    codex_like_frame(&mut harness);
    let box_col = short_prompt_box_col(COLS);
    harness.show("Sip.", Duration::ZERO);

    harness.child(b"\x1b[5;1");
    assert!(
        !harness.mirror.overlay_visible(),
        "erased before a chunk that ends mid-sequence"
    );
    assert!(harness.written.ends_with(b"\x1b[5;1"));

    harness.child(b"0HTEXT");
    assert!(
        harness
            .written
            .windows(b"\x1b[5;10HTEXT".len())
            .any(|window| window == b"\x1b[5;10HTEXT"),
        "the child's sequence must reach the terminal unbroken"
    );
    assert!(harness.mirror.overlay_visible());
    harness.assert_matches_child_outside_box(box_col);

    harness.finish();
    harness.assert_matches_child();
}

#[test]
fn leaving_the_alternate_screen_takes_the_corner_box_with_it() {
    let mut harness = Harness::new();
    harness.child(b"shell prompt$ \r\n");
    codex_like_frame(&mut harness);
    harness.show("Sip.", Duration::ZERO);

    harness.child(b"\x1b[?1049lagent exited\r\n");

    assert!(!harness.mirror.overlay_visible());
    assert!(!harness.real.screen().contents().contains("drunkcodex"));
    harness.assert_matches_child();

    harness.tick(OVERLAY_VISIBLE_FOR);
    harness.finish();
    harness.assert_matches_child();
}

#[test]
fn a_new_prompt_replaces_the_box_and_wide_characters_under_it_come_back() {
    let mut harness = Harness::new();
    codex_like_frame(&mut harness);
    let long = "A much longer prompt that makes the box wider than before.";
    let long_box_col = box_col(long, COLS);
    // A wide character whose right half sits under the long box's left border
    // (0-based column long_box_col - 1 is 1-based column long_box_col).
    harness.child(format!("\x1b[2;{long_box_col}H\u{6f22}").as_bytes());
    assert!(
        harness
            .child_only
            .screen()
            .cell(1, long_box_col - 1)
            .unwrap()
            .is_wide()
    );

    harness.show("Sip.", Duration::ZERO);
    harness.show(long, Duration::from_secs(1));

    assert!(harness.real_row(2).contains(long));
    harness.assert_matches_child_outside_box(long_box_col);

    harness.finish();
    harness.assert_matches_child();
}

#[test]
fn long_prompts_are_cut_to_fit_the_screen() {
    let mut harness = Harness::new();
    codex_like_frame(&mut harness);

    harness.show(&"word ".repeat(40), Duration::ZERO);

    let row = harness.real_row(2);
    assert!(row.ends_with("... |"), "{row:?}");
    assert_eq!(row.chars().count(), usize::from(COLS) - 1);
    harness.finish();
    harness.assert_matches_child();
}

#[test]
fn corner_box_follows_a_resize() {
    let mut harness = Harness::new();
    codex_like_frame(&mut harness);
    harness.show("Sip.", Duration::ZERO);

    harness.mirror.resize(30, 100);
    harness
        .real
        .set_size(NonZeroU16::new(30).unwrap(), NonZeroU16::new(100).unwrap());
    harness
        .child_only
        .set_size(NonZeroU16::new(30).unwrap(), NonZeroU16::new(100).unwrap());
    // Programs redraw everything after a resize.
    harness.child(b"\x1b[H\x1b[2J\x1b[1;1Hredrawn at 100 columns");

    let box_col = short_prompt_box_col(100);
    assert_eq!(
        &harness.real_row(1)[usize::from(box_col)..],
        "| drunkcodex |"
    );
    harness.finish();
    harness.assert_matches_child();
}

#[test]
fn tiny_screens_get_no_corner_box() {
    let mut harness = Harness {
        mirror: ScreenMirror::new(5, 40),
        real: terminal(5, 40),
        child_only: terminal(5, 40),
        written: Vec::new(),
        start: Instant::now(),
    };
    harness.child(ENTER_ALT_SCREEN);
    harness.show("Sip.", Duration::ZERO);

    assert!(!harness.mirror.overlay_visible());
    harness.assert_matches_child();
}

/// A small deterministic generator, so the randomized test is reproducible.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }

    fn below(&mut self, limit: u64) -> u64 {
        self.next() % limit
    }
}

fn random_frame(rng: &mut Lcg) -> Vec<u8> {
    const WORDS: [&str; 8] = [
        "Working",
        "\u{2500}\u{2500}\u{2500}",
        "\u{280b}",
        "\u{6f22}\u{5b57}",
        "esc to interrupt",
        "src/lib.rs",
        "\u{2022}",
        "ok",
    ];
    let mut frame = b"\x1b[?2026h".to_vec();
    for _ in 0..rng.below(6) + 1 {
        let row = rng.below(u64::from(ROWS)) + 1;
        let col = rng.below(u64::from(COLS)) + 1;
        frame.extend_from_slice(format!("\x1b[{row};{col}H").as_bytes());
        match rng.below(4) {
            0 => frame.extend_from_slice(b"\x1b[1;36m"),
            1 => frame.extend_from_slice(b"\x1b[48;5;236m"),
            2 => frame.extend_from_slice(b"\x1b[m"),
            _ => {}
        }
        for _ in 0..rng.below(4) + 1 {
            frame.extend_from_slice(WORDS[rng.below(WORDS.len() as u64) as usize].as_bytes());
            frame.push(b' ');
        }
        match rng.below(12) {
            0 => frame.extend_from_slice(b"\x1b[K"),
            1 => frame.extend_from_slice(b"\x1b[24;1H\n"),
            2 => frame.extend_from_slice(b"\x1b[2;18r\x1b[18;1H\n\x1b[r"),
            3 => frame.extend_from_slice(b"\x1b[2L"),
            4 => frame.extend_from_slice(b"\x1b[M"),
            5 => frame.extend_from_slice(b"\x1b[3P"),
            6 => frame.extend_from_slice(SPINNER_TITLE),
            7 => frame.extend_from_slice(IDLE_TITLE),
            8 => frame.extend_from_slice(b"\x1b[?25l"),
            9 => frame.extend_from_slice(b"\x1b[?25h"),
            _ => {}
        }
    }
    frame.extend_from_slice(b"\x1b[?2026l");
    frame
}

#[test]
fn randomized_full_screen_session_leaves_no_trace() {
    for seed in [1_u64, 7, 42, 2026] {
        let mut rng = Lcg(seed);
        let mut harness = Harness::new();
        codex_like_frame(&mut harness);
        let mut stream = Vec::new();
        for _ in 0..250 {
            stream.extend(random_frame(&mut rng));
        }

        let mut at = Duration::ZERO;
        let mut offset = 0;
        let mut shown_col = 0;
        let mut boxes_seen = 0;
        let mut step = 0_u32;
        while offset < stream.len() {
            step += 1;
            let len = (rng.below(48) + 1) as usize;
            let end = (offset + len).min(stream.len());
            harness.child(&stream[offset..end]);
            offset = end;

            at += Duration::from_millis(rng.below(400));
            let prompt = match rng.below(30) {
                0 => Some("Sip."),
                1 => Some("A longer prompt for variety."),
                _ => None,
            };
            if let Some(prompt) = prompt {
                harness.show(prompt, at);
                shown_col = box_col(prompt, COLS);
            }
            harness.tick(at);

            if harness.mirror.overlay_visible() {
                boxes_seen += 1;
            }
            if step % 4 != 0 && prompt.is_none() {
                continue;
            }

            if harness.mirror.overlay_visible() {
                let label_row = harness
                    .real
                    .screen()
                    .contents_between(1, shown_col, 1, COLS);
                assert!(
                    label_row.starts_with("| drunkcodex"),
                    "seed {seed}: {label_row:?}"
                );
                harness.assert_matches_child_outside_box(shown_col);
            } else {
                harness.assert_matches_child();
            }
        }

        assert!(
            boxes_seen > 50,
            "seed {seed}: the box should be visible for much of the run"
        );
        harness.finish();
        harness.assert_matches_child();
    }
}

#[test]
fn randomized_tail_check_is_meaningful() {
    // Guards the randomized test: a box drawn and never erased must be caught.
    let mut harness = Harness::new();
    codex_like_frame(&mut harness);
    harness.show("Sip.", Duration::ZERO);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        harness.assert_matches_child()
    }));
    assert!(result.is_err());
}
