# Domain Pitfalls: DrunkCodex

**Domain:** Terminal-first CLI wrapper around Codex with silence-triggered playful prompts  
**Researched:** 2026-06-16  
**Overall confidence:** HIGH for Node child-process, TTY, config, and health/safety guidance from official docs; MEDIUM for Codex-specific wrapper behavior until tested against the live Codex CLI.

## Phase Assumptions

No roadmap exists yet. Pitfall phase mappings use these recommended phase buckets:

1. **Phase 1: Transparent Wrapper Core** - installable CLI, argument forwarding, child lifecycle, exit-code/signal behavior.
2. **Phase 2: Silence Detection and Terminal Rendering** - stream monitoring, prompt scheduling, non-corrupting overlay behavior.
3. **Phase 3: Config and Prompt Packs** - config file, CLI overrides, built-in and custom prompt lists.
4. **Phase 4: Packaging, Docs, and Safety Polish** - npm/bin packaging, README examples, responsible-use language, compatibility checks.

## Critical Pitfalls

### Pitfall 1: Wrapper Is Not Transparent

**What goes wrong:** `drunkcodex codex ...` subtly stops behaving like `codex ...`: flags are swallowed, stdin does not pass through correctly, output is delayed, errors are hidden, or the wrapper exits `0` after Codex fails.

**Why it happens:** CLI wrappers often parse too much, use shell strings instead of argv arrays, buffer output with `exec`, forget to drain both stdout and stderr, or listen to `exit` without waiting for stdio `close`. Node docs call out that child stdio pipes have limited capacity and can block if not consumed; `exit` can fire while stdio streams are still open.

**Warning signs:**
- Unknown Codex flags fail before Codex receives them.
- Large output hangs or appears only after Codex exits.
- `stderr` output is missing from logs or tests.
- `echo $?` reports the wrapper's success instead of Codex's exit status.
- Ctrl-C terminates the wrapper but leaves Codex running.

**Prevention strategy:**
- Treat Phase 1 as a pass-through compatibility phase before adding prompt behavior.
- Launch the child with direct argv forwarding, not a shell command string.
- Consume and forward both stdout and stderr continuously.
- Base final wrapper exit on child `close`, preserving child exit code or signal.
- Forward stdin and termination signals deliberately; add tests for Ctrl-C, non-zero exit, missing `codex`, large stdout, and large stderr.
- Keep DrunkCodex's own flags before a delimiter or explicit subcommand boundary so Codex args remain untouched.

**Phase to address:** Phase 1: Transparent Wrapper Core.

### Pitfall 2: Pipes Break Terminal-Native Codex Behavior

**What goes wrong:** Codex behaves differently under DrunkCodex than when launched directly: colors disappear, interactive prompts change, raw-mode key handling fails, progress rendering gets weird, or a full-screen/TUI mode cannot operate.

**Why it happens:** A normal `spawn(..., { stdio: "pipe" })` lets DrunkCodex observe output, but the child sees pipes rather than a real TTY. Some terminal programs change behavior based on `isTTY` or need a pseudoterminal. `node-pty` exists specifically for programs that need to think they are connected to a terminal, but it adds native dependency and cross-platform complexity.

**Warning signs:**
- `codex` output under DrunkCodex lacks colors or interactive controls that work when run directly.
- Codex asks questions differently or refuses interactive mode.
- Users report broken arrow keys, prompt editing, or pasted input.
- Tests pass with fake child processes but fail with the real Codex CLI.

**Prevention strategy:**
- In Phase 1, run a real smoke test comparing `codex --help` and an interactive Codex session launched directly vs through DrunkCodex.
- Start with pipe-based observation only if real Codex remains usable.
- If Codex requires TTY semantics, move PTY support into an early technical spike before overlay rendering.
- Do not adopt `node-pty` casually: document its native build requirements and Windows constraints if chosen.
- Provide a plain pass-through fallback or `--no-overlay` mode for environments where terminal control is unreliable.

**Phase to address:** Phase 1 for discovery; Phase 2 if PTY becomes required for rendering.

### Pitfall 3: Prompt Overlay Corrupts Codex Output

