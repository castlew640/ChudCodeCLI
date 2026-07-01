# Phase 3: Conservative Prompt Rendering - Context

**Gathered:** 2026-06-18
**Status:** Ready for planning

<domain>
## Phase Boundary

This phase turns the internal child-output silence signal from Phase 2 into user-visible, bounded, playful terminal prompts. It covers conservative prompt rendering, repeat cadence, prompt rotation, built-in prompt copy, `--off`, and color disable behavior.

The renderer must write only to DrunkCodex-owned parent terminal output. It must never write prompt bytes into Codex stdin or the child PTY stream, and it must not parse, rewrite, or semantically interpret Codex output. Persistent config files, prompt packs, custom prompt lists, prompt file loading, effective-config inspection, and broader prompt personalization remain Phase 4 scope.

</domain>

<decisions>
## Implementation Decisions

### Repeat Cadence and Caps

- **D-01:** During continued silence, repeat prompts at the same interval as the first quiet threshold. If the first prompt appears after 30 seconds, subsequent prompts also appear every 30 seconds until output resumes or a configured cap is hit.
- **D-02:** There is no default max prompt cap in Phase 3. Prompts keep repeating during continued silence unless the user sets a max prompt count.
- **D-03:** When the user sets `--max-prompts`, the count applies per quiet stretch. The counter resets whenever Codex produces output again.
- **D-04:** When Codex output resumes after one or more prompts, prompt state fully resets. The next quiet stretch restarts the normal interval and begins from the first prompt in the sequence.

### Prompt Copy and Variation

- **D-05:** Phase 3 built-in copy should use low-pressure drinking-joke language, keeping the default "take a sip" flavor casual and non-pushy.
- **D-06:** Ship a small built-in set of roughly 6-8 prompt lines before user customization exists.
- **D-07:** Use deterministic prompt rotation instead of random selection. Avoid immediate repeats without adding an RNG dependency or randomness test seams.
- **D-08:** Built-in lines should have clear drinking-game energy while staying low-pressure.

### Disable and Color Controls

- **D-09:** Use `--off` as the Phase 3 one-run prompt-disable flag.
- **D-10:** `--off` disables prompt rendering only. Internal silence tracking may still run for testability and future debug seams, but it must print no prompts.
- **D-11:** Implement `--no-color` and respect the `NO_COLOR` environment variable.
- **D-12:** When color is disabled, prompts should stay visually distinct using plain text symbols or prefixes rather than ANSI styling.

### the agent's Discretion

- The exact parent-terminal write target, line-clearing mechanics, and newline-vs-overlay implementation are left to the planner, but must follow the architecture/research constraint that prompt bytes never enter the child PTY/stdin stream and resumed Codex output remains readable.
- The exact built-in prompt wording is flexible as long as it follows D-05, D-06, and D-08.
- The exact internal type names and module split are flexible, but should stay small, synchronous, and consistent with the current Rust modules.

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Phase Scope

- `.planning/ROADMAP.md` - Phase 3 goal, requirements, success criteria, and boundaries.
- `.planning/REQUIREMENTS.md` - Requirement IDs for Phase 3: `TERM-04`, `SIL-05`, `SIL-06`, `PROM-01`, `PROM-02`, `PROM-03`, `PROM-04`, `PROM-08`, and `PROM-09`.
- `.planning/PROJECT.md` - Product intent, terminal-first constraints, tone, out-of-scope boundaries, and key decisions.
- `.planning/STATE.md` - Current project state, including Phase 2 security-review gate before advancing into Phase 3 implementation.

### Prior Phase Context

- `.planning/phases/02-pty-relay-and-silence-state-machine/02-CONTEXT.md` - Phase 2 PTY relay and silence-state decisions that Phase 3 builds on.
- `.planning/phases/01-transparent-wrapper-core/01-CONTEXT.md` - Wrapper launch, lifecycle, and "implemented behavior only" documentation decisions.

