use std::env;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{ArgAction, CommandFactory, Parser, ValueHint, error::ErrorKind};

use crate::config::{
    CliOverrides, ColorMode, ResolvedConfig, ResolvedRuntimeConfig, render_color_mode,
    render_duration, render_max_prompts, render_prompt_enabled, render_prompt_mode,
    resolve_prompt_catalog,
};
use crate::prompt::{PromptColor, PromptConfig};

const ABOUT: &str =
    "DrunkCodex renders playful prompts while you wait, wrapping Codex or OpenCode.";

const LONG_ABOUT: &str = "\
DrunkCodex renders playful prompts while you wait, wrapping Codex or OpenCode
in a PTY relay.

DrunkCodex launches your command normally and, in interactive PTY mode, prints
playful drinking-game prompts while the agent works. Codex marks its window
title with a spinner while it works; commands that never do get prompts after
stretches of output silence instead. Full-screen programs get a small box in the
top-right corner that is erased after a few seconds.

When stdin, stdout, and stderr are terminals, it runs the wrapped command in a
PTY-backed interactive relay. In that interactive PTY mode, prompts render only
to DrunkCodex parent-terminal output; prompt bytes are never sent to child stdin
or the child PTY stream.

Under redirects or CI-style non-TTY handles, it uses a conservative fallback
relay and does not render prompts.

It forwards argv, cwd, environment, input, output, exit status, and termination
intent. Prompt rendering can be disabled with --off, ANSI styling can be
disabled with --no-color or NO_COLOR, and --max-prompts caps prompts per
stretch.

Persistent config loading, environment overrides, scalar CLI overrides, and
effective-config inspection are resolved before launch. Local prompt packs,
custom config prompts, inline --prompt values, and --prompts-file lines all feed
the same deterministic prompt catalog.";

const AFTER_HELP: &str = "\
Examples:
  drunkcodex codex
  drunkcodex codex -m gpt-5
  drunkcodex opencode
  drunkcodex opencode ./my-project
  drunkcodex opencode --model provider/model
  drunkcodex opencode run \"Explain this project\"
  drunkcodex --quiet-after 5s opencode
  drunkcodex --dry-run opencode --help
  drunkcodex -- codex --help
  drunkcodex -- opencode --help
  drunkcodex --dry-run codex -m gpt-5
  drunkcodex --show-config
  drunkcodex --quiet-after 5s codex
  drunkcodex --prompt-pack drinking codex
  drunkcodex --prompt-pack hydration codex
  drunkcodex --prompt \"Stretch break.\" --show-config
  drunkcodex --prompts-file ./prompts.txt --dry-run codex
  drunkcodex --off codex
  drunkcodex --no-color codex
  drunkcodex --max-prompts 2 codex

NO_COLOR=1 also disables DrunkCodex prompt ANSI styling unless overridden by
--color.

Config path: DrunkCodex reads drunkcodex.toml from the platform config
directory.";

#[derive(Debug, Parser)]
#[command(
    name = "drunkcodex",
    bin_name = "drunkcodex",
    version,
    about = ABOUT,
    long_about = LONG_ABOUT,
    after_help = AFTER_HELP,
    help_template = "{about-with-newline}\n{usage-heading} {usage}\n\nOptions:\n{options}\nArguments:\n{positionals}{after-help}",
    disable_help_subcommand = true
)]
pub struct Cli {
    /// Print the normalized launch details without starting the child command.
    #[arg(long)]
    pub dry_run: bool,

    /// Print the resolved effective configuration without starting the child command.
    #[arg(long)]
    pub show_config: bool,

    /// Override the wait before the first prompt (work time, or output silence for
    /// commands that do not report work) for this run, such as 5s, 500ms, or 1m.
    #[arg(long, value_name = "DURATION", allow_hyphen_values = true)]
    pub quiet_after: Option<String>,

    /// Override the repeat prompt interval for this run, such as 5s, 500ms, or 1m.
    #[arg(long, value_name = "DURATION", allow_hyphen_values = true)]
    pub repeat_after: Option<String>,

    /// Disable DrunkCodex prompt rendering for this run.
    #[arg(long)]
    pub off: bool,

    /// Disable ANSI styling in DrunkCodex prompt rendering.
    #[arg(long)]
    pub no_color: bool,

    /// Cap prompts per stretch of agent work or output silence.
    #[arg(long, value_name = "COUNT", value_parser = parse_positive_usize, allow_hyphen_values = true)]
    pub max_prompts: Option<usize>,

    /// Control DrunkCodex prompt color handling for this run.
    #[arg(
        long,
        value_name = "auto|always|never",
        value_parser = ["auto", "always", "never"]
    )]
    pub color: Option<String>,

    /// Select the built-in prompt pack for this run.
    #[arg(long, value_name = "drinking|hydration|focus")]
    pub prompt_pack: Option<String>,

    /// Append custom prompts to the selected pack or replace it.
    #[arg(long, value_name = "append|replace")]
    pub prompt_mode: Option<String>,

    /// Add one custom prompt for this run; can be repeated.
    #[arg(
        long,
        value_name = "TEXT",
        action = ArgAction::Append,
        allow_hyphen_values = true
    )]
    pub prompt: Vec<String>,

    /// Read one custom prompt per non-empty line for this run.
    #[arg(long, value_name = "PATH", value_hint = ValueHint::FilePath)]
    pub prompts_file: Option<PathBuf>,

    /// Command to launch, followed by arguments to forward unchanged.
    #[arg(
        value_name = "COMMAND",
        trailing_var_arg = true,
        allow_hyphen_values = true,
        num_args = 0..,
        value_hint = ValueHint::CommandWithArguments
    )]
    pub command: Vec<OsString>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedCli {
    pub dry_run: bool,
    pub show_config: bool,
    pub launch: Option<LaunchSpec>,
    pub cli_overrides: CliOverrides,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchSpec {
    pub program: OsString,
    pub args: Vec<OsString>,
    pub mode: WrapperMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WrapperMode {
    Transparent,
}

impl fmt::Display for WrapperMode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Transparent => formatter.write_str("transparent"),
        }
    }
}

