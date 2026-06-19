use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::Path;

use assert_cmd::Command;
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
