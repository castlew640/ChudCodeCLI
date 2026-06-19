# Project Research Summary

**Project:** DrunkCodex  
**Domain:** Terminal-first CLI wrapper and playful Codex companion  
**Researched:** 2026-06-16  
**Confidence:** MEDIUM-HIGH

## Executive Summary

DrunkCodex is a small interactive CLI wrapper around Codex. The product should be built like a terminal supervisor first and a joke layer second: it must launch Codex transparently, preserve terminal behavior, observe output activity, and only then render playful prompts when Codex is quiet. Users will tolerate a narrow v1 if `drunkcodex codex ...` behaves like Codex; they will abandon it if it swallows args, corrupts output, breaks Ctrl-C, or changes exit behavior.

The recommended implementation is a Rust single-binary CLI using a PTY for the normal interactive path. Rust best fits the desired distribution model and low runtime assumptions, while a PTY keeps Codex attached to terminal-like IO instead of ordinary pipes. Prompt rendering should begin with conservative newline/status-line behavior, not an ambitious full overlay, and DrunkCodex prompt bytes must never be injected into Codex's PTY stream.

The main risks are terminal fidelity, signal cleanup, cross-platform PTY behavior, prompt spam, and the alcohol-themed UX becoming annoying or awkward. Mitigate those by sequencing the roadmap around transparent wrapping first, deterministic silence-state tests second, prompt customization and disable controls third, and release/security/docs hardening before broad distribution.

## Key Findings

### Recommended Stack

Build DrunkCodex as a Rust application binary with synchronous process supervision. Avoid Node as the primary stack unless npm-first installation becomes more important than single-binary reliability; Node plus `node-pty` adds native addon and platform build risk for a tiny wrapper.

**Core technologies:**
- Rust stable, edition 2024: single native binary with strong process, file, and config APIs.
- `clap` 4.x: wrapper flag parsing, help, version, and explicit `drunkcodex codex ...` grammar.
- `portable-pty` 0.9.x: PTY-backed interactive Codex launch so Codex sees terminal-like IO.
- `crossterm` 0.29.x: narrow terminal control for prompt styling, line clearing, and cursor restoration.
- `serde` + `toml` + `directories`: typed config with platform-correct config paths.
- `anyhow`: contextual application errors for spawn, config, PTY, and terminal failures.
- `assert_cmd`, `tempfile`, `insta`: focused CLI/config/help tests, with separate PTY integration coverage.

### Expected Features

**Must have (table stakes):**
- Installable `drunkcodex` command with `--help` and `--version`.
- Explicit wrapper invocation: `drunkcodex codex ...`.
- Exact child passthrough for argv, stdin, stdout/stderr behavior, cwd/env expectations, signals, and exit status.
- Silence detection based on observable Codex output activity.
- Non-corrupting terminal prompts that are TTY-aware and disabled or plain in redirected output.
- Configurable interval, built-in prompts, user prompt list, CLI overrides, and disable switches.
- Color/plain output controls, graceful missing-Codex errors, README examples, and responsible-use note.

**Should have (differentiators):**
- Escalating or varied prompt cadence during continued silence.
- Rotation without immediate repeats and a conservative max prompt cap.
- Prompt packs or moods, including non-alcoholic options.
- Session-local overrides such as `--prompt`, `--prompts-file`, `--pack`, `--max-prompts`, and `--off`.
- Debug or config inspection once the config schema stabilizes.

**Defer (v2+):**
- Token-usage triggers, Codex internals parsing, desktop notifications, VS Code integration, attach-to-existing-session mode, remote prompt marketplace, telemetry, and shell alias mutation.

### Architecture Approach

Use a PTY supervisor architecture with clean component boundaries. The wrapper should relay terminal bytes exactly, observe activity events, and render DrunkCodex prompts only to the parent terminal surface. The central architectural rule is separation: Codex output is not parsed or rewritten, prompt rendering is not part of the child stream, and cleanup is registered for every timer, listener, raw-mode change, and signal path.

