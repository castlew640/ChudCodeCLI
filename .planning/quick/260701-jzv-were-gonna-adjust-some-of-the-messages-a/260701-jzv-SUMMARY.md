---
quick_id: 260701-jzv
slug: were-gonna-adjust-some-of-the-messages-a
subsystem: prompt-catalog
tags: [rust, cli, prompts, tests, docs]
key-files:
  created:
    - .planning/quick/260701-jzv-were-gonna-adjust-some-of-the-messages-a/260701-jzv-SUMMARY.md
  modified:
    - src/prompt.rs
    - src/cli.rs
    - src/config.rs
    - tests/prompt.rs
    - tests/cli.rs
    - tests/config.rs
    - README.md
    - .planning/STATE.md
commits:
  - 4243ed5
  - 31e6d1a
tests:
  - cargo test --test prompt
  - cargo test --test cli
  - cargo test --test config
completed: 2026-07-01T18:46:18Z
status: complete
---

# Quick Task 260701-jzv: Adjust Prompt Messages and Add Variance Summary

**Expanded deterministic prompt catalogs, corrected the default package to explicit `drinking`, and refreshed tests/docs around the package model.**

## Accomplishments

- Expanded the local built-in prompt catalog to 12 drinking prompts, 8 hydration prompts, and 8 focus prompts.
- Added the user-provided rowdier drinking-pack direction, including `Take a sip.` and `DRINK BITCH.`.
- Normalized the default prompt pack to `drinking` while keeping `classic` as a legacy alias for existing configs/CLI usage.
- Preserved deterministic prompt rotation, local-only prompt packs, and dependency-free prompt selection.
- Added regression checks for built-in pack size, duplicate prompt strings, prompt length, control characters, pressure-language guardrails, and `classic` alias behavior.
- Updated CLI/config prompt-pack expectations for the expanded drinking pack plus appended custom prompts.
- Refreshed README wording for expanded local prompt variety and explicit package names while keeping PTY-only rendering, fallback suppression, output reset behavior, and responsible-consumption boundaries.

## Task Commits

The implementation was committed as one consolidated code/docs commit, followed by a correction commit after the user clarified the desired rowdier drinking-package direction.

1. `4243ed5` - `feat(260701-jzv): expand prompt message catalog`
2. `31e6d1a` - `feat(260701-jzv): make drinking prompt pack explicit`

## Files Created/Modified

- `src/prompt.rs` - Added explicit `DRINKING_PROMPTS`, changed the default pack to `drinking`, and retained `classic` as an alias.
- `src/cli.rs` - Updated help text and prompt-pack value hints to use `drinking`.
- `src/config.rs` - Updated default/fallback pack handling and validation messages for `drinking`.
- `tests/prompt.rs` - Added built-in prompt catalog regression coverage for variety, duplicates, length, control characters, pressure-language phrases, rowdy drinking copy, and `classic` alias parsing.
- `tests/cli.rs` - Updated prompt-count expectations, CLI help assertions, and README drift assertions for the drinking package wording.
- `tests/config.rs` - Updated default and legacy-alias expectations for normalized `drinking` config output.
- `README.md` - Documented expanded local prompt variety, the default `drinking` pack, and the `classic` legacy alias.
- `.planning/STATE.md` - Added quick-task completion tracking for `260701-jzv`.
- `.planning/quick/260701-jzv-were-gonna-adjust-some-of-the-messages-a/260701-jzv-SUMMARY.md` - Captured this execution summary.

## Verification

- `cargo test --test prompt` - passed, 12 tests.
- `cargo test --test cli` - passed, 28 tests.
- `cargo test --test config` - passed, 12 tests.

## Deviations from Plan

### Auto-fixed Issues

**1. [User Correction] Reworked the default pack from polite classic copy to explicit drinking-package copy**
- **Found during:** User review after initial executor completion
- **Issue:** The initial implementation kept the pack framed as `classic` and used softer copy than the user wanted.
- **Fix:** Added explicit `drinking` package naming, retained `classic` as a legacy alias, and changed the default catalog to rowdier drinking-game copy.
- **Files modified:** `src/prompt.rs`, `src/cli.rs`, `src/config.rs`, `tests/prompt.rs`, `tests/cli.rs`, `tests/config.rs`, `README.md`
- **Verification:** `cargo test --test prompt`, `cargo test --test cli`, and `cargo test --test config` passed.
- **Committed in:** `31e6d1a`

**2. [Rule 1 - Test/Docs Drift] Adjusted README alias assertion**
- **Found during:** Task 3 verification
- **Issue:** README wrapping split the phrase ``classic` is accepted as a legacy alias`, causing `cargo test --test cli` to fail after the package-name update.
- **Fix:** Changed the assertion to check the stable phrase `legacy alias for `drinking``.
- **Files modified:** `tests/cli.rs`
- **Verification:** `cargo test --test cli` passed.
- **Committed in:** `31e6d1a`

**Total deviations:** 1 user-directed correction and 1 auto-fixed Rule 1 issue.
**Impact on plan:** Scope was refined from generic prompt variance to an explicit drinking package with compatibility aliasing.

## Issues Encountered

- Existing dirty baseline edits overlapped the same source, test, and README files touched by this quick task. The initial implementation commit was consolidated to avoid unsafe partial staging across overlapping hunks.
- User clarified that the default drinking prompt copy should be rowdier and package-structured after the initial implementation commit, so a follow-up code/docs commit captured that correction.

## Known Stubs

None.

## User Setup Required

None.

## Self-Check: PASSED

- Summary file exists at `.planning/quick/260701-jzv-were-gonna-adjust-some-of-the-messages-a/260701-jzv-SUMMARY.md`.
- Commits `4243ed5` and `31e6d1a` exist in git history.
- Required verification commands passed: `cargo test --test prompt`, `cargo test --test cli`, and `cargo test --test config`.
