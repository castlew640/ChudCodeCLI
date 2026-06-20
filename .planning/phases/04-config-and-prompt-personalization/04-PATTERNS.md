# Phase 04: config-and-prompt-personalization - Pattern Map

**Mapped:** 2026-06-20
**Files analyzed:** 15
**Analogs found:** 14 / 15

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|-------------------|------|-----------|----------------|---------------|
| `Cargo.toml` | config | batch | `Cargo.toml` | exact |
| `Cargo.lock` | config | batch | none | generated |
| `src/config.rs` | config | file-I/O + transform | `src/cli.rs`, `src/silence.rs`, `tests/runner.rs` | partial |
| `src/lib.rs` | config | module registration | `src/lib.rs` | exact |
| `src/cli.rs` | config | request-response | `src/cli.rs` | exact |
| `src/main.rs` | controller | request-response | `src/main.rs` | exact |
| `src/prompt.rs` | service | event-driven + transform | `src/prompt.rs` | exact |
| `src/runner.rs` | service | request-response + streaming | `src/runner.rs` | exact |
| `src/terminal.rs` | service | streaming + event-driven | `src/terminal.rs` | exact |
| `README.md` | docs | documentation | `README.md` | exact |
| `tests/config.rs` | test | file-I/O + transform | `tests/runner.rs`, `tests/cli.rs`, `tests/prompt.rs` | role-match |
| `tests/cli.rs` | test | request-response | `tests/cli.rs` | exact |
| `tests/prompt.rs` | test | event-driven + transform | `tests/prompt.rs` | exact |
| `tests/terminal.rs` | test | streaming + event-driven | `tests/terminal.rs` | exact |
| `tests/runner.rs` | test | request-response + file-I/O | `tests/runner.rs` | exact |

## Pattern Assignments

### `Cargo.toml` (config, batch)

**Analog:** `Cargo.toml`

**Dependency block pattern** (lines 12-23):

```toml
[dependencies]
anyhow = "1.0.102"
clap = { version = "4.6.1", features = ["derive"] }
crossterm = "0.29.0"
ctrlc = { version = "3.5.2", features = ["termination"] }
portable-pty = "0.9.0"
which = "8.0.2"

[dev-dependencies]
assert_cmd = "2.2.2"
predicates = "3.1.4"
tempfile = "3.27.0"
```

Add `serde` with `derive`, `toml`, and `directories` under `[dependencies]` after the human package-verification checkpoint required by research. Keep `assert_cmd`, `predicates`, and `tempfile` for tests.

---

### `Cargo.lock` (config, batch)

**Analog:** none.

This is a generated lockfile. Planner should let `cargo add` or `cargo update -p ...` produce it after dependency verification; do not hand-author lock entries.

---

### `src/config.rs` (config, file-I/O + transform)

**Analogs:** `src/silence.rs`, `src/cli.rs`, `src/main.rs`, `tests/runner.rs`

**Imports pattern** (from `src/cli.rs` lines 1-7 and `src/silence.rs` line 2):

```rust
use std::env;
use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context, Result};
```

**Typed config default pattern** (from `src/silence.rs` lines 4-17):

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

Use the same typed-struct-plus-`Default` style for `ResolvedConfig`, scalar runtime settings, and default prompt behavior. File config structs should be partial/optional and merge into complete resolved structs.

**Validation pattern** (from `src/cli.rs` lines 217-227):

```rust
fn parse_positive_usize(value: &str) -> Result<usize, String> {
    let parsed = value
        .parse::<usize>()
        .map_err(|_| "must be a positive integer".to_owned())?;

    if parsed == 0 {
        return Err("must be greater than 0".to_owned());
    }

    Ok(parsed)
}
```

Copy this small, actionable validation style for duration strings, max prompts, color mode, prompt pack names, and append/replace modes.

**Display rendering pattern** (from `src/cli.rs` lines 166-191):