**What goes wrong:** The "take a sip" prompt lands in the middle of Codex's text, hides a question the user needs to answer, leaves stray ANSI codes, or pollutes redirected output and shell pipelines.

**Why it happens:** Terminal output is a shared mutable surface. Writing extra lines while the child process is also writing requires serialization, TTY detection, and cleanup. Node exposes cursor and clear-line helpers through `readline`, and TTY streams expose terminal capabilities, but wrappers must still coordinate writes.

**Warning signs:**
- Prompt text appears inside copied code blocks or command output.
- Redirecting output to a file includes DrunkCodex prompt text.
- The terminal line is left partially erased after Codex resumes output.
- Prompts overlap with Codex spinners, approval prompts, or multiline output.

**Prevention strategy:**
- In Phase 2, create a renderer abstraction with exactly two modes: TTY overlay mode and plain/no-overlay mode.
- Disable overlay rendering automatically when stdout/stderr is not a TTY; never inject prompt text into redirected stdout.
- Prefer writing DrunkCodex's own status to stderr, while still testing interaction with Codex stderr output.
- Clear any active overlay before forwarding the next child chunk, then decide whether to redraw later.
- Use `readline.clearLine`, `readline.cursorTo`, and stream capability checks instead of hand-rolled ANSI strings where possible.
- Add golden-output tests for piped mode and PTY/manual tests for interactive terminal mode.

**Phase to address:** Phase 2: Silence Detection and Terminal Rendering.

### Pitfall 4: Silence Detection Measures the Wrong Thing

**What goes wrong:** Prompts fire while Codex is actively rendering to stderr, while the user is typing, immediately after process exit, or repeatedly in a spammy loop during one quiet period.

**Why it happens:** Silence is not just "no stdout." A wrapper must model child lifecycle, stdout and stderr activity, prompt state, user input, timers, and cleanup. Naive `setInterval` checks drift, duplicate, or keep running after the child exits.

**Warning signs:**
- Prompts appear after Codex has already exited.
- Stderr-only progress still triggers "quiet" prompts.
- Repeated prompts appear every interval with no escalation cap.
- The first prompt fires too soon after startup or directly after a user keystroke.

**Prevention strategy:**
- In Phase 2, build a small state machine: `starting`, `active`, `quiet`, `closed`.
- Reset `lastActivityAt` on both stdout and stderr chunks; consider user input activity if stdin is in an observable mode.
- Use one rescheduled timeout rather than multiple independent intervals.
- Clear timers on child `close`, wrapper error, and signal handling.
- Add configurable cooldown, max prompt frequency, and escalation tiers.
- Test with fake children that emit stdout-only, stderr-only, bursty output, long silence, and late output after silence.

**Phase to address:** Phase 2: Silence Detection and Terminal Rendering.

## Moderate Pitfalls

### Pitfall 5: Config Precedence Becomes Surprising

**What goes wrong:** Users cannot tell whether CLI flags, environment variables, project config, or global config won. Prompt lists unexpectedly merge, replace, or vanish.

**Warning signs:**
- README examples require explaining special cases instead of a simple precedence order.
- Bugs say "I set the interval but it used the old value."
- Prompt packs duplicate lines after repeated config loading.
- Tests only cover one config source.

**Prevention strategy:**
- Define precedence before implementation: built-in defaults < global user config < project config < environment variables < CLI flags.
- Use XDG config location on Unix-like systems, with documented platform fallbacks.
- Print effective config in a `--print-config` or debug mode.
- Treat list behavior explicitly: either replace prompt lists by default or require an explicit merge option.
- Validate config shape and fail with actionable messages instead of silently ignoring invalid values.

**Phase to address:** Phase 3: Config and Prompt Packs.

### Pitfall 6: Humor Becomes a Product Liability

**What goes wrong:** The alcohol theme reads as pressure to drink, excludes users who do not drink, or creates awkward workplace screenshots. The joke is funny once but tiring during long sessions.

