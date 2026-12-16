use std::ffi::OsStr;
use std::io::{self, IsTerminal, Read, Write};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::thread;
use std::time::{Duration, Instant};

use crossterm::terminal as crossterm_terminal;
use portable_pty::{Child, CommandBuilder, MasterPty, PtySize};

use crate::cli::LaunchSpec;
use crate::prompt::{
    PromptColor, PromptConfig, PromptEvent, PromptHandle, PromptSession, render_prompt_line,
};
use crate::runner::{ChildExitStatus, LaunchError, RunStatus, ensure_program_resolvable};
use crate::screen::ScreenMirror;
use crate::signals::SignalState;
use crate::silence::{SilenceConfig, SilenceHandle, SilenceSession};

const RELAY_POLL_INTERVAL: Duration = Duration::from_millis(25);
const RELAY_TERMINATION_GRACE: Duration = Duration::from_secs(2);

pub type OutputActivityHook = Arc<dyn Fn(Instant) + Send + Sync + 'static>;
pub type SharedParentTerminalWriter<W> = Arc<Mutex<ParentTerminalWriter<W>>>;

const DEFAULT_SCREEN_ROWS: u16 = 24;
const DEFAULT_SCREEN_COLS: u16 = 80;

/// The single writer for DrunkCodex's own terminal output. Child output and
/// prompts both go through it, so they never interleave mid-write.
pub struct ParentTerminalWriter<W> {
    inner: W,
    screen: Option<ScreenMirror>,
}

impl<W> ParentTerminalWriter<W> {
    /// A writer that mirrors an 80x24 screen.
    pub fn new(inner: W) -> Self {
        Self::with_screen_size(inner, DEFAULT_SCREEN_ROWS, DEFAULT_SCREEN_COLS)
    }

    /// A writer that mirrors the child's screen, for placing prompts safely.
    pub fn with_screen_size(inner: W, rows: u16, cols: u16) -> Self {
        Self {
            inner,
            screen: Some(ScreenMirror::new(rows, cols)),
        }
    }

    /// A writer that only passes child output through, for prompt-free runs.
    pub fn passthrough(inner: W) -> Self {
        Self {
            inner,
            screen: None,
        }
    }

    pub fn into_inner(self) -> W {
        self.inner
    }
}

impl<W: Write> ParentTerminalWriter<W> {
    /// Writes child output unchanged, plus any prompt drawing that has to
    /// happen around it. Returns the child's new working state if its window
    /// title changed it.
    pub fn write_child_output(&mut self, bytes: &[u8]) -> io::Result<Option<bool>> {
        let Some(screen) = &mut self.screen else {
            self.inner.write_all(bytes)?;
            self.inner.flush()?;
            return Ok(None);
        };

        let mut out = Vec::with_capacity(bytes.len() + 64);
        let busy_change = screen.child_output(bytes, &mut out);
        self.write_out(&out)?;
        Ok(busy_change)
    }

    pub fn write_prompt_line(&mut self, event: PromptEvent, color: PromptColor) -> io::Result<()> {
        let Some(screen) = &mut self.screen else {
            let line = render_prompt_line(&event.prompt, color);
            return self.write_out(line.as_bytes());
        };

        let mut out = Vec::new();
        screen.show_prompt(&event.prompt, color, Instant::now(), &mut out);
        self.write_out(&out)
    }

    /// Removes a corner prompt box that has been shown long enough.
    pub fn tick(&mut self, now: Instant) -> io::Result<()> {
        let Some(screen) = &mut self.screen else {
            return Ok(());
        };

        let mut out = Vec::new();
        screen.tick(now, &mut out);
        self.write_out(&out)
    }

    pub fn resize(&mut self, rows: u16, cols: u16) {
        if let Some(screen) = &mut self.screen {
            screen.resize(rows, cols);
        }
    }

    /// Erases a corner prompt box that is still showing. Called after the
    /// child exits and its output has been relayed.
    pub fn finish(&mut self) -> io::Result<()> {
        let Some(screen) = &mut self.screen else {
            return Ok(());
        };

        let mut out = Vec::new();
        screen.finish(&mut out);
        self.write_out(&out)
    }

