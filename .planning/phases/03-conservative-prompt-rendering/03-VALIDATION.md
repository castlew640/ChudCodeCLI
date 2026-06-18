---
phase: 03
slug: conservative-prompt-rendering
status: approved
nyquist_compliant: true
wave_0_complete: false
created: 2026-06-18
---

# Phase 03 - Validation Strategy

Per-phase validation contract for feedback sampling during execution.

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust built-in test harness plus `assert_cmd`, `tempfile`, and existing fake child fixtures |
| **Config file** | `Cargo.toml` |
| **Quick run command** | `cargo test prompt silence cli -- --nocapture` after `tests/prompt.rs` exists; until then run `cargo test silence cli -- --nocapture` |
| **Full suite command** | `cargo test` |
| **Estimated runtime** | ~45 seconds after dependencies are fetched |

Toolchain note: as of Phase 03 research, `cargo test --no-run` passed locally. If Cargo becomes unavailable during execution, plans must still create source/tests and record automated verification as blocked by toolchain availability.

## Sampling Rate

- **After every task commit:** Run the plan-specific `cargo test ... -- --nocapture` command when Cargo is available.
- **After every plan wave:** Run `cargo test` when Cargo is available.
- **Before `$gsd-verify-work`:** Full suite must be green, or verification must explicitly record that Rust tooling is unavailable.
- **Max feedback latency:** 45 seconds after dependency fetch.

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 03-01-01 | 01 | 1 | SIL-05, SIL-06, PROM-04, PROM-08, PROM-09 | T-03-01-I | Prompt cadence, rotation, max-count, and off-state behavior are pure and deterministic | unit | `cargo test prompt silence -- --nocapture` | `tests/prompt.rs` needed; `tests/silence.rs` exists | pending |
| 03-01-02 | 01 | 1 | TERM-04, PROM-09 | T-03-02-T | CLI flags reject invalid values before launch and color-disabled prompts contain no ANSI escape bytes | unit/integration | `cargo test cli prompt -- --nocapture` | `tests/cli.rs` exists; `tests/prompt.rs` needed | pending |
| 03-02-01 | 02 | 2 | PROM-01, PROM-02, PROM-03 | T-03-03-T, T-03-04-D | Prompt bytes write only to DrunkCodex parent output, never to child stdin or the PTY writer, and child output resumes readably | integration | `cargo test terminal prompt -- --nocapture` | `tests/terminal.rs` exists; prompt coverage needed | pending |
| 03-03-01 | 03 | 3 | TERM-04, SIL-05, SIL-06, PROM-01, PROM-02, PROM-03, PROM-04, PROM-08, PROM-09 | T-03-05-R | README, help text, UAT, and final verification describe implemented prompt behavior without claiming Phase 4 customization | full suite/docs/manual | `cargo test`; source checks; manual PTY UAT | `README.md`, `tests/cli.rs`, and UAT artifact needed | pending |

*Status: pending, green, red, or blocked.*

## Wave 0 Requirements

- [ ] `tests/prompt.rs` - cadence, per-quiet-stretch cap, reset-on-output, deterministic rotation, off-state, and color rendering tests.
- [ ] `tests/terminal.rs` extensions - serialized parent-terminal writer and child-output resume behavior tests.
- [ ] `tests/cli.rs` extensions - parser/help coverage for `--off`, `--no-color`, and `--max-prompts`.
- [ ] Manual terminal UAT checklist - delayed fake or real Codex session proving prompt readability and no child stream contamination.

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Real terminal prompt readability | PROM-01, PROM-03 | Fake IO tests cannot fully prove real terminal cursor, wrapping, and repaint behavior across shells | Run a wrapped fake Codex or real Codex session with delayed output; confirm silence prompts appear, resumed output remains readable, and no stale prompt fragments remain |
| Prompt isolation from Codex interaction | PROM-02 | Automated tests can cover fake child streams, but a real interactive smoke test catches terminal wiring mistakes | During the delayed-output run, type into Codex and confirm prompt text is not echoed into Codex input or command history |
| Color disable in an actual shell | TERM-04 | Unit tests can assert no ESC bytes; shell-level `NO_COLOR` behavior still needs a smoke check | Run with `--no-color` and with `NO_COLOR=1`; confirm prompts remain distinct and contain no ANSI styling |

## Security Notes

| Threat Ref | Threat | Required Mitigation |
|------------|--------|---------------------|
| T-03-01-I | Invalid prompt cap input causes confusing runtime behavior | Use typed clap parsing for `--max-prompts` and reject invalid values before launching Codex |
| T-03-02-T | ANSI/control bytes remain when color is disabled | Keep a plain prompt render path and assert plain output contains no ESC bytes |
| T-03-03-T | Prompt bytes are sent to child stdin or PTY master writer | Keep prompt rendering behind a parent-terminal-only writer and test fake child input/output boundaries |
| T-03-04-D | Prompt and child-output writes interleave or corrupt terminal output | Serialize prompt rendering and child-output forwarding through one parent-output abstraction |
| T-03-05-R | Docs imply custom prompts/config are available before Phase 4 | Update help/README only for implemented Phase 3 flags and keep customization marked as future scope |

## Validation Sign-Off

- [x] All anticipated tasks have `<automated>` verify or Wave 0 dependencies.
- [x] Sampling continuity: no 3 consecutive tasks without automated verify.
- [x] Wave 0 covers all missing references.
- [x] No watch-mode flags.
- [x] Feedback latency < 45s after dependency fetch.
- [x] `nyquist_compliant: true` set in frontmatter.

**Approval:** approved 2026-06-18
