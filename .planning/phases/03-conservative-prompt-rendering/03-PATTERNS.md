# Phase 03: Conservative Prompt Rendering - Pattern Map

**Mapped:** 2026-06-18
**Files analyzed:** 10
**Analogs found:** 10 / 10

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|-------------------|------|-----------|----------------|---------------|
| `src/prompt.rs` | service/state utility | event-driven | `src/silence.rs` | role-match |
| `src/silence.rs` | service/state utility | event-driven | `src/silence.rs` | exact |
| `src/terminal.rs` | IO relay/service | streaming | `src/terminal.rs` | exact |
| `src/runner.rs` | runtime coordinator | request-response + streaming | `src/runner.rs` | exact |
| `src/cli.rs` | CLI config/parser | request-response | `src/cli.rs` | exact |
| `src/main.rs` | process entrypoint | request-response | `src/main.rs` | exact |
| `src/lib.rs` | module config | transform | `src/lib.rs` | exact |
| `tests/prompt.rs` | test | event-driven + transform | `tests/silence.rs` | role-match |
| `tests/terminal.rs` | test | streaming | `tests/terminal.rs` | exact |
| `tests/cli.rs` | test | request-response | `tests/cli.rs` | exact |

## Pattern Assignments

### `src/prompt.rs` (service/state utility, event-driven)

**Analog:** `src/silence.rs`

**Imports pattern** (lines 1-2):
```rust
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
```

Use `Duration` and `Instant` directly for fake-time-friendly cadence. Only add `Arc<Mutex<_>>` if the prompt session needs a cross-thread handle like `SilenceHandle`; keep catalog/rotation pure and synchronous.

**Config/default pattern** (lines 4-17):
```rust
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
```

Copy this shape for `PromptConfig`: small public fields, `Debug + Clone + Copy + PartialEq + Eq` where possible, and a `Default` impl that encodes built-in behavior. Phase 3 should not add config-file loading.

**Core event-state pattern** (lines 36-87):
```rust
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
```

Adapt this into a pure `PromptSession`/`PromptCadence` that has `record_output_activity(now)` reset the per-stretch prompt count, next deadline, and rotation index. Unlike `SilenceTracker`, prompt cadence should emit repeatedly during continued silence by advancing `next_prompt_at += interval` after each prompt.

**Handle/session pattern** (lines 89-149):
```rust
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
}

pub struct SilenceSession {
    handle: SilenceHandle,
}

impl Drop for SilenceSession {
    fn drop(&mut self) {
        self.stop();
    }
}
```

If prompt timing is driven from a timer thread, copy this optional inactive-handle pattern so `--off` can disable rendering without forcing all callers to branch. Keep poisoned-lock behavior non-panicking, as the existing handle does.

---

### `src/silence.rs` (service/state utility, event-driven)

**Analog:** `src/silence.rs`

**Current event contract** (lines 19-22):
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SilenceEvent {
    QuietStarted,
}
```

Prefer keeping this single-start event intact and layering repeat prompts in `src/prompt.rs`. If the planner intentionally changes this contract, update `tests/silence.rs` because it currently asserts no repeated quiet event without output.

**Output reset pattern** (lines 54-67):
```rust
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
```

Prompt state must reset on this same output-activity boundary. Do not reset on stdin.

**Stop pattern** (lines 84-86, 140-148):
```rust
pub fn stop(&mut self) {
    self.active = false;
}

impl Drop for SilenceSession {
    fn drop(&mut self) {
        self.stop();
    }
}
```

Any prompt timer/session added for Phase 3 should have the same explicit stop plus `Drop` cleanup.

---

### `src/terminal.rs` (IO relay/service, streaming)

**Analog:** `src/terminal.rs`

**Imports pattern** (lines 1-13):
```rust
use std::ffi::OsStr;
use std::io::{self, IsTerminal, Read, Write};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use crossterm::terminal as crossterm_terminal;
use portable_pty::{Child, CommandBuilder, MasterPty, PtySize};

