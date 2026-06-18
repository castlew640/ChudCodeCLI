use std::ffi::{OsStr, OsString};
use std::fmt;
use std::io::{self, Read, Write};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::Result;

use crate::cli::LaunchSpec;
use crate::prompt::PromptConfig;
use crate::signals::SignalState;
use crate::silence::{SilenceConfig, SilenceHandle, SilenceSession};
use crate::terminal::{
    OutputActivityHook, RelayOptions, TerminalMode, choose_terminal_mode, current_terminal_handles,
    run_pty_relay,
};

#[cfg(windows)]
const WINDOWS_CHILD_HELPER_ARG: &str = "__drunkcodex-run-child";
#[cfg(windows)]
const WINDOWS_JOB_READY_ENV: &str = "DRUNKCODEX_WINDOWS_JOB_READY_FILE";

const CHILD_POLL_INTERVAL: Duration = Duration::from_millis(25);
const CHILD_TERMINATION_GRACE: Duration = Duration::from_secs(2);
const WRAPPER_TERMINATION_EXIT_CODE: i32 = 130;

#[derive(Debug)]
pub enum LaunchError {
    NotFound {
        program: OsString,
        source: which::Error,
    },
    Spawn {
        program: OsString,
        source: anyhow::Error,
    },
    Wait {
        program: OsString,
        source: anyhow::Error,
    },
    Terminate {
        program: OsString,
        source: anyhow::Error,
    },
}

impl fmt::Display for LaunchError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound { program, source } => write_launch_error(formatter, program, source),
            Self::Spawn { program, source } => write_launch_error(formatter, program, source),
            Self::Wait { program, source } => {
                let program = program.to_string_lossy();
                write!(
                    formatter,
                    "DrunkCodex lost track of `{program}` while waiting for it to exit: {source}"
                )
            }
            Self::Terminate { program, source } => {
                let program = program.to_string_lossy();
                write!(
                    formatter,
                    "DrunkCodex could not cleanly terminate `{program}` after receiving termination intent: {source}"
                )
            }
        }
    }
}

impl std::error::Error for LaunchError {}

#[derive(Debug)]
pub enum RunStatus {
    Child(ChildExitStatus),
    WrapperTerminatedChild {
        child_status: Option<ChildExitStatus>,
    },
}

impl RunStatus {
    pub fn code(&self) -> i32 {
        match self {
            Self::Child(status) => status.code(),
            Self::WrapperTerminatedChild { child_status } => {
                eprintln!("DrunkCodex received termination intent; cleaned up child process.");

                if let Some(status) = child_status {
                    let code = status.code();
                    if code != 0 {
                        return code;
                    }
                }

                WRAPPER_TERMINATION_EXIT_CODE
            }
        }
    }
}

#[derive(Debug)]
pub enum ChildExitStatus {
    Process(ExitStatus),
    Pty(portable_pty::ExitStatus),
}

impl ChildExitStatus {
    fn code(&self) -> i32 {
        match self {
            Self::Process(status) => status_to_code(status),
            Self::Pty(status) => pty_status_to_code(status),
        }
    }
}

pub fn run_child(spec: &LaunchSpec) -> Result<ExitStatus, LaunchError> {
    match run_child_fallback_with_signal_cleanup(spec, &SignalState::new())? {
        RunStatus::Child(ChildExitStatus::Process(status)) => Ok(status),
        RunStatus::WrapperTerminatedChild {
            child_status: Some(ChildExitStatus::Process(status)),
        } => Ok(status),
        RunStatus::Child(ChildExitStatus::Pty(_))
        | RunStatus::WrapperTerminatedChild {
            child_status: Some(ChildExitStatus::Pty(_)),
        } => Err(LaunchError::Wait {
            program: spec.program.clone(),
            source: anyhow::anyhow!("fallback child unexpectedly returned a PTY status"),
        }),
        RunStatus::WrapperTerminatedChild { child_status: None } => Err(LaunchError::Terminate {
            program: spec.program.clone(),
            source: anyhow::anyhow!("child did not report an exit status after cleanup"),
        }),
    }
}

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

pub fn run_child_fallback_with_signal_cleanup(
    spec: &LaunchSpec,
    signals: &SignalState,
) -> Result<RunStatus, LaunchError> {
    run_child_fallback_with_options(spec, signals, FallbackRelayOptions::default())
}

