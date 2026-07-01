# Phase 05: packaging-trust-and-release-polish - Pattern Map

**Mapped:** 2026-06-28
**Files analyzed:** 6 new/modified file targets
**Analogs found:** 5 / 6

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|-------------------|------|-----------|----------------|---------------|
| `Cargo.toml` | config | batch | `Cargo.toml` | exact |
| `dist.toml` or `dist-workspace.toml` (conditional if generated outside `Cargo.toml`) | config | batch | `Cargo.toml` | partial |
| `.github/workflows/release.yml` | config | event-driven batch | none in repo | no-local-analog |
| `README.md` | documentation | transform | `README.md` | exact |
| `tests/cli.rs` | test | request-response + file-I/O | `tests/cli.rs` | exact |
| `LICENSE` | documentation/legal | file-I/O | `Cargo.toml` | partial |

## Pattern Assignments

### `Cargo.toml` (config, batch)

**Analog:** `Cargo.toml`

**Package metadata pattern** (lines 1-10):

```toml
[package]
name = "drunkcodex"
version = "0.1.0"
edition = "2024"
description = "A playful terminal wrapper for Codex quiet moments."
license = "MIT"

[[bin]]
name = "drunkcodex"
path = "src/main.rs"
```

**Dependency grouping pattern** (lines 12-26):

```toml
[dependencies]
anyhow = "1.0.102"
clap = { version = "4.6.1", features = ["derive"] }
crossterm = "0.29.0"
ctrlc = { version = "3.5.2", features = ["termination"] }
directories = "6.0.0"
portable-pty = "0.9.0"
serde = { version = "1.0.228", features = ["derive"] }
toml = "1.1.2"
which = "8.0.2"

[dev-dependencies]
assert_cmd = "2.2.2"
predicates = "3.1.4"
tempfile = "3.27.0"
```

**Planner guidance:**

- Add release metadata in the existing `[package]` section, near `description` and `license`.
- Add `repository = "https://github.com/..."` only after the human confirmation checkpoint from `05-RESEARCH.md`; the current git remote uses an SSH alias and does not prove the public HTTPS URL.
- If `dist init` writes `[dist]` into `Cargo.toml`, keep it as a distinct top-level section after the existing dependency sections.
- Do not add runtime dependencies for packaging unless `cargo-dist` generation requires them; release tooling should live in generated config/workflow, not the binary.

---

### `dist.toml` or `dist-workspace.toml` (config, batch; conditional)

**Analog:** `Cargo.toml` for config-file style; no existing cargo-dist config is present.

**Config style to match** (lines 1-26 of `Cargo.toml`):

```toml
[package]
name = "drunkcodex"
version = "0.1.0"
edition = "2024"
description = "A playful terminal wrapper for Codex quiet moments."
license = "MIT"

[dependencies]
anyhow = "1.0.102"
clap = { version = "4.6.1", features = ["derive"] }
```

**Planner guidance:**

- Let `dist init` choose whether release config belongs in `Cargo.toml`, `dist.toml`, or `dist-workspace.toml`.
- Preserve generated cargo-dist structure where possible; edit only to enforce Phase 5 decisions: Linux/macOS artifacts, no Windows artifacts, no Homebrew/npm/package-manager publishing.
- Target triples should be Linux and macOS only unless a later phase reopens Windows validation.
- Because research flagged local `cargo-dist` registry verification as unresolved, insert `checkpoint:human-verify` before installing or accepting generated CI that downloads the tool.

---

### `.github/workflows/release.yml` (config, event-driven batch)

**Analog:** No local workflow analog. `.github/` does not exist in this repo.

**Source to use:** generated `cargo-dist` workflow after the human verification checkpoint.

**Planner guidance:**

- Do not hand-roll tarball/checksum shell scripts; use the generated cargo-dist release workflow.
- Keep the workflow responsibilities narrow: run tests, plan/build release artifacts, generate archives/checksums, and publish on tag-triggered releases.
- Ensure Linux and macOS artifacts are built before README claims those platforms as verified.
- Review generated permissions and prefer least-required `GITHUB_TOKEN` permissions.
- Do not add Windows jobs, package-manager publication, signing, or attestation scope in Phase 5.

---

### `README.md` (documentation, transform)

**Analog:** `README.md`

**Install section to replace** (lines 13-24):

````markdown
## Install From This Repository

DrunkCodex is currently installed only as a local Rust crate:

```sh
cargo install --path .
```

That command builds the binary from the checked-out repository and installs a
`drunkcodex` command through Cargo. Release archives, Homebrew formulas, npm
shims, and other package-manager installs are not active yet.
````

**Usage grammar to preserve** (lines 39-55):

````markdown
Run Codex through the wrapper:

```sh
drunkcodex codex
drunkcodex codex -m gpt-5
```

Use the delimiter form when you want an explicit boundary between DrunkCodex
flags and the command being wrapped:

```sh
drunkcodex -- codex --help
```

Both forms normalize to the same launch contract: DrunkCodex treats the first
command token as the program to launch and forwards the remaining tokens as child
arguments.
````