use crate::cli::LaunchSpec;
use crate::runner::{ensure_program_resolvable, ChildExitStatus, LaunchError, RunStatus};
use crate::signals::SignalState;
use crate::silence::{SilenceConfig, SilenceHandle, SilenceSession};
```

Follow this module’s std-first import order and crate-local import grouping. Add prompt types from `crate::prompt` beside the silence imports.

**Options builder pattern** (lines 33-83):
```rust
#[derive(Clone, Default)]
pub struct RelayOptions {
    initial_size: Option<PtySize>,
    enable_raw_mode: bool,
    forward_stdin: bool,
    resize: bool,
    output_activity_hook: Option<OutputActivityHook>,
    silence_config: Option<SilenceConfig>,
}

impl RelayOptions {
    pub fn for_interactive_terminal() -> Self {
        Self {
            initial_size: None,
            enable_raw_mode: true,
            forward_stdin: true,
            resize: true,
            output_activity_hook: None,
            silence_config: None,
        }
    }

    pub fn with_silence_config(mut self, config: SilenceConfig) -> Self {
        self.silence_config = Some(config);
        self
    }
}
```

Add prompt options through the same builder style, e.g. `prompt_config: Option<PromptConfig>` and `with_prompt_config`. Keep `for_test()` opt-in so tests do not unexpectedly render prompts.

**PTY boundary pattern** (lines 173-187, 197-205):
```rust
let reader = master
    .try_clone_reader()
    .map_err(|source| LaunchError::Spawn {
        program: spec.program.clone(),
        source: source.context("failed to clone PTY reader"),
    })?;

let writer = if options.forward_stdin {
    Some(master.take_writer().map_err(|source| LaunchError::Spawn {
        program: spec.program.clone(),
        source: source.context("failed to open PTY writer"),
    })?)
} else {
    None
};

let output_thread = spawn_output_thread(
    reader,
    options.output_activity_hook.clone(),
    silence_session.handle(),
);

if let Some(writer) = writer {
    spawn_stdin_thread(writer);
}
```

Prompt rendering must never use `master.take_writer()` or the stdin thread. The parent-terminal writer should be passed to the output path and prompt timer path only.

**Current child-output write pattern to replace with shared serialization** (lines 218-244):
```rust
fn spawn_output_thread(
    mut reader: Box<dyn Read + Send>,
    output_activity_hook: Option<OutputActivityHook>,
    silence_handle: SilenceHandle,
) -> thread::JoinHandle<io::Result<()>> {
    thread::spawn(move || {
        let mut stdout = io::stdout().lock();
        let mut buffer = [0_u8; 8192];

        loop {
            match reader.read(&mut buffer) {
                Ok(0) => return Ok(()),
                Ok(bytes_read) => {
                    let now = Instant::now();
                    silence_handle.record_output_activity(now);
                    if let Some(hook) = &output_activity_hook {
                        hook(now);
                    }
                    stdout.write_all(&buffer[..bytes_read])?;
                    stdout.flush()?;
                }
                Err(source) if source.kind() == io::ErrorKind::Interrupted => continue,
                Err(_) => return Ok(()),
            }
        }
    })
}
```

This is the exact Phase 3 interleaving seam. Replace the direct `io::stdout().lock()` with a shared parent-terminal writer/coordinator, and make child output and prompt writes acquire the same mutex.

**Stdin isolation pattern** (lines 246-251):
```rust
fn spawn_stdin_thread(mut writer: Box<dyn Write + Send>) {
    thread::spawn(move || {
        let mut stdin = io::stdin().lock();
        let _ = io::copy(&mut stdin, &mut writer);
    });
}
```

Keep this function prompt-free. It is the only path that should write to the child PTY writer.

**Error handling pattern** (lines 352-367):
```rust
fn join_output_thread(
    output_thread: thread::JoinHandle<io::Result<()>>,
    program: &OsStr,
) -> Result<(), LaunchError> {
    match output_thread.join() {
        Ok(Ok(())) => Ok(()),
        Ok(Err(source)) => Err(LaunchError::Wait {
            program: program.to_os_string(),
            source: anyhow::Error::new(source).context("PTY output relay failed"),
        }),
        Err(_) => Err(LaunchError::Wait {
            program: program.to_os_string(),
            source: anyhow::anyhow!("PTY output relay thread panicked"),
        }),
    }
}
```

Use the same `LaunchError::Wait` wrapping for prompt timer or parent-terminal writer thread failures.

---

### `src/runner.rs` (runtime coordinator, request-response + streaming)

**Analog:** `src/runner.rs`

**Imports pattern** (lines 1-16):
```rust
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::io::{self, Read, Write};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::Result;

