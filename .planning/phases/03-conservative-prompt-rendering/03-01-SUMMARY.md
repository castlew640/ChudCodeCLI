---
phase: 03-conservative-prompt-rendering
plan: 01
subsystem: cli
tags: [rust, clap, prompts, silence, tdd]

requires:
  - phase: 02-pty-relay-and-silence-state-machine
    provides: PTY relay, output activity hooks, silence state machine, and verified security gate
provides:
  - Deterministic prompt cadence, cap, catalog rotation, and render helpers
  - Prompt CLI flags `--off`, `--no-color`, and `--max-prompts`
  - Dry-run output for normalized prompt rendering settings
affects: [03-conservative-prompt-rendering, prompt-rendering, cli, terminal-runtime]

tech-stack:
  added: []
  patterns: [pure fake-time state machine, clap positive-value parser, TDD red-green commits]

key-files:
  created: [src/prompt.rs, tests/prompt.rs]
  modified: [src/lib.rs, src/cli.rs, src/main.rs, tests/cli.rs]

key-decisions:
  - "Repeat prompt cadence lives in `PromptTracker`; `SilenceTracker` remains one-shot per quiet stretch."
  - "`--off` disables prompt rendering config only, leaving internal silence tracking available for runtime wiring."
  - "Color resolution is normalized once from `--no-color` and non-empty `NO_COLOR`."

patterns-established:
  - "Prompt behavior is pure and fake-time-testable before terminal writer integration."
  - "Wrapper prompt flags parse before the trailing child command and dry-run reports normalized prompt settings."

requirements-completed: [TERM-04, SIL-05, SIL-06, PROM-04, PROM-08, PROM-09]

duration: 6m38s
completed: 2026-06-18
---

# Phase 03 Plan 01: Conservative Prompt Behavior and CLI Controls Summary

**Deterministic silence prompt contract with low-pressure built-ins, per-stretch caps, color resolution, and wrapper CLI controls.**

## Performance

- **Duration:** 6m38s
- **Started:** 2026-06-18T20:23:14Z
- **Completed:** 2026-06-18T20:29:52Z
- **Tasks:** 3 completed
- **Files modified:** 6

## Accomplishments

- Added `src/prompt.rs` with `PromptConfig`, `PromptColor`, `PromptEvent`, `PromptTracker`, `PromptSession`, `PromptHandle`, `PromptCatalog`, `BUILT_IN_PROMPTS`, `render_prompt_line`, and `resolve_prompt_color`.
- Added deterministic prompt tests for equal repeat intervals, no default cap, per-quiet-stretch max cap reset, disabled mode, low-pressure prompt copy, no-RNG rotation, and plain rendering without ESC bytes.
- Added CLI prompt controls: `--off`, `--no-color`, and positive `--max-prompts <COUNT>`, with dry-run reporting for prompt rendering, color mode, and max prompt cap.
- Preserved existing child argv forwarding and one-shot `SilenceTracker` behavior.

## Task Commits

1. **Task 1: Resolve Phase 2 security gate before implementation** - no code commit; checkpoint was approved and `02-SECURITY.md` was verified with `status: verified` and `threats_open: 0`.
2. **Task 2 RED: Add deterministic prompt behavior tests** - `21dff85` (test)
3. **Task 2 GREEN: Implement deterministic prompt behavior** - `37ecf54` (feat)
4. **Task 3 RED: Add prompt CLI tests** - `18a45f7` (test)
5. **Task 3 GREEN: Add prompt CLI controls** - `2e6bff7` (feat)

## Files Created/Modified

- `src/prompt.rs` - Prompt configuration, cadence, built-in catalog, deterministic rotation, color resolution, render helpers, and prompt session/handle types.
- `src/lib.rs` - Exports the prompt module for integration tests and later runtime wiring.
- `src/cli.rs` - Adds prompt flags, positive max prompt parsing, prompt config normalization, help ordering, and dry-run prompt output.
- `src/main.rs` - Passes parsed prompt config to dry-run rendering while retaining dry-run before signal installation.
- `tests/prompt.rs` - Covers deterministic prompt behavior, catalog copy, rotation, disabled mode, and plain rendering.
- `tests/cli.rs` - Covers help output, prompt flag parsing, dry-run prompt output, `NO_COLOR`, invalid caps, and child argv forwarding.

## Decisions Made

- Kept repeat prompt cadence separate from `SilenceTracker` so Phase 2 quiet-start semantics remain unchanged.
- Used deterministic array rotation over `BUILT_IN_PROMPTS`; no RNG dependency or randomness seam was added.
- Used `usize` plus a clap value parser for `--max-prompts`, rejecting zero, negative, and non-numeric values before child launch.
- Added a custom Clap help template so wrapper options appear before the trailing command argument in detailed help.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Replaced invalid Cargo multi-filter verification command**
- **Found during:** Task 2 and plan-level verification
- **Issue:** The plan specified commands such as `cargo test prompt silence -- --nocapture`, but Cargo accepts only one positional test filter before `--`, so the literal command failed before running tests.
- **Fix:** Used equivalent valid Cargo target selections: `cargo test --test prompt --test silence -- --nocapture` and `cargo test --test cli --test prompt -- --nocapture`.
- **Files modified:** None
- **Verification:** Both equivalent targeted commands passed, and full `cargo test` passed.
- **Committed in:** N/A, verification process adjustment only

---

**Total deviations:** 1 auto-fixed (Rule 3).
**Impact on plan:** No product behavior changed; verification was adjusted to valid Cargo syntax.

## Issues Encountered

- The Phase 2 security artifact was already verified with zero open threats. Some project planning text outside `02-SECURITY.md` still described Phase 2 security as pending, so Task 1 proceeded only because the user-approved checkpoint and source security artifact resolved the gate.
- Local Git author identity was not configured. Commits used per-command `git -c user.name=Codex -c user.email=codex@example.local` without mutating repository config.
- The working tree contained pre-existing staged planning/source files from earlier phases. Task commits used pathspec-limited commits to avoid staging unrelated files beyond files touched by this plan.

## Verification

- `cargo test --test prompt -- --nocapture` - passed during Task 2.
- `cargo test --test silence -- --nocapture` - passed during Task 2.
- `cargo test --test cli -- --nocapture` - passed during Task 3.
- `cargo test --test prompt --test silence -- --nocapture` - passed at plan level.
- `cargo test --test cli --test prompt -- --nocapture` - passed at plan level.
- `cargo test` - passed.

## Known Stubs

None.

## Threat Flags

None.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

Plan 03-02 can wire `PromptConfig` and `PromptTracker` into PTY-only parent-terminal rendering. Prompt bytes still are not rendered at runtime in this plan; runtime output isolation and serialization remain the next planned slice.

## Self-Check: PASSED

- Found summary file on disk.
- Found `src/prompt.rs` and `tests/prompt.rs`.
- Found task commits `21dff85`, `37ecf54`, `18a45f7`, and `2e6bff7` in git history.

---
*Phase: 03-conservative-prompt-rendering*
*Completed: 2026-06-18*
