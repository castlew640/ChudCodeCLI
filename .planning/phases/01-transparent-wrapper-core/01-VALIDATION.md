---
phase: 01
slug: transparent-wrapper-core
status: approved
nyquist_compliant: true
wave_0_complete: false
created: 2026-06-16
---

# Phase 01 - Validation Strategy

Per-phase validation contract for feedback sampling during execution.

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust built-in test harness plus `assert_cmd`, `tempfile`, and `predicates` |
| **Config file** | `Cargo.toml` (created in Wave 1) |
| **Quick run command** | `cargo test --test cli --test runner -- --nocapture` |
| **Full suite command** | `cargo test` |
| **Estimated runtime** | ~30 seconds after dependencies are fetched |

Toolchain note: `cargo`, `rustc`, and `rustup` are unavailable in the current sandbox. Execution must still create source/tests, but automated command results are blocked until Rust is installed.

## Sampling Rate

- **After every task commit:** Run `cargo test --test cli --test runner -- --nocapture` when Cargo is available.
- **After every plan wave:** Run `cargo test` when Cargo is available.
- **Before `$gsd-verify-work`:** Full suite must be green, or verification must explicitly record that Rust tooling is unavailable.
- **Max feedback latency:** 30 seconds after dependency fetch.

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 01-01-01 | 01 | 1 | supply-chain gate | T-01 | Dependency identities are verified or Cargo fetch is recorded as blocked | manual gate | `rg -n "Package Legitimacy Audit|SUS" .planning/phases/01-transparent-wrapper-core/01-RESEARCH.md` | yes | pending |
| 01-01-02 | 01 | 1 | CLI-02, CLI-03, CLI-04, CLI-05, WRAP-03, WRAP-05 | T-02 | Parser preserves argv and diagnostics avoid secret/env dumps | integration | `cargo test --test cli --test runner -- --nocapture` | Wave 1 | pending |
| 01-01-03 | 01 | 1 | CLI-02, CLI-03, CLI-04, CLI-05, WRAP-03, WRAP-05 | T-02 | Runner uses argv-based spawn with inherited cwd/env/stdio | integration | `cargo test --test cli --test runner -- --nocapture` | Wave 1 | pending |
| 01-02-01 | 02 | 2 | WRAP-04, WRAP-03 | T-03 | Interrupt/termination intent does not leave a fake child orphaned | integration | `cargo test --test signals -- --nocapture` | Wave 2 | pending |
| 01-02-02 | 02 | 2 | WRAP-04, WRAP-03 | T-03 | Signal-terminated children map to non-zero signal-aware statuses | integration | `cargo test --test signals -- --nocapture` | Wave 2 | pending |
| 01-03-01 | 03 | 3 | CLI-01, CLI-02, CLI-03 | T-04 | Local install/docs describe only implemented behavior | smoke/docs | `cargo install --path . --force` | Wave 3 | pending |
| 01-03-02 | 03 | 3 | CLI-01, CLI-02, CLI-03, CLI-04, CLI-05, WRAP-03, WRAP-04, WRAP-05 | T-04 | Final smoke checks exercise help/version/dry-run/install without real Codex | full suite | `cargo test` | Wave 3 | pending |

*Status: pending, green, red, or blocked.*

## Wave 0 Requirements

- [ ] `Cargo.toml` - package metadata, dependencies, and dev-dependencies.
- [ ] `tests/cli.rs` - CLI help/version/dry-run assertions.
- [ ] `tests/runner.rs` - fake-child forwarding, cwd/env, missing command, and exit-status assertions.
- [ ] `tests/signals.rs` - signal cleanup and signal-aware status assertions.
- [ ] Rust toolchain - install `cargo`/`rustc` before automated verification can run.

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Crate identity check before dependency fetch | supply-chain gate | GSD package-legitimacy seam returned `SUS` because registry metadata was unavailable | Verify `clap`, `anyhow`, `ctrlc`, `which`, `assert_cmd`, `tempfile`, and `predicates` on crates.io before any Cargo dependency fetch/install |
| Local Cargo install smoke | CLI-01 | Current sandbox has no Rust toolchain | After Rust is installed, run `cargo install --path . --force`, then `drunkcodex --help`, `drunkcodex --version`, and `drunkcodex --dry-run codex --version` |

## Validation Sign-Off

- [x] All tasks have `<automated>` verify or Wave 0 dependencies.
- [x] Sampling continuity: no 3 consecutive tasks without automated verify.
- [x] Wave 0 covers all missing references.
- [x] No watch-mode flags.
- [x] Feedback latency < 30s after dependency fetch.
- [x] `nyquist_compliant: true` set in frontmatter.

**Approval:** approved 2026-06-16
