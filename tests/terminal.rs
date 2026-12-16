use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};
use std::time::{Duration, Instant};

use drunkcodex::cli::{LaunchSpec, WrapperMode};
use drunkcodex::prompt::{PromptCatalog, PromptColor, PromptConfig, PromptEvent, PromptSession};
use drunkcodex::runner::RunStatus;
use drunkcodex::signals::SignalState;
use drunkcodex::terminal::{
    ParentTerminalWriter, RelayOptions, TerminalHandles, TerminalMode, choose_terminal_mode,
    join_prompt_thread, pty_size_from_columns_rows, run_pty_relay, spawn_prompt_thread,
};
use tempfile::TempDir;

#[test]
fn pty_mode_requires_all_standard_handles_to_be_terminals() {
    let cases = [
        (true, true, true, TerminalMode::Pty),
        (false, true, true, TerminalMode::Fallback),
        (true, false, true, TerminalMode::Fallback),
        (true, true, false, TerminalMode::Fallback),
        (false, false, true, TerminalMode::Fallback),
        (false, true, false, TerminalMode::Fallback),
        (true, false, false, TerminalMode::Fallback),
        (false, false, false, TerminalMode::Fallback),
    ];

    for (stdin, stdout, stderr, expected) in cases {
        assert_eq!(
            choose_terminal_mode(TerminalHandles {
                stdin,
                stdout,
                stderr,
            }),
            expected
        );
    }
}

#[test]
fn pty_size_uses_columns_rows_and_zero_pixel_dimensions() {
    let size = pty_size_from_columns_rows(120, 40);

    assert_eq!(size.cols, 120);
    assert_eq!(size.rows, 40);
    assert_eq!(size.pixel_width, 0);
    assert_eq!(size.pixel_height, 0);
}

#[test]
fn parent_terminal_writer_writes_prompt_to_parent_output() {
    let mut writer = ParentTerminalWriter::new(Vec::new());

    writer
        .write_prompt_line(
            PromptEvent {
                prompt: "Optional sip checkpoint.".to_owned(),
                prompt_index: 0,
                sequence_number: 1,
                color: PromptColor::Plain,
            },
            PromptColor::Plain,
        )
        .unwrap();

    let output = String::from_utf8(writer.into_inner()).unwrap();
    assert!(output.contains("+--------------------------+"));
    assert!(output.contains("| drunkcodex               |"));
    assert!(output.contains("| Optional sip checkpoint. |"));
    assert!(output.starts_with("\r\n  "));
    assert!(output.ends_with("\r\n"));
}

#[test]
fn parent_terminal_writer_keeps_child_output_readable_after_prompt() {
    let mut writer = ParentTerminalWriter::new(Vec::new());

    writer
        .write_prompt_line(
            PromptEvent {
                prompt: "Optional sip checkpoint.".to_owned(),
                prompt_index: 0,
                sequence_number: 1,
                color: PromptColor::Plain,
            },
            PromptColor::Plain,
        )
        .unwrap();
    writer
        .write_child_output(b"child output resumed\n")
        .unwrap();

    let output = String::from_utf8(writer.into_inner()).unwrap();
    assert!(
        output
            .contains("\r\n  +--------------------------+\r\n  | drunkcodex               |\r\n  | Optional sip checkpoint. |\r\n  +--------------------------+\r\nchild output resumed\n")
    );
}

#[test]
fn parent_terminal_writer_plain_prompt_contains_no_escape_bytes() {
    let mut writer = ParentTerminalWriter::new(Vec::new());

    writer
        .write_prompt_line(
            PromptEvent {
                prompt: "Plain prompt.".to_owned(),
                prompt_index: 0,
                sequence_number: 1,
                color: PromptColor::Plain,
            },
            PromptColor::Plain,
        )
        .unwrap();

    let output = writer.into_inner();
    assert!(!output.contains(&0x1b));
}

#[test]
fn parent_terminal_writer_serializes_prompt_and_child_bytes_through_same_writer() {
    let sink = CountingWriter::default();
    let writes = Arc::clone(&sink.writes);
    let mut writer = ParentTerminalWriter::new(sink);

    writer
        .write_prompt_line(
            PromptEvent {
                prompt: "Same sink.".to_owned(),
                prompt_index: 0,
                sequence_number: 1,
                color: PromptColor::Plain,
            },
            PromptColor::Plain,
        )
        .unwrap();
    writer.write_child_output(b"child\n").unwrap();

    assert_eq!(writes.load(Ordering::SeqCst), 2);
}