```rust
pub fn render_dry_run(spec: &LaunchSpec, prompt_config: &PromptConfig) -> Result<String> {
    let cwd = env::current_dir().context("failed to read current working directory")?;
    let resolved = resolve_for_display(&spec.program);
    let forwarded_args = render_forwarded_args(&spec.args);
    let prompt_rendering = if prompt_config.enabled { "on" } else { "off" };
    let prompt_color = render_prompt_color(prompt_config.color);
    let max_prompts = render_max_prompts(prompt_config.max_prompts);

    Ok(format!(
        "\
DrunkCodex dry run
attempted command: {command}
resolved executable: {resolved}
forwarded args:{forwarded_args}
cwd: {cwd}
wrapper mode: {mode}
prompt rendering: {prompt_rendering}
prompt color: {prompt_color}
max prompts: {max_prompts}
launch: not executed (--dry-run)
",
```

Use a deterministic `format!` renderer for `--show-config`; keep values-only output by default.

**Error boundary pattern** (from `src/main.rs` lines 12-17):

```rust
let code = match try_main() {
    Ok(code) => code,
    Err(error) => {
        eprintln!("{error}");
        1
    }
};
```

Config validation failures should return contextual errors before child launch. Warnings should be accumulated as strings and printed as one-line `warning: ...` messages before normal launch.

**File test helper pattern** (from `tests/runner.rs` lines 12-20 and 103-125):

```rust
let bin_dir = TempDir::new().unwrap();
let cwd = TempDir::new().unwrap();
write_fake_codex(bin_dir.path(), 37);

Command::cargo_bin("drunkcodex")
    .unwrap()
    .current_dir(cwd.path())
    .env("PATH", prepend_to_path(bin_dir.path()))
    .env("DRUNKCODEX_TEST_TOKEN", "visible-to-child")
```

```rust
let path = dir.join("codex");
fs::write(
    &path,
    format!(
        "\
#!/bin/sh
printf 'argc=%s\\n' \"$#\"
...
"
    ),
)
.unwrap();
```

Use `tempfile::TempDir` and explicit environment overrides for config-path and prompt-file tests.

---

### `src/lib.rs` (config, module registration)

**Analog:** `src/lib.rs`

**Module export pattern** (lines 1-6):

```rust
pub mod cli;
pub mod prompt;
pub mod runner;
pub mod signals;
pub mod silence;
pub mod terminal;
```

Add `pub mod config;` alongside the existing modules so integration tests can exercise resolver behavior directly.

---

### `src/cli.rs` (config, request-response)

**Analog:** `src/cli.rs`

**Clap derive parser pattern** (lines 52-90):

```rust
#[derive(Debug, Parser)]
#[command(
    name = "drunkcodex",
    bin_name = "drunkcodex",
    version,
    about = ABOUT,
    long_about = LONG_ABOUT,
    after_help = AFTER_HELP,
    help_template = "{about-with-newline}\n{usage-heading} {usage}\n\nOptions:\n{options}\nArguments:\n{positionals}{after-help}",
    disable_help_subcommand = true
)]
pub struct Cli {
    /// Print the normalized launch details without starting the child command.
    #[arg(long)]
    pub dry_run: bool,
```

Add Phase 4 flags here, but make CLI output raw override intent instead of final runtime config. Keep help text honest about active behavior.

**Trailing command pattern** (lines 80-90):

```rust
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
```

For `--show-config`, this requirement must become conditional so `drunkcodex --show-config` can exit without a wrapped command. Preserve normal launch and `--dry-run` command requirements.

**Parse/test seam pattern** (lines 119-148):

```rust
pub fn parse_cli() -> Result<ParsedCli, clap::Error> {
    let cli = Cli::parse();
    parsed_from_cli(cli)
}

pub fn parse_cli_from<I, T>(args: I) -> Result<ParsedCli, clap::Error>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    let cli = Cli::try_parse_from(args)?;
    parsed_from_cli(cli)
}
```

Keep this split so tests can parse synthetic argv without spawning the binary.

**Command normalization pattern** (lines 150-164):

```rust
pub fn normalize_command_tail(command_tail: Vec<OsString>) -> Result<LaunchSpec, clap::Error> {
    let mut command_tail = command_tail.into_iter();
    let Some(program) = command_tail.next() else {
        return Err(Cli::command().error(
            ErrorKind::MissingRequiredArgument,
            "missing command to wrap",
        ));
    };

    Ok(LaunchSpec {
        program,
        args: command_tail.collect(),
        mode: WrapperMode::Transparent,
    })
}
```

