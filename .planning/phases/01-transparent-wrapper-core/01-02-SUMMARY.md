---
phase: 01-transparent-wrapper-core
plan: 02
subsystem: cli
tags: [rust, ctrlc, signals, child-process, integration-tests]

requires:
  - phase: 01-transparent-wrapper-core
    provides: Plan 01 CLI parser, LaunchSpec, inherited-stdio runner, and normal child exit-code mapping
provides:
  - SignalState and process-level signal handler installation
  - Runner-owned child cleanup after wrapper termination intent
  - Unix signal-terminated child status reporting and 128-plus-signal mapping
  - Fake-child integration tests for normal exits, signal exits, and orphan prevention
affects: [01-transparent-wrapper-core, 02-pty-relay-and-silence-state-machine]

tech-stack:
  added: []
  patterns: [atomic-signal-intent, try-wait-polling-runner, bounded-child-cleanup, fake-child-signal-tests]

key-files:
  created:
    - src/signals.rs
    - tests/signals.rs
  modified:
    - src/main.rs
    - src/runner.rs

key-decisions:
  - "Signal handlers only record termination intent; runner-owned code mutates and waits on the child process."
  - "Normal child exits still flow through ExitStatus and preserve exact exit codes."
  - "Unix signal-terminated child statuses print clear stderr wording and map to 128 + signal."

patterns-established:
  - "SignalState wraps shared AtomicBool state and is passed into runner execution."
  - "Runner waits with try_wait polling so termination intent can trigger child cleanup without capturing output."
  - "Signal integration tests use generated fake codex commands and pid files instead of a real Codex install."

requirements-completed: [WRAP-03, WRAP-04]

duration: 4min
completed: 2026-06-16T18:45:48Z
---

# Phase 01 Plan 02: Signal-Aware Child Cleanup Summary

**Signal intent handling with runner-owned child cleanup, Unix signal status mapping, and fake-child orphan-prevention tests.**

## Performance

- **Duration:** 4 min
- **Started:** 2026-06-16T18:42:07Z
- **Completed:** 2026-06-16T18:45:48Z
- **Tasks:** 2
- **Files modified:** 4

## Accomplishments

- Added `src/signals.rs` with `SignalState` and `install_signal_handler`, using `ctrlc` only to record termination intent.
- Updated `src/runner.rs` with `run_child_with_signal_cleanup`, `try_wait` polling, bounded graceful termination, force-kill fallback, and Unix `128 + signal` status mapping.
- Updated `src/main.rs` to install signal handling only for real child launches; dry-run behavior remains unchanged.
- Added `tests/signals.rs` with fake-child tests for exact normal exit propagation, Unix signal status mapping, and Unix pid-file orphan prevention.

## Task Commits

Task commits are unavailable in this sandbox because `.git` is read-only and cannot create `index.lock`.

1. **Task 1: Add failing termination and signal-status tests** - `unavailable (sandbox read-only .git)`
2. **Task 2: Implement runner-owned signal cleanup** - `unavailable (sandbox read-only .git)`

## Files Created/Modified

- `src/signals.rs` - Thread-safe signal intent state plus `ctrlc` handler installation.
- `src/runner.rs` - Signal-aware child polling and cleanup, signal status reporting, and preserved normal exit-code mapping.
- `src/main.rs` - Installs signal handling for launch mode and uses the signal-aware runner path.
- `tests/signals.rs` - Fake-child integration tests for normal exit, Unix child signal exit, and Unix wrapper termination cleanup.

## Decisions Made

- Kept signal handling state-only: no child mutation or waiting happens inside the `ctrlc` handler.
- Preserved the binary-only crate shape and tested behavior through the `drunkcodex` executable instead of adding a library target.
- Used platform gates for Unix signal-number assertions and pid-file orphan checks.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Handled child-exit race during cleanup**
- **Found during:** Task 2 (Implement runner-owned signal cleanup)
- **Issue:** A child could exit after the runner observed termination intent but before the termination request was sent, causing cleanup to report a failure instead of returning the child status.
- **Fix:** If the termination request fails, the runner now performs a final `try_wait` and treats an already-exited child as a completed cleanup.
- **Files modified:** `src/runner.rs`
- **Verification:** Static inspection confirms the fallback `try_wait` path before returning `LaunchError::Terminate`; Cargo execution is blocked by missing toolchain.
- **Committed in:** `unavailable (sandbox read-only .git)`