**Prompt controls / responsible-use anchors** (lines 66-71, 101-111):

```markdown
Implemented prompt controls include `--off`, `--quiet-after`, `--repeat-after`,
`--max-prompts`, `--no-color`, `--color`, `--prompt-pack`, `--prompt-mode`,
repeatable `--prompt`, and `--prompts-file`.

Codex output activity resets prompt state for the next quiet stretch.
Fallback note: fallback and non-TTY sessions do not render prompts.
```

````markdown
Built-in prompts use low-pressure drinking-game language. They are meant as
optional terminal flavor, not instructions or pressure to drink alcohol.

Choose a local built-in prompt pack:

```sh
drunkcodex --prompt-pack hydration codex
drunkcodex --prompt-pack focus codex
```

Built-in pack names are `classic`, `hydration`, and `focus`.
````

**Config example pattern** (lines 167-226):

````markdown
Use `--show-config` to print the exact path and resolved values on your machine:

```sh
drunkcodex --show-config
```

Precedence is:

```text
defaults -> config file -> environment variables -> CLI flags
```
````

```toml
[silence]
quiet_after = "30s"

[prompts]
enabled = true
repeat_after = "30s"
max_prompts = 2
pack = "hydration"
mode = "append"
custom = [
  "Stretch break.",
  "Review the diff.",
]

[terminal]
color = "auto"
```

**Dry-run and smoke-check pattern** (lines 240-265, 301-318):

````markdown
Use `--dry-run` to inspect the launch contract without starting Codex:

```sh
drunkcodex --dry-run codex --help
```

The dry run prints:

- attempted command
- resolved executable path, or `<not found on PATH>`
- forwarded arguments as indexed argv entries
- current working directory
- wrapper mode
- prompt rendering on/off
- config file path
````

```sh
drunkcodex --help
drunkcodex --version
drunkcodex --show-config
drunkcodex --dry-run codex --help
drunkcodex --quiet-after 5s --repeat-after 10s --dry-run codex
drunkcodex --prompt-pack hydration --dry-run codex
drunkcodex --prompt "Stretch break." --show-config
drunkcodex --prompts-file ./prompts.txt --dry-run codex
drunkcodex --off --dry-run codex
drunkcodex --no-color --dry-run codex
NO_COLOR=1 drunkcodex --dry-run codex
drunkcodex --max-prompts 2 --dry-run codex
```

**Credential boundary to promote into a dedicated section** (lines 297-299):

```markdown
DrunkCodex wraps an existing Codex command. It does not ask you to paste OpenAI
credentials, Codex credentials, API keys, or session tokens into DrunkCodex.
Authentication remains whatever your normal `codex` command already uses.
```

**Responsible consumption section to retain and strengthen** (lines 357-361):

```markdown
## Responsible Consumption

The drinking-game theme is optional flavor. DrunkCodex does not enforce limits,
track consumption, or decide what you drink. Use non-alcoholic drinks freely, set
your own boundaries, and stop whenever the joke stops being useful.
```

**Planner guidance:**

- Rewrite the top install story to GitHub release archives plus checksum verification first.
- Keep `cargo install --path .` as fallback/developer source install, not the primary public path.
- Add dedicated `Security and Credentials` section using the existing credential boundary wording.
- Add factual release provenance/checksum copy, not broad security guarantees.
- Add a platform/caveat matrix: Linux/macOS verified after CI passes, fallback/non-TTY prompt disabling, PTY prompt rendering caveat, Windows not release-verified.
- Remove or revise current-boundary text that says release archives are not active once the release workflow exists.
- Keep docs aligned with actual CLI surfaces from `src/cli.rs`, `src/config.rs`, and `src/main.rs`.

---

### `tests/cli.rs` (test, request-response + file-I/O)

**Analog:** `tests/cli.rs`

**Imports pattern** (lines 1-10):

```rust
use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::Path;

use assert_cmd::Command;
use clap::error::ErrorKind;
use drunkcodex::cli::parse_cli_from;
use predicates::{prelude::PredicateBooleanExt, str::contains};
use tempfile::TempDir;
```

**CLI assertion pattern** (lines 12-34):

```rust
#[test]
fn help_shows_phase_three_wrapper_usage() {
    drunkcodex()
        .arg("--help")
        .assert()
        .success()
        .stdout(contains("wrapping Codex in a PTY"))
        .stdout(contains("PTY-backed interactive relay"))
        .stdout(contains("renders conservative silence prompts"))
        .stdout(contains("--dry-run"))
        .stdout(contains("--show-config"))
        .stdout(contains("--quiet-after <DURATION>"))
        .stdout(contains("--repeat-after <DURATION>"))
        .stdout(contains("--color <auto|always|never>"))
        .stdout(contains("--prompt-pack <classic|hydration|focus>"))
        .stdout(contains("--prompt-mode <append|replace>"))
        .stdout(contains("--prompt <TEXT>"))
        .stdout(contains("--prompts-file <PATH>"))
        .stdout(contains("--version"))
        .stdout(contains("drunkcodex codex -m gpt-5"))
        .stdout(contains("drunkcodex -- codex --help"))
        .stdout(contains("drunkcodex --show-config"));
}
```