Reuse this behavior for launch paths; do not parse child args manually.

---

### `src/main.rs` (controller, request-response)

**Analog:** `src/main.rs`

**Entrypoint flow pattern** (lines 23-34):

```rust
fn try_main() -> Result<i32> {
    let parsed = parse_cli()?;

    if parsed.dry_run {
        print!("{}", render_dry_run(&parsed.launch, &parsed.prompt_config)?);
        return Ok(0);
    }

    let signals =
        install_signal_handler().context("failed to install DrunkCodex signal handler")?;
    let status = run_child_with_signal_cleanup(&parsed.launch, &signals, parsed.prompt_config)?;
    Ok(status.code())
}
```

Insert config resolution between raw CLI parse and action dispatch. `--show-config` and `--dry-run` should return before `install_signal_handler()` and before child spawn.

---

### `src/prompt.rs` (service, event-driven + transform)

**Analog:** `src/prompt.rs`

**Built-in prompt style pattern** (lines 6-14):

```rust
pub const BUILT_IN_PROMPTS: [&str; 7] = [
    "Codex is thinking. Take a sip if you feel like it.",
    "Quiet spell detected. Optional sip checkpoint.",
    "No output yet. Tiny victory sip?",
    "The cursor is marinating. Take a sip at your own pace.",
    "Still brewing. Hydrate, sip, or just judge the spinner.",
    "Codex went contemplative. Casual sip moment.",
    "Silence streak continues. Sip-sized intermission.",
];
```

Use this concise, low-pressure tone for `classic`; add `hydration` and `focus` as local arrays. Avoid making every pack alcohol-only.

**Config shape pattern** (lines 22-39):

```rust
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
```

Extend this with an owned catalog or catalog handle. Preserve default interval alignment with `SilenceConfig` unless the resolved config sets repeat timing separately.

**Deterministic catalog pattern to adapt** (lines 49-72):

```rust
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
```

Keep the modulo rotation but change storage from static-only to owned strings, for example `Vec<String>` with `prompt_at(&self) -> Option<&str>`.

**Prompt state machine pattern** (lines 84-134):

```rust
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
```

Do not change reset semantics: output activity resets per-stretch count and prompt index.

**Render boundary pattern** (lines 215-228):

```rust
pub fn render_prompt_line(prompt: &str, color: PromptColor) -> String {
    match color {
        PromptColor::Styled => format!("\r\n\x1b[2m[drunkcodex]\x1b[0m \x1b[36m{prompt}\x1b[0m\r\n"),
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
```

Prompt text is interpolated directly into terminal output, so config and prompt-file inputs must reject or skip control characters before reaching this function.

---

### `src/runner.rs` (service, request-response + streaming)

**Analog:** `src/runner.rs`

**PTY vs fallback prompt boundary** (lines 136-164):

```rust
pub fn run_child_with_signal_cleanup(
    spec: &LaunchSpec,
    signals: &SignalState,
    prompt_config: PromptConfig,
) -> Result<RunStatus, LaunchError> {
    let silence_config = SilenceConfig::default();

    match choose_terminal_mode(current_terminal_handles()) {
        TerminalMode::Pty => {
            let relay_options =
                RelayOptions::for_interactive_terminal().with_silence_config(silence_config);
            let relay_options = if prompt_config.enabled {
                relay_options.with_prompt_config(prompt_config)
            } else {
                relay_options
            };

            run_pty_relay(spec, signals, relay_options)
        }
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

Change the signature to accept resolved silence and prompt config, but preserve the rule: fallback receives silence tracking only and never prompt rendering.

**Fallback output activity pattern** (lines 321-334):

```rust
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
```

Keep output-activity tracking separate from prompt rendering.

---

### `src/terminal.rs` (service, streaming + event-driven)

**Analog:** `src/terminal.rs`

**Serialized parent-terminal writer pattern** (lines 27-51):

```rust
pub struct ParentTerminalWriter<W> {
    inner: W,
}