**Major components:**
1. CLI Entrypoint: parse DrunkCodex flags, split forwarded Codex argv, format top-level errors.
2. Config Loader: merge defaults, config file, environment, and CLI flags; validate before launch.
3. Command Resolver: resolve `codex`, preserve args, cwd, and inherited environment.
4. PTY Session: spawn and supervise Codex, resize, kill, and expose output/exit events.
5. IO Relay: forward parent stdin to PTY and PTY output to parent stdout without mutation.
6. Activity Monitor: model child lifecycle, last output timestamp, quiet state, repeat scheduling, and caps.
7. Prompt Catalog: choose built-in, custom, rotating, and escalating prompts.
8. Prompt Renderer: serialize terminal writes, clear visible prompts, gate styling on TTY capability.
9. Runtime Coordinator: wire components together and run cleanup in deterministic shutdown order.

### Critical Pitfalls

1. **Wrapper is not transparent**: prevent by proving argv forwarding, stdin/stdout/stderr relay, Ctrl-C, missing command errors, large output, and child exit status before adding prompts.
2. **Pipes break terminal-native Codex behavior**: use a PTY for normal interactive mode and validate real Codex smoke tests early on Linux/macOS/Windows terminals.
3. **Prompt rendering corrupts output**: keep prompt bytes out of the child PTY, serialize parent-terminal writes, clear prompts before resumed output, and disable overlay in non-TTY mode.
4. **Silence detection measures the wrong thing**: track both stdout and stderr activity, child lifecycle, prompt state, max prompts, cooldowns, and timer cancellation with deterministic fake-clock tests.
5. **Config and humor become liabilities**: define precedence up front, expose disable controls, ship custom and non-alcoholic prompt options, and document responsible use without runtime enforcement.

## Implications for Roadmap

Based on research, suggested phase structure:

### Phase 1: Transparent Wrapper Core

**Rationale:** Every later feature depends on trust that `drunkcodex codex ...` behaves like `codex ...`.  
**Delivers:** Installable CLI skeleton, `drunkcodex codex ...` grammar, direct argv forwarding, cwd/env preservation, child lifecycle handling, exit status propagation, missing-command errors, and initial docs/help.  
**Addresses:** Installable command, wrapper invocation, child passthrough, Ctrl-C/signal behavior, `--help`, `--version`.  
**Avoids:** Non-transparent wrapper, swallowed flags, orphaned Codex process, incorrect exit code, shell quoting bugs.  
**Research flag:** Needs phase research/spike if PTY behavior with live Codex is uncertain in the target environment.

### Phase 2: PTY Relay and Silence State Machine

**Rationale:** Silence detection should be built on proven output events from the same runtime path used for real Codex sessions.  
**Delivers:** PTY-backed Codex launch, stdin/output relay, resize propagation, non-TTY fallback, activity monitor, lifecycle-aware timer, fake-clock tests, and stdout/stderr activity handling.  
**Addresses:** Silence timer, real terminal behavior, stderr-only progress, child-exit timer cleanup.  
**Avoids:** Pipe-induced behavior changes, prompts after exit, repeated stale timers, missed stderr activity.  
**Research flag:** Needs deeper research/testing for `portable-pty` behavior across macOS, Linux, Windows ConPTY, tmux, and CI.

### Phase 3: Conservative Prompt Rendering

**Rationale:** Prompt rendering is the highest corruption risk and should come after the relay and timer are stable.  
**Delivers:** Newline/status prompt renderer, terminal write serialization, clear-before-forward behavior, TTY/color gating, `NO_COLOR`/`--no-color`, max prompt cap, and prompt-resume cleanup.  
**Addresses:** Non-corrupting prompts, color/plain output control, prompt spam prevention.  
**Avoids:** ANSI leaks, prompts in redirected logs, hidden Codex questions, copy/paste pollution.  
**Research flag:** Needs hands-on terminal UAT; true cursor overlay should remain optional until newline mode is verified.

### Phase 4: Config and Prompt Personalization

**Rationale:** Customization turns the joke into a usable tool, but only after the core wrapper is reliable.  
**Delivers:** TOML config, platform config path, precedence order, env/CLI overrides, custom prompt files, built-in packs, non-alcoholic packs, interval controls, disable switches, and effective-config/debug output.  
**Addresses:** Config file defaults, user prompt list, CLI overrides, prompt variation, prompt packs, session-local tuning.  
**Avoids:** Surprising precedence, stale joke fatigue, workplace awkwardness, no escape hatch.  
**Research flag:** Standard patterns mostly suffice; validate final schema and list merge/replace behavior during planning.

### Phase 5: Packaging, Trust, and Release Polish

