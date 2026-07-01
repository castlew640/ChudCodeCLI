---
phase: 04
slug: config-and-prompt-personalization
status: verified
nyquist_compliant: true
wave_0_complete: true
created: 2026-06-20
updated: 2026-06-21
---

# Phase 04 - Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust Cargo tests using `assert_cmd`, `predicates`, `tempfile`, and allocated PTY/fallback integration patterns |
| **Config file** | none; tests live under `tests/` |
| **Quick run command** | `cargo test --test config --test prompt --test cli -- --nocapture` |
| **Runtime boundary command** | `cargo test --test runner --test terminal -- --nocapture` |
| **Full suite command** | `cargo test` |
| **Estimated runtime** | about 2 seconds in the verified environment |

---

## Sampling Rate

- **After every task commit:** Run the focused command for the touched surface.
- **After every plan wave:** Run `cargo build` and `cargo test`.
- **Before `$gsd-verify-work`:** Full suite must be green, plus Phase 04 PTY/fallback UAT must pass.
- **Max feedback latency:** The full suite stayed under 5 seconds in the verified environment.

---

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 04-01-01 | 04-01 | 1 | CONF-01, CONF-02, CONF-03, CONF-05 | T-04-01-SC, T-04-01-T, T-04-01-D | Approved config crates; typed resolver validates scalar values before launch. | integration | `cargo test --test config -- --nocapture` | yes | green |
| 04-01-02 | 04-01 | 1 | CONF-01, CONF-02 | T-04-01-R | Unknown config keys warn and valid settings continue. | integration | `cargo test --test config unknown_config_keys_warn_and_continue -- --nocapture` | yes | green |
| 04-02-01 | 04-02 | 2 | SIL-03, CONF-02, CONF-03, CONF-04, CONF-05 | T-04-02-D, T-04-02-T | CLI overrides remain raw resolver input; invalid config exits before fake launch. | integration | `cargo test --test cli -- --nocapture` | yes | green |
| 04-02-02 | 04-02 | 2 | CONF-04 | T-04-02-R, T-04-02-I | `--show-config` is values-only and does not launch Codex. | integration | `cargo test --test cli show_config_prints_values_only -- --nocapture` | yes | green |
| 04-03-01 | 04-03 | 3 | PROM-05, PROM-06, PROM-07, CONF-05 | T-04-03-T, T-04-03-D | Built-in and custom prompt catalogs preserve deterministic rotation and fallback behavior. | unit/integration | `cargo test --test prompt --test config -- --nocapture` | yes | green |
| 04-03-02 | 04-03 | 3 | CONF-03, PROM-07 | T-04-03-S, T-04-03-I | Unsafe config/CLI prompt text fails before launch; unsafe prompt-file lines are skipped with warnings. | integration | `cargo test --test config unsafe_config_and_cli_prompt_text_fail_before_launch unsafe_prompt_file_lines_are_skipped_with_warning -- --nocapture` | yes | green |
| 04-04-01 | 04-04 | 4 | SIL-03, PROM-05, PROM-06, PROM-07, CONF-05 | T-04-04-D, T-04-04-T | Resolved quiet interval and prompt catalog affect the PTY prompt path. | integration | `cargo test --test runner resolved_quiet_after_controls_first_pty_prompt_interval -- --nocapture` | yes | green |
| 04-04-02 | 04-04 | 4 | PROM-02, PROM-03, TERM-03 | T-04-04-S, T-04-04-T | Fallback/non-TTY remains prompt-free; PTY prompt text writes through `ParentTerminalWriter`. | integration | `cargo test --test runner --test terminal -- --nocapture` | yes | green |
| 04-04-03 | 04-04 | 4 | CONF-01, CONF-02, CONF-03, CONF-04, CONF-05 | T-04-04-R | README and verification records describe active behavior and requirement coverage. | integration/docs | `cargo test --test cli -- --nocapture` | yes | green |

*Status: pending, green, red, flaky.*

---

## Wave 0 Requirements

Existing test infrastructure covered the phase after execution:

- [x] `tests/config.rs` - config path discovery, TOML parse, duration parsing, unknown-key warnings, scalar validation, precedence, custom prompts, prompt files, and warning fallback.
- [x] `tests/cli.rs` - `--show-config`, command-optional show-config behavior, dry-run resolved config detail, invalid config pre-launch exit, prompt CLI overrides, child flag forwarding, README/help claims.
- [x] `tests/prompt.rs` - named packs, owned custom catalogs, append/replace behavior, empty catalog fallback, control-character validation, deterministic rotation, first/repeat timing.
- [x] `tests/runner.rs` and `tests/terminal.rs` - PTY runtime config handoff, fallback prompt-free behavior, parent-terminal-only prompt writing.
- [x] Rust toolchain availability - `cargo build`, focused test commands, and full `cargo test` passed.

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions | Status |
|----------|-------------|------------|-------------------|--------|
| PTY prompt readability with resolved config | PROM-02, PROM-03, TERM-03, SIL-03 | Terminal display readability benefits from real PTY smoke in addition to tests | See `04-UAT.md` UAT-01 through UAT-04 | passed |
| Redirected fallback prompt-free behavior | TERM-03, PROM-02 | Redirected/non-TTY behavior is easiest to verify by observing redirected output | See `04-UAT.md` UAT-05 | passed |
| Package legitimacy checkpoint | CONF-01, CONF-03 | Human package approval was required before adding `serde`, `toml`, and `directories` | Recorded in `04-01-SUMMARY.md` | passed |

---

## Validation Audit 2026-06-21

| Metric | Count |
|--------|-------|
| Requirements audited | 9 |
| Automated coverage | 9 |
| Manual-only supplemental checks | 3 |
| Gaps found | 0 |
| Resolved | 0 |
| Escalated | 0 |

## Validation Sign-Off

- [x] All tasks have automated verification or documented manual supplemental checks.
- [x] Sampling continuity: no 3 consecutive tasks without automated verification.
- [x] Wave 0 covers all missing test references.
- [x] No watch-mode flags in verification commands.
- [x] Feedback latency is acceptable for the local Rust toolchain.
- [x] `nyquist_compliant: true` set in frontmatter after execution verifies this strategy.

**Approval:** verified 2026-06-21
