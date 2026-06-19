# Phase 1: Transparent Wrapper Core - Research

**Researched:** 2026-06-16  
**Domain:** Rust CLI wrapper, child process lifecycle, argument forwarding, initial crate scaffolding  
**Confidence:** MEDIUM

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions
## Implementation Decisions

### Launch Contract
- **D-01:** Support both `drunkcodex codex ...` and `drunkcodex -- codex ...`; document `drunkcodex codex ...` as the main path and treat the delimiter form as an escape hatch for ambiguous argument forwarding.
- **D-02:** `drunkcodex codex` with no additional Codex args must launch plain `codex` with no extra args.
- **D-03:** Phase 1 help should describe implemented behavior only: wrapper usage, `--help`, `--version`, examples, and opt-in diagnostics. Future prompt/config behavior may be mentioned only when clearly labeled as not active until later phases.
- **D-04:** Include opt-in diagnostics, likely a dry-run/debug-style path, that reports the resolved command, forwarded args, cwd, and wrapper mode without launching Codex. Normal sessions should not print a launch summary.

### Lifecycle Rules
- **D-05:** Preserve child exit codes exactly: if Codex exits with code `N`, DrunkCodex exits `N`.
- **D-06:** If Codex terminates by signal, report the signal clearly and use a conventional non-zero mapped status where the platform requires numeric process exits.
- **D-07:** If the Codex command cannot be found or launched, print a concise DrunkCodex stderr error before spawn, include the attempted command, suggest checking `PATH` or the delimiter form, and exit non-zero.
- **D-08:** On Ctrl-C/SIGTERM, forward termination intent to the child, wait briefly for child exit, then exit with a signal-aware status. Tests should prove no child is left running.
- **D-09:** Spawn Codex with the exact current working directory and inherited environment by default. DrunkCodex should not request credentials, filter credentials, or change env/path behavior in Phase 1.

### Install Baseline
- **D-10:** Phase 1 should produce a normal Rust crate binary that can be installed from the local repo with Cargo, producing a `drunkcodex` command. Release archives, Homebrew, npm shims, and polished distribution belong to Phase 5.
- **D-11:** Create a standard minimal Rust CLI crate with `Cargo.toml`, `src/main.rs`, focused modules as needed for CLI/runner behavior, and tests around parser, forwarding, and lifecycle behavior.
- **D-12:** Avoid speculative modules for later phases. Do not scaffold empty config, prompt, PTY, terminal rendering, or silence-state modules until those phases need them.
- **D-13:** Add a minimal current README covering local Cargo install, wrapper usage, help/version, diagnostics, and clear notes that prompts/config arrive later.
- **D-14:** Use fake child command tests/fixtures to verify argv forwarding, cwd/env preservation, exit status propagation, missing-command errors, and signal/orphan behavior without requiring real Codex in automated tests.

### the agent's Discretion
- The exact diagnostics flag/subcommand name is flexible, but it must be opt-in and suitable for tests/troubleshooting.
- The planner may choose the smallest module split that keeps parser and runner behavior testable without creating placeholder architecture for later phases.

### Deferred Ideas (OUT OF SCOPE)
## Deferred Ideas

None — discussion stayed within phase scope.
</user_constraints>

## Summary

Phase 1 should build a minimal Rust binary crate that behaves like a transparent launcher for `codex`, with only enough structure to parse wrapper flags, split the target command and forwarded arguments, spawn the child with inherited cwd/env/stdio, report launch failures, propagate child status, and handle interruption without leaving an orphaned child. [VERIFIED: codebase grep] The repo currently has planning artifacts only and no existing `Cargo.toml`, `src/`, `tests/`, or README implementation files. [VERIFIED: codebase grep]

