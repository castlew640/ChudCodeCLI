---
phase: 02-pty-relay-and-silence-state-machine
plan: 01
subsystem: terminal
tags: [rust, portable-pty, crossterm, pty, relay]
requires:
  - phase: 01-transparent-wrapper-core
    provides: transparent child launch, argv forwarding, exit-code handling, signal cleanup
provides:
  - PTY route selection for fully interactive terminal sessions
  - PTY size helpers and raw-mode guard
  - PTY relay that copies child output live and forwards stdin
  - Fallback route preservation for non-TTY sessions
affects: [phase-03-prompt-rendering, terminal-relay, silence-tracking]
tech-stack:
  added: [portable-pty, crossterm]
  patterns: [narrow terminal relay boundary, route selection by standard-handle TTY state]
key-files:
  created: [src/lib.rs, src/terminal.rs, tests/terminal.rs]
  modified: [Cargo.toml, src/main.rs, src/runner.rs]
key-decisions:
  - "Expose a library target so integration tests can import terminal helper APIs."
  - "Route to PTY only when stdin, stdout, and stderr are all terminals."
  - "Keep resize best-effort by polling terminal size and ignoring resize failures."
patterns-established:
  - "Terminal relay code lives behind src/terminal.rs; runner owns launch routing."
  - "RunStatus now wraps process and PTY exit statuses behind ChildExitStatus."
requirements-completed: [WRAP-01, WRAP-02, TERM-01, TERM-02, TERM-03]
duration: unknown
completed: 2026-06-18
---

# Phase 2 Plan 01 Summary

**PTY-backed interactive relay with conservative non-TTY fallback route selection**

## Performance

- **Duration:** not measured
- **Started:** 2026-06-18
- **Completed:** 2026-06-18
- **Tasks:** 2
- **Files modified:** 6

## Accomplishments

- Added `portable-pty` and `crossterm` dependencies for interactive terminal relay behavior.
- Added `src/terminal.rs` with terminal-handle route selection, PTY sizing, raw-mode guard, stdin forwarding, output copy, and best-effort resize.
- Updated runner dispatch so PTY mode is selected only for fully interactive terminal sessions; fallback remains available for redirects and CI.
- Added terminal route/size tests plus a Unix PTY smoke test using a fake child.

## Task Commits

Commits could not be created because `.git` is read-only in this sandbox (`index.lock` cannot be created).

## Files Created/Modified

- `Cargo.toml` - Adds `portable-pty` and `crossterm`.
- `src/lib.rs` - Exposes modules to integration tests.
- `src/main.rs` - Uses the library modules instead of binary-local modules.
- `src/runner.rs` - Dispatches between PTY and fallback launch paths; maps PTY exit statuses.
- `src/terminal.rs` - Owns terminal selection and PTY relay behavior.
- `tests/terminal.rs` - Covers terminal mode selection, PTY size conversion, and fake-child PTY relay smoke.

## Decisions Made

- PTY mode requires all standard handles to be terminals to avoid terminal-only behavior under redirects.
- Raw mode is scoped to PTY mode and guarded with `Drop`.
- Resize support is best-effort and non-fatal.

## Deviations from Plan

### Auto-fixed Issues

**1. PTY setup error could leave a child running**
- **Found during:** Manual source review after Task 2.
- **Issue:** The first implementation spawned the PTY child before cloning the PTY reader and taking the writer. A setup error after spawn could have returned a wrapper error while the child kept running.
- **Fix:** Moved reader/writer setup before `spawn_command`, so setup failures happen before any child process exists.
- **Files modified:** `src/terminal.rs`
- **Verification:** Source review and `rustfmt`; compile verification remains blocked by dependency fetch.

**Total deviations:** 1 auto-fixed correctness issue.
**Impact on plan:** The fix improves cleanup behavior and stays within the PTY relay scope.

## Issues Encountered

- `cargo test` cannot run because this environment cannot resolve `index.crates.io`.
- `cargo test --offline` cannot run because `crossterm` is not cached locally.
- `.git` is read-only, so task commits could not be created.

## User Setup Required

Run verification in a network-enabled Rust environment:

```sh
cargo test --test terminal --test runner -- --nocapture
cargo test
```

## Next Phase Readiness

The code surface for silence tracking hooks exists through `RelayOptions::with_output_activity_hook`. Post-UAT update: dependencies are now available locally and `cargo test` passes.

---
*Phase: 02-pty-relay-and-silence-state-machine*
*Completed: 2026-06-18*