use crate::cli::LaunchSpec;
use crate::signals::SignalState;
use crate::silence::{SilenceConfig, SilenceHandle, SilenceSession};
use crate::terminal::{
    choose_terminal_mode, current_terminal_handles, run_pty_relay, OutputActivityHook,
    RelayOptions, TerminalMode,
};
```

Add prompt config imports here only if `run_child_with_signal_cleanup` accepts a prompt options value from `main.rs`.

**Interactive vs fallback routing pattern** (lines 135-156):
```rust
pub fn run_child_with_signal_cleanup(
    spec: &LaunchSpec,
    signals: &SignalState,
) -> Result<RunStatus, LaunchError> {
    let silence_config = SilenceConfig::default();

    match choose_terminal_mode(current_terminal_handles()) {
        TerminalMode::Pty => run_pty_relay(
            spec,
            signals,
            RelayOptions::for_interactive_terminal().with_silence_config(silence_config),
        ),
        TerminalMode::Fallback => run_child_fallback_with_options(
            spec,
            signals,
            FallbackRelayOptions {
                output_activity_hook: None,
                silence_config: Some(silence_config),
            },
        ),
    }
}
```

Wire prompt rendering only into the `TerminalMode::Pty` branch. Keep fallback silence tracking if useful, but do not render prompts in fallback/non-TTY mode.

**Fallback output pattern that should remain prompt-free** (lines 303-348):
```rust
fn spawn_fallback_output_thread<R>(
    mut reader: R,
    target: OutputTarget,
    output_activity_hook: Option<OutputActivityHook>,
    silence_handle: SilenceHandle,
) -> thread::JoinHandle<io::Result<()>>
where
    R: Read + Send + 'static,
{
    thread::spawn(move || {
        let mut buffer = [0_u8; 8192];

        loop {
            match reader.read(&mut buffer) {
                Ok(0) => return Ok(()),
                Ok(bytes_read) => {
                    let now = Instant::now();
                    silence_handle.record_output_activity(now);
                    if let Some(hook) = &output_activity_hook {
                        hook(now);
                    }
                    write_fallback_output(target, &buffer[..bytes_read])?;
                }
                Err(source) if source.kind() == io::ErrorKind::Interrupted => continue,
                Err(source) => return Err(source),
            }
        }
    })
}
```

This is an analog for activity hook behavior, not for prompt rendering. Do not pollute redirected stdout/stderr with prompt text.

---

### `src/cli.rs` (CLI config/parser, request-response)

**Analog:** `src/cli.rs`

**Imports pattern** (lines 1-8):
```rust
use std::env;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{error::ErrorKind, CommandFactory, Parser, ValueHint};
```

Add clap value parsers only if needed for positive `--max-prompts` validation; otherwise keep imports stable.

**Clap field pattern** (lines 36-61):
```rust
#[derive(Debug, Parser)]
#[command(
    name = "drunkcodex",
    bin_name = "drunkcodex",
    version,
    about = ABOUT,
    long_about = LONG_ABOUT,
    after_help = AFTER_HELP,
    disable_help_subcommand = true
)]
pub struct Cli {
    /// Print the normalized launch details without starting the child command.
    #[arg(long)]
    pub dry_run: bool,

