use std::env;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use directories::ProjectDirs;
use serde::Deserialize;

use crate::prompt::{PromptCatalog, PromptPackName, validate_prompt_text};
use crate::silence::SilenceConfig;

const CONFIG_FILE_NAME: &str = "drunkcodex.toml";
const DEFAULT_REPEAT_AFTER: Duration = Duration::from_secs(30);
const DEFAULT_PROMPT_PACK: PromptPackName = PromptPackName::Drinking;
const DEFAULT_PROMPT_MODE: PromptMergeMode = PromptMergeMode::Append;

const ALLOWED_TOP_LEVEL_KEYS: &[&str] = &["silence", "prompts", "terminal"];
const ALLOWED_SILENCE_KEYS: &[&str] = &["quiet_after"];
const ALLOWED_PROMPTS_KEYS: &[&str] = &[
    "enabled",
    "repeat_after",
    "max_prompts",
    "pack",
    "mode",
    "custom",
];
const ALLOWED_TERMINAL_KEYS: &[&str] = &["color"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigPaths {
    pub config_file: PathBuf,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
pub struct FileConfig {
    pub silence: Option<FileSilenceConfig>,
    pub prompts: Option<FilePromptsConfig>,
    pub terminal: Option<FileTerminalConfig>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
pub struct FileSilenceConfig {
    pub quiet_after: Option<DurationValue>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
pub struct FilePromptsConfig {
    pub enabled: Option<bool>,
    pub repeat_after: Option<DurationValue>,
    pub max_prompts: Option<usize>,
    pub pack: Option<String>,
    pub mode: Option<String>,
    pub custom: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
pub struct FileTerminalConfig {
    pub color: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CliOverrides {
    pub quiet_after: Option<String>,
    pub repeat_after: Option<String>,
    pub max_prompts: Option<usize>,
    pub prompts_enabled: Option<bool>,
    pub prompt_pack: Option<String>,
    pub prompt_mode: Option<String>,
    pub custom_prompts: Vec<String>,
    pub prompts_file: Option<PathBuf>,
    pub color: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EnvOverrides {
    pub quiet_after: Option<String>,
    pub repeat_after: Option<String>,
    pub max_prompts: Option<String>,
    pub prompts_enabled: Option<String>,
    pub prompt_pack: Option<String>,
    pub prompt_mode: Option<String>,
    pub color: Option<String>,
    pub no_color: bool,
}

impl EnvOverrides {
    pub fn from_env() -> Self {
        Self {
            quiet_after: env::var("DRUNKCODEX_QUIET_AFTER").ok(),
            repeat_after: env::var("DRUNKCODEX_REPEAT_AFTER").ok(),
            max_prompts: env::var("DRUNKCODEX_MAX_PROMPTS").ok(),
            prompts_enabled: env::var("DRUNKCODEX_PROMPTS_ENABLED").ok(),
            prompt_pack: env::var("DRUNKCODEX_PROMPT_PACK").ok(),
            prompt_mode: env::var("DRUNKCODEX_PROMPT_MODE").ok(),
            color: env::var("DRUNKCODEX_COLOR").ok(),
            no_color: env::var("NO_COLOR").is_ok_and(|value| !value.is_empty()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum DurationValue {
    IntegerSeconds(u64),
    Text(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorMode {
    Auto,
    Always,
    Never,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptMergeMode {
    Append,
    Replace,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigWarning {
    pub message: String,
}

impl ConfigWarning {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for ConfigWarning {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedActions {
    pub warnings: Vec<ConfigWarning>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedConfig {
    pub paths: ConfigPaths,
    pub runtime: ResolvedRuntimeConfig,
    pub actions: ResolvedActions,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedRuntimeConfig {
    pub silence: SilenceConfig,
    pub prompts: ResolvedPromptConfig,
    pub terminal: ResolvedTerminalConfig,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedPromptConfig {
    pub enabled: bool,
    pub repeat_after: Duration,
    pub max_prompts: Option<usize>,
    pub pack: PromptPackName,
    pub mode: PromptMergeMode,
    pub custom: Vec<String>,
    pub prompts_file: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedTerminalConfig {
    pub color: ColorMode,
}

#[derive(Debug, Clone)]
struct ResolvedBuilder {
    quiet_after: Duration,
    prompts_enabled: bool,
    repeat_after: Duration,
    max_prompts: Option<usize>,
    prompt_pack: PromptPackName,
    prompt_mode: PromptMergeMode,
    custom_prompts: Vec<String>,
    prompts_file: Option<PathBuf>,
    color: ColorMode,
}

impl Default for ResolvedBuilder {
    fn default() -> Self {
        Self {
            quiet_after: SilenceConfig::default().quiet_after,
            prompts_enabled: true,
            repeat_after: DEFAULT_REPEAT_AFTER,
            max_prompts: None,
            prompt_pack: DEFAULT_PROMPT_PACK,
            prompt_mode: DEFAULT_PROMPT_MODE,
            custom_prompts: Vec::new(),
            prompts_file: None,
            color: ColorMode::Auto,
        }
    }
}

impl ResolvedBuilder {
    fn finish(self, paths: ConfigPaths, warnings: Vec<ConfigWarning>) -> ResolvedConfig {
        ResolvedConfig {
            paths,
            runtime: ResolvedRuntimeConfig {
                silence: SilenceConfig {
                    quiet_after: self.quiet_after,
                },
                prompts: ResolvedPromptConfig {
                    enabled: self.prompts_enabled,
                    repeat_after: self.repeat_after,
                    max_prompts: self.max_prompts,
                    pack: self.prompt_pack,
                    mode: self.prompt_mode,
                    custom: self.custom_prompts,
                    prompts_file: self.prompts_file,
                },
                terminal: ResolvedTerminalConfig { color: self.color },
            },
            actions: ResolvedActions { warnings },
        }
    }
}

pub fn render_effective_config(config: &ResolvedConfig) -> String {
    let (catalog, _) = resolve_prompt_catalog(&config.runtime.prompts);

    format!(
        "\
DrunkCodex effective config
config file: {config_file}
prompt rendering: {prompt_rendering}
quiet after: {quiet_after}
repeat after: {repeat_after}
max prompts: {max_prompts}
prompt pack: {prompt_pack}
prompt mode: {prompt_mode}
prompt count: {prompt_count}
color: {color}
",
        config_file = config.paths.config_file.display(),
        prompt_rendering = render_prompt_enabled(config.runtime.prompts.enabled),
        quiet_after = render_duration(config.runtime.silence.quiet_after),
        repeat_after = render_duration(config.runtime.prompts.repeat_after),
        max_prompts = render_max_prompts(config.runtime.prompts.max_prompts),
        prompt_pack = config.runtime.prompts.pack.as_str(),
        prompt_mode = render_prompt_mode(config.runtime.prompts.mode),
        prompt_count = catalog.len(),
        color = render_color_mode(config.runtime.terminal.color),
    )
}

pub fn default_config_path() -> Result<PathBuf> {
    let project_dirs = ProjectDirs::from("dev", "CastleWr", "DrunkCodex")
        .ok_or_else(|| anyhow!("failed to resolve platform config directory"))?;

    Ok(project_dirs.config_dir().join(CONFIG_FILE_NAME))
}

pub fn load_file_config(path: &Path) -> Result<(Option<FileConfig>, Vec<ConfigWarning>)> {
    if !path.exists() {
        return Ok((None, Vec::new()));
    }

    let contents = fs::read_to_string(path)
        .with_context(|| format!("failed to read config file {}", path.display()))?;
    let warnings = collect_unknown_key_warnings(&contents)?
        .into_iter()
        .map(ConfigWarning::new)
        .collect();
    let config = toml::from_str::<FileConfig>(&contents)
        .with_context(|| format!("failed to parse config file {}", path.display()))?;

    Ok((Some(config), warnings))
}

pub fn load_prompt_file_lines(path: &Path) -> (Vec<String>, Vec<ConfigWarning>) {
    let loaded = load_prompt_file_lines_with_status(path);
    (loaded.prompts, loaded.warnings)
}

pub fn resolve_prompt_catalog(
    config: &ResolvedPromptConfig,
) -> (PromptCatalog, Vec<ConfigWarning>) {
    let mut warnings = Vec::new();
    let mut custom_prompts = non_empty_prompt_lines(&config.custom);
    let mut prompt_file_unavailable = false;

    if let Some(path) = &config.prompts_file {
        let loaded = load_prompt_file_lines_with_status(path);
        prompt_file_unavailable = loaded.unavailable;
        warnings.extend(loaded.warnings);
        custom_prompts.extend(loaded.prompts);
    }

    let selected_pack = PromptCatalog::for_pack(config.pack);
    let mut prompts = match config.mode {
        PromptMergeMode::Append => selected_pack.prompts().to_vec(),
        PromptMergeMode::Replace if prompt_file_unavailable && custom_prompts.is_empty() => {
            selected_pack.prompts().to_vec()
        }
        PromptMergeMode::Replace => Vec::new(),
    };

    prompts.extend(custom_prompts);

    if prompts.is_empty() {
        warnings.push(ConfigWarning::new(
            "warning: empty prompt catalog; using default drinking prompt pack",
        ));
        return (PromptCatalog::for_pack(PromptPackName::Drinking), warnings);
    }

    (PromptCatalog::from_prompts(prompts), warnings)
}

struct LoadedPromptFileLines {
    prompts: Vec<String>,
    warnings: Vec<ConfigWarning>,
    unavailable: bool,
}

fn load_prompt_file_lines_with_status(path: &Path) -> LoadedPromptFileLines {
    let contents = match fs::read_to_string(path) {
        Ok(contents) => contents,
        Err(error) => {
            return LoadedPromptFileLines {
                prompts: Vec::new(),
                warnings: vec![ConfigWarning::new(format!(
                    "warning: prompt file {} could not be read; using selected prompt pack ({error})",
                    path.display()
                ))],
                unavailable: true,
            };
        }
    };

    let mut prompts = Vec::new();
    let mut warnings = Vec::new();

    for (line_index, line) in contents.lines().enumerate() {
        let prompt = line.trim();
        if prompt.is_empty() {
            continue;
        }

        if let Err(message) = validate_prompt_text(prompt) {
            warnings.push(ConfigWarning::new(format!(
                "warning: skipped unsafe prompt line {} from {}: {message}",
                line_index + 1,
                path.display()
            )));
            continue;
        }

        prompts.push(prompt.to_owned());
    }

    LoadedPromptFileLines {
        prompts,
        warnings,
        unavailable: false,
    }
}

fn non_empty_prompt_lines(prompts: &[String]) -> Vec<String> {
    prompts
        .iter()
        .filter_map(|prompt| {
            let prompt = prompt.trim();
            (!prompt.is_empty()).then(|| prompt.to_owned())
        })
        .collect()
}

pub fn resolve_config(cli: CliOverrides) -> Result<ResolvedConfig> {
    let paths = ConfigPaths {
        config_file: default_config_path()?,
    };
    let (file_config, warnings) = load_file_config(&paths.config_file)?;
    let env = EnvOverrides::from_env();

    resolve_config_from_parts_with_warnings(paths, file_config, env, cli, warnings)
}

pub fn resolve_config_from_parts(
    paths: ConfigPaths,
    file_config: Option<FileConfig>,
    env: EnvOverrides,
    cli: CliOverrides,
) -> Result<ResolvedConfig> {
    resolve_config_from_parts_with_warnings(paths, file_config, env, cli, Vec::new())
}

fn resolve_config_from_parts_with_warnings(
    paths: ConfigPaths,
    file_config: Option<FileConfig>,
    env: EnvOverrides,
    cli: CliOverrides,
    mut warnings: Vec<ConfigWarning>,
) -> Result<ResolvedConfig> {
    let mut builder = ResolvedBuilder::default();

    if let Some(file_config) = file_config {
        apply_file_config(&mut builder, file_config)?;
    }

    apply_env_overrides(&mut builder, env)?;
    apply_cli_overrides(&mut builder, cli)?;

    let config = builder.finish(paths, Vec::new());
    let (_, catalog_warnings) = resolve_prompt_catalog(&config.runtime.prompts);
    warnings.extend(catalog_warnings);

    Ok(ResolvedConfig {
        actions: ResolvedActions { warnings },
        ..config
    })
}

pub fn parse_duration_value(value: DurationValue) -> Result<Duration> {
    match value {
        DurationValue::IntegerSeconds(seconds) => positive_duration(Duration::from_secs(seconds)),
        DurationValue::Text(value) => parse_duration_text(&value),
    }
}

pub fn collect_unknown_key_warnings(contents: &str) -> Result<Vec<String>> {
    toml::from_str::<toml::Table>(contents)
        .context("failed to parse TOML while checking unknown keys")?;
    let mut warnings = Vec::new();
    let mut current_table: Option<&str> = None;

    for line in contents.lines() {
        let Some(line) = line.split('#').next() else {
            continue;
        };
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        if line.starts_with('[') && line.ends_with(']') {
            let table_name = line.trim_matches(['[', ']']).trim();
            current_table = Some(table_name);

            if !ALLOWED_TOP_LEVEL_KEYS.contains(&table_name) {
                warnings.push(format!("warning: unknown config table {table_name}"));
            }
            continue;
        }

        let Some((key, _)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();

        match current_table {
            None => {
                if !ALLOWED_TOP_LEVEL_KEYS.contains(&key) {
                    warnings.push(format!("warning: unknown config key {key}"));
                }
            }
            Some("silence") => {
                push_unknown_nested_key_warning(&mut warnings, "silence", key, ALLOWED_SILENCE_KEYS)
            }
            Some("prompts") => {
                push_unknown_nested_key_warning(&mut warnings, "prompts", key, ALLOWED_PROMPTS_KEYS)
            }
            Some("terminal") => push_unknown_nested_key_warning(
                &mut warnings,
                "terminal",
                key,
                ALLOWED_TERMINAL_KEYS,
            ),
            Some(_) => {}
        }
    }

    Ok(warnings)
}

fn push_unknown_nested_key_warning(
    warnings: &mut Vec<String>,
    table: &str,
    key: &str,
    allowed: &[&str],
) {
    if !allowed.contains(&key) {
        warnings.push(format!("warning: unknown config key {table}.{key}"));
    }
}

fn apply_file_config(builder: &mut ResolvedBuilder, config: FileConfig) -> Result<()> {
    if let Some(silence) = config.silence {
        if let Some(quiet_after) = silence.quiet_after {
            builder.quiet_after = parse_duration_for_key("silence.quiet_after", quiet_after)?;
        }
    }

    if let Some(prompts) = config.prompts {
        if let Some(enabled) = prompts.enabled {
            builder.prompts_enabled = enabled;
        }
        if let Some(repeat_after) = prompts.repeat_after {
            builder.repeat_after = parse_duration_for_key("prompts.repeat_after", repeat_after)?;
        }
        if let Some(max_prompts) = prompts.max_prompts {
            builder.max_prompts = Some(validate_max_prompts("prompts.max_prompts", max_prompts)?);
        }
        if let Some(pack) = prompts.pack {
            builder.prompt_pack = validate_prompt_pack("prompts.pack", pack)?;
        }
        if let Some(mode) = prompts.mode {
            builder.prompt_mode = parse_prompt_mode("prompts.mode", &mode)?;
        }
        if let Some(custom) = prompts.custom {
            builder.custom_prompts = validate_custom_prompts("prompts.custom", custom)?;
        }
    }

    if let Some(terminal) = config.terminal {
        if let Some(color) = terminal.color {
            builder.color = parse_color_mode("terminal.color", &color)?;
        }
    }

    Ok(())
}

fn apply_env_overrides(builder: &mut ResolvedBuilder, env: EnvOverrides) -> Result<()> {
    if let Some(quiet_after) = env.quiet_after {
        builder.quiet_after =
            parse_duration_for_key("DRUNKCODEX_QUIET_AFTER", DurationValue::Text(quiet_after))?;
    }
    if let Some(repeat_after) = env.repeat_after {
        builder.repeat_after =
            parse_duration_for_key("DRUNKCODEX_REPEAT_AFTER", DurationValue::Text(repeat_after))?;
    }
    if let Some(max_prompts) = env.max_prompts {
        builder.max_prompts = Some(parse_max_prompts("DRUNKCODEX_MAX_PROMPTS", &max_prompts)?);
    }
    if let Some(enabled) = env.prompts_enabled {
        builder.prompts_enabled = parse_bool("DRUNKCODEX_PROMPTS_ENABLED", &enabled)?;
    }
    if let Some(pack) = env.prompt_pack {
        builder.prompt_pack = validate_prompt_pack("DRUNKCODEX_PROMPT_PACK", pack)?;
    }
    if let Some(mode) = env.prompt_mode {
        builder.prompt_mode = parse_prompt_mode("DRUNKCODEX_PROMPT_MODE", &mode)?;
    }
    if let Some(color) = env.color {
        builder.color = parse_color_mode("DRUNKCODEX_COLOR", &color)?;
    }
    if env.no_color {
        builder.color = ColorMode::Never;
    }

    Ok(())
}

fn apply_cli_overrides(builder: &mut ResolvedBuilder, cli: CliOverrides) -> Result<()> {
    if let Some(quiet_after) = cli.quiet_after {
        builder.quiet_after =
            parse_duration_for_key("cli.quiet_after", DurationValue::Text(quiet_after))?;
    }
    if let Some(repeat_after) = cli.repeat_after {
        builder.repeat_after =
            parse_duration_for_key("cli.repeat_after", DurationValue::Text(repeat_after))?;
    }
    if let Some(max_prompts) = cli.max_prompts {
        builder.max_prompts = Some(validate_max_prompts("cli.max_prompts", max_prompts)?);
    }
    if let Some(enabled) = cli.prompts_enabled {
        builder.prompts_enabled = enabled;
    }
    if let Some(pack) = cli.prompt_pack {
        builder.prompt_pack = validate_prompt_pack("cli.prompt_pack", pack)?;
    }
    if let Some(mode) = cli.prompt_mode {
        builder.prompt_mode = parse_prompt_mode("cli.prompt_mode", &mode)?;
    }
    if !cli.custom_prompts.is_empty() {
        builder
            .custom_prompts
            .extend(validate_custom_prompts("cli.prompt", cli.custom_prompts)?);
    }
    if let Some(prompts_file) = cli.prompts_file {
        builder.prompts_file = Some(prompts_file);
    }
    if let Some(color) = cli.color {
        builder.color = parse_color_mode("cli.color", &color)?;
    }

    Ok(())
}

fn parse_duration_for_key(key: &str, value: DurationValue) -> Result<Duration> {
    parse_duration_value(value).with_context(|| format!("invalid {key}"))
}

fn parse_duration_text(value: &str) -> Result<Duration> {
    let value = value.trim();

    if value.is_empty() {
        bail!("duration must not be empty");
    }

    if let Some(number) = value.strip_suffix("ms") {
        return parse_positive_u64(number)
            .map(Duration::from_millis)
            .and_then(positive_duration);
    }
    if let Some(number) = value.strip_suffix('s') {
        return parse_positive_u64(number)
            .map(Duration::from_secs)
            .and_then(positive_duration);
    }
    if let Some(number) = value.strip_suffix('m') {
        let minutes = parse_positive_u64(number)?;
        let seconds = minutes
            .checked_mul(60)
            .ok_or_else(|| anyhow!("duration is too large"))?;
        return positive_duration(Duration::from_secs(seconds));
    }

    parse_positive_u64(value)
        .map(Duration::from_secs)
        .and_then(positive_duration)
}

fn parse_positive_u64(value: &str) -> Result<u64> {
    let parsed = value.parse::<u64>().map_err(|_| {
        anyhow!("duration must be a positive integer with optional ms, s, or m suffix")
    })?;

    if parsed == 0 {
        bail!("duration must be greater than 0");
    }

    Ok(parsed)
}

fn positive_duration(duration: Duration) -> Result<Duration> {
    if duration.is_zero() {
        bail!("duration must be greater than 0");
    }

    Ok(duration)
}

fn parse_max_prompts(key: &str, value: &str) -> Result<usize> {
    let parsed = value
        .parse::<usize>()
        .with_context(|| format!("invalid {key}: must be a positive integer"))?;

    validate_max_prompts(key, parsed)
}

fn validate_max_prompts(key: &str, value: usize) -> Result<usize> {
    if value == 0 {
        bail!("invalid {key}: must be greater than 0");
    }

    Ok(value)
}

fn parse_bool(key: &str, value: &str) -> Result<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Ok(true),
        "false" | "0" | "no" | "off" => Ok(false),
        _ => bail!("invalid {key}: expected true or false"),
    }
}

fn validate_prompt_pack(key: &str, value: String) -> Result<PromptPackName> {
    if let Some(pack) = PromptPackName::parse(&value) {
        return Ok(pack);
    }

    bail!("invalid {key}: unknown prompt pack '{value}' (expected drinking, hydration, or focus)");
}

fn validate_custom_prompts(key: &str, prompts: Vec<String>) -> Result<Vec<String>> {
    for (index, prompt) in prompts.iter().enumerate() {
        validate_prompt_text(prompt)
            .map_err(|message| anyhow!("invalid {key}[{index}]: {message}"))?;
    }

    Ok(prompts)
}

fn parse_prompt_mode(key: &str, value: &str) -> Result<PromptMergeMode> {
    match value {
        "append" => Ok(PromptMergeMode::Append),
        "replace" => Ok(PromptMergeMode::Replace),
        _ => bail!("invalid {key}: expected append or replace"),
    }
}

fn parse_color_mode(key: &str, value: &str) -> Result<ColorMode> {
    match value {
        "auto" => Ok(ColorMode::Auto),
        "always" => Ok(ColorMode::Always),
        "never" => Ok(ColorMode::Never),
        _ => bail!("invalid {key}: expected auto, always, or never"),
    }
}

pub fn render_prompt_enabled(enabled: bool) -> &'static str {
    if enabled { "on" } else { "off" }
}

pub fn render_duration(duration: Duration) -> String {
    let millis = duration.as_millis();
    if millis % 1000 == 0 {
        format!("{}s", duration.as_secs())
    } else {
        format!("{millis}ms")
    }
}

pub fn render_max_prompts(max_prompts: Option<usize>) -> String {
    match max_prompts {
        Some(max_prompts) => format!("{max_prompts} per quiet stretch"),
        None => "unlimited per quiet stretch".to_owned(),
    }
}

pub fn render_prompt_mode(mode: PromptMergeMode) -> &'static str {
    match mode {
        PromptMergeMode::Append => "append",
        PromptMergeMode::Replace => "replace",
    }
}

pub fn render_color_mode(mode: ColorMode) -> &'static str {
    match mode {
        ColorMode::Auto => "auto",
        ColorMode::Always => "always",
        ColorMode::Never => "never",
    }
}