impl<W: Write> ParentTerminalWriter<W> {
    pub fn write_child_output(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.inner.write_all(bytes)?;
        self.inner.flush()
    }

    pub fn write_prompt_line(&mut self, event: PromptEvent, color: PromptColor) -> io::Result<()> {
        let line = render_prompt_line(event.prompt, color);
        self.inner.write_all(line.as_bytes())?;
        self.inner.flush()
    }
}
```

If `PromptEvent.prompt` changes to owned or borrowed `String`, keep this method as the single writer for prompt bytes.

**Relay options builder pattern** (lines 127-185):

```rust
#[derive(Clone, Default)]
pub struct RelayOptions {
    initial_size: Option<PtySize>,
    enable_raw_mode: bool,
    forward_stdin: bool,
    resize: bool,
    output_activity_hook: Option<OutputActivityHook>,
    silence_config: Option<SilenceConfig>,
    prompt_config: Option<PromptConfig>,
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
            prompt_config: None,
        }
    }
```

Continue using builder methods for optional relay concerns.

**Prompt thread pattern** (lines 59-83):

```rust
let thread = thread::spawn(move || {
    while !stop_requested_for_thread.load(Ordering::SeqCst) {
        if let Some(event) = prompt_handle.tick(Instant::now()) {
            let mut output = output.lock().map_err(|_| {
                io::Error::new(io::ErrorKind::Other, "parent terminal writer lock poisoned")
            })?;
            output.write_prompt_line(event, event.color)?;
        }

        thread::sleep(poll_interval);
    }

    Ok(())
});
```

Prompt rendering remains a PTY-only background thread that writes through the shared parent writer.

---

### `README.md` (docs, documentation)

**Analog:** `README.md`

**Prompt controls docs pattern** (lines 57-99):

```markdown
## Prompt Controls

In interactive PTY mode, DrunkCodex renders conservative silence prompts after a
quiet interval with deterministic built-in rotation. Continued silence repeats at
the same quiet interval. When Codex output activity resumes, output activity
resets prompt state so the next quiet stretch starts fresh.

Implemented prompt controls are `--off`, `--no-color`, `NO_COLOR=1`, and
`--max-prompts`.
```

Update this section from Phase 3 limitations to active config, prompt packs, custom prompts, prompt files, and precedence.

**Dry-run docs pattern** (lines 101-119):

```text
## Dry Run Diagnostics

Use `--dry-run` to inspect the launch contract without starting Codex:

    drunkcodex --dry-run codex --help

The dry run prints:

- attempted command
- resolved executable path, or `<not found on PATH>`
- forwarded arguments as indexed argv entries
```

Add `--show-config` as a separate values-only inspection path. Keep `--dry-run` launch-focused.

**Responsible-consumption note pattern** (lines 211-215):

```markdown
## Responsible Consumption

The drinking-game theme is optional flavor. DrunkCodex does not enforce limits,
track consumption, or decide what you drink. Use non-alcoholic drinks freely, set
your own boundaries, and stop whenever the joke stops being useful.
```

Keep this note after Phase 4 personalization changes.

---

### `tests/config.rs` (test, file-I/O + transform)

**Analogs:** `tests/runner.rs`, `tests/cli.rs`, `tests/prompt.rs`, `tests/silence.rs`

**Temp filesystem pattern** (from `tests/runner.rs` lines 12-20):

```rust
let bin_dir = TempDir::new().unwrap();
let cwd = TempDir::new().unwrap();
write_fake_codex(bin_dir.path(), 37);

Command::cargo_bin("drunkcodex")
    .unwrap()
    .current_dir(cwd.path())
    .env("PATH", prepend_to_path(bin_dir.path()))