**Rationale:** Codex-adjacent tooling has trust and supply-chain sensitivity, and terminal wrappers need platform validation before broad release.  
**Delivers:** GitHub Actions release builds, checksums, install docs, README examples, responsible consumption note, security note, cross-platform smoke matrix, and release provenance.  
**Addresses:** Installability, documentation, responsible-use language, clear package identity, platform compatibility.  
**Avoids:** Credential confusion, unexpected logging, unofficial-package distrust, one-terminal-only release.  
**Research flag:** Needs packaging-specific research once target distribution channels are chosen; cargo-dist is a likely starting point.

### Phase Ordering Rationale

- Transparent process behavior comes first because prompt features are worthless if Codex feels broken.
- PTY relay precedes prompt rendering so the project validates the riskiest terminal assumption early.
- Rendering is isolated from timing so output safety can be tested independently.
- Config follows a working core because flags and schema become compatibility commitments.
- Packaging and trust polish come last, but security boundaries should be respected from Phase 1.

### Research Flags

Phases likely needing deeper research during planning:
- **Phase 1:** Live Codex behavior under PTY vs direct launch and exact signal semantics.
- **Phase 2:** `portable-pty` cross-platform behavior, resize handling, raw mode, and Windows ConPTY.
- **Phase 3:** Terminal rendering UAT for newline prompts vs optional overlay mode.
- **Phase 5:** Final release channel, signing/checksum strategy, Homebrew/npm shim tradeoffs.

Phases with standard patterns where additional research can be light:
- **Phase 4:** TOML config loading, precedence, prompt list validation, and CLI override patterns are well documented.
- **Phase 1 CLI parsing subset:** `clap` help/version/subcommand behavior is standard once PTY questions are separated.

## Confidence Assessment

| Area | Confidence | Notes |
|------|------------|-------|
| Stack | HIGH for Rust/CLI/config, MEDIUM for PTY | Rust, `clap`, `serde`, TOML, config paths, and tests are well supported; `portable-pty` is the right abstraction but must be validated against real terminals and Codex. |
| Features | MEDIUM | Table stakes are strongly aligned with CLI conventions and project intent; differentiators are more product-inference-driven. |
| Architecture | MEDIUM-HIGH | PTY supervisor, evented coordinator, cleanup stack, and injectable time/session are coherent and testable; exact PTY edge cases remain empirical. |
| Pitfalls | HIGH for general CLI risks, MEDIUM for Codex-specific behavior | Process, TTY, config, and safety risks are well sourced; Codex-specific terminal behavior needs live testing. |

**Overall confidence:** MEDIUM-HIGH

### Gaps to Address

- Live Codex PTY fidelity: run direct-vs-wrapped smoke tests before locking Phase 2 implementation details.
- Cross-platform terminal behavior: verify macOS, Linux, Windows, tmux, non-TTY, and CI paths before release.
- Prompt rendering acceptance criteria: define what "non-corrupting" means for copy/paste, redirected output, approval prompts, spinners, and resumed output.
- Config schema: choose exact key names, precedence, env vars, and list replacement/merge semantics before implementation.
- Default prompt interval and tone: validate with real sessions; avoid demo-tuned noisy defaults.
- Distribution channel: decide whether Rust binary releases alone are enough for v1 or whether Homebrew/npm shim support is required.

## Sources

### Primary (HIGH confidence)
- `.planning/PROJECT.md`: project intent, active requirements, constraints, and out-of-scope decisions.
- Rust install/toolchain docs and release references: Rust runtime recommendation.
- `clap`, `portable-pty`, `crossterm`, `serde`, `toml`, `directories`, `anyhow`, `assert_cmd`, `insta` docs: Rust stack assessment.
- Command Line Interface Guidelines: CLI behavior, help, stdout/stderr, exit codes, config, and TTY conventions.
- XDG Base Directory Specification: config path and precedence guidance.
- Node.js `child_process`, `readline`, `tty`, and `process` docs: process, terminal, and pipe pitfalls.
- NO_COLOR: color opt-out convention.

### Secondary (MEDIUM confidence)
- Microsoft `node-pty` README/package metadata: PTY concepts, native addon/build risks, Windows considerations.
- npm package metadata for Node fallback packages: fallback ecosystem and version constraints.
- CDC alcohol-use guidance: responsible-use documentation framing.
- TechRadar report on malicious Codex-adjacent npm tooling: supply-chain trust sensitivity for Codex wrappers.

---
*Research completed: 2026-06-16*  
*Ready for roadmap: yes*
