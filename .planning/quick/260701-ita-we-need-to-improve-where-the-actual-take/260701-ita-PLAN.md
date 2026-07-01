---
status: planned
created: 2026-07-01
quick_id: 260701-ita
slug: we-need-to-improve-where-the-actual-take
---

# Quick Task 260701-ita: Improve Sip Prompt Placement

## Objective

Make DrunkCodex silence prompts feel more like an inline companion bubble in the Codex chat flow while preserving the current PTY-only parent-output safety boundary.

## Tasks

1. Update prompt rendering
   - Files: `src/prompt.rs`
   - Action: Change the rendered prompt surface from a raw `[drunkcodex] message` line to a compact indented bubble form.
   - Verify: Existing prompt rendering stays CRLF-framed, plain mode stays ANSI-free, and styled mode keeps ANSI styling.
   - Done: Prompt text remains parent-terminal output only and never enters child stdin or PTY streams.

2. Update regression coverage
   - Files: `tests/prompt.rs`, `tests/terminal.rs`
   - Action: Adjust prompt rendering expectations to assert the new companion bubble surface and readable child-output continuation.
   - Verify: `cargo test prompt` and relevant terminal tests pass.
   - Done: Tests guard the placement/formatting improvement.

3. Document the user-visible behavior
   - Files: `README.md`
   - Action: Update prompt controls/PTY behavior wording to describe the compact companion bubble instead of a plain line.
   - Verify: README drift tests still pass.
   - Done: Documentation matches runtime behavior.