    fn write_out(&mut self, bytes: &[u8]) -> io::Result<()> {
        if bytes.is_empty() {
            return Ok(());
        }

        self.inner.write_all(bytes)?;
        self.inner.flush()
    }
}

pub struct PromptThread {
    stop_requested: Arc<AtomicBool>,
    thread: thread::JoinHandle<io::Result<()>>,
}

pub fn spawn_prompt_thread<W>(
    prompt_handle: PromptHandle,
    output: SharedParentTerminalWriter<W>,
    poll_interval: Duration,
) -> PromptThread
where
    W: Write + Send + 'static,
{
    let stop_requested = Arc::new(AtomicBool::new(false));
    let stop_requested_for_thread = Arc::clone(&stop_requested);

    let thread = thread::spawn(move || {
        while !stop_requested_for_thread.load(Ordering::SeqCst) {
            let now = Instant::now();
            let event = prompt_handle.tick(now);
            {
                let mut output = output.lock().map_err(|_| {
                    io::Error::new(io::ErrorKind::Other, "parent terminal writer lock poisoned")
                })?;
                if let Some(event) = event {
                    let color = event.color;
                    output.write_prompt_line(event, color)?;
                }
                output.tick(now)?;
            }

            thread::sleep(poll_interval);
        }

        Ok(())
    });

    PromptThread {
        stop_requested,
        thread,
    }
}