#[derive(Clone, Default)]
struct FallbackRelayOptions {
    output_activity_hook: Option<OutputActivityHook>,
    silence_config: Option<SilenceConfig>,
}

fn run_child_fallback_with_options(
    spec: &LaunchSpec,
    signals: &SignalState,
    options: FallbackRelayOptions,
) -> Result<RunStatus, LaunchError> {
    #[cfg(windows)]
    {
        let _ = options;
        return run_child_with_windows_job_cleanup(spec, signals);
    }

    #[cfg(not(windows))]
    {
        let silence_session = SilenceSession::maybe(options.silence_config, Instant::now());
        let mut child = spawn_observable_fallback_child(spec)?;
        let output_threads = FallbackOutputThreads::spawn(
            &mut child,
            options.output_activity_hook,
            silence_session.handle(),
        );
        let result = wait_for_child_with_signal_cleanup(child, &spec.program, signals);
        let output_result = output_threads.join(&spec.program);

        match (result, output_result) {
            (Err(error), _) => Err(error),
            (Ok(_status), Err(error)) => Err(error),
            (Ok(status), Ok(())) => Ok(status),
        }
    }
}

#[cfg(windows)]
fn spawn_direct_child(spec: &LaunchSpec) -> Result<Child, LaunchError> {
    ensure_program_resolvable(&spec.program)?;

    let child = Command::new(&spec.program)
        .args(&spec.args)
        .spawn()
        .map_err(|source| LaunchError::Spawn {
            program: spec.program.clone(),
            source: anyhow::Error::new(source).context("child spawn failed"),
        })?;

    Ok(child)
}

#[cfg(not(windows))]
fn spawn_observable_fallback_child(spec: &LaunchSpec) -> Result<Child, LaunchError> {
    ensure_program_resolvable(&spec.program)?;

    let child = Command::new(&spec.program)
        .args(&spec.args)
        .stdin(Stdio::inherit())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|source| LaunchError::Spawn {
            program: spec.program.clone(),
            source: anyhow::Error::new(source).context("fallback child spawn failed"),
        })?;

    Ok(child)
}

fn wait_for_child_with_signal_cleanup(
    mut child: Child,
    program: &OsStr,
    signals: &SignalState,
) -> Result<RunStatus, LaunchError> {
    loop {
        if let Some(status) = child.try_wait().map_err(|source| LaunchError::Wait {
            program: program.to_os_string(),
            source: anyhow::Error::new(source).context("child status poll failed"),
        })? {
            return Ok(RunStatus::Child(ChildExitStatus::Process(status)));
        }

        if signals.termination_requested() {
            return cleanup_child_after_signal(&mut child, program);
        }

        thread::sleep(CHILD_POLL_INTERVAL);
    }
}

#[cfg(not(windows))]
struct FallbackOutputThreads {
    stdout: Option<thread::JoinHandle<io::Result<()>>>,
    stderr: Option<thread::JoinHandle<io::Result<()>>>,
}

#[cfg(not(windows))]
impl FallbackOutputThreads {
    fn spawn(
        child: &mut Child,
        output_activity_hook: Option<OutputActivityHook>,
        silence_handle: SilenceHandle,
    ) -> Self {
        let stdout = child.stdout.take().map(|stdout| {
            spawn_fallback_output_thread(
                stdout,
                OutputTarget::Stdout,
                output_activity_hook.clone(),
                silence_handle.clone(),
            )
        });

        let stderr = child.stderr.take().map(|stderr| {
            spawn_fallback_output_thread(
                stderr,
                OutputTarget::Stderr,
                output_activity_hook,
                silence_handle,
            )
        });

        Self { stdout, stderr }
    }

    fn join(self, program: &OsStr) -> Result<(), LaunchError> {
        join_fallback_output_thread(self.stdout, program)?;
        join_fallback_output_thread(self.stderr, program)
    }
}

#[cfg(not(windows))]
#[derive(Clone, Copy)]
enum OutputTarget {
    Stdout,
    Stderr,
}

#[cfg(not(windows))]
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

