# Phase 2: PTY Relay and Silence State Machine - Context

**Gathered:** 2026-06-17
**Status:** Ready for planning

<domain>
## Phase Boundary

This phase replaces the Phase 1 direct inherited-stdio launch path for interactive terminal sessions with a PTY-backed relay so Codex still behaves like it is attached to a terminal. It also introduces the internal silence activity clock that watches observable child output and can report quiet-state events for later prompt rendering.

Prompt rendering, prompt packs, persistent config, prompt cadence controls, color controls, and release packaging remain out of scope for this phase except where the relay and state machine need testable hooks for later phases.

</domain>

<decisions>
## Implementation Decisions

### PTY Relay Contract
- Use a PTY automatically when DrunkCodex is attached to an interactive terminal, with a non-PTY fallback for redirected or otherwise non-interactive sessions.
- Add `portable-pty` now and keep the PTY integration behind a narrow relay abstraction rather than scattering backend details through the runner.
- Handle terminal resize by best-effort syncing the current terminal size into the child PTY where supported; unsupported or transient resize failures should not kill the wrapped session.
- Treat every byte read from the child PTY output stream as child activity. In non-PTY fallback paths, treat bytes from either stdout-like or stderr-like child streams as activity.

### Silence State Machine
- Child output activity resets the silence clock. User stdin keystrokes do not reset silence because the product promise is about Codex being quiet, not the user typing.
- Phase 2 should track and expose quiet-state events internally, but it should not render user-facing silence prompts yet. Prompt rendering belongs to Phase 3.
- Implement timers with `std::time::Instant`, a small polling or tick cadence, and test seams for deterministic state-machine tests. Do not add an async runtime for this phase.
- Stop silence tracking immediately on child exit, launch failure, or relay shutdown, and cover that lifecycle explicitly in tests.

### Non-TTY Fallback and Test Boundaries
- Use the existing direct or pipe-compatible child launch behavior when terminal IO is not interactive, avoiding PTY-only behavior under redirects or CI.
- Add focused unit tests for silence-state transitions and fallback decisions, plus fake-child integration coverage for live relay and exit lifecycle where practical.
- Update help and README copy from the Phase 1 transparent-launcher wording to reflect that PTY relay and silence tracking are active while prompt rendering and config remain future work.
- Treat real Codex PTY fidelity and terminal resize behavior as UAT/manual validation items if automated coverage cannot prove them reliably.

### the agent's Discretion
The planner may choose the exact module names, helper structs, and test seam shape, provided the implementation stays small, synchronous, and aligned with the Rust stack already selected for the project.

</decisions>

<code_context>
## Existing Code Insights

### Reusable Assets
- `src/cli.rs` already defines `LaunchSpec`, command-tail parsing, dry-run diagnostics, and wrapper mode display.
- `src/runner.rs` already owns launch errors, exit-code mapping, child wait loops, signal cleanup, and Windows cleanup-job support.
- `src/signals.rs` already provides state-only signal tracking that can remain outside relay-specific details.
- Existing tests in `tests/cli.rs`, `tests/runner.rs`, and `tests/signals.rs` cover parser behavior, argv/cwd/env preservation, exit status propagation, missing-command diagnostics, and cleanup on wrapper termination.

### Established Patterns
- The codebase uses a small Rust binary split into focused modules, `anyhow` for app-level context, typed structs for launch contracts, and fake child commands for integration tests.
- Phase 1 avoided placeholder modules; Phase 2 should add only the relay and silence-state modules needed now.
- The current direct runner uses inherited stdio and a normal `Command::spawn`; the new implementation should preserve exit status and launch-error behavior while changing interactive terminal sessions to use PTY relay.

### Integration Points
- `main.rs` currently installs signal handlers, parses CLI, supports `--dry-run`, and calls `run_child_with_signal_cleanup`; Phase 2 will likely route through an interactive relay when terminal IO allows it.
- `runner.rs` remains the lifecycle boundary for child launch, wait, cleanup, and status mapping.
- `README.md` and CLI help currently label PTY relay, silence timers, and config as inactive Phase 1 limitations; Phase 2 should revise the first two while keeping prompt/config features clearly inactive.

</code_context>

<specifics>
## Specific Ideas

- Preserve the main invocation path: `drunkcodex codex ...`.
- Preserve the delimiter escape hatch: `drunkcodex -- codex ...`.
- Keep Phase 2 quiet-state behavior internal/testable; do not print "take a sip" prompts yet.
- Keep non-TTY behavior conservative so redirected output and CI are not forced through terminal-only code.

</specifics>

<deferred>
## Deferred Ideas

None - discussion stayed within phase scope.

</deferred>