pub fn join_prompt_thread(
    prompt_thread: Option<PromptThread>,
    program: &OsStr,
) -> Result<(), LaunchError> {
    let Some(prompt_thread) = prompt_thread else {
        return Ok(());
    };

    prompt_thread.stop_requested.store(true, Ordering::SeqCst);

    match prompt_thread.thread.join() {
        Ok(Ok(())) => Ok(()),
        Ok(Err(source)) => Err(LaunchError::Wait {
            program: program.to_os_string(),
            source: anyhow::Error::new(source).context("PTY prompt renderer failed"),
        }),
        Err(_) => Err(LaunchError::Wait {
            program: program.to_os_string(),
            source: anyhow::anyhow!("PTY prompt renderer thread panicked"),
        }),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerminalHandles {
    pub stdin: bool,
    pub stdout: bool,
    pub stderr: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalMode {
    Pty,
    Fallback,
}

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

    pub fn for_test() -> Self {
        Self {
            initial_size: None,
            enable_raw_mode: false,
            forward_stdin: false,
            resize: false,
            output_activity_hook: None,
            silence_config: None,
            prompt_config: None,
        }
    }

    pub fn with_initial_size(mut self, size: PtySize) -> Self {
        self.initial_size = Some(size);
        self
    }

    pub fn with_output_activity_hook<F>(mut self, hook: F) -> Self
    where
        F: Fn(Instant) + Send + Sync + 'static,
    {
        self.output_activity_hook = Some(Arc::new(hook));
        self
    }

    pub fn with_silence_config(mut self, config: SilenceConfig) -> Self {
        self.silence_config = Some(config);
        self
    }

    pub fn with_prompt_config(mut self, config: PromptConfig) -> Self {
        self.prompt_config = Some(config);
        self
    }
}

pub struct RawModeGuard {
    enabled: bool,
}

impl RawModeGuard {
    pub fn acquire(enabled: bool) -> io::Result<Self> {
        if enabled {
            crossterm_terminal::enable_raw_mode()?;
        }

        Ok(Self { enabled })
    }
}

impl Drop for RawModeGuard {
    fn drop(&mut self) {
        if self.enabled {
            let _ = crossterm_terminal::disable_raw_mode();
        }
    }
}

pub fn current_terminal_handles() -> TerminalHandles {
    TerminalHandles {
        stdin: io::stdin().is_terminal(),
        stdout: io::stdout().is_terminal(),
        stderr: io::stderr().is_terminal(),
    }
}

pub fn choose_terminal_mode(handles: TerminalHandles) -> TerminalMode {
    if handles.stdin && handles.stdout && handles.stderr {
        TerminalMode::Pty
    } else {
        TerminalMode::Fallback
    }
}

pub fn current_pty_size() -> PtySize {
    crossterm_terminal::size()
        .ok()
        .filter(|(cols, rows)| *cols > 0 && *rows > 0)
        .map(|(cols, rows)| pty_size_from_columns_rows(cols, rows))
        .unwrap_or_else(|| pty_size_from_columns_rows(80, 24))
}

pub fn pty_size_from_columns_rows(cols: u16, rows: u16) -> PtySize {
    PtySize {
        rows,
        cols,
        pixel_width: 0,
        pixel_height: 0,
    }
}

pub fn run_pty_relay(
    spec: &LaunchSpec,
    signals: &SignalState,
    options: RelayOptions,
) -> Result<RunStatus, LaunchError> {
    ensure_program_resolvable(&spec.program)?;
    let start = Instant::now();
    let silence_session = SilenceSession::maybe(options.silence_config, start);
    let prompt_enabled = options
        .prompt_config
        .as_ref()
        .is_some_and(|config| config.enabled);
    let prompt_session = PromptSession::maybe(options.prompt_config.clone(), start);

    let _raw_mode =
        RawModeGuard::acquire(options.enable_raw_mode).map_err(|source| LaunchError::Spawn {
            program: spec.program.clone(),
            source: anyhow::Error::new(source).context("failed to enable terminal raw mode"),
        })?;

    let initial_size = options.initial_size.unwrap_or_else(current_pty_size);
    let pty_system = portable_pty::native_pty_system();
    let pair = pty_system
        .openpty(initial_size)
        .map_err(|source| LaunchError::Spawn {
            program: spec.program.clone(),
            source: source.context("failed to open PTY"),
        })?;

    let portable_pty::PtyPair { master, slave } = pair;
    let mut command = CommandBuilder::new(&spec.program);
    command.args(&spec.args);

    let cwd = std::env::current_dir().map_err(|source| LaunchError::Spawn {
        program: spec.program.clone(),
        source: anyhow::Error::new(source).context("failed to read current working directory"),
    })?;
    command.cwd(cwd.as_os_str());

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

    let mut child = slave
        .spawn_command(command)
        .map_err(|source| LaunchError::Spawn {
            program: spec.program.clone(),
            source: source.context("failed to spawn child in PTY"),
        })?;
    drop(slave);

    let parent_output = Arc::new(Mutex::new(if prompt_enabled {
        ParentTerminalWriter::with_screen_size(io::stdout(), initial_size.rows, initial_size.cols)
    } else {
        ParentTerminalWriter::passthrough(io::stdout())
    }));
    let output_thread = spawn_output_thread(
        reader,
        options.output_activity_hook.clone(),
        silence_session.handle(),
        prompt_session.handle(),
        Arc::clone(&parent_output),
    );
    let prompt_thread = prompt_enabled.then(|| {
        spawn_prompt_thread(
            prompt_session.handle(),
            Arc::clone(&parent_output),
            RELAY_POLL_INTERVAL,
        )
    });

    if let Some(writer) = writer {
        spawn_stdin_thread(writer);
    }

    let status = wait_for_pty_child(
        &mut child,
        master.as_ref(),
        initial_size,
        &spec.program,
        signals,
        options.resize,
        output_thread,
        prompt_thread,
        prompt_session.handle(),
        &parent_output,
    );

    if let Ok(mut output) = parent_output.lock() {
        let _ = output.finish();
    }

    status
}

fn spawn_output_thread(
    mut reader: Box<dyn Read + Send>,
    output_activity_hook: Option<OutputActivityHook>,
    silence_handle: SilenceHandle,
    prompt_handle: PromptHandle,
    output: SharedParentTerminalWriter<io::Stdout>,
) -> thread::JoinHandle<io::Result<()>> {
    thread::spawn(move || {
        let mut buffer = [0_u8; 8192];

        loop {
            match reader.read(&mut buffer) {
                Ok(0) => return Ok(()),
                Ok(bytes_read) => {
                    let now = Instant::now();
                    silence_handle.record_output_activity(now);
                    prompt_handle.record_output_activity(now);
                    if let Some(hook) = &output_activity_hook {
                        hook(now);
                    }
                    let busy_change = output
                        .lock()
                        .map_err(|_| {
                            io::Error::new(
                                io::ErrorKind::Other,
                                "parent terminal writer lock poisoned",
                            )
                        })?
                        .write_child_output(&buffer[..bytes_read])?;
                    if let Some(busy) = busy_change {
                        prompt_handle.record_busy(now, busy);
                    }
                }
                Err(source) if source.kind() == io::ErrorKind::Interrupted => continue,
                Err(_) => return Ok(()),
            }
        }
    })
}

fn spawn_stdin_thread(mut writer: Box<dyn Write + Send>) {
    thread::spawn(move || {
        let mut stdin = io::stdin().lock();
        let _ = io::copy(&mut stdin, &mut writer);
    });
}

fn wait_for_pty_child(
    child: &mut Box<dyn Child + Send + Sync>,
    master: &dyn MasterPty,
    mut last_size: PtySize,
    program: &OsStr,
    signals: &SignalState,
    resize: bool,
    output_thread: thread::JoinHandle<io::Result<()>>,
    prompt_thread: Option<PromptThread>,
    prompt_handle: PromptHandle,
    output: &SharedParentTerminalWriter<io::Stdout>,
) -> Result<RunStatus, LaunchError> {
    let mut prompt_thread = prompt_thread;

    loop {
        if let Some(status) = child.try_wait().map_err(|source| LaunchError::Wait {
            program: program.to_os_string(),
            source: anyhow::Error::new(source).context("PTY child status poll failed"),
        })? {
            prompt_handle.stop();
            join_prompt_thread(prompt_thread.take(), program)?;
            join_output_thread(output_thread, program)?;
            return Ok(RunStatus::Child(ChildExitStatus::Pty(status)));
        }

        if signals.termination_requested() {
            let status = cleanup_pty_child_after_signal(child, program)?;
            prompt_handle.stop();
            join_prompt_thread(prompt_thread.take(), program)?;
            join_output_thread(output_thread, program)?;
            return Ok(status);
        }

        if resize {
            let current_size = current_pty_size();
            if current_size != last_size && master.resize(current_size).is_ok() {
                last_size = current_size;
                if let Ok(mut output) = output.lock() {
                    output.resize(current_size.rows, current_size.cols);
                }
            }
        }

        thread::sleep(RELAY_POLL_INTERVAL);
    }
}

fn cleanup_pty_child_after_signal(
    child: &mut Box<dyn Child + Send + Sync>,
    program: &OsStr,
) -> Result<RunStatus, LaunchError> {
    if let Err(source) = child.kill() {
        if let Some(status) = child.try_wait().map_err(|source| LaunchError::Wait {
            program: program.to_os_string(),
            source: anyhow::Error::new(source).context("PTY child cleanup status poll failed"),
        })? {
            return Ok(RunStatus::WrapperTerminatedChild {
                child_status: Some(ChildExitStatus::Pty(status)),
            });
        }

        return Err(LaunchError::Terminate {
            program: program.to_os_string(),
            source: anyhow::Error::new(source).context("failed to request PTY child termination"),
        });
    }

    if let Some(status) = wait_for_pty_child_exit(child, program, RELAY_TERMINATION_GRACE)? {
        return Ok(RunStatus::WrapperTerminatedChild {
            child_status: Some(ChildExitStatus::Pty(status)),
        });
    }

    child.kill().map_err(|source| LaunchError::Terminate {
        program: program.to_os_string(),
        source: anyhow::Error::new(source).context("failed to force-kill PTY child"),
    })?;

    let status = child.wait().map_err(|source| LaunchError::Wait {
        program: program.to_os_string(),
        source: anyhow::Error::new(source).context("PTY child wait failed after force-kill"),
    })?;

    Ok(RunStatus::WrapperTerminatedChild {
        child_status: Some(ChildExitStatus::Pty(status)),
    })
}

fn wait_for_pty_child_exit(
    child: &mut Box<dyn Child + Send + Sync>,
    program: &OsStr,
    timeout: Duration,
) -> Result<Option<portable_pty::ExitStatus>, LaunchError> {
    let deadline = Instant::now() + timeout;

    loop {
        if let Some(status) = child.try_wait().map_err(|source| LaunchError::Wait {
            program: program.to_os_string(),
            source: anyhow::Error::new(source).context("PTY child cleanup status poll failed"),
        })? {
            return Ok(Some(status));
        }

        if Instant::now() >= deadline {
            return Ok(None);
        }

        thread::sleep(RELAY_POLL_INTERVAL);
    }
}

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
