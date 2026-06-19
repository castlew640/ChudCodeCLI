use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use assert_cmd::Command as AssertCommand;
use predicates::str::contains;
use tempfile::TempDir;

#[test]
fn normal_child_exit_code_mapping_remains_exact() {
    let bin_dir = TempDir::new().unwrap();
    write_exiting_fake_codex(bin_dir.path(), 37);

    AssertCommand::cargo_bin("drunkcodex")
        .unwrap()
        .env("PATH", prepend_to_path(bin_dir.path()))
        .arg("codex")
        .assert()
        .code(37)
        .stderr("");
}

#[cfg(unix)]
#[test]
fn signal_terminated_child_maps_to_128_plus_signal_and_reports_signal() {
    let bin_dir = TempDir::new().unwrap();
    write_signal_terminating_fake_codex(bin_dir.path(), "TERM");

    AssertCommand::cargo_bin("drunkcodex")
        .unwrap()
        .env("PATH", prepend_to_path(bin_dir.path()))
        .arg("codex")
        .assert()
        .code(143)
        .stderr(contains("terminated by signal 15"));
}

#[cfg(unix)]
#[test]
fn terminating_wrapper_cleans_up_sleeping_child_without_orphaning_it() {
    let bin_dir = TempDir::new().unwrap();
    let state_dir = TempDir::new().unwrap();
    let pid_file = state_dir.path().join("fake-codex.pid");
    write_sleeping_fake_codex(bin_dir.path());

    let mut wrapper = std::process::Command::new(env!("CARGO_BIN_EXE_drunkcodex"))
        .env("PATH", prepend_to_path(bin_dir.path()))
        .env("DRUNKCODEX_TEST_PID_FILE", &pid_file)
        .arg("codex")
        .spawn()
        .unwrap();

    let child_pid = wait_for_pid_file(&pid_file);
    assert!(process_is_alive(child_pid));

    send_signal(wrapper.id(), "TERM");
    let wrapper_status = wrapper.wait().unwrap();

    assert!(!wrapper_status.success());
    wait_until_process_exits(child_pid);
    assert!(!process_is_alive(child_pid));
}

#[cfg(windows)]
#[test]
fn terminating_wrapper_cleans_up_sleeping_child_without_orphaning_it() {
    use std::os::windows::process::CommandExt;

    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;

    let bin_dir = TempDir::new().unwrap();
    let state_dir = TempDir::new().unwrap();
    let pid_file = state_dir.path().join("fake-codex.pid");
    write_sleeping_fake_codex(bin_dir.path());

    let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_drunkcodex"));
    command.creation_flags(CREATE_NEW_PROCESS_GROUP);
    let mut wrapper = command
        .env("PATH", prepend_to_path(bin_dir.path()))
        .env("DRUNKCODEX_TEST_PID_FILE", &pid_file)
        .arg("codex")
        .spawn()
        .unwrap();

    let child_pid = wait_for_pid_file(&pid_file);
    assert!(process_is_alive(child_pid));

    terminate_process(wrapper.id());
    let wrapper_status = wrapper.wait().unwrap();

    assert!(!wrapper_status.success());
    wait_until_process_exits(child_pid);
    assert!(!process_is_alive(child_pid));
}

#[cfg(windows)]
#[test]
fn fast_windows_shim_descendant_is_cleaned_after_wrapper_exit() {
    let bin_dir = TempDir::new().unwrap();
    let state_dir = TempDir::new().unwrap();
    let pid_file = state_dir.path().join("fake-codex.pid");
    write_fast_descendant_fake_codex(bin_dir.path());

    let wrapper_status = std::process::Command::new(env!("CARGO_BIN_EXE_drunkcodex"))
        .env("PATH", prepend_to_path(bin_dir.path()))
        .env("DRUNKCODEX_TEST_PID_FILE", &pid_file)
        .arg("codex")
        .status()
        .unwrap();

    let child_pid = wait_for_pid_file(&pid_file);
    assert!(wrapper_status.success());
    wait_until_process_exits(child_pid);
    assert!(!process_is_alive(child_pid));
}

fn prepend_to_path(path: &Path) -> OsString {
    let old_path = env::var_os("PATH").unwrap_or_default();
    env::join_paths(std::iter::once(path.to_path_buf()).chain(env::split_paths(&old_path))).unwrap()
}

#[cfg(unix)]
fn write_exiting_fake_codex(dir: &Path, exit_code: i32) {
    write_executable(
        dir.join("codex"),
        format!(
            "\
#!/bin/sh
exit {exit_code}
"
        ),
    );
}

