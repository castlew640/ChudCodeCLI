# Phase 2: PTY Relay and Silence State Machine - Pattern Map

**Mapped:** 2026-06-17
**Files analyzed:** 9
**Analogs found:** 9 / 9

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|-------------------|------|-----------|----------------|---------------|
| `Cargo.toml` | config | build/package metadata | `Cargo.toml` | exact-update |
| `src/main.rs` | controller | process lifecycle | `src/main.rs` | exact-update |
| `src/runner.rs` | service | child process lifecycle | `src/runner.rs` | exact-update |
| `src/terminal.rs` | service | terminal/process I/O | `src/runner.rs`, `src/signals.rs` | strong |
| `src/silence.rs` | utility | event-driven state machine | `src/signals.rs` | medium |
| `tests/terminal.rs` | test | process I/O/event-driven | `tests/runner.rs`, `tests/signals.rs` | strong |
| `tests/silence.rs` | test | deterministic state transitions | `tests/signals.rs` | medium |
| `tests/runner.rs` | test | non-TTY fallback regression | `tests/runner.rs` | exact-update |
| `README.md` | documentation | reference/instructions | `README.md` | exact-update |

## Pattern Assignments

### `src/terminal.rs`

**Analog:** `src/runner.rs` for launch/error/status shape; `src/signals.rs` for state-only signal observation.

**Apply these patterns:**
- Keep wrapper-owned lifecycle in Rust code; do not move child mutation into signal handlers.
- Preserve `LaunchError` wording and exact child status behavior where possible.
- Use small synchronous loops and bounded sleeps, matching the existing runner.
- Expose pure helpers for route selection and size conversion so tests do not require a real terminal.

### `src/silence.rs`

**Analog:** `src/signals.rs`.

**Apply these patterns:**
- Store state in a small owned type.
- Make transition methods deterministic and unit-testable.
- Do not perform terminal writes or child-process operations from the state machine.
- Expose explicit stop behavior so no events can be emitted after child exit or launch failure.

### `tests/terminal.rs`

**Analog:** `tests/runner.rs` and `tests/signals.rs`.

**Apply these patterns:**
- Create fake child programs in `TempDir`.
- Prepend fake binaries to `PATH` rather than requiring real Codex.
- Use assertions on stdout/stderr/status and pid files for observable behavior.
- Gate platform-sensitive PTY assertions with `#[cfg(unix)]` or conservative checks if Windows PTY behavior is not stable in the current environment.

### `README.md` and CLI Help

**Analog:** Phase 1 docs/help.

**Apply these patterns:**
- Document implemented behavior only.
- Update PTY relay and silence tracking from inactive to active internal behavior.
- Keep prompt rendering, prompt packs, config loading, prompt cadence, color controls, and release packaging clearly marked as future.

## Shared Constraints

- PTY mode is selected only for interactive terminal sessions where stdin, stdout, and stderr are terminals.
- PTY output is a merged stream; every non-empty child-output read counts as Codex output activity.
- Stdin input forwarding does not reset the silence clock.
- Resize support is best-effort and non-fatal.
- Real Codex PTY fidelity and resize behavior remain manual UAT items.