### Research and Architecture

- `.planning/research/FEATURES.md` - Non-corrupting prompt expectations, disable controls, color/plain output controls, prompt variation, and recommended v1 flag surface.
- `.planning/research/PITFALLS.md` - Terminal corruption, prompt spam, alcohol-theme, and cross-platform behavior risks.
- `.planning/research/ARCHITECTURE.md` - Parent-terminal-only prompt renderer boundary, newline-first rendering guidance, and evented coordinator model.
- `.planning/research/STACK.md` - Rust/crossterm guidance, deterministic rotation preference, prompt defaults, and no-full-TUI constraint.

### Existing Source

- `src/silence.rs` - Existing `SilenceTracker`, `SilenceEvent::QuietStarted`, reset-on-output behavior, and stop semantics.
- `src/terminal.rs` - PTY relay, output activity hooks, raw-mode guard, and parent stdout child-output writes.
- `src/runner.rs` - PTY vs fallback routing, silence session creation, fallback output activity, and child lifecycle boundaries.
- `src/cli.rs` - Clap-based wrapper flag parsing and help text integration point.
- `README.md` - Current Phase 2 user-facing limitations and launch contract documentation that Phase 3 must update.
- `tests/silence.rs` - Deterministic silence-state tests to extend for repeat/cap behavior.
- `tests/terminal.rs` - PTY relay tests and output activity hook coverage.

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets

- `src/silence.rs` already provides a deterministic `SilenceTracker` with `tick`, reset-on-output, stdin ignored, and stop behavior. Phase 3 can extend this or layer a prompt controller on top of it.
- `SilenceSession` and `SilenceHandle` already allow relay code to record child-output activity from both PTY and fallback paths.
- `src/terminal.rs` already owns PTY output reads and can coordinate clearing visible prompt state before forwarding resumed child output.
- `src/runner.rs` already wires `SilenceConfig::default()` into PTY and fallback paths.
- `src/cli.rs` already uses clap derive and is the natural place to add `--off`, `--no-color`, and any Phase 3 session flags such as max prompts.
- `crossterm` is already in the stack and dependency set; use it narrowly for styling/line control rather than introducing a TUI framework.

### Established Patterns

- Keep runtime synchronous using standard threads, `Instant`, and small polling intervals. Do not add an async runtime for Phase 3.
- Favor deterministic behavior for tests. Deterministic prompt rotation is preferred over randomness.
- Route terminal-only behavior conservatively. Non-TTY or redirected sessions must avoid terminal-control assumptions.
- Keep code split into focused Rust modules without placeholder architecture for later phases.

### Integration Points

- Silence events should flow from `src/silence.rs` into a prompt rendering/coordinator path without making the relay parse child output.
- Prompt rendering must be serialized with parent-terminal child-output writes so visible prompt state can be cleared or followed cleanly when Codex output resumes.
- CLI help and README need to move prompt rendering, `--off`, `--no-color`, and `NO_COLOR` from future limitations into active Phase 3 behavior while keeping config/prompt customization clearly future Phase 4 scope.
- Tests should cover repeat cadence, per-quiet-stretch max prompt counts, reset-on-output, deterministic rotation, `--off`, `--no-color`, `NO_COLOR`, and non-corruption boundaries where practical.

</code_context>

<specifics>
## Specific Ideas

- Main prompt flavor should keep the recognizable "take a sip" joke.
- Built-in prompt copy can be more clearly silly than fully workplace-neutral, but it should not pressure the user.
- Plain/no-color prompts should use visible ASCII markers or prefixes, not ANSI styling.
- The selected cadence model is intentionally simple: interval, interval, interval, reset on output.

</specifics>

<deferred>
## Deferred Ideas

- Broader user-configurable prompt styles, prompt packs, custom prompt lists, and prompt files belong to Phase 4.

</deferred>

---

*Phase: 3-Conservative Prompt Rendering*
*Context gathered: 2026-06-18*
