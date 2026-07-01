---
status: complete
completed: 2026-07-01
quick_id: 260701-ita
commit: 610953f
---

# Quick Task 260701-ita Summary

Improved DrunkCodex silence prompt rendering so "take a sip" messages appear as compact indented companion bubbles instead of raw log-style lines.

## Completed

- Updated `render_prompt_line` to keep CRLF raw-mode framing while rendering prompts as `  [drunkcodex] < message >`.
- Preserved the existing safety boundary: prompts still write only through DrunkCodex parent-terminal output and never enter Codex stdin or the child PTY stream.
- Updated prompt, terminal-writer, runner, and README regression coverage for the new prompt shape.
- Documented the compact companion bubble behavior in README prompt and PTY sections.

## Verification

- `cargo fmt --check`
- `cargo test`

## Commit

- `610953f feat: render sip prompts as companion bubbles`
