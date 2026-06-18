use std::env;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{CommandFactory, Parser, ValueHint, error::ErrorKind};

use crate::prompt::{PromptColor, PromptConfig, resolve_prompt_color};

const ABOUT: &str =
    "DrunkCodex renders conservative silence prompts while wrapping Codex.";

const LONG_ABOUT: &str = "\
DrunkCodex renders conservative silence prompts while wrapping Codex in a PTY
relay.

DrunkCodex launches Codex normally, watches child-output silence, and prints
low-pressure drinking-game prompts during quiet stretches in interactive PTY
mode.

When stdin, stdout, and stderr are terminals, it runs the wrapped command in a
PTY-backed interactive relay. In that interactive PTY mode, prompts render only
to DrunkCodex parent-terminal output; prompt bytes are never sent to Codex stdin
or the child PTY stream.

Under redirects or CI-style non-TTY handles, it uses a conservative fallback
relay and does not render prompts.

It forwards argv, cwd, environment, input, output, exit status, and termination
intent. Prompt rendering can be disabled with --off, ANSI styling can be
disabled with --no-color or NO_COLOR, and --max-prompts caps prompts per quiet
stretch.

Prompt packs, persistent config loading, custom prompt files, effective-config
inspection, and release packaging are not active yet.";

const AFTER_HELP: &str = "\
Examples:
  drunkcodex codex
  drunkcodex codex -m gpt-5
  drunkcodex -- codex --help
  drunkcodex --dry-run codex -m gpt-5
  drunkcodex --off codex
  drunkcodex --no-color codex
  drunkcodex --max-prompts 2 codex

NO_COLOR=1 also disables DrunkCodex prompt ANSI styling.

Config path: persistent config loading is inactive in Phase 3; later phases
will use a documented drunkcodex.toml config file.";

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

    /// Disable DrunkCodex prompt rendering for this run.
    #[arg(long)]
    pub off: bool,

    /// Disable ANSI styling in DrunkCodex prompt rendering.
    #[arg(long)]
    pub no_color: bool,

    /// Cap prompts per quiet stretch.
    #[arg(long, value_name = "COUNT", value_parser = parse_positive_usize, allow_hyphen_values = true)]
    pub max_prompts: Option<usize>,

    /// Command to launch, followed by arguments to forward unchanged.
    #[arg(
        value_name = "COMMAND",
        required = true,
        trailing_var_arg = true,
        allow_hyphen_values = true,
        num_args = 1..,
        value_hint = ValueHint::CommandWithArguments
    )]
    pub command: Vec<OsString>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedCli {
    pub dry_run: bool,
    pub launch: LaunchSpec,
    pub prompt_config: PromptConfig,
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
    let launch = normalize_command_tail(cli.command)?;
    let no_color_env = env::var("NO_COLOR").ok();
    let prompt_config = PromptConfig {
        enabled: !cli.off,
        color: resolve_prompt_color(cli.no_color, no_color_env.as_deref()),
        max_prompts: cli.max_prompts,
        ..PromptConfig::default()
    };

    Ok(ParsedCli {
        dry_run: cli.dry_run,
        launch,
        prompt_config,
    })
}

pub fn normalize_command_tail(command_tail: Vec<OsString>) -> Result<LaunchSpec, clap::Error> {
    let mut command_tail = command_tail.into_iter();
    let Some(program) = command_tail.next() else {
        return Err(Cli::command().error(
            ErrorKind::MissingRequiredArgument,
            "missing command to wrap",
        ));
    };

    Ok(LaunchSpec {
        program,
        args: command_tail.collect(),
        mode: WrapperMode::Transparent,
    })
}

pub fn render_dry_run(spec: &LaunchSpec, prompt_config: &PromptConfig) -> Result<String> {
    let cwd = env::current_dir().context("failed to read current working directory")?;
    let resolved = resolve_for_display(&spec.program);
    let forwarded_args = render_forwarded_args(&spec.args);
    let prompt_rendering = if prompt_config.enabled { "on" } else { "off" };
    let prompt_color = render_prompt_color(prompt_config.color);
    let max_prompts = render_max_prompts(prompt_config.max_prompts);

    Ok(format!(
        "\
DrunkCodex dry run
attempted command: {command}
resolved executable: {resolved}
forwarded args:{forwarded_args}
cwd: {cwd}
wrapper mode: {mode}
prompt rendering: {prompt_rendering}
prompt color: {prompt_color}
max prompts: {max_prompts}
launch: not executed (--dry-run)
",
        command = render_os_arg(&spec.program),
        resolved = resolved.display(),
        cwd = cwd.display(),
        mode = spec.mode,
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

fn render_prompt_color(color: PromptColor) -> &'static str {
    match color {
        PromptColor::Styled => "styled",
        PromptColor::Plain => "plain",
    }
}

fn render_max_prompts(max_prompts: Option<usize>) -> String {
    match max_prompts {
        Some(max_prompts) => format!("{max_prompts} per quiet stretch"),
        None => "unlimited per quiet stretch".to_owned(),
    }
}
