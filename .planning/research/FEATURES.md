# Feature Landscape

**Domain:** Terminal-first developer CLI wrapper and playful terminal companion
**Project:** DrunkCodex
**Researched:** 2026-06-16
**Overall confidence:** MEDIUM

## Executive Takeaway

DrunkCodex v1 should be a small, well-behaved wrapper first and a joke second. Users will forgive a narrow feature set if `drunkcodex codex ...` behaves like Codex, preserves output, exits correctly, and is easy to disable or tune. They will leave immediately if it corrupts terminal output, swallows Ctrl-C, breaks scripts, hides Codex errors, or requires a new workflow.

The differentiator is not "more CLI features." It is the timing and personality layer: quiet-period detection, escalating or varied prompts, and user-configurable prompt lists that make waiting feel playful without altering Codex behavior.

## Table Stakes

Features users expect. Missing = product feels broken, unsafe, or too annoying to keep installed.

| Feature | Why Expected | Complexity | Notes |
|---------|--------------|------------|-------|
| Installable `drunkcodex` command | A CLI wrapper must be callable from the shell without manual repo scripts. | Medium | Support the project's intended package manager and document global/local usage. |
| Wrapper invocation: `drunkcodex codex ...` | Users should not learn a separate Codex workflow. | Medium | Forward all args after `codex` exactly as provided. |
| Child process passthrough | Wrapper CLIs must preserve stdout, stderr, stdin, exit codes, and working directory expectations. | High | This is the highest-risk table-stakes feature because any drift makes DrunkCodex feel like it breaks Codex. |
| Ctrl-C and signal handling | Terminal users expect interruption to affect the underlying command promptly. | Medium | Forward interruption to Codex and exit cleanly; do not trap users in the wrapper. |
| Silence detection timer | This is the core trigger promised by the product. | Medium | Reset on observable stdout/stderr activity; avoid token-usage or private Codex internals for v1. |
| Non-corrupting terminal prompts | The prompt must not scramble Codex output or make copy/paste difficult. | High | Prefer short, line-oriented stderr messages; gate styling on TTY detection. |
| Configurable interval | Quiet thresholds vary by user tolerance and session type. | Low | Provide a sensible default plus `--interval` override. |
| Config file defaults | Persistent behavior should not require long flags every run. | Medium | Use an XDG-style user config path such as `$XDG_CONFIG_HOME/drunkcodex/config.*`, defaulting under `~/.config`. |
| CLI flag overrides | One-off sessions need fast tuning without editing config. | Low | Precedence should be flags > env vars > project config > user config > defaults. |
| Built-in prompt list | The tool must work immediately after install. | Low | Include a small, tasteful default set rather than making customization mandatory. |
| User prompt list | The core value is personal humor; users need to replace the built-ins. | Medium | Support config-defined strings before any plugin or scripting system. |
| Disable switches | Users need an escape hatch for recordings, pairing, demos, or annoyance. | Low | Include `--off`, `--no-prompts`, or interval `0`; also consider env override. |
| Color/plain output control | Modern CLIs should behave in TTY and non-TTY contexts and respect color preferences. | Low | Support `--no-color` and `NO_COLOR`; avoid ANSI in redirected output. |
| `--help` and examples | Discovery is table stakes for developer CLIs. | Low | Show the common wrapper command and config examples first. |
| `--version` | Expected for install verification and issue reports. | Low | Include package version. |
| README usage and responsible consumption note | The project framing needs clear expectations and basic safety language. | Low | Keep runtime configurable; document responsibility rather than adding v1 enforcement. |
| Graceful missing Codex handling | If Codex is not on PATH or fails to spawn, the wrapper should explain the problem. | Low | Print actionable error to stderr and return a non-zero exit code. |

## Differentiators

Features that make DrunkCodex feel like DrunkCodex. Valuable, but only after table-stakes wrapper behavior is solid.

| Feature | Value Proposition | Complexity | Notes |
|---------|-------------------|------------|-------|
| Escalating prompt cadence | Continued silence feels intentionally playful rather than repetitive. | Medium | Example: first prompt after N seconds, then alternate copy or intensity every interval. |
| Prompt variation without repeats | Keeps the joke fresh during long Codex waits. | Low | Shuffle or rotate prompts; avoid repeating the same line back-to-back. |
| Prompt packs / moods | Lets users choose the tone without writing config from scratch. | Medium | Examples: mild, chaotic, dry, meeting-safe. Keep v1 packs file-based, not a marketplace. |
| Session-local overrides | Lets users tune a single run without changing defaults. | Low | `--prompt`, `--pack`, `--interval`, `--max-prompts`, and `--off` are enough. |
| Quiet re-arm behavior | Avoids spamming users when Codex alternates between tiny output and silence. | Medium | Use clear reset semantics and possibly a cooldown after each prompt. |
| Terminal-aware prompt styling | Makes injected prompts visibly separate from Codex output. | Medium | Distinct prefix and subdued color when TTY; plain text when redirected. |
| Max prompt cap per session | Keeps the joke from becoming hostile during very long waits. | Low | Cap can be configurable; default should prevent endless noise. |
| Dry-run config inspection | Helps users debug why a prompt or interval was chosen. | Low | A `config` or `doctor` command can print resolved config without launching Codex. |
| Responsible-humor mode names | Gives personality to safety and customization controls. | Low | Keep copy playful but never obscure the actual behavior. |

## Anti-Features

Features to deliberately avoid in v1.