    /// Command to launch, followed by arguments to forward unchanged.
    #[arg(
        value_name = "COMMAND",
        required = true,
        trailing_var_arg = true,
        allow_hyphen_values = true,
        num_args = 1..,
        value_hint = ValueHint::CommandWithArguments
    )]
    pub command: Vec<OsString>,
}
```

Add `--off`, `--no-color`, and `--max-prompts` before the trailing command field. Keep `command` trailing and hyphen-tolerant so Codex args still forward unchanged.

**Parsed output pattern** (lines 63-79, 103-109):
```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedCli {
    pub dry_run: bool,
    pub launch: LaunchSpec,
}

fn parsed_from_cli(cli: Cli) -> Result<ParsedCli, clap::Error> {
    let launch = normalize_command_tail(cli.command)?;
    Ok(ParsedCli {
        dry_run: cli.dry_run,
        launch,
    })
}
```

Add a prompt options/config field to `ParsedCli`, populated in `parsed_from_cli`. Keep parsing pure; resolve `NO_COLOR` either here through a small helper or in `main.rs` before runner wiring.

**Dry-run rendering pattern** (lines 127-147):
```rust
pub fn render_dry_run(spec: &LaunchSpec) -> Result<String> {
    let cwd = env::current_dir().context("failed to read current working directory")?;
    let resolved = resolve_for_display(&spec.program);
    let forwarded_args = render_forwarded_args(&spec.args);

    Ok(format!(
        "\
DrunkCodex dry run
attempted command: {command}
resolved executable: {resolved}
forwarded args:{forwarded_args}
cwd: {cwd}
wrapper mode: {mode}
launch: not executed (--dry-run)
",
        command = render_os_arg(&spec.program),
        resolved = resolved.display(),
        cwd = cwd.display(),
        mode = spec.mode,
    ))
}
```

If dry-run should show prompt controls, append concise normalized prompt settings here. Preserve the existing stable multiline string style for CLI tests.

---

### `src/main.rs` (process entrypoint, request-response)

**Analog:** `src/main.rs`

**Entrypoint/error pattern** (lines 1-20):
```rust
use anyhow::{Context, Result};
use drunkcodex::cli::{parse_cli, render_dry_run};
use drunkcodex::runner::run_child_with_signal_cleanup;
use drunkcodex::signals::install_signal_handler;

fn main() {
    let code = match try_main() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("{error}");
            1
        }
    };

    std::process::exit(code);
}
```

Keep user-facing failures as one-line `eprintln!("{error}")` and return `1` for wrapper setup errors.

**Flag routing pattern** (lines 23-34):
```rust
fn try_main() -> Result<i32> {
    let parsed = parse_cli()?;

    if parsed.dry_run {
        print!("{}", render_dry_run(&parsed.launch)?);
        return Ok(0);
    }

    let signals =
        install_signal_handler().context("failed to install DrunkCodex signal handler")?;
    let status = run_child_with_signal_cleanup(&parsed.launch, &signals)?;
    Ok(status.code())
}
```

Resolve prompt/color options before `run_child_with_signal_cleanup`, then pass them into the runner. Do not let prompt flags affect signal installation or child exit-code propagation.

---

### `src/lib.rs` (module config, transform)

**Analog:** `src/lib.rs`

**Module export pattern** (lines 1-5):
```rust
pub mod cli;
pub mod runner;
pub mod signals;
pub mod silence;
pub mod terminal;
```

Add `pub mod prompt;` so `tests/prompt.rs` can import the pure prompt types directly.

---

### `tests/prompt.rs` (test, event-driven + transform)

**Analog:** `tests/silence.rs`

**Fake-time test pattern** (lines 5-20):
```rust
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
```

Use this exact fake-time shape for prompt cadence: assert no prompt at `interval - 1`, first prompt at `interval`, next prompt at `2 * interval`, and so on.

**Reset-on-output test pattern** (lines 22-39):
```rust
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
```

Copy this pattern for per-quiet-stretch max count and rotation reset. After output, max prompt count and prompt index must start over.

**Existing invariant to preserve or intentionally replace** (lines 41-56):
```rust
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
```

Keep this silence test if repeat logic moves to `prompt.rs`. Add separate prompt tests proving repeated prompt events during continued silence.

---

### `tests/terminal.rs` (test, streaming)

**Analog:** `tests/terminal.rs`

**Imports/fixture pattern** (lines 1-16):
```rust
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