**Warning signs:**
- Built-in prompts only mention alcohol.
- No way to disable prompts, slow them down, or use non-alcoholic wording.
- README treats responsible-use language as a throwaway footnote.
- Prompts become more aggressive the longer Codex is silent.

**Prevention strategy:**
- Keep the default copy playful but low-pressure.
- Ship non-alcoholic prompt packs early, e.g. water, stretch, breathe, snack, stand up.
- Include `--dry-run`, `--no-overlay`, `--prompt-pack`, and interval controls.
- Make custom prompts a first-class config path rather than a hidden escape hatch.
- Put a concise responsible consumption note in README and examples; avoid medical claims beyond pointing users to official guidance.

**Phase to address:** Phase 3 for prompt packs and controls; Phase 4 for README and safety polish.

### Pitfall 7: Security Boundary Is Accidentally Expanded

**What goes wrong:** A silly wrapper asks for credentials it does not need, logs sensitive Codex output, reads token files, or becomes confused with unofficial Codex tools that have recently been used in supply-chain attacks.

**Warning signs:**
- The wrapper asks users to paste OpenAI tokens.
- Debug logs include full terminal output by default.
- Config supports shell-evaluated prompt commands.
- Installation docs are vague about package identity and source.

**Prevention strategy:**
- Do not read, request, store, or forward OpenAI credentials except by inheriting the normal environment that Codex already uses.
- Do not log child output by default; if diagnostics are added later, redact and make them opt-in.
- Avoid prompt hooks that execute shell commands in v1.
- Publish with clear package naming, repository links, lockfile/release provenance, and minimal dependencies.
- Add a README security note: DrunkCodex wraps an existing Codex command and should not need account tokens.

**Phase to address:** Phase 1 for process/env boundaries; Phase 4 for packaging and trust docs.

### Pitfall 8: Cross-Platform Behavior Is Deferred Too Long

**What goes wrong:** The tool works on the author's shell but breaks on Windows, macOS Terminal, tmux, CI, Git Bash, or terminals with limited color/cursor support.

**Warning signs:**
- Tests assume POSIX paths, signals, and `/bin/sh`.
- The package uses ANSI directly without capability checks.
- Windows users report missing PATH lookup, broken colors, or Ctrl-C differences.
- CI snapshots include terminal control characters.

**Prevention strategy:**
- Keep the core process launcher shell-free and argv-based.
- Normalize environment handling carefully, especially PATH casing on Windows.
- Gate colors and cursor control on TTY/capability checks.
- Add CI tests for non-TTY mode; schedule manual or automated smoke tests for at least macOS/Linux first, then Windows before broad release.
- If using PTY, document native build requirements and test Windows explicitly.

**Phase to address:** Phase 1 for launcher basics; Phase 4 before release.

## Minor Pitfalls

### Pitfall 9: Too Many Features Before the Core Joke Works

**What goes wrong:** Roadmap drifts into token usage, agent-event parsing, desktop notifications, editor integrations, scoreboards, or complex drinking rules before the wrapper is reliable.

**Warning signs:**
- Early phases depend on private Codex internals.
- A feature requires modifying Codex behavior rather than wrapping it.
- The roadmap adds surfaces beyond terminal before a terminal MVP ships.

**Prevention strategy:**
- Keep v1 scoped to observable stream silence and terminal prompts.
- Treat token-driven triggers and Codex agent markers as post-MVP research only.
- Make "does `drunkcodex codex ...` feel like Codex plus a harmless joke?" the primary acceptance test.

**Phase to address:** All phases; especially roadmap creation.

### Pitfall 10: Prompt Frequency Is Optimized for Demo, Not Real Use

**What goes wrong:** The demo looks funny with a five-second timer, but real sessions become noisy, distracting, or hostile to concentration.

**Warning signs:**
- Default interval is tuned for a screencast.
- No cooldown, max prompt count, or escalation reset exists.
- Long Codex tasks produce dozens of prompts.

**Prevention strategy:**
- Choose a conservative default interval.
- Add max-per-session or max-per-quiet-period behavior.
- Reset escalation after Codex resumes output.
- Make interval and prompt pack visible in `--help`.

**Phase to address:** Phase 2 for timer behavior; Phase 3 for user controls.

