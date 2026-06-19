use std::fs;

use assert_cmd::Command;
use drunkcodex::cli::parse_cli_from;
use drunkcodex::prompt::PromptColor;
use predicates::str::contains;

#[test]
fn help_shows_phase_three_wrapper_usage() {
    Command::cargo_bin("drunkcodex")
        .unwrap()
        .arg("--help")
        .assert()
        .success()
        .stdout(contains("wrapping Codex in a PTY"))
        .stdout(contains("PTY-backed interactive relay"))
        .stdout(contains("renders conservative silence prompts"))
        .stdout(contains("--dry-run"))
        .stdout(contains("--version"))
        .stdout(contains("drunkcodex codex -m gpt-5"))
        .stdout(contains("drunkcodex -- codex --help"))
        .stdout(contains(
            "Config path: persistent config loading is inactive in Phase 3",
        ));
}

#[test]
fn version_uses_cargo_package_metadata() {
    Command::cargo_bin("drunkcodex")
        .unwrap()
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

#[test]
fn delimiter_form_normalizes_like_direct_form() {
    let direct = dry_run_output(["--dry-run", "codex", "--help"]);
    let delimited = dry_run_output(["--dry-run", "--", "codex", "--help"]);

    assert_eq!(direct, delimited);
    assert!(direct.contains("attempted command: \"codex\""));
    assert!(direct.contains("forwarded args:\narg0=\"--help\""));
}

#[test]
fn dry_run_codex_without_forwarded_args_reports_none() {
    Command::cargo_bin("drunkcodex")
        .unwrap()
        .args(["--dry-run", "codex"])
        .assert()
        .success()
        .stdout(contains("attempted command: \"codex\""))
        .stdout(contains("forwarded args: <none>"));
}

#[test]
fn dry_run_reports_each_forwarded_arg_boundary() {
    Command::cargo_bin("drunkcodex")
        .unwrap()
        .args(["--dry-run", "codex", "", "value with spaces"])
        .assert()
        .success()
        .stdout(contains(
            "forwarded args:\narg0=\"\"\narg1=\"value with spaces\"",
        ));
}

#[test]
fn help_shows_prompt_flags_before_command_argument() {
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
    assert!(no_color < command);
    assert!(max_prompts < command);
}

#[test]
fn help_describes_active_phase_three_prompt_rendering() {
    Command::cargo_bin("drunkcodex")
        .unwrap()
        .arg("--help")
        .assert()
        .success()
        .stdout(contains("renders conservative silence prompts"))
        .stdout(contains("interactive PTY mode"))
        .stdout(contains("NO_COLOR"))
        .stdout(contains("drunkcodex --off codex"))
        .stdout(contains("drunkcodex --no-color codex"))
        .stdout(contains("drunkcodex --max-prompts 2 codex"));
}

#[test]
fn readme_documents_active_phase_three_prompt_contract() {
    let readme = fs::read_to_string("README.md").unwrap();

    assert_contains(&readme, "renders conservative silence prompts");
    assert_contains(&readme, "`--off`");
    assert_contains(&readme, "`--no-color`");
    assert_contains(&readme, "`NO_COLOR=1`");
    assert_contains(&readme, "`--max-prompts` is per quiet stretch");
    assert_contains(&readme, "same quiet interval");
    assert_contains(&readme, "output activity resets prompt state");
    assert_contains(&readme, "deterministic built-in rotation");
    assert_contains(&readme, "low-pressure drinking-game");
    assert_contains(
        &readme,
        "fallback and non-TTY sessions do not render prompts",
    );
    assert_contains(&readme, "never sent to Codex stdin or the child PTY stream");
}

#[test]
fn readme_keeps_phase_four_personalization_out_of_active_behavior() {
    let readme = fs::read_to_string("README.md").unwrap();

    assert_contains(
        &readme,
        "Persistent config files, prompt packs, custom prompt lists, prompt files, and effective-config inspection are Phase 4 behavior",
    );
    assert!(!readme.contains("custom prompt lists are active"));
    assert!(!readme.contains("prompt files are active"));
}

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

#[test]
fn no_color_flag_and_no_color_env_resolve_plain_prompt_color() {
    let parsed = parse_cli_from(["drunkcodex", "--no-color", "codex"]).unwrap();
    assert_eq!(parsed.prompt_config.color, PromptColor::Plain);

    Command::cargo_bin("drunkcodex")
        .unwrap()
        .env("NO_COLOR", "1")
        .args(["--dry-run", "codex"])
        .assert()
        .success()
        .stdout(contains("prompt color: plain"));

    Command::cargo_bin("drunkcodex")
        .unwrap()
        .env("NO_COLOR", "")
        .args(["--dry-run", "codex"])
        .assert()
        .success()
        .stdout(contains("prompt color: styled"));
}

#[test]
fn max_prompts_sets_positive_per_quiet_stretch_cap() {
    let parsed = parse_cli_from(["drunkcodex", "--max-prompts", "2", "codex"]).unwrap();

    assert_eq!(parsed.prompt_config.max_prompts, Some(2));

    Command::cargo_bin("drunkcodex")
        .unwrap()
        .args(["--max-prompts", "2", "--dry-run", "codex"])
        .assert()
        .success()
        .stdout(contains("max prompts: 2 per quiet stretch"));
}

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

#[test]
fn prompt_flags_do_not_consume_child_flags_after_command() {
    Command::cargo_bin("drunkcodex")
        .unwrap()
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

fn dry_run_output<const N: usize>(args: [&str; N]) -> String {
    let output = Command::cargo_bin("drunkcodex")
        .unwrap()
        .args(args)
        .output()
        .unwrap();

    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

fn assert_contains(haystack: &str, needle: &str) {
    assert!(
        haystack.contains(needle),
        "expected README to contain {needle:?}"
    );
}