```

Use isolated temp dirs for config files and prompt files; do not touch the developer's real platform config.

**Direct parser/assertion pattern** (from `tests/cli.rs` lines 156-167):

```rust
#[test]
fn off_disables_prompt_rendering_for_the_wrapper_run() {
    let parsed = parse_cli_from(["drunkcodex", "--off", "codex"]).unwrap();

    assert!(!parsed.prompt_config.enabled);

    Command::cargo_bin("drunkcodex")
        .unwrap()
        .args(["--off", "--dry-run", "codex"])
        .assert()
        .success()
        .stdout(contains("prompt rendering: off"));
}
```

For resolver tests, prefer direct `resolve_from_parts(...)` style unit tests for precedence and integration tests for binary behavior.

**Pure state test pattern** (from `tests/silence.rs` lines 5-20):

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

Use table-like unit tests for duration parsing and merge precedence.

---

### `tests/cli.rs` (test, request-response)

**Analog:** `tests/cli.rs`

**Binary assertion pattern** (lines 40-52):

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
        .stdout(contains("cwd:"))
        .stdout(contains("wrapper mode: transparent"))
        .stdout(contains("launch: not executed (--dry-run)"));
}
```

Use this for `--show-config`, prompt override display, and dry-run resolved config summaries.

**Help ordering pattern** (lines 88-107):

```rust
let output = Command::cargo_bin("drunkcodex")
    .unwrap()
    .arg("--help")
    .output()
    .unwrap();

assert!(output.status.success());
let help = String::from_utf8(output.stdout).unwrap();

let off = help.find("--off").unwrap();
let no_color = help.find("--no-color").unwrap();
let max_prompts = help.find("--max-prompts <COUNT>").unwrap();
let command = help.find("Arguments:").unwrap();

assert!(off < command);
```

Extend this to ensure Phase 4 wrapper flags appear before `Arguments:`.

**Invalid input pattern** (lines 206-215):

```rust
#[test]
fn invalid_max_prompts_fail_before_launch() {
    for value in ["0", "-1", "not-a-number"] {
        Command::cargo_bin("drunkcodex")
            .unwrap()
            .args(["--max-prompts", value, "--dry-run", "codex"])
            .assert()
            .failure()
            .stderr(contains("invalid value"));
    }
}
```

Use this shape for bad durations, colors, pack names, prompt merge modes, and invalid inline prompts.

---

### `tests/prompt.rs` (test, event-driven + transform)

**Analog:** `tests/prompt.rs`

**Cadence and deterministic event pattern** (lines 9-29):

```rust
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
```

Preserve cadence semantics while adding custom catalogs.

**Prompt safety copy tests** (lines 91-108):

```rust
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
```

Adapt for each built-in pack and for custom prompt validation.

**Catalog rotation pattern** (lines 110-122):

```rust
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
```

Change expected type from `&'static str` to `&str` or `String` as needed after owned catalogs.

---

### `tests/terminal.rs` (test, streaming + event-driven)

**Analog:** `tests/terminal.rs`

**Terminal mode safety pattern** (lines 20-43):

```rust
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
```

Keep fallback prompt-free regardless of resolved prompt configuration.

**Writer safety pattern** (lines 55-98):

```rust
#[test]
fn parent_terminal_writer_writes_prompt_to_parent_output() {
    let mut writer = ParentTerminalWriter::new(Vec::new());

    writer
        .write_prompt_line(
            PromptEvent {
                prompt: "Optional sip checkpoint.",
                prompt_index: 0,
                sequence_number: 1,
                color: PromptColor::Plain,
            },
            PromptColor::Plain,
        )
        .unwrap();

    let output = String::from_utf8(writer.into_inner()).unwrap();
    assert!(output.contains("[drunkcodex] Optional sip checkpoint."));
    assert!(output.starts_with("\r\n"));
    assert!(output.ends_with("\r\n"));
}
```

Update for owned prompt events while retaining CRLF framing checks and no-escape checks for plain mode.

**Prompt thread pattern** (lines 155-181):

```rust
#[test]
fn prompt_thread_writes_prompt_events_through_parent_writer() {
    let bytes = Arc::new(Mutex::new(Vec::new()));
    let writer = Arc::new(Mutex::new(ParentTerminalWriter::new(SharedBufferWriter {
        bytes: Arc::clone(&bytes),
    })));
    let session = PromptSession::maybe(
        Some(PromptConfig {
            enabled: true,
            interval: Duration::ZERO,
            max_prompts: Some(1),
            color: PromptColor::Plain,
        }),
        Instant::now(),
    );
```

