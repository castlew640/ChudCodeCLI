---
status: complete
phase: 02-pty-relay-and-silence-state-machine
source:
  - .planning/phases/02-pty-relay-and-silence-state-machine/02-01-SUMMARY.md
  - .planning/phases/02-pty-relay-and-silence-state-machine/02-02-SUMMARY.md
  - .planning/phases/02-pty-relay-and-silence-state-machine/02-03-SUMMARY.md
started: 2026-06-18T08:48:20-04:00
updated: 2026-06-18T09:15:34-04:00
---

## Current Test

[testing complete]

## Tests

### 1. Real Codex Interactive PTY
expected: Run `cargo run -- codex` in a real terminal. Codex should render as an interactive terminal application, keyboard input should reach Codex, output should appear live while Codex works, exiting Codex should return control to the shell, and the terminal should not be left in raw mode after exit.
result: pass

### 2. Codex Arguments
expected: Run `cargo run -- codex -m gpt-5`. The `-m` and `gpt-5` arguments should be forwarded to Codex, and the session should still use the PTY path when stdin/stdout/stderr are terminals.
result: pass

### 3. Resize Smoke
expected: Run `cargo run -- codex`, then resize the terminal wider, narrower, taller, and shorter. The display should remain usable after each resize, and resize failures should not terminate the wrapper session.
result: pass

### 4. Ctrl-C Cleanup
expected: Run `cargo run -- codex`, start a long-running Codex operation, then press Ctrl-C. DrunkCodex should request child termination, the wrapper should exit non-zero, and no Codex child process should remain orphaned.
result: pass

### 5. Fake-Child Fallback Under Redirect
expected: Create a temporary fake `codex` earlier on `PATH`, then run `PATH="$tmpdir:$PATH" cargo run -- codex alpha beta > /tmp/drunkcodex.out 2> /tmp/drunkcodex.err`. The wrapper should exit with status `17`, `/tmp/drunkcodex.out` should contain `stdout:alpha`, `/tmp/drunkcodex.err` should contain `stderr:beta`, and no PTY-only/raw-mode behavior should be visible under redirected handles.
result: pass

### 6. Dry Run Still Non-Launching
expected: Run `cargo run -- --dry-run codex --help`. The command should not launch Codex, the normalized launch contract should be printed, and wrapper mode should remain `transparent`.
result: pass

## Summary

total: 6
passed: 6
issues: 0
pending: 0
skipped: 0
blocked: 0

## Gaps

[]
