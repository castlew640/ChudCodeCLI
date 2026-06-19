# Architecture Patterns

**Domain:** Terminal-first CLI wrapper for an interactive CLI
**Project:** DrunkCodex
**Researched:** 2026-06-16
**Overall confidence:** MEDIUM

## Recommendation

Build DrunkCodex as a small PTY supervisor, not as a stdout/stderr pipe transformer.

The wrapper should launch `codex` inside a pseudo-terminal, relay parent terminal input/output, observe child output activity, and render DrunkCodex prompts only to the parent terminal. Prompt bytes must never be written into Codex's PTY input/output stream because Codex may be using terminal control sequences, cursor movement, colors, raw mode, or future interactive UI behavior.

Use a plain `child_process.spawn` relay only as a non-interactive fallback when the parent process is not attached to a TTY. For the normal `drunkcodex codex ...` path, a PTY is the safer abstraction because it preserves the illusion that Codex is connected to a real terminal.

## Component Boundaries

| Component | Responsibility | Owns | Must Not Own |
|-----------|----------------|------|--------------|
| CLI Entrypoint | Parse `drunkcodex` flags, split wrapper options from forwarded Codex command/args, choose mode, return Codex exit status | Argument grammar, help text, top-level error formatting | PTY events, timer state, prompt rendering details |
| Config Loader | Merge built-in defaults, config file, environment, and CLI overrides | Config schema, validation, default prompt set, resolved runtime config | Process launch or terminal writes |
| Command Resolver | Resolve executable and forwarded args for `drunkcodex codex ...` | Command path lookup, argv preservation, cwd/env selection | Config parsing, terminal rendering |
| PTY Session | Launch and supervise Codex in a pseudo-terminal | `node-pty.spawn`, cwd/env, cols/rows, `onData`, `onExit`, `write`, `resize`, `kill` | Prompt selection, silence policy |
| IO Relay | Move bytes between parent terminal and PTY | Parent stdin to PTY, PTY data to parent stdout, raw-mode setup/restore, resize listener | Mutating Codex output bytes, injecting prompts into PTY |
| Activity Monitor | Convert PTY output events into silence/active state | Last-output timestamp, interval timer, escalation count, child-running state | Terminal cursor control, prompt text storage |
| Prompt Catalog | Select prompt text | Built-ins, user prompt lists, random/rotating/escalating selection | Terminal writes, timers |
| Prompt Renderer | Render and clear DrunkCodex prompts on the parent terminal | Overlay/newline strategy, ANSI/TTY safety checks, output serialization | PTY stdin/stdout, command lifecycle |
| Runtime Coordinator | Wire components together | Event subscriptions, shutdown ordering, cleanup on exit/signals | Low-level implementation details of config, PTY, or renderer |

## Data Flow

```text
User command
  -> CLI Entrypoint
  -> Config Loader
  -> Command Resolver
  -> Runtime Coordinator
  -> PTY Session launches Codex

Parent stdin
  -> IO Relay
  -> PTY Session.write()
  -> Codex

Codex PTY output
  -> PTY Session.onData()
  -> IO Relay writes exact bytes to parent stdout
  -> Activity Monitor resets silence timer
  -> Prompt Renderer clears any visible prompt before/around resumed output

Silence timer fires
  -> Activity Monitor emits silence event
  -> Prompt Catalog picks prompt for escalation level
  -> Prompt Renderer writes prompt to parent terminal only

Terminal resize
  -> IO Relay reads parent stdout columns/rows
  -> PTY Session.resize(cols, rows)

Codex exit or wrapper signal
  -> Runtime Coordinator clears timers/prompts
  -> IO Relay restores terminal mode/listeners
  -> process exits with Codex status
```

Direction is intentionally one-way at each boundary: terminal bytes flow through IO Relay, timer events flow through Activity Monitor, prompt text flows through Prompt Catalog, and terminal drawing is centralized in Prompt Renderer.

## Process Model

### Primary Mode: PTY

Use `node-pty` for the normal interactive path:

