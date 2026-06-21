use anyhow::{Context, Result};
use drunkcodex::cli::{parse_cli, prompt_config_from_resolved, render_dry_run};
use drunkcodex::config::{render_effective_config, resolve_config};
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
    let config = resolve_config(parsed.cli_overrides)?;

    for warning in &config.actions.warnings {
        eprintln!("{warning}");
    }

    if parsed.show_config {
        print!("{}", render_effective_config(&config));
        println!("launch: not executed (--show-config)");
        return Ok(0);
    }

    let launch = parsed.launch.as_ref().context("missing command to wrap")?;

    if parsed.dry_run {
        print!("{}", render_dry_run(launch, &config)?);
        return Ok(0);
    }

    let prompt_config = prompt_config_from_resolved(&config.runtime);
    let signals =
        install_signal_handler().context("failed to install DrunkCodex signal handler")?;
    let status =
        run_child_with_signal_cleanup(launch, &signals, config.runtime.silence, prompt_config)?;
    Ok(status.code())
}
