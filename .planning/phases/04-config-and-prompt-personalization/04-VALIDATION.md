---
phase: 04
slug: config-and-prompt-personalization
status: draft
nyquist_compliant: false
wave_0_complete: false
created: 2026-06-20
---

# Phase 04 - Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust Cargo tests using existing `assert_cmd`, `predicates`, and `tempfile` integration patterns |
| **Config file** | none; tests live under `tests/` |
| **Quick run command** | `cargo test --test config --test prompt --test cli -- --nocapture` |
| **Full suite command** | `cargo test` |
| **Estimated runtime** | Unknown in this environment; `cargo` and `rustc` are unavailable here |

---

## Sampling Rate

- **After every task commit:** Run `cargo test --test config --test prompt --test cli -- --nocapture` when the Rust toolchain is available.
- **After every plan wave:** Run `cargo test`.
- **Before `$gsd-verify-work`:** Full suite must be green, plus manual PTY smoke must pass.
- **Max feedback latency:** Keep quick checks under 60 seconds when possible; if unavailable, record toolchain blocker in the SUMMARY.md self-check.

---

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 04-W0-01 | TBD | 1 | CONF-01, CONF-02, CONF-03, CONF-05 | T-04-config-parse | Config resolution validates before launch and does not spawn Codex on invalid scalar values | unit/integration | `cargo test --test config -- --nocapture` | no W0 | pending |
| 04-W0-02 | TBD | 1 | PROM-05, PROM-06, PROM-07 | T-04-prompt-injection | Custom prompt text cannot inject terminal control bytes into rendered prompt lines | unit | `cargo test --test prompt -- --nocapture` | existing file, new tests needed | pending |
| 04-W0-03 | TBD | 1 | SIL-03, CONF-04 | T-04-launch-order | `--show-config` and invalid config exits happen before signal handler and child launch | integration | `cargo test --test cli -- --nocapture` | existing file, new tests needed | pending |
| 04-W1-01 | TBD | 1 | CONF-01, CONF-02 | T-04-config-path | Platform config path and precedence are deterministic and testable | unit | `cargo test --test config project_dirs_config_path precedence_order_is_stable -- --nocapture` | no W0 | pending |
| 04-W2-01 | TBD | 2 | PROM-05, PROM-06, PROM-07, CONF-05 | T-04-prompt-catalog | Built-in and custom prompt catalogs preserve deterministic rotation and fallback behavior | unit | `cargo test --test prompt prompt_pack_selection -- --nocapture` | existing file, new tests needed | pending |
| 04-W3-01 | TBD | 3 | SIL-03, TERM-03, PROM-02, PROM-03 | T-04-pty-boundary | Resolved config reaches PTY prompt renderer only; fallback/non-TTY remains prompt-free | integration/manual | `cargo test --test terminal --test runner -- --nocapture` | existing files, new tests may be needed | pending |

*Status: pending, green, red, flaky.*

---

## Wave 0 Requirements

- [ ] `tests/config.rs` - add focused coverage for config path discovery, TOML parse, duration parsing, unknown-key warnings, scalar validation, and precedence.
- [ ] `tests/cli.rs` - add coverage for `--show-config`, command-optional show-config behavior, dry-run resolved config detail, invalid config pre-launch exit, prompt CLI overrides, and README/help claims.
- [ ] `tests/prompt.rs` - extend coverage for named packs, owned custom catalogs, append/replace mode, empty catalog fallback, prompt-file line handling, and control-character rejection or skipping.
- [ ] Rust toolchain availability - executor must verify `cargo` and `rustc` exist before dependency install and test execution.

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| PTY prompt rendering with resolved config | PROM-02, PROM-03, TERM-03 | Terminal display corruption and parent-terminal-only output are not fully proven by unit tests | Run a short interactive wrapped command in a real TTY with a low quiet interval and custom prompt pack; confirm prompt bytes do not enter child stdin/PTY and resumed output is readable |
| Missing Rust toolchain in current environment | CONF-03 | This environment cannot run Cargo checks | Executor must run the automated commands in an environment with `cargo` and `rustc`, or record the blocker before verification |
| New crate legitimacy | CONF-01, CONF-03 | Research marked `serde`, `toml`, and `directories` as `SUS` only because registry metadata was unavailable | Before adding dependencies, human verifies crates are the expected crates.io packages and versions, then proceeds with dependency installation |

---

## Validation Sign-Off

- [ ] All tasks have automated verification or Wave 0 dependencies.
- [ ] Sampling continuity: no 3 consecutive tasks without automated verification.
- [ ] Wave 0 covers all missing test references.
- [ ] No watch-mode flags in verification commands.
- [ ] Feedback latency is acceptable for the local Rust toolchain.
- [ ] `nyquist_compliant: true` set in frontmatter after execution verifies this strategy.

**Approval:** pending