#[cfg(not(windows))]
fn write_fallback_output(target: OutputTarget, bytes: &[u8]) -> io::Result<()> {
    match target {
        OutputTarget::Stdout => {
            let mut stdout = io::stdout().lock();
            stdout.write_all(bytes)?;
            stdout.flush()
        }
        OutputTarget::Stderr => {
            let mut stderr = io::stderr().lock();
            stderr.write_all(bytes)?;
            stderr.flush()
        }
    }
}

#[cfg(not(windows))]
fn join_fallback_output_thread(
    thread: Option<thread::JoinHandle<io::Result<()>>>,
    program: &OsStr,
) -> Result<(), LaunchError> {
    let Some(thread) = thread else {
        return Ok(());
    };

    match thread.join() {
        Ok(Ok(())) => Ok(()),
        Ok(Err(source)) => Err(LaunchError::Wait {
            program: program.to_os_string(),
            source: anyhow::Error::new(source).context("fallback output relay failed"),
        }),
        Err(_) => Err(LaunchError::Wait {
            program: program.to_os_string(),
            source: anyhow::anyhow!("fallback output relay thread panicked"),
        }),
    }
}

#[cfg(windows)]
pub fn maybe_run_windows_child_helper() -> Option<i32> {
    use std::ffi::OsString;

    let mut args = std::env::args_os();
    let _exe = args.next();

    if args.next().as_deref() != Some(OsStr::new(WINDOWS_CHILD_HELPER_ARG)) {
        return None;
    }

    let Some(program) = args.next() else {
        eprintln!("DrunkCodex internal child helper missing command.");
        return Some(1);
    };

    let Some(ready_file) = std::env::var_os(WINDOWS_JOB_READY_ENV) else {
        eprintln!("DrunkCodex internal child helper missing job-ready handshake.");
        return Some(1);
    };

    if let Err(error) = wait_for_windows_job_ready(std::path::Path::new(&ready_file)) {
        eprintln!("DrunkCodex internal child helper could not start safely: {error}");
        return Some(1);
    }

    let spec = LaunchSpec {
        program,
        args: args.collect::<Vec<OsString>>(),
        mode: crate::cli::WrapperMode::Transparent,
    };

    match spawn_direct_child(&spec).and_then(|mut child| {
        child.wait().map_err(|source| LaunchError::Wait {
            program: spec.program.clone(),
            source: anyhow::Error::new(source).context("child wait failed"),
        })
    }) {
        Ok(status) => Some(status_to_code(&status)),
        Err(error) => {
            eprintln!("{error}");
            Some(1)
        }
    }
}

#[cfg(windows)]
fn run_child_with_windows_job_cleanup(
    spec: &LaunchSpec,
    signals: &SignalState,
) -> Result<RunStatus, LaunchError> {
    let ready_file = windows_job_ready_file();
    let current_exe = std::env::current_exe().map_err(|source| LaunchError::Spawn {
        program: spec.program.clone(),
        source: anyhow::Error::new(source).context("failed to locate current executable"),
    })?;

    let mut child = Command::new(current_exe)
        .arg(WINDOWS_CHILD_HELPER_ARG)
        .arg(&spec.program)
        .args(&spec.args)
        .env(WINDOWS_JOB_READY_ENV, &ready_file)
        .spawn()
        .map_err(|source| LaunchError::Spawn {
            program: spec.program.clone(),
            source: anyhow::Error::new(source).context("failed to spawn Windows child helper"),
        })?;

    let cleanup_job = match attach_child_to_cleanup_job(&child) {
        Ok(job) => job,
        Err(source) => {
            let _ = child.kill();
            let _ = child.wait();
            let _ = std::fs::remove_file(&ready_file);
            return Err(LaunchError::Spawn {
                program: spec.program.clone(),
                source: anyhow::Error::new(source)
                    .context("failed to attach child helper to cleanup job"),
            });
        }
    };

    if let Err(source) = std::fs::write(&ready_file, b"ready") {
        let _ = child.kill();
        let _ = child.wait();
        drop(cleanup_job);
        let _ = std::fs::remove_file(&ready_file);
        return Err(LaunchError::Spawn {
            program: spec.program.clone(),
            source: anyhow::Error::new(source).context("failed to write job-ready handshake"),
        });
    }

    let result = wait_for_child_with_signal_cleanup(child, &spec.program, signals);
    drop(cleanup_job);
    let _ = std::fs::remove_file(&ready_file);
    result
}