#[cfg(windows)]
fn write_exiting_fake_codex(dir: &Path, exit_code: i32) {
    fs::write(
        dir.join("codex.cmd"),
        format!(
            "\
@echo off
exit /b {exit_code}
"
        ),
    )
    .unwrap();
}

#[cfg(unix)]
fn write_signal_terminating_fake_codex(dir: &Path, signal: &str) {
    write_executable(
        dir.join("codex"),
        format!(
            "\
#!/bin/sh
kill -{signal} $$
sleep 1
exit 99
"
        ),
    );
}

#[cfg(unix)]
fn write_sleeping_fake_codex(dir: &Path) {
    write_executable(
        dir.join("codex"),
        "\
#!/bin/sh
printf '%s\n' \"$$\" > \"$DRUNKCODEX_TEST_PID_FILE\"
exec sleep 30
"
        .to_owned(),
    );
}

#[cfg(windows)]
fn write_sleeping_fake_codex(dir: &Path) {
    fs::write(
        dir.join("codex.cmd"),
        "\
@echo off
powershell -NoProfile -ExecutionPolicy Bypass -Command \"$p=Start-Process -FilePath ping -ArgumentList '-n','31','127.0.0.1' -WindowStyle Hidden -PassThru; Set-Content -LiteralPath $env:DRUNKCODEX_TEST_PID_FILE -Value $p.Id; $p.WaitForExit()\"
exit /b 0
",
    )
    .unwrap();
}

#[cfg(windows)]
fn write_fast_descendant_fake_codex(dir: &Path) {
    fs::write(
        dir.join("codex.cmd"),
        "\
@echo off
powershell -NoProfile -ExecutionPolicy Bypass -Command \"$p=Start-Process -FilePath ping -ArgumentList '-n','31','127.0.0.1' -WindowStyle Hidden -PassThru; Set-Content -LiteralPath $env:DRUNKCODEX_TEST_PID_FILE -Value $p.Id\"
exit /b 0
",
    )
    .unwrap();
}

#[cfg(unix)]
fn write_executable(path: PathBuf, contents: String) {
    use std::os::unix::fs::PermissionsExt;

    fs::write(&path, contents).unwrap();
    let mut permissions = fs::metadata(&path).unwrap().permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(path, permissions).unwrap();
}

fn wait_for_pid_file(path: &Path) -> u32 {
    let deadline = Instant::now() + Duration::from_secs(5);

    loop {
        if let Ok(contents) = fs::read_to_string(path) {
            if let Ok(pid) = contents.trim().parse() {
                return pid;
            }
        }

        assert!(
            Instant::now() < deadline,
            "timed out waiting for fake codex pid file at {}",
            path.display()
        );
        thread::sleep(Duration::from_millis(25));
    }
}

#[cfg(unix)]
fn send_signal(pid: u32, signal: &str) {
    let status = std::process::Command::new("kill")
        .arg(format!("-{signal}"))
        .arg(pid.to_string())
        .status()
        .unwrap();

    assert!(status.success());
}

#[cfg(unix)]
fn process_is_alive(pid: u32) -> bool {
    std::process::Command::new("kill")
        .arg("-0")
        .arg(pid.to_string())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

#[cfg(windows)]
fn process_is_alive(pid: u32) -> bool {
    use std::ffi::c_void;

    type Handle = *mut c_void;
    const SYNCHRONIZE: u32 = 0x0010_0000;
    const WAIT_TIMEOUT: u32 = 258;

    unsafe extern "system" {
        fn OpenProcess(dwDesiredAccess: u32, bInheritHandle: i32, dwProcessId: u32) -> Handle;
        fn WaitForSingleObject(hHandle: Handle, dwMilliseconds: u32) -> u32;
        fn CloseHandle(hObject: Handle) -> i32;
    }

    let handle = unsafe { OpenProcess(SYNCHRONIZE, 0, pid) };
    if handle.is_null() {
        return false;
    }

    let wait_result = unsafe { WaitForSingleObject(handle, 0) };
    unsafe {
        CloseHandle(handle);
    }

    wait_result == WAIT_TIMEOUT
}

#[cfg(windows)]
fn terminate_process(pid: u32) {
    let status = std::process::Command::new("taskkill")
        .args(["/F", "/PID"])
        .arg(pid.to_string())
        .status()
        .unwrap();

    assert!(status.success());
}

fn wait_until_process_exits(pid: u32) {
    let deadline = Instant::now() + Duration::from_secs(5);

    while process_is_alive(pid) {
        assert!(
            Instant::now() < deadline,
            "fake codex pid {pid} was still alive after wrapper termination"
        );
        thread::sleep(Duration::from_millis(25));
    }
}
