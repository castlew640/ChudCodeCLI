---
phase: 01-transparent-wrapper-core
plan: 01
subsystem: cli
tags: [rust, clap, command-wrapper, process-spawn, integration-tests]

requires: []
provides:
  - Rust binary crate metadata for `drunkcodex`
  - CLI parser for wrapper flags and command-tail normalization
  - Dry-run diagnostics for command, args, cwd, resolved path, and wrapper mode
  - Transparent inherited-stdio child runner with actionable launch errors
  - Integration tests for help, version, dry-run, argv forwarding, cwd/env inheritance, missing commands, and exit-code propagation
affects: [01-transparent-wrapper-core, 01-02-signal-cleanup, 01-03-readme-install]

tech-stack:
  added: [clap, anyhow, ctrlc, which, assert_cmd, predicates, tempfile]
  patterns: [thin-main-entrypoint, command-tail-normalization, inherited-stdio-spawn, fake-child-integration-tests]

key-files:
  created:
    - Cargo.toml
    - src/main.rs
    - src/cli.rs
    - src/runner.rs
    - tests/cli.rs
    - tests/runner.rs
  modified: []

key-decisions:
  - "Kept Phase 1 to parser, dry-run diagnostics, and inherited-stdio process launch only."
  - "Used clap for help/version and command-tail parsing, with child program and args kept separate through LaunchSpec."
  - "Recorded crate legitimacy and Cargo verification as blocked because no dependency fetch or Rust toolchain is available in this sandbox."

patterns-established:
  - "Main delegates to CLI parsing and runner behavior without owning wrapper logic."
  - "Dry-run is the only normal path that prints DrunkCodex diagnostics."
  - "Runner uses Command::new(program).args(args).spawn().wait() and does not build shell command strings."

requirements-completed: [CLI-02, CLI-03, CLI-04, CLI-05, WRAP-03, WRAP-05]

duration: 14min
completed: 2026-06-16T18:39:18Z
---

# Phase 01 Plan 01: Transparent Wrapper Core Summary

**Rust walking skeleton for `drunkcodex` with wrapper help/version, dry-run launch diagnostics, and inherited-stdio child process execution.**

## Performance

- **Duration:** 14 min
- **Started:** 2026-06-16T18:25:00Z
- **Completed:** 2026-06-16T18:39:18Z
- **Tasks:** 3
- **Files modified:** 7

## Accomplishments

- Created a Rust 2024 binary crate named `drunkcodex` with docs-backed dependencies and dev-dependencies from the plan.
- Implemented `Cli`, `LaunchSpec`, `WrapperMode`, `parse_cli`, `normalize_command_tail`, and `render_dry_run`.
- Implemented `run_child`, `status_to_code`, and `LaunchError` using argv-based `Command` spawning with inherited stdio/cwd/env behavior.
- Added fake-child integration tests covering help/version, dry-run normalization, argv forwarding, cwd/env inheritance, exact child exit code propagation, and missing-command guidance.

## Task Commits

Task commits are unavailable in this sandbox because `.git` is read-only and cannot create `index.lock`.

1. **Task 1: Verify crate legitimacy before Cargo fetch** - `unavailable (sandbox read-only .git)`
2. **Task 2: Create manifest and failing CLI/runner tests** - `unavailable (sandbox read-only .git)`
3. **Task 3: Implement CLI parser, dry-run diagnostics, and transparent launch** - `unavailable (sandbox read-only .git)`

## Files Created/Modified

- `Cargo.toml` - Package metadata, binary target, runtime dependencies, and integration-test dependencies.
- `src/main.rs` - Thin entrypoint that parses CLI, runs dry-run diagnostics, launches the child, maps exit status, and prints wrapper-owned errors to stderr.
- `src/cli.rs` - Clap parser, launch spec normalization, wrapper mode, and dry-run rendering.
- `src/runner.rs` - PATH preflight for simple commands, inherited-stdio child spawn/wait, exit-code mapping, and actionable launch errors.
- `tests/cli.rs` - Help, version, dry-run, delimiter-normalization, and no-forwarded-args tests.
- `tests/runner.rs` - Fake `codex` tests for argv, cwd/env inheritance, missing command guidance, and exact exit-code propagation.
- `.planning/phases/01-transparent-wrapper-core/01-01-SUMMARY.md` - This execution summary.

## Decisions Made