#[cfg(windows)]
fn windows_job_ready_file() -> std::path::PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();

    std::env::temp_dir().join(format!(
        "drunkcodex-job-ready-{}-{nanos}.flag",
        std::process::id()
    ))
}

#[cfg(windows)]
fn wait_for_windows_job_ready(path: &std::path::Path) -> io::Result<()> {
    let deadline = Instant::now() + Duration::from_secs(5);

    loop {
        if path.exists() {
            return Ok(());
        }

        if Instant::now() >= deadline {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "timed out waiting for job assignment",
            ));
        }

        thread::sleep(CHILD_POLL_INTERVAL);
    }
}

pub fn status_to_code(status: &ExitStatus) -> i32 {
    if let Some(code) = status.code() {
        return code;
    }

    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;

        if let Some(signal) = status.signal() {
            eprintln!("DrunkCodex child terminated by signal {signal}.");
            return 128 + signal;
        }
    }

    eprintln!("DrunkCodex child terminated without an exit code.");
    1
}

pub(crate) fn ensure_program_resolvable(program: &OsStr) -> Result<(), LaunchError> {
    if should_resolve_on_path(program) {
        which::which(program).map_err(|source| LaunchError::NotFound {
            program: program.to_os_string(),
            source,
        })?;
    }

    Ok(())
}

fn pty_status_to_code(status: &portable_pty::ExitStatus) -> i32 {
    if let Some(signal) = status.signal() {
        eprintln!("DrunkCodex child terminated by {signal}.");
    }

    let code = status.exit_code();
    if code <= i32::MAX as u32 {
        code as i32
    } else {
        eprintln!("DrunkCodex child exited with status {code}, which is too large to return.");
        1
    }
}

fn should_resolve_on_path(program: &OsStr) -> bool {
    let program = program.to_string_lossy();
    !program.contains('/') && !program.contains('\\')
}

fn cleanup_child_after_signal(
    child: &mut Child,
    program: &OsStr,
) -> Result<RunStatus, LaunchError> {
    if let Err(source) = request_child_termination(child) {
        if let Some(status) = child.try_wait().map_err(|source| LaunchError::Wait {
            program: program.to_os_string(),
            source: anyhow::Error::new(source).context("child cleanup status poll failed"),
        })? {
            return Ok(RunStatus::WrapperTerminatedChild {
                child_status: Some(ChildExitStatus::Process(status)),
            });
        }

        return Err(LaunchError::Terminate {
            program: program.to_os_string(),
            source: anyhow::Error::new(source).context("failed to request child termination"),
        });
    }

    if let Some(status) = wait_for_child_exit(child, program, CHILD_TERMINATION_GRACE)? {
        return Ok(RunStatus::WrapperTerminatedChild {
            child_status: Some(ChildExitStatus::Process(status)),
        });
    }

    child.kill().map_err(|source| LaunchError::Terminate {
        program: program.to_os_string(),
        source: anyhow::Error::new(source).context("failed to force-kill child"),
    })?;

    let status = child.wait().map_err(|source| LaunchError::Wait {
        program: program.to_os_string(),
        source: anyhow::Error::new(source).context("child wait failed after force-kill"),
    })?;

    Ok(RunStatus::WrapperTerminatedChild {
        child_status: Some(ChildExitStatus::Process(status)),
    })
}

fn wait_for_child_exit(
    child: &mut Child,
    program: &OsStr,
    timeout: Duration,
) -> Result<Option<ExitStatus>, LaunchError> {
    let deadline = Instant::now() + timeout;

    loop {
        if let Some(status) = child.try_wait().map_err(|source| LaunchError::Wait {
            program: program.to_os_string(),
            source: anyhow::Error::new(source).context("child cleanup status poll failed"),
        })? {
            return Ok(Some(status));
        }

        if Instant::now() >= deadline {
            return Ok(None);
        }

        thread::sleep(CHILD_POLL_INTERVAL);
    }
}

