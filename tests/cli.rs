use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::Path;

use assert_cmd::Command;
use clap::error::ErrorKind;
use drunkcodex::cli::parse_cli_from;
use predicates::{prelude::PredicateBooleanExt, str::contains};
use tempfile::TempDir;

#[test]
fn help_shows_supported_wrapper_usage() {
    drunkcodex()
        .arg("--help")
        .assert()
        .success()
        .stdout(contains("wrapping Codex or OpenCode"))
        .stdout(contains("PTY-backed interactive relay"))
        .stdout(contains("renders playful prompts while you wait"))
        .stdout(contains("--dry-run"))
        .stdout(contains("--show-config"))
        .stdout(contains("--quiet-after <DURATION>"))
        .stdout(contains("--repeat-after <DURATION>"))
        .stdout(contains("--color <auto|always|never>"))
        .stdout(contains("--prompt-pack <drinking|hydration|focus>"))
        .stdout(contains("--prompt-mode <append|replace>"))
        .stdout(contains("--prompt <TEXT>"))
        .stdout(contains("--prompts-file <PATH>"))
        .stdout(contains("--version"))
        .stdout(contains("drunkcodex codex -m gpt-5"))
        .stdout(contains("drunkcodex opencode"))
        .stdout(contains("drunkcodex -- opencode --help"))
        .stdout(contains("drunkcodex -- codex --help"))
        .stdout(contains("drunkcodex --show-config"));
}

#[test]
fn version_uses_cargo_package_metadata() {
    drunkcodex()
        .arg("--version")
        .assert()
        .success()
        .stdout(contains(format!(
            "drunkcodex {}",
            env!("CARGO_PKG_VERSION")
        )));
}