#[test]
fn relay_options_accepts_enabled_prompt_config() {
    let config = PromptConfig {
        enabled: true,
        first_after: Duration::from_millis(1),
        repeat_after: Duration::from_millis(1),
        max_prompts: Some(1),
        color: PromptColor::Plain,
        ..PromptConfig::default()
    };

    let _options = RelayOptions::for_test().with_prompt_config(config);
}

#[test]
fn prompt_thread_writes_prompt_events_through_parent_writer() {
    let bytes = Arc::new(Mutex::new(Vec::new()));
    let writer = Arc::new(Mutex::new(ParentTerminalWriter::new(SharedBufferWriter {
        bytes: Arc::clone(&bytes),
    })));
    let session = PromptSession::maybe(
        Some(PromptConfig {
            enabled: true,
            first_after: Duration::ZERO,
            repeat_after: Duration::from_secs(60),
            max_prompts: Some(1),
            color: PromptColor::Plain,
            ..PromptConfig::default()
        }),
        Instant::now(),
    );

    let prompt_thread = spawn_prompt_thread(
        session.handle(),
        Arc::clone(&writer),
        Duration::from_millis(1),
    );
    std::thread::sleep(Duration::from_millis(20));
    session.stop();
    join_prompt_thread(Some(prompt_thread), OsStr::new("codex")).unwrap();

    let output = String::from_utf8(bytes.lock().unwrap().clone()).unwrap();
    assert!(output.contains("| drunkcodex"));
}

#[test]
fn prompt_thread_writes_personalized_prompts_through_parent_writer() {
    let bytes = Arc::new(Mutex::new(Vec::new()));
    let writer = Arc::new(Mutex::new(ParentTerminalWriter::new(SharedBufferWriter {
        bytes: Arc::clone(&bytes),
    })));
    let session = PromptSession::maybe(
        Some(PromptConfig {
            enabled: true,
            first_after: Duration::ZERO,
            repeat_after: Duration::from_secs(60),
            max_prompts: Some(1),
            color: PromptColor::Plain,
            catalog: PromptCatalog::from_prompts(vec!["Custom parent prompt.".to_owned()]),
        }),
        Instant::now(),
    );

    let prompt_thread = spawn_prompt_thread(
        session.handle(),
        Arc::clone(&writer),
        Duration::from_millis(1),
    );
    std::thread::sleep(Duration::from_millis(20));
    session.stop();
    join_prompt_thread(Some(prompt_thread), OsStr::new("codex")).unwrap();

    let output = String::from_utf8(bytes.lock().unwrap().clone()).unwrap();
    assert!(output.contains("| drunkcodex            |"));
    assert!(output.contains("| Custom parent prompt. |"));
    assert!(!output.contains("Codex is thinking"));
}

#[test]
fn prompt_thread_stops_without_late_prompt_output() {
    let bytes = Arc::new(Mutex::new(Vec::new()));
    let writer = Arc::new(Mutex::new(ParentTerminalWriter::new(SharedBufferWriter {
        bytes: Arc::clone(&bytes),
    })));
    let session = PromptSession::maybe(
        Some(PromptConfig {
            enabled: true,
            first_after: Duration::from_secs(60),
            repeat_after: Duration::from_secs(60),
            max_prompts: None,
            color: PromptColor::Plain,
            ..PromptConfig::default()
        }),
        Instant::now(),
    );

    let prompt_thread = spawn_prompt_thread(
        session.handle(),
        Arc::clone(&writer),
        Duration::from_millis(1),
    );
    session.stop();
    join_prompt_thread(Some(prompt_thread), OsStr::new("codex")).unwrap();

    assert!(bytes.lock().unwrap().is_empty());
}