---

**Total deviations:** 1 auto-fixed Rule 1 issue.
**Impact on plan:** The fix improves cleanup correctness without expanding the feature scope.

## Issues Encountered

- **Rust verification:** `cargo`, `rustc`, and `rustup` are unavailable in this sandbox. Red/green Cargo gates and full test execution are blocked until Rust is installed.
- **Formatting verification:** `rustfmt` is unavailable in this sandbox.
- **Git commits:** `.git` is read-only in this sandbox, so per-task and metadata commits are unavailable. Changed files are listed instead.

## Verification

| Check | Command | Result |
|-------|---------|--------|
| Red-phase signal test gate | `if ! command -v cargo >/dev/null 2>&1; then echo "BLOCKED: cargo unavailable..."; exit 0; fi; if cargo test --test signals -- --nocapture; then ...` | BLOCKED - `cargo` unavailable |
| Implementation test gate | `if command -v cargo >/dev/null 2>&1; then cargo test --test runner --test signals -- --nocapture; else echo "BLOCKED: cargo unavailable..."; exit 0; fi` | BLOCKED - `cargo` unavailable |
| Required files | `[ -f ... ]` for `src/signals.rs`, `src/runner.rs`, `src/main.rs`, `tests/signals.rs`, `tests/runner.rs` | PASS - all required files found |
| Source symbols | `rg -n "pub struct SignalState|pub fn install_signal_handler|pub fn run_child_with_signal_cleanup|pub fn status_to_code|try_wait|request_child_termination|terminated by signal|return 128 \\+ signal" src` | PASS |
| Signal tests | `rg -n "normal_child_exit_code_mapping_remains_exact|signal_terminated_child_maps_to_128_plus_signal|terminating_wrapper_cleans_up_sleeping_child|cfg\\(unix\\)|CARGO_BIN_EXE_drunkcodex|DRUNKCODEX_TEST_PID_FILE|code\\(143\\)|code\\(37\\)" tests/signals.rs` | PASS |
| Scope scan | `rg -n "portable-pty|node-pty|PTY|silence timer|prompt pack|prompt rendering|config loading|crossterm|terminal rendering|Command::output|stdout\\(Stdio|stderr\\(Stdio" src tests Cargo.toml` | PASS - only existing inactive help text references found |
| Stub scan | `rg -n "TODO|FIXME|placeholder|coming soon|not available|=\\[\\]|=\\{\\}|=null|=\\\"\\\"" src/main.rs src/runner.rs src/signals.rs tests/signals.rs` | PASS - no matches |

## Blocked Verification Commands

- `cargo test --test signals -- --nocapture`
- `cargo test --test runner --test signals -- --nocapture`
- Manual smoke: start `drunkcodex codex` with a fake sleeping `codex`, terminate wrapper, and confirm the fake child exits.
- `rustfmt --edition 2024 src/main.rs src/runner.rs src/signals.rs tests/signals.rs`

Blocked reason for all Rust commands: `cargo`, `rustc`, `rustup`, and `rustfmt` are unavailable in this sandbox.

## Known Stubs

None.

## Threat Flags

None. The introduced signal and child-process cleanup trust boundaries are covered by the plan threat model.

## User Setup Required

Install Rust/Cargo outside this sandbox before running automated verification. No new dependencies were added in this plan.

## Next Phase Readiness

Plan 01-03 can document the local Cargo install and smoke checks after the blocked Rust verification is run in a developer environment.

## Self-Check: PASSED

- Required source/test files exist on disk.
- Required summary file exists on disk.
- Commit hashes are intentionally recorded as `unavailable (sandbox read-only .git)` per runtime constraints.
- STATE.md and ROADMAP.md were not updated.

---
*Phase: 01-transparent-wrapper-core*
*Completed: 2026-06-16*