pub fn parse_cli() -> Result<ParsedCli, clap::Error> {
    let cli = Cli::parse();
    parsed_from_cli(cli)
}

pub fn parse_cli_from<I, T>(args: I) -> Result<ParsedCli, clap::Error>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    let cli = Cli::try_parse_from(args)?;
    parsed_from_cli(cli)
}

fn parsed_from_cli(cli: Cli) -> Result<ParsedCli, clap::Error> {
    let launch = if cli.command.is_empty() {
        if cli.show_config && !cli.dry_run {
            None
        } else {
            return Err(missing_command_error());
        }
    } else {
        Some(normalize_command_tail(cli.command)?)
    };

    let cli_overrides = CliOverrides {
        quiet_after: cli.quiet_after,
        repeat_after: cli.repeat_after,
        max_prompts: cli.max_prompts,
        prompts_enabled: cli.off.then_some(false),
        prompt_pack: cli.prompt_pack,
        prompt_mode: cli.prompt_mode,
        custom_prompts: cli.prompt,
        prompts_file: cli.prompts_file,
        color: cli.no_color.then(|| "never".to_owned()).or(cli.color),
    };

    Ok(ParsedCli {
        dry_run: cli.dry_run,
        show_config: cli.show_config,
        launch,
        cli_overrides,
    })
}

pub fn normalize_command_tail(command_tail: Vec<OsString>) -> Result<LaunchSpec, clap::Error> {
    let mut command_tail = command_tail.into_iter();
    let Some(program) = command_tail.next() else {
        return Err(missing_command_error());
    };

    Ok(LaunchSpec {
        program,
        args: command_tail.collect(),
        mode: WrapperMode::Transparent,
    })
}

pub fn prompt_config_from_resolved(runtime: &ResolvedRuntimeConfig) -> PromptConfig {
    let (catalog, _) = resolve_prompt_catalog(&runtime.prompts);

    PromptConfig {
        enabled: runtime.prompts.enabled,
        first_after: runtime.silence.quiet_after,
        repeat_after: runtime.prompts.repeat_after,
        color: match runtime.terminal.color {
            ColorMode::Never => PromptColor::Plain,
            ColorMode::Auto | ColorMode::Always => PromptColor::Styled,
        },
        max_prompts: runtime.prompts.max_prompts,
        catalog,
    }
}

fn missing_command_error() -> clap::Error {
    Cli::command().error(
        ErrorKind::MissingRequiredArgument,
        "missing command to wrap",
    )
}

pub fn render_dry_run(spec: &LaunchSpec, config: &ResolvedConfig) -> Result<String> {
    let cwd = env::current_dir().context("failed to read current working directory")?;
    let resolved = resolve_for_display(&spec.program);
    let forwarded_args = render_forwarded_args(&spec.args);
    let (catalog, _) = resolve_prompt_catalog(&config.runtime.prompts);

    Ok(format!(
        "\
DrunkCodex dry run
attempted command: {command}
resolved executable: {resolved}
forwarded args:{forwarded_args}
cwd: {cwd}
wrapper mode: {mode}
config file: {config_file}
prompt rendering: {prompt_rendering}
quiet after: {quiet_after}
repeat after: {repeat_after}
max prompts: {max_prompts}
prompt pack: {prompt_pack}
prompt mode: {prompt_mode}
prompt count: {prompt_count}
color: {color}
launch: not executed (--dry-run)
",
        command = render_os_arg(&spec.program),
        resolved = resolved.display(),
        cwd = cwd.display(),
        mode = spec.mode,
        config_file = config.paths.config_file.display(),
        prompt_rendering = render_prompt_enabled(config.runtime.prompts.enabled),
        quiet_after = render_duration(config.runtime.silence.quiet_after),
        repeat_after = render_duration(config.runtime.prompts.repeat_after),
        max_prompts = render_max_prompts(config.runtime.prompts.max_prompts),
        prompt_pack = config.runtime.prompts.pack.as_str(),
        prompt_mode = render_prompt_mode(config.runtime.prompts.mode),
        prompt_count = catalog.len(),
        color = render_color_mode(config.runtime.terminal.color),
    ))
}

fn render_forwarded_args(args: &[OsString]) -> String {
    if args.is_empty() {
        return " <none>".to_owned();
    }

    format!(
        "\n{}",
        args.iter()
            .enumerate()
            .map(|(index, arg)| format!("arg{index}={}", render_os_arg(arg)))
            .collect::<Vec<_>>()
            .join("\n")
    )
}

fn render_os_arg(value: &OsStr) -> String {
    format!("{value:?}")
}

fn resolve_for_display(program: &OsStr) -> PathBuf {
    which::which(program).unwrap_or_else(|_| PathBuf::from("<not found on PATH>"))
}

fn parse_positive_usize(value: &str) -> Result<usize, String> {
    let parsed = value
        .parse::<usize>()
        .map_err(|_| "must be a positive integer".to_owned())?;

    if parsed == 0 {
        return Err("must be greater than 0".to_owned());
    }

    Ok(parsed)
}
