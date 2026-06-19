---
phase: 01-transparent-wrapper-core
fixed_at: 2026-06-16T19:18:00Z
review_path: .planning/phases/01-transparent-wrapper-core/01-REVIEW.md
iteration: 3
findings_in_scope: 10
fixed: 10
skipped: 0
status: all_fixed
---

# Phase 01: Code Review Fix Report

**Fixed at:** 2026-06-16T19:18:00Z
**Source review:** `.planning/phases/01-transparent-wrapper-core/01-REVIEW.md`
**Iteration:** 3

**Summary:**
- Findings in scope: 10
- Fixed: 10
- Skipped: 0

## Fixed Issues

### CR-01: BLOCKER - Non-UTF-8 argv cannot be forwarded unchanged

**Files modified:** `src/cli.rs`, `src/runner.rs`, `tests/runner.rs`
**Commit:** Not committed per sandbox/user constraint.
**Applied fix:** Changed CLI command tail, `LaunchSpec`, launch resolution, and `Command` spawning to preserve `OsString`/`OsStr` through the child launch boundary. Added Unix coverage for forwarding a non-UTF-8 argv value without lossy conversion.

### CR-02: BLOCKER - Child exit codes above 255 are replaced with 1

**Files modified:** `src/main.rs`, `tests/runner.rs`
**Commit:** Not committed per sandbox/user constraint.
**Applied fix:** Replaced `ExitCode::from(u8)` narrowing with `std::process::exit(i32)` from `main`, preserving wider child exit codes. Added Windows-specific coverage for a child exit code above 255.

### WR-01: WARNING - Dry-run output collapses argv boundaries

**Files modified:** `src/cli.rs`, `tests/cli.rs`, `README.md`
**Commit:** Not committed per sandbox/user constraint.
**Applied fix:** Rendered the attempted command with `OsStr` debug formatting and rendered forwarded arguments as indexed argv entries so spaces and empty arguments remain visible. Updated dry-run tests and README wording.

### WR-02: WARNING - Windows fake-child test reports argc incorrectly

**Files modified:** `tests/runner.rs`
**Commit:** Not committed per sandbox/user constraint.
**Applied fix:** Replaced `echo argc=%*` with a shifted-argument counter in the Windows `codex.cmd` fixture, then prints `argc=%count%`.

### WR-03: WARNING - Windows cleanup path is implemented but not tested

**Files modified:** `tests/signals.rs`
**Commit:** Not committed per sandbox/user constraint.
**Applied fix:** Added a Windows-specific cleanup test that starts the wrapper in a new process group, uses a long-running fake `codex.cmd`, sends Ctrl-Break with `GenerateConsoleCtrlEvent`, waits for wrapper exit, and checks the child process is no longer alive.

### CR-03: BLOCKER - Windows cleanup can leave descendant Codex processes orphaned

**Files modified:** `src/runner.rs`, `tests/signals.rs`
**Commit:** Not committed per sandbox/user constraint.
**Applied fix:** Changed the non-Unix cleanup path to invoke `taskkill /T /F /PID <wrapper-child-pid>` and fall back to `child.kill()` only if `taskkill` fails. Updated the Windows signal fixture to spawn a separate long-running descendant process and write that descendant PID to the test file so the cleanup assertion targets process-tree cleanup rather than only the direct batch shim.

### WR-04: WARNING - Windows signal test can pass without exercising wrapper cleanup

**Files modified:** `tests/signals.rs`
**Commit:** Not committed per sandbox/user constraint.
**Applied fix:** Adjusted the fake `codex.cmd` to start a hidden `ping` descendant through PowerShell, write the descendant PID, wait on it, and rely on DrunkCodex process-tree cleanup to terminate it after Ctrl-Break reaches the wrapper.

### CR-04: BLOCKER - Windows cleanup can be bypassed if direct child exits before signal handling

**Files modified:** `src/runner.rs`, `tests/signals.rs`
**Commit:** Not committed per sandbox/user constraint.
**Applied fix:** Added a Windows Job Object cleanup boundary immediately after child spawn using `CreateJobObjectW`, `SetInformationJobObject` with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`, and `AssignProcessToJobObject`. The job handle stays alive for the full runner wait and is closed when `run_child_with_signal_cleanup` returns or the wrapper process exits, killing remaining descendants even when the direct child has already exited.

### WR-05: WARNING - Windows descendant test can receive Ctrl-Break directly

**Files modified:** `tests/signals.rs`
**Commit:** Not committed per sandbox/user constraint.
**Applied fix:** Changed the Windows cleanup test to terminate only the wrapper process with `taskkill /F /PID <wrapper-pid>` and then assert that the recorded hidden `ping` descendant exits. This verifies the wrapper-owned Job Object cleanup boundary instead of relying on console Ctrl-Break delivery to a process group.

### CR-05: BLOCKER - Windows child can run before Job Object assignment

**Files modified:** `src/main.rs`, `src/runner.rs`, `tests/signals.rs`
**Commit:** Not committed per sandbox/user constraint.
**Applied fix:** Added a Windows-only internal helper mode. The parent wrapper launches the helper, assigns the helper to a kill-on-close Job Object, then writes a ready-file handshake. The helper waits for that handshake before launching the real wrapped command, so the wrapped command and descendants cannot run before the helper is inside the cleanup boundary. Added a Windows test where a fast shim immediately starts a detached descendant and exits; the wrapper must still clean up the descendant when the Job Object closes.

## Skipped Issues

None.

## Verification

Static verification only. `cargo`, `rustc`, `rustfmt`, and git commits were unavailable by runtime constraint, so compile checks, formatting, and test execution were not run. Modified sections were re-read and stale-pattern searches found no remaining `String` launch fields, joined dry-run argv rendering, `ExitCode` narrowing helper, `argc=%*` Windows fixture, or Ctrl-Break-only Windows cleanup test path in source or test files.

---

_Fixed: 2026-06-16T19:18:00Z_
_Fixer: the agent (gsd-code-fixer)_
_Iteration: 3_