use drunkcodex::cli::{LaunchSpec, WrapperMode};
use drunkcodex::runner::RunStatus;
use drunkcodex::signals::SignalState;
use drunkcodex::terminal::{
    choose_terminal_mode, pty_size_from_columns_rows, run_pty_relay, RelayOptions, TerminalHandles,
    TerminalMode,
};
use tempfile::TempDir;
```

Add prompt test imports here only for terminal writer/coordinator coverage. Keep fake command helpers local to this file.

**PTY mode matrix pattern** (lines 18-41):
```rust
#[test]
fn pty_mode_requires_all_standard_handles_to_be_terminals() {
    let cases = [
        (true, true, true, TerminalMode::Pty),
        (false, true, true, TerminalMode::Fallback),
        (true, false, true, TerminalMode::Fallback),
        (true, true, false, TerminalMode::Fallback),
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
```

Extend this style if adding helper decisions around prompt-enabled PTY-only behavior. Prompts should be disabled when mode is fallback.

**PTY relay fixture pattern** (lines 53-80):
```rust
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
```

Use this as the integration style for prompt safety where feasible. Prefer pure writer tests for serialization and a fake PTY test for "prompt bytes never reach child input" if the implementation exposes an injectable writer.

**Executable helper pattern** (lines 82-104):
```rust
#[cfg(unix)]
fn write_pty_fake_codex(dir: &Path, exit_code: i32) {
    write_executable(
        dir.join("codex"),
        format!(
            "\
#!/bin/sh
printf 'pty-output:%s\n' \"$1\"
exit {exit_code}
"
        ),
    );
}
```

Copy the temp executable style for delayed-output manual/automated fixtures. Avoid external dependencies.

---

### `tests/cli.rs` (test, request-response)

**Analog:** `tests/cli.rs`

**Assert_cmd help pattern** (lines 1-20):
```rust
use assert_cmd::Command;
use predicates::str::contains;

#[test]
fn help_shows_phase_two_wrapper_usage() {
    Command::cargo_bin("drunkcodex")
        .unwrap()
        .arg("--help")
        .assert()
        .success()
        .stdout(contains("Wrap Codex in a PTY relay"))
        .stdout(contains("--dry-run"))
        .stdout(contains("--version"));
}
```

Update this test for Phase 3 help text and add assertions for `--off`, `--no-color`, `--max-prompts`, prompt rendering being active, and config/prompt customization remaining future scope.

**Dry-run parser pattern** (lines 37-49):
```rust
#[test]
fn dry_run_reports_normalized_command_args_cwd_and_mode() {
    Command::cargo_bin("drunkcodex")
        .unwrap()
        .args(["--dry-run", "codex", "-m", "model"])
        .assert()
        .success()
        .stdout(contains("DrunkCodex dry run"))
        .stdout(contains("attempted command: \"codex\""))
        .stdout(contains("forwarded args:\narg0=\"-m\"\narg1=\"model\""))
        .stdout(contains("wrapper mode: transparent"))
        .stdout(contains("launch: not executed (--dry-run)"));
}
```

Add CLI tests for valid prompt flags before the command tail, plus invalid `--max-prompts` values. Keep command-forwarding assertions to ensure `codex --flag` is not swallowed by wrapper parsing.

**Output helper pattern** (lines 84-93):
```rust
fn dry_run_output<const N: usize>(args: [&str; N]) -> String {
    let output = Command::cargo_bin("drunkcodex")
        .unwrap()
        .args(args)
        .output()
        .unwrap();

    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}
```

Reuse this helper for comparing direct and `--` delimited forms after adding prompt flags.

---

### `README.md` (documentation, transform)

**Analog:** `src/cli.rs` help text and `tests/cli.rs`

**User-facing wording source** (src/cli.rs lines 11-24):
```rust
const LONG_ABOUT: &str = "\
Wrap Codex in a PTY relay and track quiet output internally.

DrunkCodex is currently a Phase 2 wrapper for launching Codex.

When stdin, stdout, and stderr are terminals, it runs the wrapped command in a
PTY-backed interactive relay. Under redirects or CI-style non-TTY handles, it
uses a conservative fallback relay.
";
```

README updates should match CLI help: Phase 3 prompt rendering is active in interactive PTY mode, `--off` disables prompts for one run, `--no-color` and `NO_COLOR` disable styling, and config/custom prompt packs remain Phase 4.

## Shared Patterns

### Parent-Terminal-Only Rendering

**Source:** `src/terminal.rs`
**Apply to:** `src/terminal.rs`, `src/prompt.rs`, `tests/terminal.rs`

Use PTY reader for child output and PTY writer only for stdin forwarding:
```rust
let reader = master.try_clone_reader()?;
let writer = if options.forward_stdin {
    Some(master.take_writer()?)
} else {
    None
};
```

Prompt bytes must go to a parent-terminal writer, not either of these PTY handles.

### Serialized Output Writes

**Source:** `src/terminal.rs` lines 223-238
**Apply to:** `src/terminal.rs`

Current direct stdout writes:
```rust
let mut stdout = io::stdout().lock();
stdout.write_all(&buffer[..bytes_read])?;
stdout.flush()?;
```

Replace this direct lock with one shared writer/coordinator used by both child-output forwarding and prompt rendering. This is the central non-corruption pattern for Phase 3.

### Deterministic Time Tests

**Source:** `tests/silence.rs`
**Apply to:** `tests/prompt.rs`, `tests/silence.rs`

Use `Instant::now()` once, then test by adding `Duration` offsets. Do not sleep in unit tests.

### Clap Trailing Command Safety

**Source:** `src/cli.rs` lines 51-60
**Apply to:** `src/cli.rs`, `tests/cli.rs`

Keep wrapper flags before the trailing command:
```rust
#[arg(
    value_name = "COMMAND",
    required = true,
    trailing_var_arg = true,
    allow_hyphen_values = true,
    num_args = 1..,
    value_hint = ValueHint::CommandWithArguments
)]
pub command: Vec<OsString>,
```

### Contextual Errors

**Source:** `src/terminal.rs`, `src/runner.rs`, `src/main.rs`
**Apply to:** terminal/prompt thread setup and runner wiring

Wrap IO/thread failures in existing error variants with contextual messages:
```rust
Err(source) => Err(LaunchError::Wait {
    program: program.to_os_string(),
    source: anyhow::Error::new(source).context("PTY output relay failed"),
})
```

## No Analog Found

All Phase 3 source and test files have close analogs in the current codebase.

| File | Role | Data Flow | Reason |
|------|------|-----------|--------|

## Metadata

**Analog search scope:** `src/`, `tests/`, `Cargo.toml`, `README.md`, `.planning/phases/03-conservative-prompt-rendering/03-CONTEXT.md`, `.planning/phases/03-conservative-prompt-rendering/03-RESEARCH.md`
**Files scanned:** 15
**Pattern extraction date:** 2026-06-18