The correct Phase 1 primitive is `std::process::Command::spawn` plus `Child::wait`, not output capture or PTY relay. [CITED: https://doc.rust-lang.org/std/process/struct.Command.html] Rust std docs state that `spawn` returns a child handle and inherits stdin/stdout/stderr by default, while `output` captures stdout/stderr and closes stdin, which would be wrong for a transparent wrapper. [CITED: https://doc.rust-lang.org/std/process/struct.Command.html]

**Primary recommendation:** Scaffold the smallest testable Rust CLI: `cli` for parse/diagnostics, `runner` for spawn/wait/status mapping, `signals` for Ctrl-C/SIGTERM forwarding, and fake-child integration tests; do not add PTY, prompt, silence, config, or terminal-rendering modules in this phase. [VERIFIED: codebase grep]

## Project Constraints (from AGENTS.md)

- DrunkCodex is a terminal-first CLI wrapper around Codex, not a desktop or editor UI. [VERIFIED: AGENTS.md]
- v1 triggering must use observable silence and must not depend on live token usage or private Codex internals. [VERIFIED: AGENTS.md]
- Prompt behavior must be non-disruptive and must not corrupt Codex output; Phase 1 should not implement prompts. [VERIFIED: AGENTS.md]
- Persistent configuration plus CLI overrides are a project constraint, but config loading is deferred out of Phase 1 except for README notes clearly labeling future behavior. [VERIFIED: AGENTS.md]
- Built-in prompt tone should be funny and configurable in later phases; Phase 1 help should describe implemented wrapper behavior only. [VERIFIED: AGENTS.md]
- README must eventually include responsible consumption expectations because v1 does not enforce limits; Phase 1 README should state prompts/config arrive later. [VERIFIED: AGENTS.md]
- Before file-changing implementation work, use a GSD workflow entry point such as `/gsd-execute-phase`; this research file was produced as a GSD research artifact for planning. [VERIFIED: AGENTS.md]

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| CLI-01 | User can install and run a `drunkcodex` command from the shell. [VERIFIED: .planning/REQUIREMENTS.md] | Cargo supports installing a local binary package via `cargo install --path path`, and the phase should create a normal binary crate. [CITED: https://doc.rust-lang.org/cargo/commands/cargo-install.html] |
| CLI-02 | User can run `drunkcodex --help` and see wrapper command, key flags, config path, and examples. [VERIFIED: .planning/REQUIREMENTS.md] | `clap` [WARNING: flagged as suspicious - verify before using.] provides generated help/version behavior and is the Rust CLI parser already chosen in project stack research. [CITED: https://docs.rs/clap/latest/clap/] |
| CLI-03 | User can run `drunkcodex --version` and see the installed version. [VERIFIED: .planning/REQUIREMENTS.md] | `clap` [WARNING: flagged as suspicious - verify before using.] derives version metadata from Cargo package metadata when configured with `#[command(version)]`. [CITED: https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html] |
| CLI-04 | User can run `drunkcodex codex ...` and have all arguments after `codex` forwarded. [VERIFIED: .planning/REQUIREMENTS.md] | `clap` [WARNING: flagged as suspicious - verify before using.] supports variable trailing arguments and external subcommands; tests must cover hyphenated forwarded args and `--` delimiter behavior. [CITED: https://docs.rs/clap/latest/clap/struct.Arg.html] |
| CLI-05 | User receives actionable non-zero error when Codex cannot be resolved or launched. [VERIFIED: .planning/REQUIREMENTS.md] | Use preflight command resolution for diagnostics and handle `Command::spawn` errors before waiting on a child. [CITED: https://doc.rust-lang.org/std/process/struct.Command.html] |
| WRAP-03 | DrunkCodex exits with the Codex child process exit code when Codex exits normally. [VERIFIED: .planning/REQUIREMENTS.md] | `ExitStatus::code()` returns the process exit code when the child exited normally. [CITED: https://doc.rust-lang.org/std/process/struct.ExitStatus.html] |
| WRAP-04 | DrunkCodex forwards interrupt/termination intent so Ctrl-C does not leave an orphaned Codex process. [VERIFIED: .planning/REQUIREMENTS.md] | `ctrlc` [WARNING: flagged as suspicious - verify before using.] handles Ctrl-C cross-platform and can include SIGTERM/SIGHUP on Unix through its `termination` feature. [CITED: https://docs.rs/ctrlc/latest/ctrlc/] |
| WRAP-05 | DrunkCodex preserves current working directory and inherited environment for the wrapped Codex command. [VERIFIED: .planning/REQUIREMENTS.md] | `Command` can set `current_dir`, set or clear env, and by default inherits the parent process environment unless changed. [CITED: https://doc.rust-lang.org/std/process/struct.Command.html] |
</phase_requirements>

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|--------------|----------------|-----------|
| CLI help/version/install shape | CLI Binary | Cargo Package | `clap` [WARNING: flagged as suspicious - verify before using.] and Cargo metadata own user-facing command discovery and installed binary identity. [CITED: https://docs.rs/clap/latest/clap/] |
| Wrapper argument splitting | CLI Binary | Runner | The CLI layer must decide which tokens are DrunkCodex flags and which tokens belong to Codex before runner launch. [CITED: https://docs.rs/clap/latest/clap/struct.Arg.html] |
| Child process launch | Runner / OS Process | CLI Binary | `std::process::Command` owns spawn, cwd, env, stdio inheritance, and child handle creation. [CITED: https://doc.rust-lang.org/std/process/struct.Command.html] |
| Exit status propagation | Runner / OS Process | CLI Binary | The runner should convert `ExitStatus` into the process status returned by `main`. [CITED: https://doc.rust-lang.org/std/process/struct.ExitStatus.html] |
| Signal and orphan prevention | Runner / OS Process | Test Harness | `ctrlc` [WARNING: flagged as suspicious - verify before using.] can observe wrapper termination intent; the runner must forward or terminate the child and wait. [CITED: https://docs.rs/ctrlc/latest/ctrlc/] |
| Diagnostics without launch | CLI Binary | Command Resolver | Diagnostics are an opt-in wrapper concern and should not print during normal child sessions. [VERIFIED: .planning/phases/01-transparent-wrapper-core/01-CONTEXT.md] |
| README install/use proof | Documentation | Cargo Package | Phase 1 docs should cover only local Cargo install, help/version, diagnostics, and no-prompt/no-config status. [VERIFIED: .planning/phases/01-transparent-wrapper-core/01-CONTEXT.md] |

## Standard Stack

### Core

| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| Rust stable | 1.96.0 docs current on 2026-06-16 | Language/runtime for first binary crate | Rust official install guidance recommends rustup for managing Rust toolchains, and Cargo can install local binary packages. [CITED: https://rust-lang.org/tools/install/] |
| `clap` [WARNING: flagged as suspicious - verify before using.] | 4.6.1 | Parse `drunkcodex`, generate help/version, support forwarded command tail | `clap` docs describe Rust command-line argument parsing, derive support, help/version generation, and command builder settings. [CITED: https://docs.rs/clap/latest/clap/] |
| `anyhow` [WARNING: flagged as suspicious - verify before using.] | 1.0.102 | Application-level contextual errors | `anyhow` docs recommend `Result<T, anyhow::Error>` for fallible application code and `.context(...)` for troubleshooting context. [CITED: https://docs.rs/anyhow/latest/anyhow/] |
| `ctrlc` [WARNING: flagged as suspicious - verify before using.] | 3.5.2 with `termination` feature | Observe Ctrl-C and Unix termination intent | `ctrlc` docs describe cross-platform Ctrl-C handling and a termination feature for SIGTERM/SIGHUP on Unix. [CITED: https://docs.rs/ctrlc/latest/ctrlc/] |
| `which` [WARNING: flagged as suspicious - verify before using.] | 8.0.2 | Resolve executable path for opt-in diagnostics and preflight errors | `which` docs describe finding executable binaries by name, matching Phase 1 dry-run diagnostics needs. [CITED: https://docs.rs/which/latest/which/] |

### Supporting

| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| `assert_cmd` [WARNING: flagged as suspicious - verify before using.] | 2.2.2 | Integration tests for CLI binary, output, stdin, env, cwd, timeouts, and exit code assertions | Use for `--help`, `--version`, dry-run, fake child command, and exit-code tests. [CITED: https://docs.rs/assert_cmd/latest/assert_cmd/] |
| `tempfile` [WARNING: flagged as suspicious - verify before using.] | 3.27.0 | Isolated temporary directories and files for fake child scripts and cwd/env assertions | Use for test fixtures that must not touch the developer's real cwd or config paths. [CITED: https://docs.rs/tempfile/latest/tempfile/] |
| `predicates` [WARNING: flagged as suspicious - verify before using.] | 3.1.4 | Readable stdout/stderr assertions with `assert_cmd` [WARNING: flagged as suspicious - verify before using.] | Use for actionable error text and help/version content assertions. [CITED: https://docs.rs/predicates/latest/predicates/] |

### Alternatives Considered

| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| `std::process::Command::spawn` with inherited stdio | PTY via `portable-pty` | PTY is required for Phase 2 terminal-compatible relay, but Phase 1 explicitly excludes PTY relay and should prove transparent command launch first. [VERIFIED: .planning/phases/01-transparent-wrapper-core/01-CONTEXT.md] |
| `clap` [WARNING: flagged as suspicious - verify before using.] trailing/external command parsing | Manual `std::env::args_os()` parsing | Manual parsing may preserve raw tokens, but it loses generated help/version behavior and increases parser edge-case risk. [CITED: https://clig.dev/] |
| `ctrlc` [WARNING: flagged as suspicious - verify before using.] | Ad hoc platform-specific signal code | `ctrlc` centralizes cross-platform Ctrl-C handling and Unix termination support behind a documented crate API. [CITED: https://docs.rs/ctrlc/latest/ctrlc/] |
| `which` [WARNING: flagged as suspicious - verify before using.] preflight diagnostics | Let `Command::spawn` fail only | Spawn failure is necessary to handle, but preflight resolution gives the locked dry-run requirement a resolved path without launching Codex. [VERIFIED: .planning/phases/01-transparent-wrapper-core/01-CONTEXT.md] |

**Installation:**
```bash
cargo add clap --features derive
cargo add anyhow
cargo add ctrlc --features termination
cargo add which
cargo add --dev assert_cmd tempfile predicates
```

The planner must put a human verification checkpoint before running these install commands because the package-legitimacy seam returned `SUS` for every external crate. [VERIFIED: gsd-tools package-legitimacy check]

**Version verification:** docs.rs pages were opened on 2026-06-16 and showed `clap` [WARNING: flagged as suspicious - verify before using.] 4.6.1, `anyhow` [WARNING: flagged as suspicious - verify before using.] 1.0.102, `ctrlc` [WARNING: flagged as suspicious - verify before using.] 3.5.2, `which` [WARNING: flagged as suspicious - verify before using.] 8.0.2, `assert_cmd` [WARNING: flagged as suspicious - verify before using.] 2.2.2, `tempfile` [WARNING: flagged as suspicious - verify before using.] 3.27.0, and `predicates` [WARNING: flagged as suspicious - verify before using.] 3.1.4. [CITED: https://docs.rs/clap/latest/clap/] [CITED: https://docs.rs/anyhow/latest/anyhow/] [CITED: https://docs.rs/ctrlc/latest/ctrlc/] [CITED: https://docs.rs/which/latest/which/] [CITED: https://docs.rs/assert_cmd/latest/assert_cmd/] [CITED: https://docs.rs/tempfile/latest/tempfile/] [CITED: https://docs.rs/predicates/latest/predicates/]

## Package Legitimacy Audit

> The required package-legitimacy seam was run for all recommended crates. It returned `SUS` for every crate because registry age, downloads, and repository metadata were unavailable in this runtime; docs.rs pages independently confirmed crate names and current docs, but the planner must still insert a human verification checkpoint before installing because the seam verdict is not `OK`. [VERIFIED: gsd-tools package-legitimacy check]

| Package | Registry | Age | Downloads | Source Repo | Verdict | Disposition |
|---------|----------|-----|-----------|-------------|---------|-------------|
| `clap` [WARNING: flagged as suspicious — verify before using.] | crates.io | unknown-seam | unknown-seam | unknown-seam; docs.rs links repository | SUS | Flagged — planner must add checkpoint |
| `anyhow` [WARNING: flagged as suspicious — verify before using.] | crates.io | unknown-seam | unknown-seam | unknown-seam; docs.rs links repository | SUS | Flagged — planner must add checkpoint |
| `ctrlc` [WARNING: flagged as suspicious — verify before using.] | crates.io | unknown-seam | unknown-seam | unknown-seam; docs.rs links repository | SUS | Flagged — planner must add checkpoint |
| `which` [WARNING: flagged as suspicious — verify before using.] | crates.io | unknown-seam | unknown-seam | unknown-seam; docs.rs links repository | SUS | Flagged — planner must add checkpoint |
| `assert_cmd` [WARNING: flagged as suspicious — verify before using.] | crates.io | unknown-seam | unknown-seam | unknown-seam; docs.rs links repository | SUS | Flagged — planner must add checkpoint |
| `tempfile` [WARNING: flagged as suspicious — verify before using.] | crates.io | unknown-seam | unknown-seam | unknown-seam; docs.rs links repository | SUS | Flagged — planner must add checkpoint |
| `predicates` [WARNING: flagged as suspicious — verify before using.] | crates.io | unknown-seam | unknown-seam | unknown-seam; docs.rs links repository | SUS | Flagged — planner must add checkpoint |

**Packages removed due to [SLOP] verdict:** none. [VERIFIED: gsd-tools package-legitimacy check]  
**Packages flagged as suspicious [SUS]:** `clap` [WARNING: flagged as suspicious - verify before using.], `anyhow` [WARNING: flagged as suspicious - verify before using.], `ctrlc` [WARNING: flagged as suspicious - verify before using.], `which` [WARNING: flagged as suspicious - verify before using.], `assert_cmd` [WARNING: flagged as suspicious - verify before using.], `tempfile` [WARNING: flagged as suspicious - verify before using.], `predicates` [WARNING: flagged as suspicious - verify before using.]. [VERIFIED: gsd-tools package-legitimacy check]

*Packages discovered via WebSearch or training data that have not been verified against an authoritative source are tagged `[ASSUMED]` and the planner must gate each install behind a `checkpoint:human-verify` task.*

## Architecture Patterns

### System Architecture Diagram

```text
User shell
  -> drunkcodex CLI parser
       -> wrapper flags: --help / --version / --dry-run
       -> command tail: codex [forwarded args...]
  -> command resolver
       -> dry-run path: print resolved command, forwarded args, cwd, mode; exit 0
       -> launch path: build std::process::Command
  -> runner
       -> current_dir = process cwd
       -> env = inherited process env
       -> stdin/stdout/stderr = inherited
       -> spawn child
            -> spawn failure: DrunkCodex stderr error; non-zero wrapper exit
            -> child running: wait for child or signal request
                 -> child exit code: wrapper exits same code
                 -> child signal: report signal; wrapper exits mapped non-zero status
                 -> wrapper Ctrl-C/SIGTERM: request child termination, wait briefly, prevent orphan
```

### Recommended Project Structure

```text
Cargo.toml              # package metadata, binary crate, dependencies
README.md               # local install, wrapper usage, diagnostics, future behavior note
src/
├── main.rs             # thin entrypoint; parse, run, map errors/status
├── cli.rs              # clap parser and command-tail normalization
├── runner.rs           # Command spawn/wait, cwd/env/stdio, status mapping
└── signals.rs          # Ctrl-C/SIGTERM coordination around a running child
tests/
├── cli.rs              # help/version/parse/dry-run tests
├── runner.rs           # fake child forwarding, cwd/env, missing command, exit code tests
└── fixtures/           # tiny fake child programs/scripts created or generated by tests
```

This split is intentionally smaller than the full v1 architecture because Phase 1 excludes config, PTY relay, prompt rendering, silence state, and terminal styling. [VERIFIED: .planning/phases/01-transparent-wrapper-core/01-CONTEXT.md]

### Pattern 1: Explicit Command Tail Normalization

**What:** Normalize both `drunkcodex codex ...` and `drunkcodex -- codex ...` into a `LaunchSpec { program, args }`. [VERIFIED: .planning/phases/01-transparent-wrapper-core/01-CONTEXT.md]  
**When to use:** Use for all launch and dry-run paths before any child process is spawned. [VERIFIED: .planning/phases/01-transparent-wrapper-core/01-CONTEXT.md]  
**Example:**
```rust
// Source: https://docs.rs/clap/latest/clap/struct.Arg.html
Command::new("drunkcodex")
    .trailing_var_arg(true)
    .arg(
        Arg::new("command")
            .num_args(1..)
            .value_hint(ValueHint::CommandWithArguments),
    );
```

### Pattern 2: Spawn Inherited, Then Wait

**What:** Use `Command::new(program).args(args).current_dir(env::current_dir()?).spawn()?` and then `child.wait()?`. [CITED: https://doc.rust-lang.org/std/process/struct.Command.html]  
**When to use:** Use for Phase 1 normal launches to preserve the parent's stdio behavior without capture. [CITED: https://doc.rust-lang.org/std/process/struct.Command.html]  
**Example:**
```rust
// Source: https://doc.rust-lang.org/std/process/struct.Command.html
let mut child = Command::new(&spec.program)
    .args(&spec.args)
    .current_dir(&cwd)
    .spawn()
    .with_context(|| format!("failed to launch {}", spec.program))?;

let status = child.wait().context("failed while waiting for child process")?;
```

### Pattern 3: Signal Request Flag plus Child Cleanup

**What:** Install one `ctrlc` [WARNING: flagged as suspicious - verify before using.] handler early; have it set an atomic flag or notify a channel, and let runner-owned code terminate/wait for the child. [CITED: https://docs.rs/ctrlc/latest/ctrlc/]  
**When to use:** Use while the child is running; avoid doing complex child mutation directly inside the signal handler. [CITED: https://docs.rs/ctrlc/latest/ctrlc/]  
**Example:**
```rust
// Source: https://docs.rs/ctrlc/latest/ctrlc/
let interrupted = Arc::new(AtomicBool::new(false));
let flag = interrupted.clone();
ctrlc::set_handler(move || {
    flag.store(true, Ordering::SeqCst);
})?;
```

### Anti-Patterns to Avoid

- **Capturing child output with `Command::output`:** It captures output and closes stdin by default, which breaks transparent interactive launch behavior. [CITED: https://doc.rust-lang.org/std/process/struct.Command.html]
- **Shell string launch:** Building one shell command string creates quoting and injection ambiguity; use argv-based `Command::new(...).args(...)`. [CITED: https://doc.rust-lang.org/std/process/struct.Command.html]
- **Parsing future prompt/config flags now:** Phase 1 help should describe implemented behavior only, with future behavior clearly labeled as inactive. [VERIFIED: .planning/phases/01-transparent-wrapper-core/01-CONTEXT.md]
- **Adding empty future modules:** The context explicitly forbids placeholder config, prompt, PTY, terminal rendering, or silence-state modules in Phase 1. [VERIFIED: .planning/phases/01-transparent-wrapper-core/01-CONTEXT.md]

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| CLI parser/help/version | Custom parser over `env::args` | `clap` [WARNING: flagged as suspicious - verify before using.] | CLI guidelines recommend argument parsing libraries; `clap` handles help/version and common parser behavior. [CITED: https://clig.dev/] |
| Child process launch | Shell command strings | `std::process::Command` | `Command` supports argv, cwd, env, inherited stdio, spawn, and wait directly. [CITED: https://doc.rust-lang.org/std/process/struct.Command.html] |
| Error context | Raw `io::Error` strings everywhere | `anyhow::Context` [WARNING: flagged as suspicious - verify before using.] | `anyhow` documents contextual error messages for application troubleshooting. [CITED: https://docs.rs/anyhow/latest/anyhow/] |
| Ctrl-C/SIGTERM observation | Platform-specific signal boilerplate | `ctrlc` [WARNING: flagged as suspicious - verify before using.] with `termination` feature | `ctrlc` documents cross-platform Ctrl-C and Unix termination feature behavior. [CITED: https://docs.rs/ctrlc/latest/ctrlc/] |
| CLI integration assertions | Manual process spawning and brittle string comparisons | `assert_cmd` [WARNING: flagged as suspicious - verify before using.] + `predicates` [WARNING: flagged as suspicious - verify before using.] | `assert_cmd` provides binary lookup, args/env/current_dir, timeout, and exit/stdout/stderr assertions. [CITED: https://docs.rs/assert_cmd/latest/assert_cmd/] |

**Key insight:** Phase 1 is a trust boundary, not a feature playground; every task should prove that `drunkcodex codex ...` behaves like a predictable parent process around Codex. [VERIFIED: .planning/ROADMAP.md]

## Common Pitfalls

### Pitfall 1: Wrapper Eats Codex Flags
**What goes wrong:** A Codex flag after `codex` is parsed as a DrunkCodex flag or rejected before reaching Codex. [VERIFIED: .planning/research/PITFALLS.md]  
**Why it happens:** Wrapper parsers often fail to model external command tails and hyphenated values. [CITED: https://docs.rs/clap/latest/clap/struct.Arg.html]  
**How to avoid:** Normalize the entire command tail once and add tests for `drunkcodex codex --help`, `drunkcodex codex -m model`, and `drunkcodex -- codex --flag value`. [VERIFIED: .planning/phases/01-transparent-wrapper-core/01-CONTEXT.md]  
**Warning signs:** Parser errors mention DrunkCodex when the invalid token was intended for Codex. [VERIFIED: .planning/research/PITFALLS.md]

### Pitfall 2: Output Capture Breaks Transparency
**What goes wrong:** Codex output is delayed, stdin closes, or interactive behavior changes. [VERIFIED: .planning/research/PITFALLS.md]  
**Why it happens:** `Command::output` captures stdout/stderr and does not inherit stdin. [CITED: https://doc.rust-lang.org/std/process/struct.Command.html]  
**How to avoid:** Use `spawn`/`wait` with inherited stdio in Phase 1 and reserve PTY relay for Phase 2. [CITED: https://doc.rust-lang.org/std/process/struct.Command.html]  
**Warning signs:** Fake child tests that require stdin fail or output appears only after child exit. [CITED: https://docs.rs/assert_cmd/latest/assert_cmd/]

### Pitfall 2.5: Forwarded Args Become a Stringly Shell Command
**What goes wrong:** Arguments with spaces, quotes, glob characters, or platform-specific bytes are reinterpreted before Codex receives them. [CITED: https://doc.rust-lang.org/std/process/struct.Command.html]  
**Why it happens:** Wrapper code concatenates args into one string or uses a shell-like mental model. [CITED: https://doc.rust-lang.org/std/process/struct.Command.html]  
**How to avoid:** Keep program and args separate all the way into `Command::new(program).args(args)`, and prefer `OsString`/`OsStr` in the runner boundary because `Command::arg` and `Command::args` accept `AsRef<OsStr>`. [CITED: https://doc.rust-lang.org/std/process/struct.Command.html]  
**Warning signs:** Tests assert a joined string instead of an argv vector, or fake child output shows quote characters that the shell would normally remove. [ASSUMED]

### Pitfall 3: Exit Status Is Replaced by Wrapper Success
**What goes wrong:** `drunkcodex` exits `0` even when the child exits non-zero. [VERIFIED: .planning/research/PITFALLS.md]  
**Why it happens:** The wrapper treats successful wait completion as a successful child run. [CITED: https://doc.rust-lang.org/std/process/struct.ExitStatus.html]  
**How to avoid:** Distinguish "wait call succeeded" from "child status was successful" and return the child code exactly when `ExitStatus::code()` is present. [CITED: https://doc.rust-lang.org/std/process/struct.ExitStatus.html]  
**Warning signs:** Tests check `.success()` for a child that intentionally exits `42`. [CITED: https://docs.rs/assert_cmd/latest/assert_cmd/]

### Pitfall 4: Signal Handling Leaves an Orphan
**What goes wrong:** Interrupting the wrapper leaves fake Codex or real Codex still running. [VERIFIED: .planning/ROADMAP.md]  
**Why it happens:** Parent-directed signals may not cleanly terminate a separately spawned child on every platform and context. [ASSUMED]  
**How to avoid:** Use `ctrlc` [WARNING: flagged as suspicious - verify before using.] to detect Ctrl-C/termination intent, request child shutdown, wait briefly, and force cleanup if the child does not exit. [CITED: https://docs.rs/ctrlc/latest/ctrlc/]  
**Warning signs:** A test child writes a pid file and is still alive after wrapper termination. [VERIFIED: .planning/phases/01-transparent-wrapper-core/01-CONTEXT.md]

### Pitfall 5: Diagnostics Leak Too Much
**What goes wrong:** Normal sessions print cwd, env, or command summaries before launching Codex. [VERIFIED: .planning/phases/01-transparent-wrapper-core/01-CONTEXT.md]  
**Why it happens:** Debug output is implemented as a normal launch preamble. [ASSUMED]  
**How to avoid:** Make diagnostics opt-in and report resolved command, forwarded args, cwd, and mode without printing inherited environment values. [VERIFIED: .planning/phases/01-transparent-wrapper-core/01-CONTEXT.md]  
**Warning signs:** `drunkcodex codex ...` emits DrunkCodex text before Codex starts. [VERIFIED: .planning/phases/01-transparent-wrapper-core/01-CONTEXT.md]

## Code Examples

### Help and Version Derive
```rust
// Source: https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html
#[derive(clap::Parser, Debug)]
#[command(name = "drunkcodex", version, about)]
struct Cli {
    #[arg(long)]
    dry_run: bool,
}
```

### Status Mapping
```rust
// Source: https://doc.rust-lang.org/std/process/struct.ExitStatus.html
fn status_code(status: std::process::ExitStatus) -> i32 {
    if let Some(code) = status.code() {
        return code;
    }

    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        if let Some(signal) = status.signal() {
            return 128 + signal;
        }
    }

    1
}
```

### CLI Integration Test Shape
```rust
// Source: https://docs.rs/assert_cmd/latest/assert_cmd/
use assert_cmd::Command;
use predicates::str::contains;

#[test]
fn missing_command_is_actionable() {
    let mut cmd = Command::cargo_bin("drunkcodex").unwrap();
    cmd.args(["definitely-not-codex"])
        .assert()
        .failure()
        .stderr(contains("definitely-not-codex"));
}
```

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| Hand-written CLI parsing for wrappers | Use a parser library such as Rust `clap` [WARNING: flagged as suspicious - verify before using.] | Current CLI guideline guidance | Planner should test parser boundaries rather than writing a bespoke parser. [CITED: https://clig.dev/] |
| Capture child output then replay it | Inherit stdio for Phase 1; PTY relay in Phase 2 | Locked roadmap split on 2026-06-16 | Phase 1 should not monitor silence or relay PTY bytes yet. [VERIFIED: .planning/ROADMAP.md] |
| Release packaging first | Local Cargo install first, release packaging in Phase 5 | Locked context on 2026-06-16 | Phase 1 install proof should use `cargo install --path .`, not Homebrew/npm archives. [VERIFIED: .planning/phases/01-transparent-wrapper-core/01-CONTEXT.md] |

**Deprecated/outdated:**
- Implementing prompt/config/PTY modules in Phase 1 is out of scope for the current plan. [VERIFIED: .planning/phases/01-transparent-wrapper-core/01-CONTEXT.md]

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | Parent-directed signals may not cleanly terminate a separately spawned child on every platform and context. | Common Pitfalls | Planner may overbuild signal handling; implementation tests should determine exact platform behavior. |
| A2 | Debug output commonly leaks into normal launch paths when not intentionally isolated. | Common Pitfalls | Planner may not allocate a separate diagnostics path; normal Codex sessions could become noisy. |
| A3 | Fake child quote-output tests are the best early signal for accidental shell-style argument joining. | Common Pitfalls | Planner may miss argv preservation tests for quoted and spaced values. |

## Open Questions (RESOLVED)

1. **What exact diagnostics flag should ship?**
   - What we know: Diagnostics must be opt-in and suitable for tests/troubleshooting. [VERIFIED: .planning/phases/01-transparent-wrapper-core/01-CONTEXT.md]
   - What's unclear: The context leaves the exact flag/subcommand name to the planner. [VERIFIED: .planning/phases/01-transparent-wrapper-core/01-CONTEXT.md]
   - RESOLVED: Ship `--dry-run` for launch diagnostics because it is explicit, non-mutating, and suitable for automated assertions. [CITED: https://doc.rust-lang.org/cargo/commands/cargo-install.html]

2. **How strict should command resolution be for `drunkcodex -- codex ...`?**
   - What we know: Both non-delimiter and delimiter forms are locked. [VERIFIED: .planning/phases/01-transparent-wrapper-core/01-CONTEXT.md]
   - What's unclear: Whether Phase 1 should permit arbitrary command names beyond `codex` for tests and future flexibility. [ASSUMED]
   - RESOLVED: Implement generic command-tail launching internally so fake-child tests can exercise the runner without a real Codex install, while README documents `codex` as the supported user path. [VERIFIED: .planning/phases/01-transparent-wrapper-core/01-CONTEXT.md]

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|-------------|-----------|---------|----------|
| `rustc` | Build/test Rust crate | no | — | Install Rust via rustup before implementation verification. [CITED: https://rust-lang.org/tools/install/] |
| `cargo` | `cargo add`, `cargo test`, `cargo install --path .` | no | — | Install Rust via rustup; no useful fallback for Rust implementation. [CITED: https://rust-lang.org/tools/install/] |
| `rustup` | Toolchain installation/management | no | — | Use platform package manager only if rustup is unavailable, but official Rust guidance prefers rustup. [CITED: https://rust-lang.org/tools/install/] |
| `git` | Repo state and commits | yes | 2.53.0 | — [VERIFIED: command output] |
| `codex` | Optional manual smoke test only | yes | codex-cli 0.140.0 | Fake child tests remain primary automated verification. [VERIFIED: command output] |
| `node` | GSD tooling only | yes | v22.22.1 | — [VERIFIED: command output] |
| `timeout` | Signal/orphan integration tests on Unix | yes | uutils coreutils 0.8.0 | Rust test harness timeout support via `assert_cmd` [WARNING: flagged as suspicious - verify before using.] if shell command unavailable. [CITED: https://docs.rs/assert_cmd/latest/assert_cmd/] |
| `pkill` | Manual orphan-test cleanup on Unix | yes | procps-ng 4.0.4 | Avoid relying on it in portable automated tests. [VERIFIED: command output] |

**Missing dependencies with no fallback:**
- `rustc`, `cargo`, and `rustup` are missing in the current shell, so implementation and verification commands cannot run until Rust is installed. [VERIFIED: command output]

**Missing dependencies with fallback:**
- None for Phase 1 implementation. [VERIFIED: command output]

## Validation Architecture

### Test Framework

| Property | Value |
|----------|-------|
| Framework | Rust built-in test harness plus `assert_cmd` [WARNING: flagged as suspicious - verify before using.] 2.2.2, `tempfile` [WARNING: flagged as suspicious - verify before using.] 3.27.0, and `predicates` [WARNING: flagged as suspicious - verify before using.] 3.1.4. [CITED: https://docs.rs/assert_cmd/latest/assert_cmd/] |
| Config file | none yet; Wave 0 should create `Cargo.toml` and tests. [VERIFIED: codebase grep] |
| Quick run command | `cargo test cli -- --nocapture` after Rust is installed. [ASSUMED] |
| Full suite command | `cargo test` after Rust is installed. [ASSUMED] |

### Phase Requirements to Test Map

| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|--------------|
| CLI-01 | Local Cargo install produces `drunkcodex` | smoke/manual plus cargo command | `cargo install --path . --force` | no; Wave 0 |
| CLI-02 | `--help` shows wrapper usage, key flags, config path note, examples | integration | `cargo test help_shows_phase1_usage` | no; Wave 0 |
| CLI-03 | `--version` prints installed crate version | integration | `cargo test version_prints_package_version` | no; Wave 0 |
| CLI-04 | `drunkcodex codex ...` forwards all args after `codex` | integration with fake child | `cargo test forwards_codex_args` | no; Wave 0 |
| CLI-05 | missing command returns actionable non-zero stderr | integration | `cargo test missing_command_is_actionable` | no; Wave 0 |
| WRAP-03 | wrapper exits with child exit code | integration with fake child | `cargo test preserves_child_exit_code` | no; Wave 0 |
| WRAP-04 | Ctrl-C/SIGTERM does not leave fake child running | integration, platform-sensitive | `cargo test signal_cleanup_no_orphan` | no; Wave 0 |
| WRAP-05 | cwd and inherited env reach child | integration with fake child | `cargo test preserves_cwd_and_env` | no; Wave 0 |

### Sampling Rate

- **Per task commit:** `cargo test` for changed crate behavior after Rust is installed. [ASSUMED]
- **Per wave merge:** `cargo test` plus `cargo install --path . --force` smoke when install behavior changes. [CITED: https://doc.rust-lang.org/cargo/commands/cargo-install.html]
- **Phase gate:** Full suite green, local install smoke completed, and manual `drunkcodex --dry-run codex --version` or equivalent diagnostic proof captured. [VERIFIED: .planning/ROADMAP.md]

### Wave 0 Gaps

- [ ] `Cargo.toml` — binary crate metadata, dependencies, dev-dependencies. [VERIFIED: codebase grep]
- [ ] `src/main.rs` — entrypoint that returns mapped process code. [VERIFIED: codebase grep]
- [ ] `src/cli.rs` — parser and command-tail normalization. [VERIFIED: codebase grep]
- [ ] `src/runner.rs` — spawn/wait/status mapping and launch errors. [VERIFIED: codebase grep]
- [ ] `src/signals.rs` — Ctrl-C/SIGTERM coordination. [VERIFIED: codebase grep]
- [ ] `tests/cli.rs` and `tests/runner.rs` — requirement coverage. [VERIFIED: codebase grep]
- [ ] Rust toolchain install — `rustc` and `cargo` are absent. [VERIFIED: command output]

## Security Domain

### Applicable ASVS Categories

| ASVS Category | Applies | Standard Control |
|---------------|---------|------------------|
| V2 Authentication | no | DrunkCodex should not request or store credentials in Phase 1. [VERIFIED: AGENTS.md] |
| V3 Session Management | no | No sessions or auth cookies exist in Phase 1. [VERIFIED: .planning/REQUIREMENTS.md] |
| V4 Access Control | no | Phase 1 has no multi-user authorization boundary. [VERIFIED: .planning/REQUIREMENTS.md] |
| V5 Input Validation | yes | Validate wrapper grammar, preserve command args as argv, and reject missing command with actionable errors. [CITED: https://owasp.org/www-project-application-security-verification-standard/] |
| V6 Cryptography | no | No cryptography is required in Phase 1. [VERIFIED: .planning/REQUIREMENTS.md] |

### Known Threat Patterns for Rust CLI Wrappers

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| OS command injection through shell strings | Tampering | Use `std::process::Command` with program plus argv, not shell interpolation. [CITED: https://doc.rust-lang.org/std/process/struct.Command.html] |
| Secret exposure through debug diagnostics | Information Disclosure | Do not print inherited environment values; diagnostics should report cwd, command, args, and mode only. [VERIFIED: .planning/phases/01-transparent-wrapper-core/01-CONTEXT.md] |
| Supply-chain confusion around Codex-adjacent tooling | Spoofing | Use minimal dependencies, document source, and add human verification checkpoints for SUS package-legitimacy verdicts. [VERIFIED: gsd-tools package-legitimacy check] |
| Orphaned child after wrapper termination | Denial of Service | Handle Ctrl-C/SIGTERM, request child termination, wait briefly, and clean up. [CITED: https://docs.rs/ctrlc/latest/ctrlc/] |

## Sources

### Primary (HIGH confidence)
- `.planning/phases/01-transparent-wrapper-core/01-CONTEXT.md` — locked Phase 1 decisions, boundaries, discretion, and deferred scope. [VERIFIED: codebase grep]
- `.planning/REQUIREMENTS.md` — requirement text and Phase 1 traceability. [VERIFIED: codebase grep]
- `.planning/ROADMAP.md` — Phase 1 goal and success criteria. [VERIFIED: codebase grep]
- `AGENTS.md` — repository constraints, stack summary, and GSD workflow requirements. [VERIFIED: codebase grep]
- Rust std docs — `std::process::Command`, `ExitStatus`, and Unix `ExitStatusExt`. [CITED: https://doc.rust-lang.org/std/process/struct.Command.html]
- Cargo Book — `cargo install --path` behavior. [CITED: https://doc.rust-lang.org/cargo/commands/cargo-install.html]
- Rust install docs — rustup recommendation and PATH notes. [CITED: https://rust-lang.org/tools/install/]

### Secondary (MEDIUM confidence)
- docs.rs `clap` [WARNING: flagged as suspicious - verify before using.] 4.6.1 docs - parser, derive, help/version, trailing args. [CITED: https://docs.rs/clap/latest/clap/]
- docs.rs `anyhow` [WARNING: flagged as suspicious - verify before using.] 1.0.102 docs - application error context. [CITED: https://docs.rs/anyhow/latest/anyhow/]
- docs.rs `ctrlc` [WARNING: flagged as suspicious - verify before using.] 3.5.2 docs - Ctrl-C and Unix termination feature. [CITED: https://docs.rs/ctrlc/latest/ctrlc/]
- docs.rs `which` [WARNING: flagged as suspicious - verify before using.] 8.0.2 docs - executable resolution. [CITED: https://docs.rs/which/latest/which/]
- docs.rs `assert_cmd` [WARNING: flagged as suspicious - verify before using.] 2.2.2 docs - CLI integration testing. [CITED: https://docs.rs/assert_cmd/latest/assert_cmd/]
- docs.rs `tempfile` [WARNING: flagged as suspicious - verify before using.] 3.27.0 docs - temporary directories/files and cleanup caveats. [CITED: https://docs.rs/tempfile/latest/tempfile/]
- docs.rs `predicates` [WARNING: flagged as suspicious - verify before using.] 3.1.4 docs - predicate assertions. [CITED: https://docs.rs/predicates/latest/predicates/]
- Command Line Interface Guidelines — argument parser, help, stderr, exit code conventions. [CITED: https://clig.dev/]
- OWASP ASVS project page — ASVS purpose, current stable 5.0.0, and command injection requirement example. [CITED: https://owasp.org/www-project-application-security-verification-standard/]

### Tertiary (LOW confidence)
- Assumptions A1-A3 in the Assumptions Log. [ASSUMED]

## Metadata

**Confidence breakdown:**
- Standard stack: MEDIUM — docs.rs and official Rust docs confirm APIs and versions, but package-legitimacy seam returned SUS because registry metadata was unavailable. [VERIFIED: gsd-tools package-legitimacy check]
- Architecture: HIGH — Phase 1 boundaries are locked in CONTEXT.md and the repository currently has no implementation to conflict with. [VERIFIED: codebase grep]
- Pitfalls: MEDIUM — major pitfalls are backed by project research and Rust docs, while exact signal behavior still needs implementation tests. [VERIFIED: .planning/research/PITFALLS.md]

**Research date:** 2026-06-16  
**Valid until:** 2026-07-16 for crate/API guidance; re-run package legitimacy and docs.rs version checks before implementation if planning slips beyond 30 days. [ASSUMED]
