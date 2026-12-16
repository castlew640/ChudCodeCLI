use std::env;
use std::ffi::OsString;
use std::fs;
use std::io::Read;
use std::path::Path;
use std::thread;

use assert_cmd::Command;
use predicates::prelude::PredicateBooleanExt;
use predicates::str::contains;
use tempfile::TempDir;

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
        .stdout(contains("arg2=--flag"))
        .stdout(contains("arg3=value with spaces"))
        .stdout(contains(format!("cwd={}", cwd.path().display())))
        .stdout(contains("env=visible-to-child"))
        .stderr("");
}

#[cfg(unix)]
#[test]
fn fake_codex_receives_non_utf8_argv_without_lossy_conversion() {
    use std::os::unix::ffi::OsStringExt;

    let bin_dir = TempDir::new().unwrap();
    let state_dir = TempDir::new().unwrap();
    let arg_file = state_dir.path().join("arg.bin");
    write_arg_capturing_fake_codex(bin_dir.path());

    let raw_arg = OsString::from_vec(vec![b'n', b'o', b'n', 0xff, b'u', b't', b'f', b'8']);

    Command::cargo_bin("drunkcodex")
        .unwrap()
        .env("PATH", prepend_to_path(bin_dir.path()))
        .env("DRUNKCODEX_TEST_ARG_FILE", &arg_file)
        .args([OsString::from("codex"), raw_arg])
        .assert()
        .success()
        .stderr("");

    assert_eq!(
        fs::read(arg_file).unwrap(),
        vec![b'n', b'o', b'n', 0xff, b'u', b't', b'f', b'8']
    );
}

#[cfg(windows)]
#[test]
fn fake_codex_wide_exit_status_is_preserved() {
    let bin_dir = TempDir::new().unwrap();
    write_fake_codex(bin_dir.path(), 301);

    Command::cargo_bin("drunkcodex")
        .unwrap()
        .env("PATH", prepend_to_path(bin_dir.path()))
        .arg("codex")
        .assert()
        .code(301);
}

#[test]
fn missing_command_reports_attempted_command_and_path_guidance() {
    let empty_path = TempDir::new().unwrap();

    Command::cargo_bin("drunkcodex")
        .unwrap()
        .env("PATH", empty_path.path())
        .arg("definitely-missing-drunkcodex-command")
        .assert()
        .failure()
        .stderr(contains(
            "attempted command: definitely-missing-drunkcodex-command",
        ))
        .stderr(contains("PATH"))
        .stderr(contains(
            "drunkcodex -- definitely-missing-drunkcodex-command",
        ));
}

#[cfg(unix)]
#[test]
fn prompts_follow_the_agent_working_signal_not_output_silence() {
    let bin_dir = TempDir::new().unwrap();
    let config_home = TempDir::new().unwrap();
    write_working_fake_agent(bin_dir.path());

    let output = run_drunkcodex_under_pty(
        bin_dir.path(),
        config_home.path(),
        [
            "--quiet-after",
            "400ms",
            "--repeat-after",
            "400ms",
            "--prompt-mode",
            "replace",
            "--prompt",
            "Sip one.",
            "--prompt",
            "Sip two.",
            "--prompt",
            "Sip three.",
            "--prompt",
            "Sip four.",
            "--prompt",
            "Sip five.",
            "--prompt",
            "Sip six.",
            "--color",
            "never",
            "codex",
        ],
    );

    let done = output
        .find("\x1b[5;1Hdone")
        .unwrap_or_else(|| panic!("fake agent never finished: {output:?}"));
    let first_prompt = output
        .find("| Sip one.")
        .unwrap_or_else(|| panic!("no prompt while the agent worked: {output:?}"));
    assert!(
        first_prompt < done,
        "the first prompt must appear while the agent is still working, despite constant output"
    );
    assert!(
        output.contains("\x1b[2;"),
        "prompts on a full-screen program are drawn in place: {output:?}"
    );
    assert!(
        !output.contains("\r\n  +--"),
        "no printed popup on a full-screen program: {output:?}"
    );

    let (working, waiting) = output.split_at(done);
    for prompt in [
        "Sip one.",
        "Sip two.",
        "Sip three.",
        "Sip four.",
        "Sip five.",
        "Sip six.",
    ] {
        assert!(
            !waiting.contains(prompt) || working.contains(prompt),
            "{prompt:?} was first shown after the agent stopped working: {output:?}"
        );
    }
    assert!(output.contains("fake-agent: exit"), "{output:?}");
}

#[cfg(unix)]
#[test]
fn resolved_quiet_after_controls_first_pty_prompt_interval() {
    let bin_dir = TempDir::new().unwrap();
    let config_home = TempDir::new().unwrap();
    write_slow_fake_codex(bin_dir.path());

    let output = run_drunkcodex_under_pty(
        bin_dir.path(),
        config_home.path(),
        [
            "--quiet-after",
            "100ms",
            "--repeat-after",
            "5s",
            "--prompt-mode",
            "replace",
            "--prompt",
            "Configured quick prompt.",
            "--color",
            "never",
            "--max-prompts",
            "1",
            "codex",
        ],
    );

    assert!(output.contains("fake-codex: start"), "{output:?}");
    assert!(
        output.contains("| drunkcodex               |")
            && output.contains("| Configured quick prompt. |"),
        "resolved quiet-after should drive the first PTY prompt before the fake child resumes: {output:?}"
    );
    assert!(output.contains("fake-codex: resumed"), "{output:?}");
}