- `--dry-run` is the only DrunkCodex diagnostic output path; normal launch prints no wrapper preamble before spawning the child.
- Command execution keeps program and args separate via `LaunchSpec` and `Command::args`, avoiding shell command-string construction.
- Missing simple command names are resolved with `which` for actionable errors, while explicit paths are left to `Command::spawn`.
- No PTY, silence, prompt, config-loading, prompt-pack, color, signal, or release-packaging modules were created.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Preserved clap help/version success behavior**
- **Found during:** Task 3
- **Issue:** The initial entrypoint path used fallible clap parsing in `main`, which would have made `--help` and `--version` return through the generic error path instead of clap's normal success exits.
- **Fix:** Changed `parse_cli()` to use `Cli::parse()` for the real process entrypoint while retaining `parse_cli_from()` for fallible test/helper parsing.
- **Files modified:** `src/cli.rs`
- **Verification:** Static inspection confirms `parse_cli()` uses `Cli::parse()` and `parse_cli_from()` uses `Cli::try_parse_from(...)`; Cargo execution is blocked by missing toolchain.
- **Committed in:** `unavailable (sandbox read-only .git)`

**Total deviations:** 1 auto-fixed Rule 1 issue.
**Impact on plan:** The fix was necessary for CLI-02 and CLI-03 correctness and did not expand scope.

## Issues Encountered

- **Crate legitimacy gate:** The research package audit still marks `clap`, `anyhow`, `ctrlc`, `which`, `assert_cmd`, `tempfile`, and `predicates` as `SUS`. Per runtime constraints, no Cargo fetch/install/test was performed, so crate legitimacy verification is recorded as `blocked - no dependency fetch performed`; no human approval is claimed.
- **Rust verification:** `cargo`, `rustc`, and `rustup` are unavailable in this sandbox. Cargo test and Cargo run smoke checks are blocked until Rust is installed.
- **Git commits:** `.git` is read-only in this sandbox, so per-task and metadata commits are unavailable. Changed files are listed instead.

## Verification

| Check | Command | Result |
|-------|---------|--------|
| Crate audit references | `rg -n "Package Legitimacy Audit|SUS|clap|anyhow|ctrlc|which|assert_cmd|tempfile|predicates" .planning/phases/01-transparent-wrapper-core/01-RESEARCH.md` | PASS - audit references found |
| Required files | `[ -f ... ]` for `Cargo.toml`, `src/main.rs`, `src/cli.rs`, `src/runner.rs`, `tests/cli.rs`, `tests/runner.rs` | PASS - all required files found |
| Manifest metadata | `rg -n "name = \"drunkcodex\"|edition = \"2024\"|clap|anyhow|ctrlc|which|assert_cmd|tempfile|predicates" Cargo.toml` | PASS |
| Source symbols | `rg -n "pub struct Cli|pub struct LaunchSpec|pub enum WrapperMode|pub fn parse_cli|pub fn normalize_command_tail|pub fn render_dry_run|pub fn run_child|pub fn status_to_code|pub enum LaunchError" src` | PASS |
| No later-scope modules | `find . -maxdepth 3 ...` and scoped `rg` for PTY/silence/prompt/config module patterns | PASS - only allowed inactive help text references found |
| CLI/runner tests | `cargo test --test cli --test runner -- --nocapture` | BLOCKED - `cargo` unavailable |
| Smoke checks | `cargo run -- --help`, `cargo run -- --version`, `cargo run -- --dry-run codex --help` | BLOCKED - `cargo` unavailable |

## Blocked Verification Commands

- `cargo test --test cli --test runner -- --nocapture`
- `cargo run -- --help`
- `cargo run -- --version`
- `cargo run -- --dry-run codex --help`

Blocked reason for all commands: `cargo` is unavailable in this sandbox.

## Known Stubs

None.

## Threat Flags

None. The introduced trust boundaries match the plan threat model: shell args to parser, wrapper to child process, and inherited environment to child process.

## User Setup Required

Install Rust/Cargo outside this sandbox before running automated verification. Human crate-legitimacy approval is still required before any dependency fetch/install.

## Next Phase Readiness

Plan 01-02 can build on `LaunchSpec`, `run_child`, and `status_to_code` for signal-aware cleanup. Before proceeding in a full developer environment, run the blocked Cargo test and smoke commands and verify the listed crates on crates.io.

## Self-Check: PASSED

- Required source/test files exist on disk.
- Required summary file exists on disk.
- Commit hashes are intentionally recorded as `unavailable (sandbox read-only .git)` per runtime constraints.
- STATE.md and ROADMAP.md were not updated.

---
*Phase: 01-transparent-wrapper-core*
*Completed: 2026-06-16*
