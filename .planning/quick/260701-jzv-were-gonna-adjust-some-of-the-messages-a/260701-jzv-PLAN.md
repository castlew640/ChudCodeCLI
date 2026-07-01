---
status: planned
created: 2026-07-01
quick_id: 260701-jzv
slug: were-gonna-adjust-some-of-the-messages-a
---

# Quick Task 260701-jzv: Adjust Prompt Messages and Add Variance

## Objective

Refresh DrunkCodex's built-in silence prompt copy, make the default drinking-game package explicit, and add more local prompt variance while preserving deterministic rotation and non-disruptive PTY-only terminal rendering.

## Context

- Current prompt packs live in `src/prompt.rs` as local static arrays. The corrected package model uses `drinking`, `hydration`, and `focus`, with `classic` retained as a legacy alias for `drinking`.
- Current behavior rotates prompts deterministically through `PromptCatalog::prompt_at`; do not add random selection or new dependencies.
- Prompt rendering already uses popup-style terminal bubbles through `render_prompt_line`; keep that rendering contract unchanged unless copy length exposes a real formatting issue.
- Existing uncommitted changes in `src/prompt.rs`, `tests/prompt.rs`, `tests/cli.rs`, `README.md`, `.planning/STATE.md`, `tests/runner.rs`, and `tests/terminal.rs` are the implementation baseline. Work with them and do not revert unrelated edits.
- User correction after initial execution: the default drinking copy should be rowdier, include user-provided lines such as `Take a sip.` and `DRINK BITCH.`, and be structured as the `drinking` package so later package themes can be added cleanly.
- No project-local skills were found under `.codex/skills/` or `.agents/skills/`.

## Tasks

1. Refresh and expand built-in prompt copy
   - Files: `src/prompt.rs`
   - Action: Revise the built-in prompt messages and add additional variance across `DRINKING_PROMPTS`, `HYDRATION_PROMPTS`, and `FOCUS_PROMPTS`. Keep all packs local and deterministic, normalize the default pack to `drinking`, keep `classic` as a compatibility alias, and avoid introducing randomization, remote prompt loading, config mutation, or new dependencies. Keep each built-in prompt within the current readable bubble length budget enforced by tests.
   - Verify: `cargo test --test prompt`
   - Done: The drinking, hydration, and focus packs each contain a broader set of distinct messages and still rotate in stable order.

2. Update prompt variance regression coverage
   - Files: `tests/prompt.rs`, `tests/cli.rs`
   - Action: Update tests that depend on exact built-in prompt counts or copy. Add assertions that each built-in pack has enough variety, contains no duplicate prompt strings within the same pack, stays under the prompt length limit, and continues to reject control characters and extreme pressure phrases. Update show-config and dry-run prompt-count expectations to match the expanded drinking pack plus appended custom prompts.
   - Verify: `cargo test --test prompt`; `cargo test --test cli`
   - Done: Tests fail if prompt variance regresses, deterministic ordering changes, unsafe copy appears, or CLI-reported prompt counts drift from the catalog.

3. Refresh user-facing prompt documentation
   - Files: `README.md`, `tests/cli.rs`
   - Action: Update README prompt-control wording to describe the expanded built-in prompt variety while preserving existing guarantees: deterministic built-in rotation, local-only prompt packs, custom prompt support, PTY-only popup-style rendering, fallback/non-TTY prompt suppression, output activity reset behavior, and responsible consumption framing. Keep README drift assertions aligned with the revised wording.
   - Verify: `cargo test --test cli`
   - Done: Documentation accurately describes the refreshed prompt catalog without changing runtime safety, install, config, or release-trust claims.

## Verification

Run `cargo test --test prompt` and `cargo test --test cli` after implementation. If prompt bubble formatting changes are needed because of longer copy, also run `cargo test --test terminal -- --test-threads=1` and `cargo test --test runner -- --test-threads=1`.

## Success Criteria

- Built-in prompt copy is funnier, rowdier, and structured as the `drinking` package.
- Prompt selection remains deterministic and dependency-free.
- Existing PTY-only, parent-terminal prompt rendering remains unchanged.
- CLI effective-config prompt counts match the expanded catalog.
- README reflects the updated prompt package names and keeps the responsible-use boundaries intact.