## Phase-Specific Warnings

| Phase Topic | Likely Pitfall | Mitigation |
|-------------|----------------|------------|
| Phase 1: Wrapper Core | Not preserving Codex args, stdio, exit code, and signal behavior | Build pass-through tests before adding prompts |
| Phase 1: Real Codex Smoke Test | Pipe mode changes Codex behavior | Compare direct Codex vs wrapped Codex; decide early whether PTY is required |
| Phase 2: Silence Timer | Prompts fire on stderr-only activity or after exit | Use a lifecycle-aware state machine and one managed timer |
| Phase 2: Terminal Overlay | Prompt corrupts Codex output or redirected logs | TTY-gated renderer, clear-before-forward discipline, piped-output tests |
| Phase 3: Config | Users cannot predict override behavior | Publish precedence order and add effective-config/debug output |
| Phase 3: Prompt Packs | Alcohol joke excludes users or gets stale | Ship non-alcoholic packs and custom prompts as core behavior |
| Phase 4: Packaging | Users distrust an unofficial Codex-adjacent package | Minimal dependencies, clear provenance, no credential handling, explicit security note |
| Phase 4: Release Readiness | Works only on one terminal | Non-TTY CI coverage plus manual terminal matrix |

## Roadmap Guidance

- Put transparent wrapping first. If `drunkcodex codex ...` is not indistinguishable from `codex ...` except for prompts, every later feature is built on bad trust.
- Validate real Codex behavior under pipes before designing the overlay. If Codex needs TTY semantics, do the PTY spike early and accept the packaging cost consciously.
- Build rendering as a separate component from silence detection. This makes non-TTY mode, tests, and future prompt styles much easier.
- Treat config and safety copy as product features, not cleanup. The alcohol framing is the brand joke, but configurability and responsible-use language keep it usable.

## Sources

| Source | Confidence | Relevant Finding |
|--------|------------|------------------|
| Node.js `child_process` docs, https://nodejs.org/api/child_process.html | HIGH | `spawn` stdio pipes have limited capacity; child `exit`, `close`, `error`, signals, PATH/env, and shell behavior need explicit handling. |
| Node.js `readline` docs, https://nodejs.org/api/readline.html | HIGH | Cursor movement and line clearing are available through official APIs for terminal rendering. |
| Node.js `tty` docs, https://nodejs.org/api/tty.html | HIGH | TTY streams expose `isTTY`, color, cursor, size, and capability information needed before overlay rendering. |
| Node.js `process` docs, https://nodejs.org/api/process.html | HIGH | stdout/stderr have platform-dependent sync behavior; TTY detection matters; process I/O can block under some conditions. |
| XDG Base Directory Specification, https://specifications.freedesktop.org/basedir-spec/latest/ | HIGH | User config should respect `$XDG_CONFIG_HOME` and absolute path rules on Unix-like systems. |
| npm `.npmrc` docs, https://docs.npmjs.com/cli/v11/configuring-npm/npmrc/ | HIGH | Mature CLI tools document config scopes and precedence; DrunkCodex should be equally explicit. |
| Microsoft `node-pty` README, https://github.com/microsoft/node-pty | MEDIUM | PTY support can make programs think they are attached to a terminal, but brings native build, Windows, security, and thread-safety considerations. |
| CDC Alcohol Use and Your Health, https://www.cdc.gov/alcohol/about-alcohol-use/index.html | HIGH | Responsible-use note should acknowledge that drinking less reduces health risk and avoid encouraging excessive alcohol use. |
| TechRadar report on Codex-adjacent malicious npm package, https://www.techradar.com/pro/security/openai-codex-tool-with-over-29-000-downloads-linked-to-malicious-npm-supply-chain-attack-stealing-authentication-tokens | MEDIUM | Codex-adjacent tooling has trust/supply-chain sensitivity; wrappers should avoid credentials and document provenance. |
| Project context, `.planning/PROJECT.md` | HIGH | v1 scope is terminal-first wrapper, observable silence timer, non-disruptive overlay, config plus CLI overrides, and responsible consumption note. |