#[cfg(unix)]
fn request_child_termination(child: &mut Child) -> io::Result<()> {
    const SIGTERM: i32 = 15;

    unsafe extern "C" {
        fn kill(pid: i32, sig: i32) -> i32;
    }

    let result = unsafe { kill(child.id() as i32, SIGTERM) };
    if result == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

#[cfg(not(unix))]
fn request_child_termination(child: &mut Child) -> io::Result<()> {
    child.kill()
}

#[cfg(windows)]
fn attach_child_to_cleanup_job(child: &Child) -> io::Result<std::os::windows::io::OwnedHandle> {
    use std::ffi::c_void;
    use std::mem::size_of;
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};

    const JOB_OBJECT_EXTENDED_LIMIT_INFORMATION_CLASS: i32 = 9;
    const JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE: u32 = 0x0000_2000;

    type Handle = *mut c_void;

    #[repr(C)]
    struct JobObjectBasicLimitInformation {
        per_process_user_time_limit: i64,
        per_job_user_time_limit: i64,
        limit_flags: u32,
        minimum_working_set_size: usize,
        maximum_working_set_size: usize,
        active_process_limit: u32,
        affinity: usize,
        priority_class: u32,
        scheduling_class: u32,
    }

    #[repr(C)]
    struct IoCounters {
        read_operation_count: u64,
        write_operation_count: u64,
        other_operation_count: u64,
        read_transfer_count: u64,
        write_transfer_count: u64,
        other_transfer_count: u64,
    }

    #[repr(C)]
    struct JobObjectExtendedLimitInformation {
        basic_limit_information: JobObjectBasicLimitInformation,
        io_info: IoCounters,
        process_memory_limit: usize,
        job_memory_limit: usize,
        peak_process_memory_used: usize,
        peak_job_memory_used: usize,
    }

    unsafe extern "system" {
        fn CreateJobObjectW(job_attributes: *mut c_void, name: *const u16) -> Handle;
        fn SetInformationJobObject(
            job: Handle,
            info_class: i32,
            info: *mut c_void,
            info_length: u32,
        ) -> i32;
        fn AssignProcessToJobObject(job: Handle, process: Handle) -> i32;
    }

    let job = unsafe { CreateJobObjectW(std::ptr::null_mut(), std::ptr::null()) };
    if job.is_null() {
        return Err(io::Error::last_os_error());
    }

    let job = unsafe { OwnedHandle::from_raw_handle(job) };
    let mut limits = JobObjectExtendedLimitInformation {
        basic_limit_information: JobObjectBasicLimitInformation {
            per_process_user_time_limit: 0,
            per_job_user_time_limit: 0,
            limit_flags: JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
            minimum_working_set_size: 0,
            maximum_working_set_size: 0,
            active_process_limit: 0,
            affinity: 0,
            priority_class: 0,
            scheduling_class: 0,
        },
        io_info: IoCounters {
            read_operation_count: 0,
            write_operation_count: 0,
            other_operation_count: 0,
            read_transfer_count: 0,
            write_transfer_count: 0,
            other_transfer_count: 0,
        },
        process_memory_limit: 0,
        job_memory_limit: 0,
        peak_process_memory_used: 0,
        peak_job_memory_used: 0,
    };

    let set_result = unsafe {
        SetInformationJobObject(
            job.as_raw_handle(),
            JOB_OBJECT_EXTENDED_LIMIT_INFORMATION_CLASS,
            &mut limits as *mut _ as *mut c_void,
            size_of::<JobObjectExtendedLimitInformation>() as u32,
        )
    };
    if set_result == 0 {
        return Err(io::Error::last_os_error());
    }

    let assign_result =
        unsafe { AssignProcessToJobObject(job.as_raw_handle(), child.as_raw_handle()) };
    if assign_result == 0 {
        return Err(io::Error::last_os_error());
    }

    Ok(job)
}

fn write_launch_error(
    formatter: &mut fmt::Formatter<'_>,
    program: &OsStr,
    source: &dyn fmt::Display,
) -> fmt::Result {
    let program = program.to_string_lossy();

    write!(
        formatter,
        "\
DrunkCodex could not launch `{program}`: {source}
attempted command: {program}
guidance: check that Codex is installed and that PATH contains the command.
guidance: use the delimiter form `drunkcodex -- {program} ...` when forwarding arguments that look like wrapper flags."
    )
}
