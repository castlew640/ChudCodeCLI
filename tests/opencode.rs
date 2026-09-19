use std::ffi::OsString;

use assert_cmd::Command;
use drunkcodex::cli::parse_cli_from;
use predicates::prelude::PredicateBooleanExt;
use predicates::str::contains;
use tempfile::TempDir;

const WRAPPER_ENV: [&str; 8] = [
    "NO_COLOR",
    "DRUNKCODEX_QUIET_AFTER",
    "DRUNKCODEX_REPEAT_AFTER",
    "DRUNKCODEX_MAX_PROMPTS",
    "DRUNKCODEX_PROMPTS_ENABLED",
    "DRUNKCODEX_PROMPT_PACK",
    "DRUNKCODEX_PROMPT_MODE",
    "DRUNKCODEX_COLOR",
];

#[test]
fn opencode_project_and_model_args_match_in_direct_and_delimiter_forms() {
    let tail = [
        "opencode",
        "./project with spaces",
        "--model",
        "local/model",
        "--continue",
    ];
    let direct = parse_cli_from(["drunkcodex"].into_iter().chain(tail)).unwrap();
    let delimited = parse_cli_from(["drunkcodex", "--"].into_iter().chain(tail)).unwrap();

    assert_eq!(direct, delimited);
    let launch = direct.launch.unwrap();
    assert_eq!(launch.program, OsString::from("opencode"));
    assert_eq!(
        launch.args,
        tail[1..].iter().map(OsString::from).collect::<Vec<_>>()
    );
}

#[test]
fn opencode_run_flags_and_prompt_text_stay_in_child_argv() {
    let parsed = parse_cli_from([
        "drunkcodex",
        "--quiet-after",
        "5s",
        "opencode",
        "run",
        "--model",
        "local/model",
        "--format",
        "json",
        "--prompt",
        "literal child flag",
        "Explain this project; $(leave this alone)",
        "",
    ])
    .unwrap();

    assert_eq!(parsed.cli_overrides.quiet_after.as_deref(), Some("5s"));
    assert!(parsed.cli_overrides.custom_prompts.is_empty());
    assert_eq!(
        parsed.launch.unwrap().args,
        [
            "run",
            "--model",
            "local/model",
            "--format",
            "json",
            "--prompt",
            "literal child flag",
            "Explain this project; $(leave this alone)",
            "",
        ]
        .map(OsString::from)
    );
}

#[test]
fn opencode_dry_run_does_not_require_an_installed_child() {
    let empty_path = TempDir::new().unwrap();
    let config = TempDir::new().unwrap();
    wrapper(&config)
        .env("PATH", empty_path.path())
        .args([
            "--dry-run",
            "opencode",
            "run",
            "--format",
            "json",
            "Explain this project",
        ])
        .assert()
        .success()
        .stdout(contains("attempted command: \"opencode\""))
        .stdout(contains("resolved executable: <not found on PATH>"))
        .stdout(contains(
            "arg0=\"run\"\narg1=\"--format\"\narg2=\"json\"\narg3=\"Explain this project\"",
        ))
        .stdout(contains("launch: not executed (--dry-run)"));
}

#[test]
fn missing_opencode_reports_the_correct_install_guidance() {
    let empty_path = TempDir::new().unwrap();
    let config = TempDir::new().unwrap();
    wrapper(&config)
        .env("PATH", empty_path.path())
        .arg("opencode")
        .assert()
        .failure()
        .stderr(contains("check that `opencode` is installed"))
        .stderr(contains("PATH"))
        .stderr(contains("drunkcodex -- opencode"))
        .stderr(contains("check that Codex is installed").not());
}

fn wrapper(config: &TempDir) -> Command {
    let mut command = Command::cargo_bin("drunkcodex").unwrap();
    command.env("XDG_CONFIG_HOME", config.path());
    for key in WRAPPER_ENV {
        command.env_remove(key);
    }
    command
}

#[cfg(unix)]
mod unix {
    use super::*;
    use std::env;
    use std::fs;
    use std::io::{Read, Write};
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;
    use std::sync::mpsc;
    use std::thread;
    use std::time::{Duration, Instant};

    use portable_pty::{CommandBuilder, PtySize};