```typescript
const ptyProcess = pty.spawn(command, args, {
  name: process.env.TERM || 'xterm-256color',
  cols: process.stdout.columns || 80,
  rows: process.stdout.rows || 24,
  cwd: process.cwd(),
  env: process.env,
});
```

The PTY session should expose a small internal interface:

```typescript
interface CodexSession {
  onOutput(listener: (chunk: string | Buffer) => void): Disposable;
  onExit(listener: (exit: { exitCode: number; signal?: number }) => void): Disposable;
  write(input: string | Buffer): void;
  resize(columns: number, rows: number): void;
  kill(signal?: string): void;
}
```

This keeps the rest of DrunkCodex testable with a fake session.

### Fallback Mode: Pipes

If `!process.stdin.isTTY || !process.stdout.isTTY`, avoid overlay behavior. Launch with `child_process.spawn(command, args, { stdio: ['inherit', 'pipe', 'pipe'] })`, relay output, and either disable prompts or print newline-only prompts to stderr. This mode is for scripts/log capture, not the main product experience.

## Prompt Rendering Strategy

Default to conservative rendering:

1. Never write prompt bytes to the child PTY.
2. Serialize all parent-terminal writes through one `TerminalWriter`.
3. Before writing any child output while a prompt is visible, clear the prompt first.
4. Prefer a newline prompt for v1 reliability:

```text

[drunkcodex] Still quiet. Take a sip.
```

5. Add true single-line overlay later, guarded by `stdout.isTTY`, known cursor position assumptions, and tests.

Overlay mode, when implemented, should use parent `tty.WriteStream` helpers such as `clearLine`, `cursorTo`, and terminal width. Save/restore cursor escape sequences are common, but they are not enough by themselves if the child process is actively repainting the screen. Treat overlay as an enhancement, not the core architecture.

## Timer Model

The silence timer should be output-driven:

```text
on child output:
  clear visible prompt
  lastOutputAt = now
  silenceLevel = 0
  schedule next timer

on timer:
  if child still running and now - lastOutputAt >= interval:
    emit silence(level)
    level += 1
    schedule next timer using escalation policy
```

User input should clear a visible prompt so typing does not happen beside DrunkCodex text. It should not reset the output silence timer by default; the product promise is "Codex has been quiet," not "the terminal has been idle."

## Config Shape

Keep runtime config boring and serializable:

```typescript
interface RuntimeConfig {
  silenceIntervalMs: number;
  repeatIntervalMs: number;
  promptMode: 'newline' | 'overlay' | 'off';
  prompts: string[];
  escalationPrompts: string[];
  randomize: boolean;
  codexCommand: string;
}
```

Merge order should be:

```text
built-in defaults -> config file -> environment -> CLI flags
```

The config loader should validate ranges and fail before launching Codex. Bad config should never leave a spawned child process running.

## Patterns to Follow

### Pattern: Evented Coordinator

**What:** Components communicate through events/callbacks instead of reaching into each other's state.

**Why:** Silence detection, PTY output, terminal rendering, and process cleanup are independently testable.

**Example:**

```typescript
session.onOutput((chunk) => {
  renderer.clearIfVisible();
  relay.writeChildOutput(chunk);
  monitor.recordOutput();
});

monitor.onSilence((level) => {
  renderer.showPrompt(catalog.pick(level));
});
```

### Pattern: Cleanup Stack

**What:** Every listener, timer, raw-mode change, and PTY subscription registers a cleanup callback.

**Why:** Terminal wrappers fail badly when they leave raw mode enabled or keep timers alive after the child exits.

```typescript
const cleanup = new CleanupStack();
cleanup.defer(() => monitor.stop());
cleanup.defer(() => renderer.clearIfVisible());
cleanup.defer(() => relay.restoreTerminal());
```

### Pattern: Injectable Time and Session

**What:** Activity Monitor accepts a clock/timer adapter; Runtime Coordinator accepts a session factory.

**Why:** Silence behavior needs deterministic tests without sleeping or launching real Codex.

## Anti-Patterns to Avoid

### Anti-Pattern: Piping and Rewriting Output

**What:** Capture stdout/stderr, parse strings, insert prompt text into the same stream, then print modified chunks.

