---
phase: 03-conservative-prompt-rendering
plan: 02
subsystem: terminal-runtime
tags: [rust, pty, prompts, terminal, tdd]

requires:
  - phase: 03-conservative-prompt-rendering
    plan: 01
    provides: PromptConfig, PromptSession, PromptHandle, PromptEvent, render_prompt_line
provides:
  - PTY-only prompt rendering through a serialized parent terminal writer
  - Prompt timer lifecycle with explicit stop and join behavior
  - Runner wiring from parsed PromptConfig to PTY relay only
affects: [terminal-runtime, runner, prompt-rendering, pty-relay]

tech-stack:
  added: []
  patterns: [shared parent writer, prompt timer thread, PTY-only runtime wiring, TDD red-green commits]

key-files:
  created: []
  modified: [src/terminal.rs, src/runner.rs, src/main.rs, tests/terminal.rs]

key-decisions:
  - "Prompt and child-output writes share one `Arc<Mutex<ParentTerminalWriter<_>>>` in PTY mode."
  - "`run_child_with_signal_cleanup` receives parsed `PromptConfig`, but fallback mode never receives prompt renderer config."
  - "Prompt timer shutdown uses both `PromptHandle::stop()` and a joined thread stop flag so no late prompts survive PTY child exit."

patterns-established:
  - "Parent-terminal prompt rendering is isolated from `master.take_writer()` and stdin forwarding."
  - "Runtime prompt tests exercise the timer and writer seam without requiring a real terminal capture."

requirements-completed: [TERM-04, SIL-05, SIL-06, PROM-01, PROM-02, PROM-03, PROM-09]

duration: 6m04s
completed: 2026-06-18
---

# Phase 03 Plan 02: PTY-Only Serialized Prompt Rendering Summary

**PTY-only silence prompts rendered through one parent-terminal writer, isolated from child stdin and PTY streams.**

## Performance

- **Duration:** 6m04s
- **Started:** 2026-06-18T20:33:53Z
- **Completed:** 2026-06-18T20:39:57Z
- **Tasks:** 2 completed
- **Files modified:** 4

## Accomplishments

- Added `ParentTerminalWriter<W>` with `write_child_output` and `write_prompt_line` so child bytes and prompt lines share one parent-output abstraction.
- Replaced direct child-output writes in the PTY output thread with `ParentTerminalWriter::write_child_output`.
- Added `RelayOptions::with_prompt_config`, `spawn_prompt_thread`, and `join_prompt_thread` for PTY prompt runtime wiring.
- Wired parsed `PromptConfig` from `main.rs` into `run_child_with_signal_cleanup`.
- Kept prompt rendering PTY-only: the fallback route still tracks silence but never receives prompt renderer config.
- Ensured child output activity records both `SilenceHandle` and `PromptHandle` activity before writing resumed child bytes.
- Stopped and joined the prompt timer on normal PTY child exit and signal cleanup.

## Task Commits

1. **Task 1 RED: Add parent terminal writer tests** - `121b0ba` (test)
2. **Task 1 GREEN: Serialize parent terminal output** - `3f10085` (feat)
3. **Task 2 RED: Add prompt runtime tests** - `7ed352a` (test)
4. **Task 2 GREEN: Wire PTY prompt runtime** - `d7b75b7` (feat)

## Files Created/Modified

- `src/terminal.rs` - Adds shared parent terminal writer, prompt thread lifecycle, prompt relay options, and PTY output reset/writer serialization.
- `src/runner.rs` - Accepts parsed `PromptConfig`; applies it only in `TerminalMode::Pty`.
- `src/main.rs` - Passes parsed prompt config into the runner after dry-run handling.
- `tests/terminal.rs` - Covers parent writer behavior, prompt/plain isolation, shared writer use, runtime prompt thread writes, and prompt thread stop behavior.

## Decisions Made

- Kept fallback mode prompt-free even when prompt settings are parsed, preserving redirected/non-TTY output compatibility.
- Used a shared `Arc<Mutex<ParentTerminalWriter<_>>>` between output and prompt threads to avoid independent stdout locks.
- Left prompt formatting in `render_prompt_line`; terminal runtime only chooses the parent writer and lifecycle.
- Used a timer stop flag plus `PromptHandle::stop()` so joining the prompt thread is deterministic and prompt state is inactive after child shutdown.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Replaced invalid Cargo multi-filter verification command**
- **Found during:** Task 1, Task 2, and plan-level verification
- **Issue:** The plan specified `cargo test terminal prompt -- --nocapture`, but Cargo accepts only one positional test filter before `--`.
- **Fix:** Used the equivalent valid target selection: `cargo test --test terminal --test prompt -- --nocapture`.
- **Files modified:** None
- **Verification:** `cargo test --test terminal --test prompt -- --nocapture` passed, and full `cargo test` passed.
- **Committed in:** N/A, verification process adjustment only

---

**Total deviations:** 1 auto-fixed (Rule 3).
**Impact on plan:** No product behavior changed; verification was adjusted to valid Cargo syntax.

## Issues Encountered

- The working tree contained pre-existing staged and untracked files from earlier GSD work. Task commits used pathspec-limited commits for current-plan files only.
- Local Git author identity was not configured globally. Commits used per-command `git -c user.name=Codex -c user.email=codex@example.local` without mutating repository config.

## Verification

- `cargo test --test terminal -- --nocapture` - failed during Task 1 RED before `ParentTerminalWriter` existed, as expected.
- `cargo test --test terminal -- --nocapture` - failed during Task 2 RED before prompt runtime wiring existed, as expected.
- `cargo test --test terminal -- --nocapture` - passed after each GREEN implementation.
- `cargo test terminal prompt -- --nocapture` - invalid Cargo syntax; replaced by equivalent target selection.
- `cargo test --test terminal --test prompt -- --nocapture` - passed at task and plan level.
- `cargo test` - passed at plan level.

## Acceptance Criteria Results

- `src/terminal.rs` contains `ParentTerminalWriter`, `write_child_output`, and `write_prompt_line` - PASS.
- Child output writes use `ParentTerminalWriter::write_child_output` in the PTY output thread - PASS.
- Prompt writing is reachable through `ParentTerminalWriter::write_prompt_line`, not through `master.take_writer()` or `spawn_stdin_thread` - PASS.
- Only the PTY branch calls `with_prompt_config`; fallback has no prompt renderer config - PASS.
- Prompt timer stops and joins on PTY child exit and termination cleanup - PASS.
- Terminal tests prove resumed child output remains readable after prompt output - PASS.

## Known Stubs

None.

## Threat Flags

None.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

Plan 03-03 can document the implemented prompt runtime and perform manual PTY UAT. Real terminal readability and prompt isolation still need hands-on verification as planned.

## Self-Check: PASSED

- Found summary file on disk.
- Found modified files `src/terminal.rs`, `src/runner.rs`, `src/main.rs`, and `tests/terminal.rs`.
- Found task commits `121b0ba`, `3f10085`, `7ed352a`, and `d7b75b7` in git history.
- Final verification commands passed.

---
*Phase: 03-conservative-prompt-rendering*
*Completed: 2026-06-18*