#[test]
fn parent_terminal_writer_reports_working_titles_and_shows_a_corner_box_on_full_screen_programs() {
    let bytes = Arc::new(Mutex::new(Vec::new()));
    let mut writer = ParentTerminalWriter::with_screen_size(
        SharedBufferWriter {
            bytes: Arc::clone(&bytes),
        },
        24,
        80,
    );
    let written_since =
        |mark: usize| String::from_utf8(bytes.lock().unwrap()[mark..].to_vec()).unwrap();

    let busy = writer
        .write_child_output("\x1b[?1049h\x1b[H\x1b]0;\u{280b} Fix the tests | repo\x07".as_bytes())
        .unwrap();
    assert_eq!(busy, Some(true));

    let mark = bytes.lock().unwrap().len();
    let shown_at = Instant::now();
    writer
        .write_prompt_line(
            PromptEvent {
                prompt: "Corner prompt.".to_owned(),
                prompt_index: 0,
                sequence_number: 1,
                color: PromptColor::Plain,
            },
            PromptColor::Plain,
        )
        .unwrap();
    let drawn = written_since(mark);
    // An 18-column box, one column in from the right edge of 80: 1-based column 62.
    assert!(
        drawn.contains("\x1b[2;62H\x1b[m| drunkcodex     |"),
        "{drawn:?}"
    );
    assert!(
        drawn.contains("\x1b[3;62H\x1b[m| Corner prompt. |"),
        "{drawn:?}"
    );
    assert!(
        !drawn.contains("\r\n"),
        "no line breaks: nothing may scroll"
    );

    let busy = writer
        .write_child_output(b"\x1b]0;Fix the tests | repo\x07")
        .unwrap();
    assert_eq!(busy, Some(false));

    let mark = bytes.lock().unwrap().len();
    writer.tick(shown_at + Duration::from_secs(1)).unwrap();
    assert_eq!(written_since(mark), "", "still inside its display time");

    writer
        .tick(shown_at + drunkcodex::screen::OVERLAY_VISIBLE_FOR + Duration::from_secs(1))
        .unwrap();
    let erased = written_since(mark);
    assert!(erased.contains("\x1b[1;62H\x1b[m\x1b[K"), "{erased:?}");
    assert!(!erased.contains("drunkcodex"));

    let mark = bytes.lock().unwrap().len();
    writer.finish().unwrap();
    assert_eq!(written_since(mark), "", "nothing left to erase");
}

#[test]
fn passthrough_writer_relays_child_bytes_exactly_and_never_reports_titles() {
    let mut writer = ParentTerminalWriter::passthrough(Vec::new());
    let bytes = "\x1b[?1049h\x1b]0;\u{280b} busy\x07partial \x1b[3".as_bytes();

    assert_eq!(writer.write_child_output(bytes).unwrap(), None);
    writer.tick(Instant::now()).unwrap();
    writer.finish().unwrap();

    assert_eq!(writer.into_inner(), bytes);
}

#[derive(Default)]
struct CountingWriter {
    writes: Arc<AtomicUsize>,
}

impl std::io::Write for CountingWriter {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.writes.fetch_add(1, Ordering::SeqCst);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

struct SharedBufferWriter {
    bytes: Arc<Mutex<Vec<u8>>>,
}

impl std::io::Write for SharedBufferWriter {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.bytes.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[cfg(unix)]
#[test]
fn pty_relay_copies_child_output_and_preserves_exit_code() {
    let bin_dir = TempDir::new().unwrap();
    write_pty_fake_codex(bin_dir.path(), 29);

    let output_reads = Arc::new(AtomicUsize::new(0));
    let output_reads_for_hook = Arc::clone(&output_reads);

    let status = run_pty_relay(
        &LaunchSpec {
            program: bin_dir.path().join("codex").into_os_string(),
            args: vec![OsString::from("hello")],
            mode: WrapperMode::Transparent,
        },
        &SignalState::new(),
        RelayOptions::for_test()
            .with_initial_size(pty_size_from_columns_rows(80, 24))
            .with_output_activity_hook(move |_| {
                output_reads_for_hook.fetch_add(1, Ordering::SeqCst);
            }),
    )
    .unwrap();

    assert!(matches!(status, RunStatus::Child(_)));
    assert_eq!(status.code(), 29);
    assert!(output_reads.load(Ordering::SeqCst) > 0);
}

#[cfg(unix)]
fn write_pty_fake_codex(dir: &Path, exit_code: i32) {
    write_executable(
        dir.join("codex"),
        format!(
            "\
#!/bin/sh
printf 'pty-output:%s\\n' \"$1\"
exit {exit_code}
"
        ),
    );
}

#[cfg(unix)]
fn write_executable(path: PathBuf, contents: String) {
    use std::os::unix::fs::PermissionsExt;

    fs::write(&path, contents).unwrap();
    let mut permissions = fs::metadata(&path).unwrap().permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(path, permissions).unwrap();
}
