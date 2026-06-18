# Phase 03: Conservative Prompt Rendering - Research

**Researched:** 2026-06-18
**Domain:** Rust terminal prompt rendering, silence cadence, CLI color controls
**Confidence:** MEDIUM

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions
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

### Deferred Ideas (OUT OF SCOPE)
## Deferred Ideas

- Broader user-configurable prompt styles, prompt packs, custom prompt lists, and prompt files belong to Phase 4.
</user_constraints>

## Summary

Phase 3 should add a conservative prompt layer on top of the Phase 2 PTY relay and silence state without changing the child PTY contract. The existing Rust code already has a PTY relay, fallback relay, output-activity hooks, `SilenceTracker`, `SilenceSession`, clap CLI parsing, and `cargo test` infrastructure. [VERIFIED: src/terminal.rs, src/runner.rs, src/silence.rs, src/cli.rs, tests/]

The primary implementation risk is write interleaving: the current PTY output thread writes child bytes directly to locked parent stdout, while a future prompt timer thread would also need to write prompts. The planner should introduce a small serialized parent-terminal writer/coordinator so prompt rendering and child-output forwarding cannot race, and prompt bytes must never use the PTY master writer or stdin-forwarding path. [VERIFIED: src/terminal.rs] [CITED: https://docs.rs/portable-pty/0.9.0/portable_pty/]

**Primary recommendation:** implement newline-terminated, deterministic prompts in interactive PTY mode only, using existing `clap`, `crossterm`, `portable-pty`, and standard-library timing; do not add new dependencies for RNG, TUI rendering, or config in Phase 3. [VERIFIED: Cargo.toml] [VERIFIED: .planning/phases/03-conservative-prompt-rendering/03-CONTEXT.md]

## Project Constraints (from AGENTS.md)

- DrunkCodex is a terminal-first CLI wrapper around Codex. [VERIFIED: AGENTS.md]
- v1 triggering uses observable silence, not token usage or private Codex internals. [VERIFIED: AGENTS.md]
- Prompt behavior must be a non-disruptive overlay or terminal companion that does not corrupt Codex output. [VERIFIED: AGENTS.md]
- Prompt tone must be funny and configurable later; Phase 3 built-ins must have personality without pressure. [VERIFIED: AGENTS.md]
- README must include responsible consumption expectations because v1 does not enforce runtime limits. [VERIFIED: AGENTS.md]
- Follow existing patterns because project conventions and architecture are not yet fully established. [VERIFIED: AGENTS.md]
- Use GSD workflow artifacts for planned changes; direct repo edits outside GSD are disallowed unless explicitly bypassed. [VERIFIED: AGENTS.md]

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| TERM-04 | User can disable ANSI styling with `--no-color` and DrunkCodex respects `NO_COLOR`. [VERIFIED: .planning/REQUIREMENTS.md] | Add clap `--no-color`, check non-empty `NO_COLOR`, and keep plain prefixes distinct. [CITED: https://no-color.org/] |
| SIL-05 | DrunkCodex can repeat prompts during continued silence using controlled cadence. [VERIFIED: .planning/REQUIREMENTS.md] | Add repeat scheduling at the same interval as first quiet threshold, reset on child output. [VERIFIED: 03-CONTEXT.md] |
| SIL-06 | User can set a max prompt count for a session to prevent endless prompt spam. [VERIFIED: .planning/REQUIREMENTS.md] | Add `--max-prompts` as an optional per-quiet-stretch cap; no default cap. [VERIFIED: 03-CONTEXT.md] |
| PROM-01 | User sees a short terminal prompt during qualifying silence. [VERIFIED: .planning/REQUIREMENTS.md] | Render a short newline-terminated prompt to parent terminal output in PTY mode. [VERIFIED: .planning/research/ARCHITECTURE.md] |
| PROM-02 | Prompt text is never written into Codex stdin or the child PTY stream. [VERIFIED: .planning/REQUIREMENTS.md] | Keep renderer out of `master.take_writer()` and stdin relay path; write only through parent-terminal writer. [VERIFIED: src/terminal.rs] |
| PROM-03 | Prompt rendering does not corrupt resumed Codex output or leave stale fragments. [VERIFIED: .planning/REQUIREMENTS.md] | Serialize prompt and child-output writes; prefer newline-first rendering for v1. [VERIFIED: .planning/research/ARCHITECTURE.md] |
| PROM-04 | Built-in prompt copy is funny, low-pressure, and usable after install. [VERIFIED: .planning/REQUIREMENTS.md] | Ship 6-8 built-in lines with casual "take a sip" flavor and no pressure wording. [VERIFIED: 03-CONTEXT.md] |
| PROM-08 | Prompt selection varies across repeated prompts without immediate repeats. [VERIFIED: .planning/REQUIREMENTS.md] | Use deterministic rotation over the built-in list. [VERIFIED: 03-CONTEXT.md] |
| PROM-09 | User can disable prompts for one run with `--off`. [VERIFIED: .planning/REQUIREMENTS.md] | Add `--off` to prompt rendering config only; silence tracking may remain active. [VERIFIED: 03-CONTEXT.md] |
</phase_requirements>

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|--------------|----------------|-----------|
| CLI prompt controls | CLI / Process Entrypoint | Runtime Coordinator | `src/cli.rs` owns clap parsing and `main.rs` routes parsed flags into runtime behavior. [VERIFIED: src/cli.rs, src/main.rs] |
| Silence repeat cadence | Runtime Coordinator | Silence State | Existing silence logic is process-local state built on `Instant`; repeated prompt scheduling belongs near the silence session, not in terminal rendering. [VERIFIED: src/silence.rs] |
| Prompt catalog and rotation | Application Runtime | - | Built-in prompt text and deterministic index rotation are pure state, independent of PTY IO. [VERIFIED: 03-CONTEXT.md] |
| Parent-terminal prompt rendering | Terminal / IO Relay | Runtime Coordinator | Prompt bytes must share the parent-terminal writer with child-output forwarding and must not enter the PTY writer. [VERIFIED: src/terminal.rs] |
| Color disable behavior | CLI / Terminal Renderer | Environment | `--no-color` and `NO_COLOR` are runtime rendering inputs, not child-process inputs. [CITED: https://no-color.org/] |
| Non-TTY behavior | Terminal / IO Relay | Runner | Phase 2 routes non-interactive handles to fallback mode; Phase 3 should disable prompt rendering there to avoid redirected-output pollution. [VERIFIED: src/terminal.rs, src/runner.rs] |

## Standard Stack

### Core

| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| Rust std | rustc 1.96.0 installed | `Instant`, `Duration`, threads, `Arc<Mutex<_>>`, IO locks | Existing project uses synchronous Rust without async runtime. [VERIFIED: rustc --version, src/] |
| `clap` | 4.6.1 in `Cargo.toml` | Add `--off`, `--no-color`, and `--max-prompts` flags | Existing CLI parser and help generation already use clap derive. [VERIFIED: Cargo.toml, src/cli.rs] |
| `portable-pty` | 0.9.0 in `Cargo.toml` | Existing PTY boundary for child Codex sessions | Official docs expose distinct PTY reader/writer handles; prompt rendering must not write to the master writer. [VERIFIED: Cargo.toml] [CITED: https://docs.rs/portable-pty/0.9.0/portable_pty/] |
| `crossterm` | 0.29.0 in `Cargo.toml` | Optional parent-terminal styling, reset, and line clearing | Official docs include clear-current-line and reset-color primitives; use narrowly. [VERIFIED: Cargo.toml] [CITED: https://docs.rs/crossterm/0.29.0/crossterm/terminal/enum.ClearType.html] |

### Supporting

| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| `anyhow` | 1.0.102 in `Cargo.toml` | Contextual application errors | Keep using existing launch/render error style if terminal write setup fails. [VERIFIED: Cargo.toml, src/runner.rs] |
| `assert_cmd` | 2.2.2 in `Cargo.toml` | CLI integration tests | Cover help text, `--off`, `--no-color`, `--max-prompts`, and environment controls. [VERIFIED: Cargo.toml, tests/cli.rs] |
| `tempfile` | 3.27.0 in `Cargo.toml` | Isolated fake command fixtures | Existing fake Codex tests use temporary directories. [VERIFIED: Cargo.toml, tests/runner.rs] |

### Alternatives Considered

| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| Newline-first parent-terminal prompts | Cursor overlay with `Clear(CurrentLine)` | Overlay can look cleaner but has higher corruption risk if Codex repaints concurrently. Prefer newline-first for Phase 3. [VERIFIED: .planning/research/ARCHITECTURE.md] |
| Deterministic rotation | `rand` | Randomness adds a dependency and test seams that the locked decisions explicitly avoid. [VERIFIED: 03-CONTEXT.md] |
| Existing std threads | `tokio` | The current project is synchronous; async runtime is unnecessary for a PTY relay plus timer. [VERIFIED: .planning/research/STACK.md] |
| Existing `crossterm` helpers | Ratatui/full TUI | A full TUI owns too much terminal surface and conflicts with the non-disruptive wrapper goal. [VERIFIED: .planning/research/STACK.md] |

**Installation:**

```bash
# No new packages recommended for Phase 3.
cargo test
```

**Version verification:** Existing versions were verified from `Cargo.toml`, `cargo metadata --no-deps`, and docs.rs pages for `crossterm` and `portable-pty`. [VERIFIED: Cargo.toml] [VERIFIED: cargo metadata --no-deps] [CITED: https://docs.rs/crossterm/0.29.0/crossterm/] [CITED: https://docs.rs/portable-pty/0.9.0/portable_pty/]

## Package Legitimacy Audit

Phase 3 should not install new external packages. [VERIFIED: 03-CONTEXT.md] The package legitimacy seam was run against existing crates and returned `SUS` for each because registry age/download/source signals were unavailable, not because a concrete malicious signal was reported. [VERIFIED: gsd-tools package-legitimacy check]

| Package | Registry | Age | Downloads | Source Repo | Verdict | Disposition |
|---------|----------|-----|-----------|-------------|---------|-------------|
| `clap` | crates.io | Unknown to seam | Unknown to seam | Unknown to seam | SUS | Already present; do not add/upgrade in Phase 3. [VERIFIED: Cargo.toml] |
| `crossterm` | crates.io | Unknown to seam | Unknown to seam | Unknown to seam | SUS | Already present; use narrowly. [VERIFIED: Cargo.toml] |
| `portable-pty` | crates.io | Unknown to seam | Unknown to seam | Unknown to seam | SUS | Already present; no new PTY dependency. [VERIFIED: Cargo.toml] |
| `anyhow` | crates.io | Unknown to seam | Unknown to seam | Unknown to seam | SUS | Already present; no change required. [VERIFIED: Cargo.toml] |
| `assert_cmd` | crates.io | Unknown to seam | Unknown to seam | Unknown to seam | SUS | Already present as dev dependency. [VERIFIED: Cargo.toml] |
| `tempfile` | crates.io | Unknown to seam | Unknown to seam | Unknown to seam | SUS | Already present as dev dependency. [VERIFIED: Cargo.toml] |

**Packages removed due to [SLOP] verdict:** none. [VERIFIED: gsd-tools package-legitimacy check]
**Packages flagged as suspicious [SUS]:** existing crates above, due unavailable seam metadata. Planner should add a human verification checkpoint only if it proposes adding or upgrading dependencies. [VERIFIED: gsd-tools package-legitimacy check]

## Architecture Patterns

### System Architecture Diagram

```text
User starts `drunkcodex [prompt flags] codex ...`
  -> CLI parses wrapper flags and command tail
  -> Runner chooses PTY mode only when stdin/stdout/stderr are terminals
  -> Runtime creates shared ParentTerminalWriter and PromptSession
  -> PTY child starts

PTY child output bytes
  -> output thread records child output activity
  -> PromptSession resets quiet stretch, count, and rotation index
  -> ParentTerminalWriter follows/clears prompt state if needed
  -> ParentTerminalWriter writes exact child bytes to parent stdout

Timer tick during continued child-output silence
  -> PromptSession checks interval and optional per-stretch cap
  -> PromptCatalog picks next deterministic built-in line
  -> ParentTerminalWriter writes newline-terminated prompt to parent terminal only

Child output resumes or child exits
  -> PromptSession resets or stops
  -> ParentTerminalWriter leaves resumed output readable
  -> Wrapper exits with child status
```

### Recommended Project Structure

```text
src/
|-- cli.rs          # Add prompt flags to existing clap parser.
|-- prompt.rs       # PromptConfig, PromptCatalog, deterministic rotation, cadence state.
|-- silence.rs      # Keep or extend output-activity state; no rendering here.
|-- terminal.rs     # Shared parent-terminal writer and PTY output serialization.
|-- runner.rs       # Wire prompt options into PTY mode; disable prompts in fallback.
`-- main.rs         # Pass parsed prompt options into runner.
tests/
|-- prompt.rs       # Pure cadence, rotation, cap, color-mode tests.
|-- silence.rs      # Update/extend quiet-state tests for repeat support.
|-- terminal.rs     # Writer serialization and PTY safety tests.
`-- cli.rs          # Help and flag parsing tests.
```

### Pattern 1: Shared ParentTerminalWriter

**What:** Route DrunkCodex prompt writes and child-output writes through one mutex-protected parent-terminal writer abstraction. [VERIFIED: src/terminal.rs]

**When to use:** Use in PTY mode where both the output thread and prompt timer can write to the same parent stdout. [VERIFIED: src/terminal.rs]

**Example:**

```rust
// Source: existing terminal relay plus crossterm ClearType docs.
pub struct ParentTerminalWriter<W> {
    inner: W,
    prompt_visible: bool,
    color_enabled: bool,
}

impl<W: std::io::Write> ParentTerminalWriter<W> {
    pub fn write_child_output(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        if self.prompt_visible {
            // Newline-first prompts can be followed cleanly; overlay mode would clear here.
            self.prompt_visible = false;
        }
        self.inner.write_all(bytes)?;
        self.inner.flush()
    }

    pub fn write_prompt_line(&mut self, text: &str) -> std::io::Result<()> {
        if self.color_enabled {
            write!(self.inner, "\r\n[drunkcodex] {text}\r\n")?;
        } else {
            write!(self.inner, "\r\n[drunkcodex] {text}\r\n")?;
        }
        self.prompt_visible = true;
        self.inner.flush()
    }
}
```

### Pattern 2: Pure Prompt Cadence State

**What:** Keep cadence, max count, reset-on-output, and deterministic rotation in a pure state machine with injectable `Instant`. [VERIFIED: tests/silence.rs]

**When to use:** Use for SIL-05, SIL-06, PROM-08, and `--off` tests without launching Codex. [VERIFIED: .planning/REQUIREMENTS.md]

**Example:**

```rust
// Source: existing SilenceTracker fake-time tests.
#[derive(Debug)]
pub struct PromptCadence {
    interval: std::time::Duration,
    next_prompt_at: std::time::Instant,
    prompts_this_stretch: usize,
    max_prompts: Option<usize>,
    next_prompt_index: usize,
}

impl PromptCadence {
    pub fn record_output(&mut self, now: std::time::Instant) {
        self.next_prompt_at = now + self.interval;
        self.prompts_this_stretch = 0;
        self.next_prompt_index = 0;
    }
}
```

### Pattern 3: Explicit Color Mode Resolution

**What:** Resolve color once from `--no-color` and `NO_COLOR`, then pass a bool or enum to the renderer. [CITED: https://no-color.org/]

**When to use:** Use before spawning Codex so help, dry-run, and runtime behavior have one interpretation. [VERIFIED: src/main.rs]

**Example:**

```rust
// Source: NO_COLOR standard.
pub fn resolve_prompt_color(no_color_flag: bool) -> bool {
    if no_color_flag {
        return false;
    }

    match std::env::var_os("NO_COLOR") {
        Some(value) if !value.is_empty() => false,
        _ => true,
    }
}
```

### Anti-Patterns to Avoid

- **Writing prompts through the PTY master writer:** this sends prompt bytes to Codex instead of the parent terminal. [VERIFIED: src/terminal.rs] [CITED: https://docs.rs/portable-pty/0.9.0/portable_pty/]
- **Independent stdout locks from multiple threads:** the current output thread locks stdout directly; adding a prompt thread without shared serialization can interleave prompt and child bytes. [VERIFIED: src/terminal.rs]
- **Random prompt choice:** deterministic rotation is locked for Phase 3. [VERIFIED: 03-CONTEXT.md]
- **Default prompt cap:** no default cap is locked; cap applies only when the user sets `--max-prompts`. [VERIFIED: 03-CONTEXT.md]
- **Prompt rendering in fallback/non-TTY mode:** redirected output should avoid terminal-only prompt behavior. [VERIFIED: src/terminal.rs] [VERIFIED: .planning/research/PITFALLS.md]

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| CLI parsing | Manual argv scanner | Existing `clap` derive parser | The project already uses clap for trailing command args and help. [VERIFIED: src/cli.rs] |
| Terminal clear/color escapes | Raw ANSI strings everywhere | Existing `crossterm` commands where needed | Crossterm documents current-line clearing and color reset primitives. [CITED: https://docs.rs/crossterm/0.29.0/crossterm/terminal/enum.ClearType.html] |
| PTY routing | Custom terminal/pipe abstraction | Existing `portable-pty` relay | Phase 2 already owns PTY setup, reader, writer, resize, and fallback mode. [VERIFIED: src/terminal.rs] |
| Randomization | Custom RNG or new `rand` dependency | Deterministic modulo rotation | Locked decision avoids immediate repeats without randomness. [VERIFIED: 03-CONTEXT.md] |
| Config system | TOML/config loader | CLI flags plus built-ins only | Persistent config and custom prompt lists are Phase 4 scope. [VERIFIED: 03-CONTEXT.md] |

**Key insight:** the hard part is not drawing a prompt; it is preserving the child terminal stream while a second producer writes to the same parent terminal. [VERIFIED: .planning/research/ARCHITECTURE.md]

## Common Pitfalls

### Pitfall 1: Prompt Bytes Enter the Child PTY
**What goes wrong:** Codex receives `[drunkcodex] take a sip` as stdin or PTY input. [VERIFIED: PROM-02 in .planning/REQUIREMENTS.md]
**Why it happens:** The PTY master writer is already used for parent stdin forwarding. [VERIFIED: src/terminal.rs]
**How to avoid:** Only the stdin relay thread may write to `master.take_writer()`; prompt rendering writes to parent stdout/stderr abstraction. [VERIFIED: src/terminal.rs]
**Warning signs:** Tests see prompt text in a fake child stdin capture. [VERIFIED: tests/runner.rs pattern]

### Pitfall 2: Prompt and Child Output Interleave
**What goes wrong:** Codex output resumes halfway through a prompt line, producing unreadable terminal text. [VERIFIED: .planning/research/PITFALLS.md]
**Why it happens:** Separate threads write to stdout without a shared writer lock. [VERIFIED: src/terminal.rs]
**How to avoid:** Serialize prompt and child-output writes through one parent-terminal writer. [VERIFIED: .planning/research/ARCHITECTURE.md]
**Warning signs:** PTY integration tests intermittently fail or prompt fragments appear inside child output. [VERIFIED: tests/terminal.rs pattern]

### Pitfall 3: Repeats Break Reset Semantics
**What goes wrong:** A prompt cap applies to the whole process instead of each quiet stretch, or rotation resumes mid-list after output. [VERIFIED: 03-CONTEXT.md]
**Why it happens:** Prompt state is global rather than reset on `record_output_activity`. [VERIFIED: src/silence.rs]
**How to avoid:** Reset prompt count, next deadline, and prompt sequence on any child output activity. [VERIFIED: 03-CONTEXT.md]
**Warning signs:** A second quiet stretch starts at prompt two or stays capped after prior output. [VERIFIED: 03-CONTEXT.md]

### Pitfall 4: Color Disable Only Removes Foreground Color
**What goes wrong:** `--no-color` or `NO_COLOR` still leaves ANSI style/control output in prompts. [CITED: https://no-color.org/]
**Why it happens:** Renderer treats color and non-color paths as the same formatted string. [VERIFIED: 03-CONTEXT.md]
**How to avoid:** Build separate styled/plain render paths and assert no ESC bytes in plain output tests. [CITED: https://no-color.org/]
**Warning signs:** `NO_COLOR=1 drunkcodex ...` output contains `\x1b[`. [CITED: https://no-color.org/]

### Pitfall 5: Scope Creep into Phase 4
**What goes wrong:** Planner adds config files, prompt packs, custom prompts, or prompt files. [VERIFIED: 03-CONTEXT.md]
**Why it happens:** Prompt rendering and personalization are adjacent features. [VERIFIED: .planning/ROADMAP.md]
**How to avoid:** Phase 3 ships built-ins plus CLI controls only; defer persistent config and customization. [VERIFIED: 03-CONTEXT.md]
**Warning signs:** New `serde`, `toml`, or `directories` implementation tasks appear in Phase 3. [VERIFIED: .planning/ROADMAP.md]

## Code Examples

### Deterministic Built-In Rotation

```rust
// Source: Phase 3 decisions D-06 and D-07.
pub const BUILT_IN_PROMPTS: &[&str] = &[
    "Codex is thinking. Take a tiny sip.",
    "Quiet patch detected. Hydration turn.",
    "Still brewing. Optional sip checkpoint.",
    "Codex went contemplative. Small sip if you want.",
    "Silence bonus round. Keep it gentle.",
    "No output yet. The glass may proceed at walking speed.",
];

pub fn prompt_at(index: usize) -> &'static str {
    BUILT_IN_PROMPTS[index % BUILT_IN_PROMPTS.len()]
}
```

### Optional Max Prompt Gate

```rust
// Source: Phase 3 decisions D-02 and D-03.
fn can_prompt(count_this_stretch: usize, max_prompts: Option<usize>) -> bool {
    match max_prompts {
        Some(max) => count_this_stretch < max,
        None => true,
    }
}
```

### Plain Output Assertion

```rust
// Source: NO_COLOR standard and TERM-04.
#[test]
fn no_color_prompt_contains_no_ansi_escape() {
    let rendered = render_prompt("Codex is thinking. Take a tiny sip.", false);
    assert!(!rendered.as_bytes().contains(&0x1b));
    assert!(rendered.contains("[drunkcodex]"));
}
```

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| Pipe child stdout/stderr and inject wrapper text | PTY relay plus parent-terminal-only prompts | Phase 2 selected PTY relay before Phase 3 prompts | Keeps Codex terminal behavior closer to direct use. [VERIFIED: .planning/phases/02-pty-relay-and-silence-state-machine/02-CONTEXT.md] |
| Random prompt selection | Deterministic prompt rotation | Locked in Phase 3 context on 2026-06-18 | Avoids RNG dependency and test flake. [VERIFIED: 03-CONTEXT.md] |
| Overlay/status-line prompt | Newline-first prompt line | Current research recommendation | Reduces terminal corruption risk for v1. [VERIFIED: .planning/research/ARCHITECTURE.md] |
| Color-only distinct prompt | Plain prefix when color disabled | Locked in Phase 3 context | Makes `--no-color` and `NO_COLOR` usable. [VERIFIED: 03-CONTEXT.md] |

**Deprecated/outdated:**

- README and CLI help still say prompt rendering and color controls are inactive in Phase 2; Phase 3 must update that after implementation. [VERIFIED: README.md, src/cli.rs]
- `tests/silence.rs` currently asserts quiet events do not repeat without new output; Phase 3 planning must either keep that invariant in `SilenceTracker` and add a prompt cadence layer, or intentionally update tests with the new repeat model. [VERIFIED: tests/silence.rs]

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| - | No claims are tagged `[ASSUMED]`. | All | No user confirmation needed for assumptions. Phase 2 security was later verified with zero open threats. [VERIFIED: .planning/phases/02-pty-relay-and-silence-state-machine/02-SECURITY.md] |

## Open Questions (RESOLVED)

1. **May Phase 3 implementation start before Phase 2 security review is complete?**
   - RESOLVED: Phase 2 security review is complete. `.planning/phases/02-pty-relay-and-silence-state-machine/02-SECURITY.md` has `status: verified` and `threats_open: 0`. [VERIFIED: .planning/phases/02-pty-relay-and-silence-state-machine/02-SECURITY.md]
   - Outcome: Phase 3 plans may proceed, while Plan 03-01 still includes a defensive checkpoint so execution notices any future mismatch between STATE and the security artifact. [VERIFIED: .planning/phases/03-conservative-prompt-rendering/03-01-PLAN.md]

2. **Should prompts render in fallback mode at all?**
   - RESOLVED: Prompt rendering is disabled in fallback/non-TTY mode for Phase 3. [VERIFIED: .planning/phases/03-conservative-prompt-rendering/03-02-PLAN.md]
   - Outcome: Phase 3 terminal prompts are PTY-only; fallback mode preserves child output relay and silence tracking without emitting DrunkCodex prompt text into redirected/non-TTY output. [VERIFIED: .planning/phases/03-conservative-prompt-rendering/03-02-PLAN.md]

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|-------------|-----------|---------|----------|
| Rust compiler | Build and tests | yes | rustc 1.96.0 | none required. [VERIFIED: rustc --version] |
| Cargo | Build and tests | yes | cargo 1.96.0 | none required. [VERIFIED: cargo --version] |
| Codex CLI | Manual terminal UAT | yes | codex-cli 0.140.0 | fake Codex fixtures for automated tests. [VERIFIED: codex --version, tests/] |
| Git graphify | Semantic graph context | no | disabled | Continue with source/document grep. [VERIFIED: gsd-tools graphify status] |

**Missing dependencies with no fallback:**

- None for research or automated test planning. [VERIFIED: cargo test --no-run]

**Missing dependencies with fallback:**

- Graphify is disabled; source files and planning docs provide enough local context. [VERIFIED: gsd-tools graphify status]

## Validation Architecture

### Test Framework

| Property | Value |
|----------|-------|
| Framework | Rust built-in test harness plus `assert_cmd` integration tests. [VERIFIED: Cargo.toml, tests/] |
| Config file | none; Cargo discovers unit/integration tests. [VERIFIED: Cargo.toml] |
| Quick run command | `cargo test prompt silence cli -- --nocapture` after adding `tests/prompt.rs`; until then use `cargo test silence cli`. [VERIFIED: tests/] |
| Full suite command | `cargo test`. [VERIFIED: cargo test --no-run] |

### Phase Requirements -> Test Map

| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|--------------|
| TERM-04 | `--no-color` and `NO_COLOR` remove ANSI color from prompts | unit + CLI | `cargo test cli prompt` | `tests/cli.rs` exists; `tests/prompt.rs` needed. [VERIFIED: tests/cli.rs] |
| SIL-05 | Repeat prompts fire at same interval during continued silence | unit | `cargo test prompt` | Needed. [VERIFIED: 03-CONTEXT.md] |
| SIL-06 | `--max-prompts` caps prompts per quiet stretch | unit + CLI | `cargo test prompt cli` | Needed. [VERIFIED: 03-CONTEXT.md] |
| PROM-01 | Qualifying silence emits a short prompt | unit + integration | `cargo test prompt terminal` | `tests/terminal.rs` exists; prompt coverage needed. [VERIFIED: tests/terminal.rs] |
| PROM-02 | Prompt bytes never enter stdin or PTY writer | integration/fake IO | `cargo test terminal` | Extend existing terminal tests. [VERIFIED: tests/terminal.rs] |
| PROM-03 | Resumed child output is readable after prompt | integration/manual UAT | `cargo test terminal` plus manual PTY UAT | Extend existing terminal tests. [VERIFIED: tests/terminal.rs] |
| PROM-04 | Built-in prompt copy exists and is low-pressure | unit | `cargo test prompt` | Needed. [VERIFIED: 03-CONTEXT.md] |
| PROM-08 | Rotation varies without immediate repeats | unit | `cargo test prompt` | Needed. [VERIFIED: 03-CONTEXT.md] |
| PROM-09 | `--off` disables rendering only | unit + CLI | `cargo test prompt cli` | Needed. [VERIFIED: 03-CONTEXT.md] |

### Sampling Rate

- **Per task commit:** `cargo test prompt silence cli` once prompt tests exist; otherwise `cargo test silence cli`. [VERIFIED: tests/]
- **Per wave merge:** `cargo test`. [VERIFIED: cargo test --no-run]
- **Phase gate:** Full suite green plus manual PTY UAT proving prompt output does not corrupt resumed Codex output. [VERIFIED: .planning/ROADMAP.md]

### Wave 0 Gaps

- [ ] `tests/prompt.rs` - cadence, cap, rotation, off, and color rendering for TERM-04, SIL-05, SIL-06, PROM-04, PROM-08, PROM-09. [VERIFIED: tests/]
- [ ] `tests/terminal.rs` extensions - prompt writer serialization and child-output resume behavior for PROM-02 and PROM-03. [VERIFIED: tests/terminal.rs]
- [ ] CLI tests in `tests/cli.rs` - help and parser coverage for `--off`, `--no-color`, `--max-prompts`. [VERIFIED: tests/cli.rs]
- [ ] Manual terminal UAT script/checklist - run real or fake Codex with delayed output and confirm prompt readability. [VERIFIED: .planning/STATE.md]

## Security Domain

### Applicable ASVS Categories

| ASVS Category | Applies | Standard Control |
|---------------|---------|------------------|
| V2 Authentication | no | DrunkCodex must not request or store Codex/OpenAI credentials. [VERIFIED: README.md] |
| V3 Session Management | no | No web or user session state in Phase 3. [VERIFIED: .planning/REQUIREMENTS.md] |
| V4 Access Control | no | No authorization boundary in Phase 3. [VERIFIED: .planning/REQUIREMENTS.md] |
| V5 Input Validation | yes | Validate CLI numeric `--max-prompts` as non-negative/positive according to chosen clap type; reject invalid values before launch. [VERIFIED: src/cli.rs] |
| V6 Cryptography | no | No cryptographic behavior in Phase 3. [VERIFIED: .planning/REQUIREMENTS.md] |

### Known Threat Patterns for Rust Terminal Wrapper

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Prompt injection into child stdin/PTY | Tampering | Separate parent-terminal writer from PTY master writer and test fake child input. [VERIFIED: src/terminal.rs] |
| ANSI/control sequence pollution under `--no-color` | Information Disclosure / Tampering | Assert plain prompt rendering contains no ESC byte when color disabled. [CITED: https://no-color.org/] |
| Credential confusion from Codex-adjacent wrapper | Spoofing | Keep README/security copy stating DrunkCodex wraps existing Codex and does not ask for tokens. [VERIFIED: README.md] |
| Terminal corruption on crash/signal | Denial of Service | Keep raw-mode guard and avoid persistent cursor/overlay state in Phase 3. [VERIFIED: src/terminal.rs] |

## Sources

### Primary (HIGH confidence)

- `.planning/phases/03-conservative-prompt-rendering/03-CONTEXT.md` - locked Phase 3 decisions, scope, and deferred work.
- `.planning/REQUIREMENTS.md` - Phase 3 requirement IDs and descriptions.
- `.planning/STATE.md` - Phase 2 verification status and pending security gate.
- `Cargo.toml`, `src/`, `tests/` - current Rust dependencies, relay implementation, silence tracker, CLI parser, and test surface.
- `AGENTS.md` - project constraints and GSD workflow requirements.

### Secondary (MEDIUM confidence)

- https://docs.rs/crossterm/0.29.0/crossterm/terminal/enum.ClearType.html - `ClearType::CurrentLine` and `UntilNewLine` terminal clearing primitives.
- https://docs.rs/crossterm/0.29.0/crossterm/style/struct.ResetColor.html - reset color command.
- https://docs.rs/portable-pty/0.9.0/portable_pty/ - PTY reader/writer and child spawn boundary.
- https://no-color.org/ - `NO_COLOR` convention and override FAQ.
- `.planning/research/ARCHITECTURE.md`, `.planning/research/PITFALLS.md`, `.planning/research/STACK.md`, `.planning/research/FEATURES.md` - prior project research.

### Tertiary (LOW confidence)

- None used for locked recommendations. [VERIFIED: research process]

## Metadata

**Confidence breakdown:**

- Standard stack: HIGH - versions and current use verified from `Cargo.toml`, `cargo metadata`, and source. [VERIFIED: Cargo.toml]
- Architecture: MEDIUM - component boundaries are strongly supported by code and prior research, but terminal non-corruption still needs manual UAT. [VERIFIED: src/terminal.rs] [VERIFIED: .planning/STATE.md]
- Pitfalls: MEDIUM - based on current relay implementation, prior project research, and official terminal/color docs. [VERIFIED: .planning/research/PITFALLS.md] [CITED: https://no-color.org/]

**Research date:** 2026-06-18
**Valid until:** 2026-07-18 for codebase-local architecture; re-check crate docs and Codex CLI behavior before release packaging. [VERIFIED: current_date]