Extend if `PromptConfig` gains a catalog field.

---

### `tests/runner.rs` (test, request-response + file-I/O)

**Analog:** `tests/runner.rs`

**Fake child launch pattern** (lines 10-32):

```rust
#[test]
fn fake_codex_receives_argv_cwd_env_and_exit_status_is_preserved() {
    let bin_dir = TempDir::new().unwrap();
    let cwd = TempDir::new().unwrap();
    write_fake_codex(bin_dir.path(), 37);

    Command::cargo_bin("drunkcodex")
        .unwrap()
        .current_dir(cwd.path())
        .env("PATH", prepend_to_path(bin_dir.path()))
        .env("DRUNKCODEX_TEST_TOKEN", "visible-to-child")
        .args(["codex", "-m", "model", "--flag", "value with spaces"])
        .assert()
        .code(37)
        .stdout(contains("argc=4"))
        .stdout(contains("arg0=-m"))
        .stdout(contains("arg1=model"))
```

Use this when proving invalid config exits before launch and does not execute fake Codex.

**Path helper pattern** (lines 94-97):

```rust
fn prepend_to_path(path: &Path) -> OsString {
    let old_path = env::var_os("PATH").unwrap_or_default();
    env::join_paths(std::iter::once(path.to_path_buf()).chain(env::split_paths(&old_path))).unwrap()
}
```

Preserve argv/path forwarding behavior while adding config env vars.

## Shared Patterns

### CLI Parsing And Raw Overrides

**Source:** `src/cli.rs` lines 52-90, 119-148, 150-164
**Apply to:** `src/cli.rs`, `src/config.rs`, `tests/cli.rs`

Keep `clap` as the only argv parser. Add Phase 4 flags to `Cli`, then return raw override fields that the config resolver can merge in the required order: defaults -> config file -> environment variables -> CLI flags.

### Config Validation And Error Messages

**Source:** `src/cli.rs` lines 217-227; `src/main.rs` lines 12-17
**Apply to:** `src/config.rs`, `src/main.rs`, `tests/config.rs`, `tests/cli.rs`

Use small validators returning clear messages. Fatal scalar errors should bubble up through `anyhow`/`clap` and be printed once by `main`.

### Prompt Catalog Rotation

**Source:** `src/prompt.rs` lines 49-72 and 84-134
**Apply to:** `src/prompt.rs`, `src/config.rs`, `tests/prompt.rs`

Keep deterministic modulo rotation and output-activity reset semantics. Only the catalog storage changes from static to owned.

### Terminal Safety Boundary

**Source:** `src/runner.rs` lines 136-164; `src/terminal.rs` lines 27-51, 242-335
**Apply to:** `src/runner.rs`, `src/terminal.rs`, `src/prompt.rs`, `tests/terminal.rs`

Prompt bytes must still be written only through `ParentTerminalWriter` in interactive PTY mode. Fallback/non-TTY paths must remain prompt-free.

### Integration Test Style

**Source:** `tests/cli.rs` lines 40-52, 206-215; `tests/runner.rs` lines 10-32
**Apply to:** all `tests/*.rs`

Use `assert_cmd::Command`, `predicates::str::contains`, and `tempfile::TempDir`. Keep binary-level tests for user-visible output and direct unit tests for resolver and prompt state.

## No Exact Analog Found

| File | Role | Data Flow | Reason |
|------|------|-----------|--------|
| `src/config.rs` | config | file-I/O + transform | No existing TOML/config-path resolver exists. Compose from typed defaults in `src/silence.rs`, parser/display patterns in `src/cli.rs`, and file/env test patterns in `tests/runner.rs`; use research examples for `serde`, `toml::Value`, and `directories::ProjectDirs`. |
| `Cargo.lock` | config | batch | Generated by Cargo after dependency changes; no hand-written source pattern. |

## Metadata

**Analog search scope:** project root, `src/`, `tests/`, `README.md`, phase context/research artifacts
**Files scanned:** 17
**Pattern extraction date:** 2026-06-20
**Project skills:** none found in `.codex/skills/` or `.agents/skills/`
