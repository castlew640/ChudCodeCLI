use std::path::PathBuf;
use std::time::Duration;

use drunkcodex::config::{
    CliOverrides, ColorMode, ConfigPaths, DurationValue, EnvOverrides, FileConfig,
    FilePromptsConfig, FileSilenceConfig, FileTerminalConfig, PromptMergeMode,
    collect_unknown_key_warnings, default_config_path, parse_duration_value,
    resolve_config_from_parts,
};
use tempfile::TempDir;

#[test]
fn project_dirs_config_path() {
    let path = default_config_path().expect("project config path should resolve");

    assert_eq!(
        path.file_name().and_then(|name| name.to_str()),
        Some("drunkcodex.toml")
    );
    assert!(
        path.parent()
            .is_some_and(|parent| parent != PathBuf::from("").as_path()),
        "config path should include a platform config directory"
    );
}

#[test]
fn parse_duration_accepts_seconds_and_human_suffixes() {
    assert_eq!(
        parse_duration_value(DurationValue::IntegerSeconds(2)).unwrap(),
        Duration::from_secs(2)
    );
    assert_eq!(
        parse_duration_value(DurationValue::Text("250ms".to_owned())).unwrap(),
        Duration::from_millis(250)
    );
    assert_eq!(
        parse_duration_value(DurationValue::Text("5s".to_owned())).unwrap(),
        Duration::from_secs(5)
    );
    assert_eq!(
        parse_duration_value(DurationValue::Text("2m".to_owned())).unwrap(),
        Duration::from_secs(120)
    );
}

#[test]
fn precedence_order_is_stable() {
    let config_dir = TempDir::new().unwrap();
    let paths = ConfigPaths {
        config_file: config_dir.path().join("drunkcodex.toml"),
    };
    let file_config = FileConfig {
        silence: Some(FileSilenceConfig {
            quiet_after: Some(DurationValue::Text("10s".to_owned())),
        }),
        prompts: Some(FilePromptsConfig {
            enabled: None,
            repeat_after: Some(DurationValue::Text("20s".to_owned())),
            max_prompts: Some(2),
            pack: Some("hydration".to_owned()),
            mode: Some("replace".to_owned()),
            custom: None,
        }),
        terminal: Some(FileTerminalConfig {
            color: Some("never".to_owned()),
        }),
    };
    let env = EnvOverrides {
        quiet_after: Some("15s".to_owned()),
        repeat_after: Some("25s".to_owned()),
        max_prompts: Some("3".to_owned()),
        prompts_enabled: None,
        prompt_pack: Some("focus".to_owned()),
        prompt_mode: Some("append".to_owned()),
        color: Some("auto".to_owned()),
        no_color: false,
    };
    let cli = CliOverrides {
        quiet_after: Some("30s".to_owned()),
        repeat_after: Some("45s".to_owned()),
        max_prompts: Some(4),
        prompts_enabled: None,
        prompt_pack: Some("classic".to_owned()),
        prompt_mode: Some("replace".to_owned()),
        color: Some("always".to_owned()),
    };

    let resolved = resolve_config_from_parts(paths, Some(file_config), env, cli).unwrap();

    assert_eq!(
        resolved.runtime.silence.quiet_after,
        Duration::from_secs(30)
    );
    assert_eq!(
        resolved.runtime.prompts.repeat_after,
        Duration::from_secs(45)
    );
    assert_eq!(resolved.runtime.prompts.max_prompts, Some(4));
    assert_eq!(resolved.runtime.prompts.pack.as_str(), "classic");
    assert_eq!(resolved.runtime.prompts.mode, PromptMergeMode::Replace);
    assert_eq!(resolved.runtime.terminal.color, ColorMode::Always);
}

#[test]
fn invalid_scalar_values_are_actionable_errors() {
    let cases = [
        (
            "silence.quiet_after",
            FileConfig {
                silence: Some(FileSilenceConfig {
                    quiet_after: Some(DurationValue::Text("banana".to_owned())),
                }),
                ..FileConfig::default()
            },
        ),
        (
            "prompts.repeat_after",
            FileConfig {
                prompts: Some(FilePromptsConfig {
                    repeat_after: Some(DurationValue::Text("0s".to_owned())),
                    ..FilePromptsConfig::default()
                }),
                ..FileConfig::default()
            },
        ),
        (
            "prompts.max_prompts",
            FileConfig {
                prompts: Some(FilePromptsConfig {
                    max_prompts: Some(0),
                    ..FilePromptsConfig::default()
                }),
                ..FileConfig::default()
            },
        ),
        (
            "terminal.color",
            FileConfig {
                terminal: Some(FileTerminalConfig {
                    color: Some("sparkles".to_owned()),
                }),
                ..FileConfig::default()
            },
        ),
        (
            "prompts.pack",
            FileConfig {
                prompts: Some(FilePromptsConfig {
                    pack: Some("party-mode".to_owned()),
                    ..FilePromptsConfig::default()
                }),
                ..FileConfig::default()
            },
        ),
        (
            "prompts.mode",
            FileConfig {
                prompts: Some(FilePromptsConfig {
                    mode: Some("mergeish".to_owned()),
                    ..FilePromptsConfig::default()
                }),
                ..FileConfig::default()
            },
        ),
    ];

    for (key, file_config) in cases {
        let err = resolve_config_from_parts(
            test_paths(),
            Some(file_config),
            EnvOverrides::default(),
            CliOverrides::default(),
        )
        .unwrap_err()
        .to_string();

        assert!(
            err.contains(key),
            "error for {key} should name the invalid key, got: {err}"
        );
    }
}

#[test]
fn unknown_config_keys_warn_and_continue() {
    let toml = r#"
root_level = true

[silence]
quiet_after = "12s"
surprise = true

[prompts]
enabled = true
repeat_after = "8s"
max_prompts = 2
pack = "classic"
mode = "append"
custom = ["sip"]
extra = "ignored"

[terminal]
color = "auto"
theme = "ignored"

[future]
enabled = true
"#;

    let warnings = collect_unknown_key_warnings(toml).unwrap();

    assert_eq!(
        warnings,
        vec![
            "warning: unknown config key root_level",
            "warning: unknown config key silence.surprise",
            "warning: unknown config key prompts.extra",
            "warning: unknown config key terminal.theme",
            "warning: unknown config table future",
        ]
    );
}

fn test_paths() -> ConfigPaths {
    let dir = TempDir::new().unwrap();

    ConfigPaths {
        config_file: dir.path().join("drunkcodex.toml"),
    }
}
