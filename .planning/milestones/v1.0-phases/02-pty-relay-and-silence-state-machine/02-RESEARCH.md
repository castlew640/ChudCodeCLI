# Phase 2: PTY Relay and Silence State Machine - Research

**Researched:** 2026-06-17
**Status:** Complete

## Research Complete

Phase 2 needs a small synchronous relay layer, not a full terminal UI. The existing Phase 1 runner already owns the launch contract, error display, child wait loop, and signal cleanup. The safest path is to add a relay module that decides whether an interactive PTY is appropriate, then either runs the PTY relay or delegates to a non-interactive pipe/direct fallback that keeps redirected and CI behavior conservative.

## External API Findings

### `portable-pty`

- `portable_pty::native_pty_system()` returns the platform-native PTY implementation, and `PtySystem::openpty(PtySize)` creates a master/slave pair.
- `CommandBuilder` is intentionally similar to `std::process::Command`, supports `new`, `args`, `env`, and `cwd`, and is the type passed to `pair.slave.spawn_command`.
- `MasterPty` exposes `try_clone_reader()` for child output, `take_writer()` for stdin forwarding, `resize(PtySize)` for terminal resize propagation, and `get_size()` for current kernel-visible size.
- `portable_pty::Child` exposes `try_wait`, `wait`, `process_id`, and child-killer behavior. This can support the same poll loop shape as the existing direct child lifecycle.
- `PtySize` carries `rows`, `cols`, `pixel_width`, and `pixel_height`. Pixel values can remain `0` because some systems ignore or never fill them.

### Terminal Detection and Sizing

- Rust `std::io::IsTerminal` is available on the standard input/output/error handles and returns whether a descriptor or handle is a terminal. It returns `false` on unsupported detection or unexpected descriptor errors.
- `crossterm::terminal::size()` returns `(columns, rows)`, which maps directly into `PtySize { cols, rows, pixel_width: 0, pixel_height: 0 }`.
- `crossterm::terminal::enable_raw_mode()` and `disable_raw_mode()` can bracket an interactive relay so keystrokes are forwarded without line buffering or terminal-local echo transforms.
- `crossterm::event::Event::Resize(columns, rows)` exists, and `event::poll(Duration)` plus `event::read()` can support non-blocking resize observation. This is useful if the implementation chooses event polling rather than OS-signal-specific resize handling.

## Implementation Implications

### Relay Selection

Use a pure function for route selection so TERM-03 is easy to test:

- PTY relay is eligible only when `stdin`, `stdout`, and `stderr` are terminals.
- Non-TTY fallback should keep the current no-terminal behavior and should not attempt raw mode, cursor control, or prompt rendering.
- This phase should expose the selected mode in dry-run diagnostics so tests and users can understand why a session will use PTY or fallback.

### PTY Relay Shape

The PTY relay should stay synchronous and thread-based:

- Spawn Codex into a PTY using `portable_pty::CommandBuilder`.
- Set the command cwd to `std::env::current_dir()` so Phase 1's cwd preservation remains explicit.
- Preserve inherited environment by default. Avoid `env_clear`; only add env overrides if a later phase needs them.
- Clone the PTY reader and copy bytes to wrapper stdout immediately.
- Take the PTY writer and copy bytes from wrapper stdin into it.
- Reset output activity on every successful non-empty child-output read.
- Poll child exit and wrapper signal state on a small interval, reusing the Phase 1 cleanup philosophy.
- Disable raw mode through a guard so panic/error paths restore the terminal.

### Silence State Machine

Keep the silence logic independent from PTY internals:

- Add a state machine type that accepts `OutputActivity`, `Tick(now)`, and `Stop` style inputs.
- Track `last_output_at`, `quiet_after`, whether the quiet state has already been entered, and whether tracking is stopped.
- Emit an internal event such as `QuietStarted` once when output silence first crosses the threshold.
- Do not render prompts in Phase 2. Tests can validate event emission without requiring terminal output.
- Stdin forwarding must not reset the clock.

### Resize Handling

Minimum viable resize support:

- Set initial PTY size from `crossterm::terminal::size()`, falling back to `80x24` if unavailable.
- Watch resize events or resize signals where practical and call `MasterPty::resize`.
- Treat resize errors as non-fatal unless they make the PTY unusable. This honors the accepted decision that resize is best-effort.
- Manual UAT should still verify real Codex resize behavior because automated fake-child tests may not prove full terminal fidelity.

### Testing Strategy

Automated tests should avoid requiring a real Codex install:

- Unit-test relay route selection with explicit terminal booleans.
- Unit-test silence transitions with deterministic `Instant` values.
- Integration-test non-TTY fallback with fake child commands to preserve Phase 1 behavior.
- Add a Unix-focused PTY smoke test using a fake child that prints immediately and exits, guarded with `#[cfg(unix)]` if Windows PTY behavior is not stable in CI.
- Keep real Codex PTY fidelity and live terminal resize as UAT/manual validation.

## Risks and Constraints

- PTY output merges stdout-like and stderr-like streams. Phase 2 should count any PTY output byte as activity rather than pretending separate streams are still observable.
- Raw mode must be restored even if child launch, relay IO, or signal cleanup fails.
- `portable-pty` status type may require conversion into the existing `std::process::ExitStatus`-based status handling, or the runner should add a small unified status enum that preserves existing behavior.
- Windows signal/job cleanup from Phase 1 should not be regressed. If portable-pty child cleanup cannot reuse the Windows job helper directly, Phase 2 should document remaining Windows PTY UAT risk and keep fallback behavior passing.

## Validation Architecture

### Must Verify Automatically

- WRAP-01: user input bytes are forwarded to the child in PTY mode, using fake children where practical.
- WRAP-02: child output is relayed live rather than buffered until process exit.
- TERM-01: interactive sessions select PTY mode when all standard handles are terminals.
- TERM-03: non-TTY route selection avoids terminal-only behavior.
- SIL-01: silence is computed from observable output activity.
- SIL-02: output activity resets the silence clock.
- SIL-04: stop events prevent further quiet events after exit or launch failure.

### Must Verify Manually

- TERM-02: resizing a real terminal during a wrapped Codex session keeps the display usable.
- Real Codex PTY fidelity: colors, interactive prompts, Ctrl-C behavior, and fullscreen/editor-like terminal behavior should be smoke-tested outside fake-child tests.

## Sources

- `portable-pty` crate docs: https://docs.rs/portable-pty/latest/portable_pty/
- `portable_pty::PtySystem`: https://docs.rs/portable-pty/latest/portable_pty/trait.PtySystem.html
- `portable_pty::MasterPty`: https://docs.rs/portable-pty/latest/portable_pty/trait.MasterPty.html
- `portable_pty::Child`: https://docs.rs/portable-pty/latest/portable_pty/trait.Child.html
- `portable_pty::CommandBuilder`: https://docs.rs/portable-pty/latest/portable_pty/cmdbuilder/struct.CommandBuilder.html
- `std::io::IsTerminal`: https://doc.rust-lang.org/std/io/trait.IsTerminal.html
- `crossterm::terminal::size`: https://docs.rs/crossterm/latest/crossterm/terminal/fn.size.html
- `crossterm::event`: https://docs.rs/crossterm/latest/crossterm/event/enum.Event.html
- `crossterm::terminal::enable_raw_mode`: https://docs.rs/crossterm/latest/crossterm/terminal/fn.enable_raw_mode.html
