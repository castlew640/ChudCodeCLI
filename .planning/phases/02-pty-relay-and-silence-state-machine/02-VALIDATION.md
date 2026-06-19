---
phase: 02
slug: pty-relay-and-silence-state-machine
status: passed
nyquist_compliant: true
wave_0_complete: true
created: 2026-06-17
updated: 2026-06-18T09:33:38-04:00
---

# Phase 02 - Validation Strategy

Per-phase validation contract for feedback sampling during execution.

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust built-in test harness plus `assert_cmd`, `tempfile`, `predicates`, and fake child commands |
| **Config file** | `Cargo.toml` |
| **Quick run command** | `cargo test --test silence --test terminal -- --nocapture` |
| **Full suite command** | `cargo test` |
| **Estimated runtime** | ~45 seconds after dependencies are fetched |

Toolchain note: if `cargo` is unavailable in the current environment, execution must still create source/tests, but automated command results are blocked until Rust is installed. As of the 2026-06-18 validation audit, dependencies are available locally and all automated commands listed below pass.

## Sampling Rate

- **After every task commit:** Run the plan-specific `cargo test --test ... -- --nocapture` command when Cargo is available.
- **After every plan wave:** Run `cargo test` when Cargo is available.
- **Before `$gsd-verify-work`:** Full suite must be green, or verification must explicitly record that Rust tooling is unavailable.
- **Max feedback latency:** 45 seconds after dependency fetch.

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 02-01-01 | 01 | 1 | TERM-03 | T-02-01-I | Route selection avoids terminal-only behavior under redirects/CI | unit | `cargo test --test terminal -- --nocapture` | `tests/terminal.rs::pty_mode_requires_all_standard_handles_to_be_terminals` | green |
| 02-01-02 | 01 | 1 | WRAP-01, WRAP-02, TERM-01, TERM-02 | T-02-02-D, T-02-03-T, T-02-04-D, T-02-SC | PTY relay copies child output live, preserves exit status, uses terminal sizing, and keeps resize best-effort | integration/manual | `cargo test --test terminal -- --nocapture` plus `02-UAT.md` | `tests/terminal.rs::pty_relay_copies_child_output_and_preserves_exit_code`; `tests/terminal.rs::pty_size_uses_columns_rows_and_zero_pixel_dimensions` | green |
| 02-01-03 | 01 | 1 | WRAP-03, WRAP-05 | T-02-01-I | Fallback route preserves argv, cwd/env, launch error, and exit-code behavior from Phase 1 | integration | `cargo test --test runner -- --nocapture` | `tests/runner.rs` | green |
| 02-02-01 | 02 | 2 | SIL-01, SIL-02, SIL-04 | T-02-05-D, T-02-06-T, T-02-07-I, T-02-08-R | Silence state emits once per quiet period, resets only on child output, ignores stdin, and stops on lifecycle shutdown | unit/integration | `cargo test --test silence --test terminal -- --nocapture` | `tests/silence.rs`; PTY output hook in `tests/terminal.rs::pty_relay_copies_child_output_and_preserves_exit_code` | green |
| 02-03-01 | 03 | 3 | WRAP-01, WRAP-02, TERM-01, TERM-02, TERM-03, SIL-01, SIL-02, SIL-04 | T-02-09-R, T-02-10-I, T-02-11-T | Help, README, UAT, and verification records describe actual Phase 2 PTY/silence behavior without claiming prompt/config behavior | full suite/docs | `cargo test`; `cargo test --test cli -- --nocapture`; source checks | `tests/cli.rs`; `README.md`; `02-UAT.md`; `02-VERIFICATION.md` | green |

*Status: pending, green, red, or blocked.*

## Wave 0 Requirements

- [x] `Cargo.toml` - add `portable-pty` and `crossterm` dependencies.
- [x] `src/terminal.rs` - terminal route selection, size mapping, and PTY relay.
- [x] `src/silence.rs` - deterministic silence state machine.
- [x] `tests/terminal.rs` - route/fallback and PTY smoke coverage.
- [x] `tests/silence.rs` - silence transition coverage.

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Real Codex terminal fidelity | TERM-01 | Fake child tests cannot prove full Codex interactive behavior | Passed in `02-UAT.md`: run `cargo run -- codex`, confirm Codex renders interactively, accepts input, and exits normally |
| Terminal resize during wrapped Codex | TERM-02 | Automated resize signals do not prove real terminal redraw behavior across shells | Passed in `02-UAT.md`: start `cargo run -- codex`, resize the terminal during a Codex prompt/session, confirm display remains usable |
| Redirected output fallback | TERM-03 | CI tests cover route selection and fallback behavior, but real shell redirects should be smoke-tested | Passed in `02-UAT.md`: run a fake `codex` under redirected stdout/stderr and confirm no PTY-only control behavior appears |

## Validation Audit 2026-06-18

| Metric | Count |
|--------|-------|
| Requirements audited | 8 |
| Gaps found | 0 |
| Resolved | 0 |
| Escalated | 0 |
| Manual-only checks reviewed | 3 |

Audit evidence:
- `cargo test --test terminal --test runner -- --nocapture` passed.
- `cargo test --test silence --test terminal -- --nocapture` passed.
- `cargo test --test cli -- --nocapture` passed.
- `cargo test` passed: 21 integration tests plus lib/bin/doc test targets.
- Source checks passed with expected help/docs-only prompt/config wording.

## Validation Sign-Off

- [x] All tasks have `<automated>` verify or Wave 0 dependencies.
- [x] Sampling continuity: no 3 consecutive tasks without automated verify.
- [x] Wave 0 covers all missing references.
- [x] No watch-mode flags.
- [x] Feedback latency < 45s after dependency fetch.
- [x] `nyquist_compliant: true` set in frontmatter.

**Approval:** approved 2026-06-17