#[test]
fn dry_run_reports_normalized_command_args_cwd_and_mode() {
    drunkcodex()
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

#[test]
fn delimiter_form_normalizes_like_direct_form() {
    let config_home = TempDir::new().unwrap();
    let direct =
        dry_run_output_with_config_home(config_home.path(), ["--dry-run", "codex", "--help"]);
    let delimited =
        dry_run_output_with_config_home(config_home.path(), ["--dry-run", "--", "codex", "--help"]);

    assert_eq!(direct, delimited);
    assert!(direct.contains("attempted command: \"codex\""));
    assert!(direct.contains("forwarded args:\narg0=\"--help\""));
}

#[test]
fn dry_run_codex_without_forwarded_args_reports_none() {
    drunkcodex()
        .args(["--dry-run", "codex"])
        .assert()
        .success()
        .stdout(contains("attempted command: \"codex\""))
        .stdout(contains("forwarded args: <none>"));
}

#[test]
fn dry_run_reports_each_forwarded_arg_boundary() {
    drunkcodex()
        .args(["--dry-run", "codex", "", "value with spaces"])
        .assert()
        .success()
        .stdout(contains(
            "forwarded args:\narg0=\"\"\narg1=\"value with spaces\"",
        ));
}

#[test]
fn help_shows_prompt_flags_before_command_argument() {
    let output = drunkcodex().arg("--help").output().unwrap();

    assert!(output.status.success());
    let help = String::from_utf8(output.stdout).unwrap();

    let off = help.find("--off").unwrap();
    let no_color = help.find("--no-color").unwrap();
    let max_prompts = help.find("--max-prompts <COUNT>").unwrap();
    let show_config = help.find("--show-config").unwrap();
    let quiet_after = help.find("--quiet-after <DURATION>").unwrap();
    let prompt_pack = help
        .find("--prompt-pack <drinking|hydration|focus>")
        .unwrap();
    let prompt_mode = help.find("--prompt-mode <append|replace>").unwrap();
    let prompt = help.find("--prompt <TEXT>").unwrap();
    let prompts_file = help.find("--prompts-file <PATH>").unwrap();
    let command = help.find("Arguments:").unwrap();

    assert!(off < command);
    assert!(no_color < command);
    assert!(max_prompts < command);
    assert!(show_config < command);
    assert!(quiet_after < command);
    assert!(prompt_pack < command);
    assert!(prompt_mode < command);
    assert!(prompt < command);
    assert!(prompts_file < command);
}

#[test]
fn help_describes_active_phase_three_prompt_rendering() {
    drunkcodex()
        .arg("--help")
        .assert()
        .success()
        .stdout(contains("renders playful prompts while you wait"))
        .stdout(contains("interactive PTY mode"))
        .stdout(contains("NO_COLOR"))
        .stdout(contains("drunkcodex --off codex"))
        .stdout(contains("drunkcodex --no-color codex"))
        .stdout(contains("drunkcodex --max-prompts 2 codex"))
        .stdout(contains("drunkcodex --show-config"))
        .stdout(contains("drunkcodex --quiet-after 5s codex"));
}

#[test]
fn readme_documents_active_phase_three_prompt_contract() {
    let readme = fs::read_to_string("README.md").unwrap();

    assert_contains(&readme, "renders playful prompts while you wait");
    assert_contains(&readme, "popup-style terminal bubbles");
    assert_contains(&readme, "spinner at the start of its window title");
    assert_contains(&readme, "none appear while the agent waits for you");
    assert_contains(&readme, "fall back to output\nsilence");
    assert_contains(&readme, "small box in the top-right corner");
    assert_contains(&readme, "erased after 10 seconds");
    assert_contains(&readme, "only written between complete escape sequences");
    assert_contains(&readme, "expanded local prompt variety");
    assert_contains(&readme, "`--off`");
    assert_contains(&readme, "`--no-color`");
    assert_contains(&readme, "`NO_COLOR=1`");
    assert_contains(&readme, "`--max-prompts` caps each stretch");
    assert_contains(&readme, "same interval");
    assert_contains(&readme, "output activity resets prompt state");
    assert_contains(&readme, "deterministic built-in rotation");
    assert_contains(&readme, "default `drinking` pack");
    assert_contains(
        &readme,
        "fallback and non-TTY sessions do not render prompts",
    );
    assert_contains(&readme, "never sent to child stdin or the child PTY stream");
}

#[test]
fn readme_documents_active_phase_four_config_and_prompt_personalization() {
    let readme = fs::read_to_string("README.md").unwrap();

    assert_contains(
        &readme,
        "DrunkCodex reads `drunkcodex.toml` from the platform config directory",
    );
    assert_contains(
        &readme,
        "defaults -> config file -> environment variables -> CLI flags",
    );
    assert_contains(&readme, "`--show-config`");
    assert_contains(&readme, "`drinking`, `hydration`, and `focus`");
    assert_contains(&readme, "legacy alias for `drinking`");
    assert_contains(&readme, "deterministic built-in rotation");
    assert_contains(&readme, "`--prompt \"Stretch break.\"`");
    assert_contains(&readme, "`--prompts-file ./prompts.txt`");
    assert_contains(&readme, "one prompt per non-empty line");
    assert_contains(
        &readme,
        "fallback and non-TTY sessions do not render prompts",
    );
    assert_contains(&readme, "There is no setup wizard");
    assert_contains(&readme, "No prompt packs are downloaded");
    assert_contains(
        &readme,
        "live token accounting or unstable internal Codex signals",
    );
    assert!(!readme.contains("effective-config inspection are Phase 4 behavior"));
    assert!(!readme.contains("They are not implemented in Phase 3"));
}

#[test]
fn readme_documents_phase_five_release_trust_surface() {
    let readme = fs::read_to_string("README.md").unwrap();

    assert_contains(&readme, "## Install From GitHub Releases");
    assert_contains(&readme, "## Verify Checksums");
    assert_contains(&readme, "drunkcodex-x86_64-unknown-linux-gnu.tar.xz");
    assert_contains(&readme, "drunkcodex-x86_64-unknown-linux-gnu.tar.xz.sha256");
    assert_contains(&readme, "drunkcodex-aarch64-apple-darwin.tar.xz");
    assert_contains(&readme, "drunkcodex-x86_64-apple-darwin.tar.xz");
    assert_contains(&readme, "sha256sum -c");
    assert_contains(&readme, "shasum -a 256 -c");
    assert_contains(&readme, "cargo install --path .");

    assert_contains(&readme, "drunkcodex codex");
    assert_contains(&readme, "drunkcodex codex -m gpt-5");
    assert_contains(&readme, "drunkcodex -- codex --help");
    assert_contains(&readme, "`--show-config`");
    assert_contains(&readme, "`--dry-run`");
    assert_contains(&readme, "`--off`");

    assert_contains(&readme, "## Security and Credentials");
    assert_contains(&readme, "OpenAI credentials");
    assert_contains(&readme, "Codex credentials");
    assert_contains(&readme, "API keys");
    assert_contains(&readme, "session tokens");
    assert_contains(&readme, "never asks");

    assert_contains(&readme, "## Release Provenance");
    assert_contains(&readme, "https://github.com/castlew640/ChudCodeCLI");
    assert_contains(&readme, "tagged source");
    assert_contains(&readme, "Cargo.lock");
    assert_contains(&readme, "checksums");

    assert_contains(&readme, "## Platform Support");
    assert_contains(&readme, "| Linux |");
    assert_contains(&readme, "| macOS |");
    assert_contains(&readme, "| Windows |");
    assert_contains(&readme, "not release-verified");
    assert_contains(&readme, "PTY prompt rendering");
    assert_contains(&readme, "popup-style terminal bubbles");
    assert_contains(
        &readme,
        "fallback and non-TTY sessions do not render prompts",
    );

    assert_contains(&readme, "## Responsible Consumption");
    assert_contains(&readme, "`hydration`");
    assert_contains(&readme, "`focus`");
    assert_contains(&readme, "`--max-prompts`");
    assert_contains(&readme, "custom prompts");
    assert_contains(&readme, "config overrides");

    assert!(!readme.contains("audited"));
    assert!(!readme.contains("malware-free"));
    assert!(!readme.contains("guaranteed secure"));
}

#[test]
fn off_disables_prompt_rendering_for_the_wrapper_run() {
    let parsed = parse_cli_from(["drunkcodex", "--off", "codex"]).unwrap();

    assert_eq!(parsed.cli_overrides.prompts_enabled, Some(false));

    drunkcodex()
        .args(["--off", "--dry-run", "codex"])
        .assert()
        .success()
        .stdout(contains("prompt rendering: off"));
}

#[test]
fn no_color_flag_and_no_color_env_resolve_plain_prompt_color() {
    let parsed = parse_cli_from(["drunkcodex", "--no-color", "codex"]).unwrap();
    assert_eq!(parsed.cli_overrides.color.as_deref(), Some("never"));

    drunkcodex()
        .env("NO_COLOR", "1")
        .args(["--dry-run", "codex"])
        .assert()
        .success()
        .stdout(contains("color: never"));

    drunkcodex()
        .env("NO_COLOR", "")
        .args(["--dry-run", "codex"])
        .assert()
        .success()
        .stdout(contains("color: auto"));
}

#[test]
fn max_prompts_sets_positive_per_quiet_stretch_cap() {
    let parsed = parse_cli_from(["drunkcodex", "--max-prompts", "2", "codex"]).unwrap();

    assert_eq!(parsed.cli_overrides.max_prompts, Some(2));

    drunkcodex()
        .args(["--max-prompts", "2", "--dry-run", "codex"])
        .assert()
        .success()
        .stdout(contains("max prompts: 2 per stretch"));
}

#[test]
fn invalid_max_prompts_fail_before_launch() {
    for value in ["0", "-1", "not-a-number"] {
        drunkcodex()
            .args(["--max-prompts", value, "--dry-run", "codex"])
            .assert()
            .failure()
            .stderr(contains("invalid value"));
    }
}

#[test]
fn prompt_flags_do_not_consume_child_flags_after_command() {
    drunkcodex()
        .args([
            "--max-prompts",
            "2",
            "--dry-run",
            "codex",
            "--help",
            "--model",
            "gpt-5",
        ])
        .assert()
        .success()
        .stdout(contains(
            "forwarded args:\narg0=\"--help\"\narg1=\"--model\"\narg2=\"gpt-5\"",
        ));
}

#[test]
fn prompt_personalization_flags_parse_into_cli_overrides() {
    let parsed = parse_cli_from([
        "drunkcodex",
        "--prompt-pack",
        "hydration",
        "--prompt-mode",
        "replace",
        "--prompt",
        "Stretch break.",
        "--prompt",
        "Review the diff.",
        "--prompts-file",
        "prompts.txt",
        "codex",
    ])
    .unwrap();

    assert_eq!(
        parsed.cli_overrides.prompt_pack.as_deref(),
        Some("hydration")
    );
    assert_eq!(parsed.cli_overrides.prompt_mode.as_deref(), Some("replace"));
    assert_eq!(
        parsed.cli_overrides.custom_prompts,
        vec!["Stretch break.".to_owned(), "Review the diff.".to_owned()]
    );
    assert_eq!(
        parsed.cli_overrides.prompts_file,
        Some(Path::new("prompts.txt").to_path_buf())
    );
}

#[test]
fn inline_prompt_show_config_reports_resolved_prompt_count() {
    drunkcodex()
        .args(["--prompt", "Stretch break.", "--show-config"])
        .assert()
        .success()
        .stdout(contains("DrunkCodex effective config"))
        .stdout(contains("prompt pack: drinking"))
        .stdout(contains("prompt mode: append"))
        .stdout(contains("prompt count: 13"));
}

#[test]
fn prompts_file_dry_run_reports_resolved_prompt_details_and_launch_diagnostics() {
    let dir = TempDir::new().unwrap();
    let prompt_file = dir.path().join("prompts.txt");
    fs::write(&prompt_file, "Stretch break.\nReview the diff.\n").unwrap();

    drunkcodex()
        .arg("--prompts-file")
        .arg(&prompt_file)
        .args(["--dry-run", "codex"])
        .assert()
        .success()
        .stdout(contains("DrunkCodex dry run"))
        .stdout(contains("attempted command: \"codex\""))
        .stdout(contains("prompt pack: drinking"))
        .stdout(contains("prompt mode: append"))
        .stdout(contains("prompt count: 14"))
        .stdout(contains("launch: not executed (--dry-run)"));
}

#[test]
fn missing_prompts_file_warns_and_falls_back_for_one_run() {
    let dir = TempDir::new().unwrap();
    let missing = dir.path().join("missing.txt");

    drunkcodex()
        .arg("--prompts-file")
        .arg(&missing)
        .arg("--show-config")
        .assert()
        .success()
        .stderr(contains("warning: prompt file"))
        .stdout(contains("prompt count: 12"));
}

#[test]
fn invalid_prompt_pack_mode_and_inline_prompt_fail_before_launch() {
    let cases = [
        (["--prompt-pack", "party-mode"], "invalid cli.prompt_pack"),
        (["--prompt-mode", "mergeish"], "invalid cli.prompt_mode"),
        (["--prompt", "bad\u{1b}[2J"], "invalid cli.prompt"),
    ];

    for (args, expected_error) in cases {
        let bin_dir = TempDir::new().unwrap();
        let config_home = TempDir::new().unwrap();
        let marker = config_home.path().join("launched");
        write_marker_codex(bin_dir.path(), &marker);

        drunkcodex_with_config_home(config_home.path())
            .env("PATH", prepend_to_path(bin_dir.path()))
            .args(args)
            .arg("codex")
            .assert()
            .failure()
            .stderr(contains(expected_error));

        assert!(
            !marker.exists(),
            "invalid prompt args must stop before launching fake codex"
        );
    }
}

#[test]
fn child_prompt_flags_after_command_are_forwarded() {
    drunkcodex()
        .args([
            "--prompt",
            "Wrapper prompt.",
            "--dry-run",
            "codex",
            "--prompt",
            "child prompt value",
            "--prompts-file",
            "child-file.txt",
        ])
        .assert()
        .success()
        .stdout(contains(
            "forwarded args:\narg0=\"--prompt\"\narg1=\"child prompt value\"\narg2=\"--prompts-file\"\narg3=\"child-file.txt\"",
        ));
}

#[test]
fn show_config_does_not_require_command() {
    let parsed = parse_cli_from(["drunkcodex", "--show-config"]).unwrap();
    assert!(parsed.show_config);
    assert_eq!(parsed.launch, None);

    drunkcodex()
        .arg("--show-config")
        .assert()
        .success()
        .stdout(contains("DrunkCodex effective config"))
        .stdout(contains("launch: not executed (--show-config)"))
        .stdout(contains("attempted command:").not());
}

#[test]
fn show_config_prints_values_only() {
    drunkcodex()
        .arg("--show-config")
        .assert()
        .success()
        .stdout(contains("config file:"))
        .stdout(contains("prompt rendering: on"))
        .stdout(contains("quiet after: 30s"))
        .stdout(contains("repeat after: 30s"))
        .stdout(contains("max prompts: unlimited per stretch"))
        .stdout(contains("prompt pack: drinking"))
        .stdout(contains("prompt mode: append"))
        .stdout(contains("color: auto"))
        .stdout(contains("source:").not())
        .stdout(contains("source attribution").not());
}

#[test]
fn quiet_after_cli_override_wins() {
    let config_home = TempDir::new().unwrap();
    write_config(
        config_home.path(),
        r#"
[silence]
quiet_after = "10s"

[prompts]
repeat_after = "20s"
max_prompts = 2

[terminal]
color = "never"
"#,
    );

    drunkcodex_with_config_home(config_home.path())
        .env("DRUNKCODEX_QUIET_AFTER", "15s")
        .env("DRUNKCODEX_REPEAT_AFTER", "25s")
        .env("DRUNKCODEX_MAX_PROMPTS", "3")
        .env("DRUNKCODEX_COLOR", "always")
        .args([
            "--show-config",
            "--quiet-after",
            "5s",
            "--repeat-after",
            "7s",
            "--max-prompts",
            "4",
            "--color",
            "auto",
        ])
        .assert()
        .success()
        .stdout(contains("quiet after: 5s"))
        .stdout(contains("repeat after: 7s"))
        .stdout(contains("max prompts: 4 per stretch"))
        .stdout(contains("color: auto"))
        .stdout(contains("quiet after: 10s").not())
        .stdout(contains("quiet after: 15s").not());
}

#[test]
fn dry_run_includes_resolved_config_details() {
    drunkcodex()
        .args([
            "--dry-run",
            "--quiet-after",
            "3s",
            "--repeat-after",
            "4s",
            "--max-prompts",
            "2",
            "--color",
            "never",
            "codex",
            "-m",
            "model",
        ])
        .assert()
        .success()
        .stdout(contains("DrunkCodex dry run"))
        .stdout(contains("attempted command: \"codex\""))
        .stdout(contains("forwarded args:\narg0=\"-m\"\narg1=\"model\""))
        .stdout(contains("config file:"))
        .stdout(contains("quiet after: 3s"))
        .stdout(contains("repeat after: 4s"))
        .stdout(contains("max prompts: 2 per stretch"))
        .stdout(contains("color: never"))
        .stdout(contains("launch: not executed (--dry-run)"));
}

#[test]
fn invalid_config_exits_before_launch() {
    let bin_dir = TempDir::new().unwrap();
    let config_home = TempDir::new().unwrap();
    let marker = config_home.path().join("launched");
    write_marker_codex(bin_dir.path(), &marker);
    write_config(
        config_home.path(),
        r#"
[silence]
quiet_after = "not-a-duration"
"#,
    );

    drunkcodex_with_config_home(config_home.path())
        .env("PATH", prepend_to_path(bin_dir.path()))
        .arg("codex")
        .assert()
        .failure()
        .stderr(contains("invalid silence.quiet_after"));

    assert!(
        !marker.exists(),
        "invalid config must stop before launching fake codex"
    );
}

#[test]
fn dry_run_without_command_still_fails() {
    let error = parse_cli_from(["drunkcodex", "--dry-run"]).unwrap_err();

    assert_eq!(error.kind(), ErrorKind::MissingRequiredArgument);
}

fn dry_run_output_with_config_home<const N: usize>(config_home: &Path, args: [&str; N]) -> String {
    let output = drunkcodex_with_config_home(config_home)
        .args(args)
        .output()
        .unwrap();

    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

fn drunkcodex() -> Command {
    let config_home = TempDir::new().unwrap();
    drunkcodex_with_config_home(config_home.path())
}

fn drunkcodex_with_config_home(config_home: &Path) -> Command {
    let mut command = Command::cargo_bin("drunkcodex").unwrap();
    isolate_config_env(&mut command, config_home);
    command
}

fn isolate_config_env(command: &mut Command, config_home: &Path) {
    command
        .env("XDG_CONFIG_HOME", config_home)
        .env_remove("DRUNKCODEX_QUIET_AFTER")
        .env_remove("DRUNKCODEX_REPEAT_AFTER")
        .env_remove("DRUNKCODEX_MAX_PROMPTS")
        .env_remove("DRUNKCODEX_PROMPTS_ENABLED")
        .env_remove("DRUNKCODEX_PROMPT_PACK")
        .env_remove("DRUNKCODEX_PROMPT_MODE")
        .env_remove("DRUNKCODEX_COLOR")
        .env_remove("NO_COLOR");
}

fn write_config(config_home: &Path, contents: &str) {
    let path = config_path(config_home);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}

#[cfg(target_os = "linux")]
fn config_path(config_home: &Path) -> std::path::PathBuf {
    config_home.join("drunkcodex").join("drunkcodex.toml")
}

#[cfg(target_os = "macos")]
fn config_path(config_home: &Path) -> std::path::PathBuf {
    config_home
        .join("com.CastleWr.DrunkCodex")
        .join("drunkcodex.toml")
}

#[cfg(windows)]
fn config_path(config_home: &Path) -> std::path::PathBuf {
    config_home
        .join("CastleWr")
        .join("DrunkCodex")
        .join("config")
        .join("drunkcodex.toml")
}

fn prepend_to_path(path: &Path) -> OsString {
    let old_path = env::var_os("PATH").unwrap_or_default();
    env::join_paths(std::iter::once(path.to_path_buf()).chain(env::split_paths(&old_path))).unwrap()
}

#[cfg(unix)]
fn write_marker_codex(dir: &Path, marker: &Path) {
    use std::os::unix::fs::PermissionsExt;

    let path = dir.join("codex");
    fs::write(
        &path,
        format!(
            "\
#!/bin/sh
printf launched > {}
",
            marker.display()
        ),
    )
    .unwrap();

    let mut permissions = fs::metadata(&path).unwrap().permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(path, permissions).unwrap();
}

#[cfg(windows)]
fn write_marker_codex(dir: &Path, marker: &Path) {
    let path = dir.join("codex.cmd");
    fs::write(
        path,
        format!("@echo off\r\necho launched>{}\r\n", marker.display()),
    )
    .unwrap();
}

fn assert_contains(haystack: &str, needle: &str) {
    assert!(
        haystack.contains(needle),
        "expected README to contain {needle:?}"
    );
}
