---
phase: 04-config-and-prompt-personalization
plan: "03"
subsystem: config
tags: [rust, prompts, cli, config, terminal-safety]
requires:
  - phase: 04-config-and-prompt-personalization
    provides: 04-02 raw CLI override intent, show-config, and scalar config resolution
provides:
  - Local built-in prompt packs: classic, hydration, and focus
  - Owned deterministic PromptCatalog storage with append/replace merge behavior
  - Config custom prompts plus repeatable inline --prompt and one-run --prompts-file inputs
  - Prompt text control-character validation with prompt-file skip warnings
affects: [04-config-and-prompt-personalization, prompt-personalization, cli, terminal-runtime]
tech-stack:
  added: []
  patterns: [owned prompt catalog, local-only prompt packs, config warning fallback, pre-launch prompt validation]
key-files:
  created: [.planning/phases/04-config-and-prompt-personalization/04-03-SUMMARY.md]
  modified: [src/prompt.rs, src/config.rs, src/cli.rs, src/terminal.rs, tests/prompt.rs, tests/config.rs, tests/cli.rs, tests/terminal.rs]
key-decisions:
  - "Prompt packs remain local built-ins; no remote pack loading, marketplace behavior, or randomization was added."
  - "Config and inline CLI prompt text containing control characters fails before launch; unsafe prompt-file lines are skipped with warnings."
  - "Missing prompt files warn and fall back to the selected pack, while empty final catalogs warn and use the default classic pack."
patterns-established:
  - "PromptCatalog owns Vec<String> and exposes deterministic prompt_at(index) -> Option<&str> rotation."
  - "Prompt personalization is resolved in src/config.rs, then converted into PromptConfig for the existing PTY prompt path."
requirements-completed: [PROM-05, PROM-06, PROM-07, CONF-03, CONF-05]
duration: 8min
completed: 2026-06-21
status: complete
---

# Phase 04 Plan 03: Prompt Pack and Custom Catalog Summary

**Local prompt packs, owned deterministic catalogs, and safe config/CLI/file prompt personalization**

## Performance

- **Duration:** 8 min
- **Started:** 2026-06-21T14:38:52Z
- **Completed:** 2026-06-21T14:47:00Z
- **Tasks:** 3/3
- **Files modified:** 8

## Accomplishments

- Added local `classic`, `hydration`, and `focus` prompt packs behind `PromptPackName`.
- Refactored `PromptCatalog` to own prompt strings while preserving deterministic modulo rotation and PromptTracker reset semantics.
- Added config resolver support for append/replace custom prompts, repeatable inline prompts, one-run prompt files, missing-file warnings, unsafe-line skips, and empty-catalog fallback.
- Added prompt personalization CLI flags and kept child `--prompt`/`--prompts-file` flags forwarded after the wrapped command.

## Task Commits

1. **Task 1: Add prompt personalization tests** - `2886642` (test)
2. **Task 2: Implement owned prompt catalog and merge rules** - `1f666de` (feat)
3. **Task 3: Add prompt personalization CLI flags** - `bc523b8` (feat)

**Plan metadata:** included in the final close-out docs commit.

## Files Created/Modified

- `src/prompt.rs` - Adds `PromptPackName`, local packs, owned `PromptCatalog`, owned prompt events, and prompt text validation.
- `src/config.rs` - Resolves prompt catalogs from selected packs, config custom prompts, CLI custom prompts, and prompt files with warning/fallback rules.
- `src/cli.rs` - Adds `--prompt-pack`, `--prompt-mode`, repeatable `--prompt`, `--prompts-file`, prompt counts in diagnostics, and raw override forwarding.
- `src/terminal.rs` - Updates parent-terminal prompt writing for owned prompt events.
- `tests/prompt.rs` - Covers local pack selection, owned catalog rotation, and control-character validation.
- `tests/config.rs` - Covers append/replace custom prompts, prompt-file lines, warnings, fallback, and unsafe prompt handling.
- `tests/cli.rs` - Covers prompt flags, no-launch prompt counts, invalid prompt args before launch, and child flag forwarding.
- `tests/terminal.rs` - Updates direct prompt event/config construction for owned prompt values.

## Decisions Made

- Kept pack selection deterministic and local-only per D-10 and D-14.
- Applied append/replace mode to the combined custom prompt inputs: config custom prompts plus one-run CLI/file prompts.
- Trimmed prompt-file lines and skipped empty lines; config and inline CLI prompts retain validation but empty custom entries are ignored during catalog construction.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Propagated owned prompt types through call sites**
- **Found during:** Task 2 (owned catalog implementation)
- **Issue:** Changing `PromptConfig` and `PromptEvent` from static/copy prompt data to owned catalog/event data required source call-site updates outside the task's narrow file list.
- **Fix:** Updated `src/cli.rs` to attach resolved catalogs to `PromptConfig` and `src/terminal.rs` to write owned prompt events without moving values incorrectly.
- **Files modified:** `src/cli.rs`, `src/terminal.rs`
- **Verification:** `cargo test --test prompt -- --nocapture` and `cargo test --test config -- --nocapture` passed.
- **Committed in:** `1f666de`

**2. [Post-wave integration] Updated terminal tests for owned prompt values**
- **Found during:** Wave 3 post-merge `cargo test`
- **Issue:** `tests/terminal.rs` directly constructed `PromptEvent` and `PromptConfig` with the pre-owned-prompt shape, so the narrower plan test set passed but the full suite failed.
- **Fix:** Updated terminal tests to use owned prompt strings and default catalog-backed prompt config.
- **Files modified:** `tests/terminal.rs`
- **Verification:** `cargo fmt --check`, `cargo test --test terminal -- --nocapture`, and full `cargo test` passed.
- **Committed in:** `7465322`

---

**Total deviations:** 2 fixes (1 Rule 3 blocking, 1 post-wave integration fix).
**Impact on plan:** Required for the owned catalog refactor to compile across the full suite and preserve the existing terminal writer boundary. No scope expansion beyond planned prompt personalization.

## Issues Encountered

None. The RED test command failed for the expected missing APIs before implementation, then all requested verification commands passed after implementation.

## Verification

- **Passed:** `cargo fmt --check`
- **Passed:** `cargo test --test prompt -- --nocapture`
- **Passed:** `cargo test --test config -- --nocapture`
- **Passed:** `cargo test --test cli -- --nocapture`
- **Passed:** `cargo test --test config --test prompt --test cli -- --nocapture`
- **Passed:** `cargo build`
- **Passed:** `cargo test`

## Known Stubs

None.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

Plan 04-04 can update runtime/docs/UAT around the now-active prompt personalization surface. The prompt catalog is resolved before launch and the PTY prompt writer boundary remains intact.

## Self-Check: PASSED

- Found `.planning/phases/04-config-and-prompt-personalization/04-03-SUMMARY.md` on disk.
- Found `src/prompt.rs`, `src/config.rs`, and `src/cli.rs` on disk.
- Found task commits `2886642`, `1f666de`, and `bc523b8` in git history.
- Found post-wave full-suite fix commit `7465322` in git history.
- Stub scan found no TODO, FIXME, placeholder, coming soon, or hardcoded empty UI placeholder patterns in touched source/test files.

---
*Phase: 04-config-and-prompt-personalization*
*Completed: 2026-06-21*