| Anti-Feature | Why Avoid | What to Do Instead |
|--------------|-----------|-------------------|
| Token-usage-driven triggers | Live token usage is not a stable observable wrapper signal and may depend on Codex internals. | Use stdout/stderr silence detection. |
| Desktop notifications | Expands scope into OS-specific permissions and UX. | Keep prompts in the terminal. |
| VS Code/editor extension | Adds a separate integration surface before validating the CLI. | Ship the CLI wrapper first. |
| Attaching to already-running Codex sessions | Harder than launch-wrapping and likely terminal-dependent. | Require launching through `drunkcodex codex ...`. |
| Full-screen terminal UI | Overkill and risks fighting Codex terminal behavior. | Use short line-oriented prompts. |
| Rewriting or parsing Codex output semantically | Fragile and likely to break as Codex changes. | Treat output activity as bytes/events only. |
| Enforced drinking limits or safety controls | Turns a joke wrapper into policy software and was already scoped out. | Add responsible consumption note and easy disable/cap controls. |
| Remote prompt marketplace | Adds trust, moderation, versioning, and network dependencies. | Support local prompt files and built-in packs. |
| Analytics by default | Developer CLIs are sensitive to unexpected telemetry, especially wrappers around coding sessions. | Avoid telemetry in v1. If ever added, make it explicit opt-in. |
| Shell alias magic that changes `codex` globally | Surprising shell mutation is risky and hard to undo. | Document explicit wrapper usage; maybe suggest optional aliases manually. |
| Catch-all command passthrough | Ambiguous parsing makes future subcommands harder to add. | Keep explicit `drunkcodex codex ...` plus explicit DrunkCodex subcommands. |

## Feature Dependencies

```
Installable CLI -> Wrapper invocation -> Child process passthrough -> Silence detection
Child process passthrough -> Ctrl-C/signal handling
Child process passthrough -> Non-corrupting terminal prompts
Silence detection -> Configurable interval -> CLI flag overrides
Config file defaults -> User prompt list
Built-in prompt list -> Prompt variation -> Escalating prompt cadence
TTY detection -> Color/plain output control -> Non-corrupting terminal prompts
Non-corrupting prompts -> Max prompt cap -> Escalating prompt cadence
Help/examples -> README usage -> Responsible consumption note
```

## MVP Recommendation

Prioritize:

1. Installable `drunkcodex` CLI with `drunkcodex codex ...` argument forwarding.
2. Correct child-process passthrough: stdin, stdout, stderr, exit code, working directory, and Ctrl-C.
3. Silence timer that prints short, non-corrupting prompts to the terminal.
4. Configurable interval and prompt list through config file plus CLI overrides.
5. Built-in prompt list with simple variation and a conservative max prompt cap.
6. `--help`, `--version`, README examples, and responsible consumption note.

Defer:

- Prompt packs beyond one or two built-ins: useful, but not required before wrapper correctness is proven.
- `doctor` or config inspection command: helpful after config format stabilizes.
- Editor integrations, desktop notifications, attach mode, telemetry, and remote prompt sharing: all expand scope without improving the core v1 promise.

## Suggested V1 Flag Surface

Keep the public interface small because flags and config keys become compatibility commitments.

| Flag | Purpose | Table Stakes? |
|------|---------|---------------|
| `--interval <seconds>` | Override silence threshold. | Yes |
| `--prompt <text>` | Add or replace a session prompt. | Yes |
| `--prompts-file <path>` | Load user-defined prompts. | Yes |
| `--max-prompts <count>` | Prevent endless prompt spam. | Yes |
| `--off` / `--no-prompts` | Disable prompts for one run. | Yes |
| `--no-color` | Disable ANSI styling. | Yes |
| `--pack <name>` | Choose a built-in mood pack. | Differentiator |
| `--debug` | Show wrapper diagnostics. | Differentiator |

## Confidence Assessment

| Area | Confidence | Notes |
|------|------------|-------|
| CLI table stakes | MEDIUM | Cross-checked against CLI design guidelines and project constraints. |
| Config expectations | MEDIUM | Supported by CLI guidelines and XDG Base Directory Specification. |
| Terminal prompt behavior | MEDIUM | Based on CLI output conventions; exact implementation needs phase-specific testing with Codex. |
| Differentiators | MEDIUM | Inferred from project value proposition and adjacent CLI UX patterns; less directly source-backed than table stakes. |
| Anti-features | MEDIUM | Strongly aligned with project out-of-scope decisions and CLI future-proofing guidance. |

## Research Flags for Requirements Definition

- Define exactly what "non-corrupting" means in acceptance tests: redirected output, TTY output, interrupted sessions, and Codex output arriving immediately after a prompt.
- Decide config file format during stack planning, then freeze a minimal schema for v1.
- Validate default interval with real Codex sessions; an interval that is funny in a demo may be noisy in actual development.
- Decide whether prompts go to stderr, stdout, or terminal device directly. The feature requirement should state the desired user-visible behavior before implementation picks the mechanism.

## Sources

- Command Line Interface Guidelines, `clig.dev` (MEDIUM): help, stdout/stderr, exit codes, TTY-aware output, configuration precedence, signals, and future-proofing. https://clig.dev/
- XDG Base Directory Specification v0.8, freedesktop.org (MEDIUM): user config directory defaults and precedence concepts. https://specifications.freedesktop.org/basedir-spec/latest/
- NO_COLOR informal standard (MEDIUM): convention for disabling ANSI color in CLI output. https://no-color.org/
- Project context, `.planning/PROJECT.md` (HIGH for product intent): wrapper command, silence timer, terminal overlay, customization, and explicit out-of-scope boundaries.