#[test]
fn fallback_launch_stays_prompt_free_with_resolved_prompt_config() {
    let bin_dir = TempDir::new().unwrap();
    let config_home = TempDir::new().unwrap();
    write_fake_codex(bin_dir.path(), 0);

    Command::cargo_bin("drunkcodex")
        .unwrap()
        .env("PATH", prepend_to_path(bin_dir.path()))
        .env("XDG_CONFIG_HOME", config_home.path())
        .args([
            "--quiet-after",
            "1ms",
            "--repeat-after",
            "1ms",
            "--prompt-mode",
            "replace",
            "--prompt",
            "Fallback must not print this.",
            "codex",
        ])
        .assert()
        .success()
        .stdout(contains("Fallback must not print this.").not())
        .stdout(contains("[drunkcodex]").not());
}

fn prepend_to_path(path: &Path) -> OsString {
    let old_path = env::var_os("PATH").unwrap_or_default();
    env::join_paths(std::iter::once(path.to_path_buf()).chain(env::split_paths(&old_path))).unwrap()
}

#[cfg(unix)]
fn write_fake_codex(dir: &Path, exit_code: i32) {
    use std::os::unix::fs::PermissionsExt;

    let path = dir.join("codex");
    fs::write(
        &path,
        format!(
            "\
#!/bin/sh
printf 'argc=%s\\n' \"$#\"
i=0
for arg in \"$@\"; do
  printf 'arg%s=%s\\n' \"$i\" \"$arg\"
  i=$((i + 1))
done
printf 'cwd=%s\\n' \"$(pwd)\"
printf 'env=%s\\n' \"$DRUNKCODEX_TEST_TOKEN\"
exit {exit_code}
"
        ),
    )
    .unwrap();

    let mut permissions = fs::metadata(&path).unwrap().permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(path, permissions).unwrap();
}

#[cfg(unix)]
fn write_arg_capturing_fake_codex(dir: &Path) {
    use std::os::unix::fs::PermissionsExt;

    let path = dir.join("codex");
    fs::write(
        &path,
        "\
#!/bin/sh
printf '%s' \"$1\" > \"$DRUNKCODEX_TEST_ARG_FILE\"
",
    )
    .unwrap();

    let mut permissions = fs::metadata(&path).unwrap().permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(path, permissions).unwrap();
}

#[cfg(unix)]
fn write_slow_fake_codex(dir: &Path) {
    use std::os::unix::fs::PermissionsExt;

    let path = dir.join("codex");
    fs::write(
        &path,
        "\
#!/bin/sh
printf 'fake-codex: start\\n'
sleep 1
printf 'fake-codex: resumed\\n'
",
    )
    .unwrap();

    let mut permissions = fs::metadata(&path).unwrap().permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(path, permissions).unwrap();
}

/// Behaves like Codex's full-screen UI: a braille spinner in the window title
/// and a status line redrawn every 100ms while working, then a plain title and
/// silence while waiting for the user.
#[cfg(unix)]
fn write_working_fake_agent(dir: &Path) {
    use std::os::unix::fs::PermissionsExt;

    let path = dir.join("codex");
    fs::write(
        &path,
        r#"#!/bin/sh
printf '\033[?1049h\033[H\033[2J\033[1;1Hfake-agent ready'
i=0
while [ "$i" -lt 14 ]; do
  printf '\033]0;\342\240\213 task | demo\007\033[5;1Hworking %s' "$i"
  sleep 0.1
  i=$((i + 1))
done
printf '\033]0;task | demo\007\033[5;1Hdone      '
sleep 2
printf '\033[?1049l'
printf 'fake-agent: exit\n'
"#,
    )
    .unwrap();

    let mut permissions = fs::metadata(&path).unwrap().permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(path, permissions).unwrap();
}

#[cfg(unix)]
fn run_drunkcodex_under_pty<const N: usize>(
    bin_dir: &Path,
    config_home: &Path,
    args: [&str; N],
) -> String {
    use portable_pty::{CommandBuilder, PtySize};

    let pty_system = portable_pty::native_pty_system();
    let pair = pty_system
        .openpty(PtySize {
            rows: 24,
            cols: 80,
            pixel_width: 0,
            pixel_height: 0,
        })
        .unwrap();

    let mut command = CommandBuilder::new(assert_cmd::cargo::cargo_bin("drunkcodex"));
    command.args(args);
    command.env("PATH", prepend_to_path(bin_dir));
    command.env("XDG_CONFIG_HOME", config_home.as_os_str());
    command.env_remove("NO_COLOR");
    command.env_remove("DRUNKCODEX_QUIET_AFTER");
    command.env_remove("DRUNKCODEX_REPEAT_AFTER");
    command.env_remove("DRUNKCODEX_MAX_PROMPTS");
    command.env_remove("DRUNKCODEX_PROMPTS_ENABLED");
    command.env_remove("DRUNKCODEX_PROMPT_PACK");
    command.env_remove("DRUNKCODEX_PROMPT_MODE");
    command.env_remove("DRUNKCODEX_COLOR");

    let mut reader = pair.master.try_clone_reader().unwrap();
    let mut child = pair.slave.spawn_command(command).unwrap();
    drop(pair.slave);

    let reader_thread = thread::spawn(move || {
        let mut output = Vec::new();
        reader.read_to_end(&mut output).unwrap();
        output
    });

    let status = child.wait().unwrap();
    let output = reader_thread.join().unwrap();

    assert_eq!(status.exit_code(), 0);
    String::from_utf8_lossy(&output).into_owned()
}

#[cfg(windows)]
fn write_fake_codex(dir: &Path, exit_code: i32) {
    let path = dir.join("codex.cmd");
    fs::write(
        path,
        format!(
            "\
@echo off
set count=0
:loop
if \"%~1\"==\"\" goto done
echo arg%count%=%~1
set /a count+=1
shift
goto loop
:done
echo argc=%count%
echo cwd=%CD%
echo env=%DRUNKCODEX_TEST_TOKEN%
exit /b {exit_code}
"
        ),
    )
    .unwrap();
}
