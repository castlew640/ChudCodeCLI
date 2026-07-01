use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use drunkcodex::config::{
    CliOverrides, ColorMode, ConfigPaths, DurationValue, EnvOverrides, FileConfig,
    FilePromptsConfig, FileSilenceConfig, FileTerminalConfig, PromptMergeMode,
    collect_unknown_key_warnings, default_config_path, load_prompt_file_lines,
    parse_duration_value, resolve_config_from_parts, resolve_prompt_catalog,
};
use drunkcodex::prompt::{PromptCatalog, PromptPackName};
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
        custom_prompts: Vec::new(),
        prompts_file: None,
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
    assert_eq!(resolved.runtime.prompts.pack.as_str(), "drinking");
    assert_eq!(resolved.runtime.prompts.mode, PromptMergeMode::Replace);
    assert_eq!(resolved.runtime.terminal.color, ColorMode::Always);
}

#[test]
fn custom_prompts_from_config_replace_pack() {
    let file_config = FileConfig {
        prompts: Some(FilePromptsConfig {
            pack: Some("focus".to_owned()),
            mode: Some("replace".to_owned()),
            custom: Some(vec![
                "Stretch break.".to_owned(),
                "Review the diff.".to_owned(),
            ]),
            ..FilePromptsConfig::default()
        }),
        ..FileConfig::default()
    };

    let resolved = resolve_config_from_parts(
        test_paths(),
        Some(file_config),
        EnvOverrides::default(),
        CliOverrides::default(),
    )
    .unwrap();
    let (catalog, warnings) = resolve_prompt_catalog(&resolved.runtime.prompts);

    assert!(warnings.is_empty());
    assert_eq!(catalog.len(), 2);
    assert_eq!(catalog.prompt_at(0), Some("Stretch break."));
    assert_eq!(catalog.prompt_at(1), Some("Review the diff."));
}

#[test]
fn custom_prompts_append_to_pack() {
    let file_config = FileConfig {
        prompts: Some(FilePromptsConfig {
            pack: Some("hydration".to_owned()),
            mode: Some("append".to_owned()),
            custom: Some(vec!["Stand up checkpoint.".to_owned()]),
            ..FilePromptsConfig::default()
        }),
        ..FileConfig::default()
    };

    let resolved = resolve_config_from_parts(
        test_paths(),
        Some(file_config),
        EnvOverrides::default(),
        CliOverrides::default(),
    )
    .unwrap();
    let (catalog, warnings) = resolve_prompt_catalog(&resolved.runtime.prompts);
    let pack_len = PromptCatalog::for_pack(PromptPackName::Hydration).len();

    assert!(warnings.is_empty());
    assert_eq!(catalog.len(), pack_len + 1);
    assert_eq!(catalog.prompt_at(pack_len), Some("Stand up checkpoint."));
}

#[test]
fn prompt_file_uses_one_non_empty_prompt_per_line() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("prompts.txt");
    fs::write(
        &path,
        "First custom prompt.\n\n  Second custom prompt.  \n\t\nThird custom prompt.\n",
    )
    .unwrap();

    let (prompts, warnings) = load_prompt_file_lines(&path);

    assert!(warnings.is_empty());
    assert_eq!(
        prompts,
        vec![
            "First custom prompt.".to_owned(),
            "Second custom prompt.".to_owned(),
            "Third custom prompt.".to_owned(),
        ]
    );
}

#[test]
fn missing_prompt_file_warns_and_uses_pack() {
    let dir = TempDir::new().unwrap();
    let missing = dir.path().join("missing-prompts.txt");
    let cli = CliOverrides {
        prompts_file: Some(missing),
        ..CliOverrides::default()
    };
    let resolved =
        resolve_config_from_parts(test_paths(), None, EnvOverrides::default(), cli).unwrap();
    let (catalog, warnings) = resolve_prompt_catalog(&resolved.runtime.prompts);
    let drinking = PromptCatalog::for_pack(PromptPackName::Drinking);

    assert_eq!(catalog, drinking);
    assert_eq!(warnings.len(), 1);
    assert!(warnings[0].message.contains("prompt file"));
    assert!(!warnings[0].message.contains("missing-prompts contents"));
}

#[test]
fn empty_final_catalog_warns_and_uses_default_pack() {
    let file_config = FileConfig {
        prompts: Some(FilePromptsConfig {
            pack: Some("focus".to_owned()),
            mode: Some("replace".to_owned()),
            custom: Some(vec!["".to_owned(), "   ".to_owned()]),
            ..FilePromptsConfig::default()
        }),
        ..FileConfig::default()
    };

    let resolved = resolve_config_from_parts(
        test_paths(),
        Some(file_config),
        EnvOverrides::default(),
        CliOverrides::default(),
    )
    .unwrap();
    let (catalog, warnings) = resolve_prompt_catalog(&resolved.runtime.prompts);

    assert_eq!(catalog, PromptCatalog::for_pack(PromptPackName::Drinking));
    assert_eq!(warnings.len(), 1);
    assert!(warnings[0].message.contains("empty prompt catalog"));
}

#[test]
fn unsafe_config_and_cli_prompt_text_fail_before_launch() {
    let config_err = resolve_config_from_parts(
        test_paths(),
        Some(FileConfig {
            prompts: Some(FilePromptsConfig {
                custom: Some(vec!["bad\u{1b}[2J".to_owned()]),
                ..FilePromptsConfig::default()
            }),
            ..FileConfig::default()
        }),
        EnvOverrides::default(),
        CliOverrides::default(),
    )
    .unwrap_err()
    .to_string();

    assert!(config_err.contains("prompts.custom"));

    let cli_err = resolve_config_from_parts(
        test_paths(),
        None,
        EnvOverrides::default(),
        CliOverrides {
            custom_prompts: vec!["bad\roverwrite".to_owned()],
            ..CliOverrides::default()
        },
    )
    .unwrap_err()
    .to_string();

    assert!(cli_err.contains("cli.prompt"));
}

#[test]
fn unsafe_prompt_file_lines_are_skipped_with_warning() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("prompts.txt");
    fs::write(
        &path,
        "Safe prompt.\nUnsafe \u{1b}[2J prompt.\nAnother safe prompt.\n",
    )
    .unwrap();

    let (prompts, warnings) = load_prompt_file_lines(&path);

    assert_eq!(
        prompts,
        vec!["Safe prompt.".to_owned(), "Another safe prompt.".to_owned()]
    );
    assert_eq!(warnings.len(), 1);
    assert!(warnings[0].message.contains("skipped unsafe prompt line"));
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