**README assertion pattern** (lines 143-189):

```rust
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
    assert_contains(&readme, "`classic`, `hydration`, and `focus`");
    assert_contains(&readme, "`--prompt \"Stretch break.\"`");
    assert_contains(&readme, "`--prompts-file ./prompts.txt`");
    assert_contains(&readme, "one prompt per non-empty line");
}
```

**Dry-run assertion pattern** (lines 473-500):

```rust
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
        .stdout(contains("max prompts: 2 per quiet stretch"))
        .stdout(contains("color: never"))
        .stdout(contains("launch: not executed (--dry-run)"));
}
```

**Test helper pattern** (lines 547-568, 635-640):

```rust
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
```

```rust
fn assert_contains(haystack: &str, needle: &str) {
    assert!(
        haystack.contains(needle),
        "expected README to contain {needle:?}"
    );
}
```

**Planner guidance:**

- Add a Phase 5 README assertion test next to the existing Phase 3/4 README tests.
- Use `assert_contains` for required docs claims and negative `!readme.contains(...)` checks for forbidden security/platform overclaims.
- Cover release archives/checksums, `Security and Credentials`, no OpenAI/Codex credentials/API keys/session tokens, responsible-consumption controls, Linux/macOS platform matrix, Windows not release-verified, `--show-config`, `--dry-run`, and `--off`.
- Keep command-output assertions isolated with `drunkcodex()` so config/env state does not leak.

---

### `LICENSE` (documentation/legal, file-I/O)

**Analog:** `Cargo.toml`

**License metadata source** (lines 1-6):

```toml
[package]
name = "drunkcodex"
version = "0.1.0"
edition = "2024"
description = "A playful terminal wrapper for Codex quiet moments."
license = "MIT"
```

**Planner guidance:**

- Add a standard `LICENSE` file matching the existing `license = "MIT"` Cargo metadata.
- Do not change license metadata unless the user explicitly chooses a different license.
- Keep README trust wording factual: the release archive includes source repository metadata, tagged source, checksums, and the license file; this is not an audit or malware-free guarantee.

## Shared Patterns

### CLI Examples As Source Of Truth

**Source:** `src/cli.rs` lines 44-63  
**Apply to:** `README.md`, `tests/cli.rs`

```rust
const AFTER_HELP: &str = "\
Examples:
  drunkcodex codex
  drunkcodex codex -m gpt-5
  drunkcodex -- codex --help
  drunkcodex --dry-run codex -m gpt-5
  drunkcodex --show-config
  drunkcodex --quiet-after 5s codex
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
```

### Effective Config Output

**Source:** `src/config.rs` lines 230-256  
**Apply to:** `README.md`, `tests/cli.rs`

```rust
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
```

### Dry Run Output

**Source:** `src/cli.rs` lines 254-292  
**Apply to:** `README.md`, `tests/cli.rs`

```rust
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
```

### Launch Ordering

**Source:** `src/main.rs` lines 24-50  
**Apply to:** `README.md`, `tests/cli.rs`

```rust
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
```

### Boundary-Based Trust Copy

**Source:** `README.md` lines 267-299  
**Apply to:** `README.md`, release notes, platform caveats

```markdown
Current behavior:

- `drunkcodex codex ...` launches an existing `codex` command found on `PATH`.
- Arguments after `codex` are forwarded as argv values, not joined into a shell
  string.
- The child process inherits the current working directory.
- The child process inherits the parent environment by default.
- When stdin, stdout, and stderr are all terminals, the child runs inside a
  PTY-compatible session.
- Keyboard input is forwarded to the PTY writer during interactive sessions.
- Child PTY output is copied to wrapper stdout as bytes are read.
- In interactive PTY mode, prompt output is serialized with child output through
  DrunkCodex parent-terminal output.
- Prompt bytes are never sent to Codex stdin or the child PTY stream.
```

### Error Handling

**Source:** `src/main.rs` lines 13-18 and `src/config.rs` lines 265-279  
**Apply to:** release/doc examples that describe wrapper failures

```rust
let code = match try_main() {
    Ok(code) => code,
    Err(error) => {
        eprintln!("{error}");
        1
    }
};
```

```rust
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
```

## No Analog Found

Files with no close local match in the codebase. The planner should use `05-RESEARCH.md` cargo-dist/GitHub Actions guidance and generated output instead of copying local code.

| File | Role | Data Flow | Reason |
|------|------|-----------|--------|
| `.github/workflows/release.yml` | config | event-driven batch | No `.github/` directory or workflow exists yet; use generated `cargo-dist` workflow after human verification. |

## Metadata

**Analog search scope:** repo root, `src/`, `tests/`, `.github/`, root manifest/docs files  
**Files scanned:** 20 repo files from `rg --files`, plus absence checks for `.github` and `LICENSE*`  
**Project skills:** none found under `.codex/skills/` or `.agents/skills/`  
**Pattern extraction date:** 2026-06-28