**Why bad:** It can corrupt ANSI control sequences, split multibyte characters, alter stderr/stdout ordering, and break interactive TTY detection.

**Instead:** Preserve PTY output bytes exactly and render prompts separately to the parent terminal.

### Anti-Pattern: `setInterval` Without State Gates

**What:** Fire prompts every N seconds regardless of whether Codex output resumed, the child exited, or a prompt is already visible.

**Why bad:** Produces stale prompts, double prompts, and terminal clutter.

**Instead:** Use a single rescheduled timeout keyed to `lastOutputAt` and child-running state.

### Anti-Pattern: Terminal Mutation Without Cleanup

**What:** Enable raw mode, resize listeners, cursor changes, or hidden cursor state without guaranteed restoration.

**Why bad:** A crash or Ctrl-C can leave the user's terminal in a broken state.

**Instead:** Centralize terminal lifecycle in IO Relay and run cleanup on child exit, wrapper error, `SIGINT`, `SIGTERM`, and uncaught top-level failures where possible.

## Suggested Build Order

1. **CLI + Config Skeleton** - Parse wrapper flags, support `drunkcodex codex ...`, validate config, and print resolved dry-run data in tests.
2. **PTY Session + Exact Relay** - Launch Codex through `node-pty`, forward argv/cwd/env, relay stdin/stdout, mirror resize, and exit with Codex status.
3. **Activity Monitor** - Add deterministic silence timer tests using fake time and fake session output events.
4. **Newline Prompt Renderer** - Render prompts only to the parent terminal, clear visible prompt on resumed output, and disable overlay in non-TTY mode.
5. **Prompt Catalog + Escalation** - Add built-ins, user prompt list loading, rotation/randomization, and escalation policy.
6. **Terminal Hardening** - Raw-mode restoration, signal cleanup, resize edge cases, Windows/ConPTY smoke test, non-TTY fallback.
7. **Optional Overlay Mode** - Add cursor-based single-line overlay only after the reliable newline mode is covered by terminal snapshot/manual tests.

This order proves the riskiest architectural assumption first: Codex can be launched under a PTY and still behave normally. Prompt humor should come after relay correctness.

## Verification Targets

| Concern | Verification |
|---------|--------------|
| Argument forwarding | Unit tests for argv splitting and command resolution |
| PTY relay | Integration test with a small fake interactive CLI that emits ANSI color, reads stdin, and exits with a chosen code |
| Silence timer | Fake-clock tests for reset, repeat, escalation, and child-exit cancellation |
| Prompt safety | Tests that prompt text is never written to PTY input and child output bytes are not mutated |
| Cleanup | Tests for raw-mode restore and listener/timer disposal on exit and signals |
| Non-TTY mode | Pipe output to file and verify no cursor escape overlay is emitted |

## Roadmap Implications

- Phase 1 should end with a working transparent wrapper, even before prompts exist.
- Phase 2 can add silence detection because it depends only on PTY output events.
- Phase 3 can add prompt rendering in newline mode; true overlay should be later because it has the highest terminal-corruption risk.
- Config and prompt catalog can be developed alongside timer/rendering, but config validation must happen before spawning Codex.

## Sources

- Node.js child process docs, `spawn` and `stdio`: https://nodejs.org/api/child_process.html (MEDIUM)
- Node.js TTY docs, cursor/line/window helpers: https://nodejs.org/api/tty.html (MEDIUM)
- `microsoft/node-pty` README and TypeScript API: https://github.com/microsoft/node-pty and https://raw.githubusercontent.com/microsoft/node-pty/main/typings/node-pty.d.ts (MEDIUM)
- xterm.js terminal sequence reference for save/restore cursor and erase-in-line behavior: https://xtermjs.org/docs/api/vtfeatures/ (MEDIUM)

## Research Notes

- `gsd-tools` research-plan was used from `/home/castl/.codex/gsd-core/bin/gsd-tools.cjs`.
- Context7 and `ctx7` were not available in this runtime, so the planned documentation lookups were verified through official/current web sources instead.
