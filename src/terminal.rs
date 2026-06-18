use std::ffi::OsStr;
use std::io::{self, IsTerminal, Read, Write};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use crossterm::terminal as crossterm_terminal;
use portable_pty::{Child, CommandBuilder, MasterPty, PtySize};

use crate::cli::LaunchSpec;
use crate::prompt::{PromptColor, PromptEvent, render_prompt_line};
use crate::runner::{ChildExitStatus, LaunchError, RunStatus, ensure_program_resolvable};
use crate::signals::SignalState;
use crate::silence::{SilenceConfig, SilenceHandle, SilenceSession};

const RELAY_POLL_INTERVAL: Duration = Duration::from_millis(25);
const RELAY_TERMINATION_GRACE: Duration = Duration::from_secs(2);

pub type OutputActivityHook = Arc<dyn Fn(Instant) + Send + Sync + 'static>;

pub struct ParentTerminalWriter<W> {
    inner: W,
    prompt_visible: bool,
}

impl<W> ParentTerminalWriter<W> {
    pub fn new(inner: W) -> Self {
        Self {
            inner,
            prompt_visible: false,
        }
    }

    pub fn into_inner(self) -> W {
        self.inner
    }
}

impl<W: Write> ParentTerminalWriter<W> {
    pub fn write_child_output(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.prompt_visible = false;
        self.inner.write_all(bytes)?;
        self.inner.flush()
    }

    pub fn write_prompt_line(&mut self, event: PromptEvent, color: PromptColor) -> io::Result<()> {
        let line = render_prompt_line(event.prompt, color);
        self.inner.write_all(line.as_bytes())?;
        self.inner.flush()?;
        self.prompt_visible = true;
        Ok(())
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

    pub fn for_test() -> Self {
        Self {
            initial_size: None,
            enable_raw_mode: false,
            forward_stdin: false,
            resize: false,
            output_activity_hook: None,
            silence_config: None,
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
    let silence_session = SilenceSession::maybe(options.silence_config, Instant::now());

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

    let output_thread = spawn_output_thread(
        reader,
        options.output_activity_hook.clone(),
        silence_session.handle(),
    );

    if let Some(writer) = writer {
        spawn_stdin_thread(writer);
    }

    wait_for_pty_child(
        &mut child,
        master.as_ref(),
        initial_size,
        &spec.program,
        signals,
        options.resize,
        output_thread,
    )
}

fn spawn_output_thread(
    mut reader: Box<dyn Read + Send>,
    output_activity_hook: Option<OutputActivityHook>,
    silence_handle: SilenceHandle,
) -> thread::JoinHandle<io::Result<()>> {
    thread::spawn(move || {
        let stdout = io::stdout().lock();
        let mut output = ParentTerminalWriter::new(stdout);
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
                    output.write_child_output(&buffer[..bytes_read])?;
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
) -> Result<RunStatus, LaunchError> {
    loop {
        if let Some(status) = child.try_wait().map_err(|source| LaunchError::Wait {
            program: program.to_os_string(),
            source: anyhow::Error::new(source).context("PTY child status poll failed"),
        })? {
            join_output_thread(output_thread, program)?;
            return Ok(RunStatus::Child(ChildExitStatus::Pty(status)));
        }

        if signals.termination_requested() {
            let status = cleanup_pty_child_after_signal(child, program)?;
            join_output_thread(output_thread, program)?;
            return Ok(status);
        }

        if resize {
            let current_size = current_pty_size();
            if current_size != last_size && master.resize(current_size).is_ok() {
                last_size = current_size;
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