    #[test]
    fn opencode_fallback_preserves_streams_input_argv_environment_cwd_and_exit() {
        let bin = TempDir::new().unwrap();
        let config = TempDir::new().unwrap();
        let cwd = TempDir::new().unwrap();
        write_fixture(
            bin.path(),
            r#"#!/bin/sh
test "$#" -eq 5 || exit 91
test "$1" = run || exit 92
test "$2" = --format || exit 93
test "$3" = json || exit 94
test "$4" = 'Explain this project; $(leave this alone)' || exit 95
test "$5" = '' || exit 96
test "$OPENCODE_CONFIG" = './provider config.json' || exit 97
test "$PWD" = "$EXPECTED_CWD" || exit 98
IFS= read -r input
test "$input" = 'input from the caller' || exit 99
sleep 0.2
printf '{"type":"text","text":"fixture response"}\n'
printf 'fixture diagnostic\n' >&2
exit 37
"#,
        );

        wrapper(&config)
            .current_dir(cwd.path())
            .env("PATH", prepend_path(bin.path()))
            .env("OPENCODE_CONFIG", "./provider config.json")
            .env("EXPECTED_CWD", cwd.path())
            .args([
                "--quiet-after",
                "1ms",
                "--repeat-after",
                "1ms",
                "opencode",
                "run",
                "--format",
                "json",
                "Explain this project; $(leave this alone)",
                "",
            ])
            .write_stdin("input from the caller\n")
            .timeout(Duration::from_secs(10))
            .assert()
            .code(37)
            .stdout("{\"type\":\"text\",\"text\":\"fixture response\"}\n")
            .stderr("fixture diagnostic\n");
    }

    #[test]
    fn opencode_pty_renders_prompts_and_keeps_them_out_of_child_input() {
        let bin = TempDir::new().unwrap();
        let config = TempDir::new().unwrap();
        write_fixture(
            bin.path(),
            r#"#!/bin/sh
test -t 0 && test -t 1 && test -t 2 || exit 91
stty -echo
printf 'opencode fixture ready\n'
IFS= read -r input
test "$input" = 'input from the caller' || exit 92
printf 'opencode fixture resumed: %s\n' "$input"
exit 23
"#,
        );

        let pair = portable_pty::native_pty_system()
            .openpty(PtySize {
                rows: 24,
                cols: 100,
                pixel_width: 0,
                pixel_height: 0,
            })
            .unwrap();
        let mut command = CommandBuilder::new(assert_cmd::cargo::cargo_bin("drunkcodex"));
        command.args([
            "--quiet-after",
            "100ms",
            "--repeat-after",
            "100ms",
            "--max-prompts",
            "2",
            "--prompt-pack",
            "hydration",
            "--color",
            "never",
            "opencode",
        ]);
        command.env("PATH", prepend_path(bin.path()));
        command.env("XDG_CONFIG_HOME", config.path());
        for key in WRAPPER_ENV {
            command.env_remove(key);
        }

        let mut reader = pair.master.try_clone_reader().unwrap();
        let mut writer = pair.master.take_writer().unwrap();
        let mut child = pair.slave.spawn_command(command).unwrap();
        drop(pair.slave);
        let (send, receive) = mpsc::channel();
        let reader_thread = thread::spawn(move || {
            let mut buffer = [0; 4096];
            loop {
                match reader.read(&mut buffer) {
                    Ok(0) => break,
                    Ok(len) => {
                        if send.send(buffer[..len].to_vec()).is_err() {
                            break;
                        }
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                    Err(error) if error.raw_os_error() == Some(5) => break,
                    Err(error) => panic!("PTY read failed: {error}"),
                }
            }
        });

        let deadline = Instant::now() + Duration::from_secs(10);
        let mut bytes = Vec::new();
        let mut sent_input = false;
        let status = loop {
            if let Ok(chunk) = receive.recv_timeout(Duration::from_millis(20)) {
                bytes.extend(chunk);
            }
            if !sent_input
                && String::from_utf8_lossy(&bytes)
                    .contains("The agent is thinking. Tiny hydration intermission.")
            {
                writer.write_all(b"input from the caller\n").unwrap();
                writer.flush().unwrap();
                sent_input = true;
            }
            if let Some(status) = child.try_wait().unwrap() {
                break status;
            }
            if Instant::now() >= deadline {
                let _ = child.kill();
                panic!(
                    "OpenCode PTY fixture timed out: {}",
                    String::from_utf8_lossy(&bytes)
                );
            }
        };
        reader_thread.join().unwrap();
        for chunk in receive.try_iter() {
            bytes.extend(chunk);
        }
        let output = String::from_utf8(bytes).unwrap();

        assert_eq!(status.exit_code(), 23, "{output}");
        assert!(sent_input, "{output}");
        let ready = output.find("opencode fixture ready").unwrap();
        let prompt = output.find("Quiet stretch. Water checkpoint").unwrap();
        let resumed = output
            .find("opencode fixture resumed: input from the caller")
            .unwrap();
        assert!(ready < prompt && prompt < resumed, "{output}");
        assert_eq!(output.matches("| drunkcodex").count(), 2, "{output}");
        assert!(!output.contains("Codex is thinking"), "{output}");
    }

    fn write_fixture(dir: &Path, script: &str) {
        let path = dir.join("opencode");
        fs::write(&path, script).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn prepend_path(dir: &Path) -> OsString {
        let path = env::var_os("PATH").unwrap_or_default();
        env::join_paths(std::iter::once(dir.to_path_buf()).chain(env::split_paths(&path))).unwrap()
    }
}
