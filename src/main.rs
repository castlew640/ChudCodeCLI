use anyhow::{Context, Result};
use drunkcodex::cli::{parse_cli, render_dry_run};
use drunkcodex::runner::run_child_with_signal_cleanup;
use drunkcodex::signals::install_signal_handler;

fn main() {
    #[cfg(windows)]
    if let Some(code) = drunkcodex::runner::maybe_run_windows_child_helper() {
        std::process::exit(code);
    }

    let code = match try_main() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("{error}");
            1
        }
    };

    std::process::exit(code);
}

fn try_main() -> Result<i32> {
    let parsed = parse_cli()?;

    if parsed.dry_run {
        print!("{}", render_dry_run(&parsed.launch, &parsed.prompt_config)?);
        return Ok(0);
    }

    let signals =
        install_signal_handler().context("failed to install DrunkCodex signal handler")?;
    let status = run_child_with_signal_cleanup(&parsed.launch, &signals, parsed.prompt_config)?;
    Ok(status.code())
}
