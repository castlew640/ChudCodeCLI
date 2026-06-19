# Technology Stack: DrunkCodex

**Project:** DrunkCodex  
**Research type:** Stack dimension for a terminal-first CLI wrapper around Codex  
**Researched:** 2026-06-16  
**Overall confidence:** HIGH for CLI/runtime choices, MEDIUM for PTY edge cases until tested on Windows/macOS/Linux terminals

## Recommendation

Build DrunkCodex as a small Rust CLI that launches Codex inside a pseudo-terminal, mirrors the PTY stream to the user's terminal, updates a silence timer on output, and prints short prompts using conservative terminal control.

Use Rust because the product is a wrapper executable, not an npm library. The core risks are terminal fidelity, signal handling, cross-platform process behavior, and installability. Rust gives a single native binary, mature CLI parsing, strong config typing, and fewer runtime assumptions than a Node wrapper. Node remains a fallback only if the project prioritizes `npm install -g drunkcodex` over terminal correctness.

## Recommended Stack

| Layer | Technology | Version / Line | Confidence | Why |
|---|---:|---:|---|---|
| Language/runtime | Rust | Stable 1.96.x, edition 2024 | HIGH | Single-binary distribution, strong process/file APIs, good cross-platform CLI ecosystem. Rustup is the official install path and manages toolchains consistently across supported platforms. |
| CLI parser | `clap` | 4.6.x | HIGH | Standard Rust CLI parser with derive support, help generation, colored output, completions, and active Rust CLI WG maintainership. Use `#[derive(Parser)]` and a trailing command arg for `drunkcodex codex ...`. |
| PTY/process wrapper | `portable-pty` | 0.9.x | MEDIUM | Correct primitive for an interactive command: Codex should believe it is attached to a terminal. It provides a cross-platform PTY API and is part of the WezTerm ecosystem. This is preferable to piping stdout/stderr because piping can change child CLI behavior. |
| Terminal control | `crossterm` | 0.29.x | HIGH | Pure Rust cross-platform cursor/style/clear commands. Use narrowly: save/restore cursor, clear current prompt line, reset style. Do not build a full TUI. |
| Config loading | `serde` + `toml` + `directories` | `serde` 1.0.x, `toml` 1.1.x, `directories` 6.x | HIGH | Typed config with platform-correct config paths. Store defaults in `drunkcodex.toml`; resolve via `directories::ProjectDirs`; parse via TOML into a strongly typed `Config`. |
| Config layering | In-house merge logic | N/A | HIGH | The needed order is simple: built-ins -> config file -> env vars -> CLI flags. Avoid a large config framework until there are nested profiles or live reload. |
| Error handling | `anyhow` | 1.0.x | HIGH | Best fit for an application binary where contextual errors matter more than a public error API. Add `.context(...)` on config, spawn, PTY, and terminal-write failures. |
| Timing | Rust standard library | N/A | HIGH | Use `std::time::{Duration, Instant}` plus channels/threads. No async runtime is needed for v1. |
| Random prompt choice | `rand` or deterministic rotation | 0.9.x if random is required | MEDIUM | Prefer deterministic rotation first for testability. Add `rand` only if random prompt selection is a validated UX requirement. |
| Tests | `assert_cmd`, `tempfile`, `insta` | `assert_cmd` 2.2.x, `tempfile` 3.27.x, `insta` 1.48.x | HIGH | `assert_cmd` covers CLI flag/config behavior; `tempfile` isolates config; `insta` snapshots help/prompt rendering after ANSI is normalized. Add PTY integration tests separately because they are platform-sensitive. |
| Release | GitHub Actions + cargo-dist | Current cargo-dist line | MEDIUM | Use CI to build signed/checksummed binaries for Linux, macOS, and Windows. Add Homebrew and npm shim distribution later if install friction is a real blocker. |

## Implementation Shape

```text
src/
  main.rs              # Parse CLI, load config, call runner
  cli.rs               # clap definitions
  config.rs            # defaults + file/env/flag merge
  prompt.rs            # prompt catalog, rotation/escalation
  runner.rs            # PTY spawn, stream forwarding, silence timer
  terminal.rs          # small crossterm helpers for prompt painting
  signals.rs           # resize/signal forwarding where supported
tests/
  cli.rs               # assert_cmd tests for flags/help/config
  fixtures/
```

Keep the runtime synchronous:

1. Parse `drunkcodex [wrapper flags] -- <command> [args...]`, with a convenience path for `drunkcodex codex ...`.
2. Open a PTY at the current terminal size.
3. Spawn the target command inside the PTY.
4. Forward stdin to the PTY and PTY output to stdout.
5. Every PTY output chunk updates `last_output_at`.
6. A timer thread prints a prompt only after the configured quiet interval and clears/redraws it when output resumes.
7. Propagate child exit status as DrunkCodex's exit status.

## Prescriptive Defaults

| Decision | Default |
|---|---|
| Config path | Platform config dir from `directories::ProjectDirs`, file named `drunkcodex.toml` |
| Quiet interval | 30 seconds, configurable via `--quiet-after` and config |
| Prompt output | Minimal single-line prompt, visually distinct, written through terminal helper |
| Prompt behavior | Rotate/escalate prompts while silence continues; reset escalation on child output |
| Color | Auto-detect TTY; support `--color auto|always|never` |
| Responsible note | README only; do not encode drinking limits in runtime behavior for v1 |
| Exit behavior | Return child exit code; if wrapper fails before spawn, return non-zero with contextual error |

## What Not To Use

| Avoid | Why |
|---|---|
| Plain Node `child_process.spawn` with piped stdout/stderr | It is easy, but it can make Codex see pipes instead of a TTY, changing interactivity, color, progress rendering, and input behavior. |
| `node-pty` as the primary stack | It solves the TTY problem, but it is a native Node addon. Official docs note platform build requirements, Windows ConPTY constraints, and thread-safety caveats. That is a lot of install risk for a tiny wrapper. |
| Full TUI frameworks such as Ratatui | DrunkCodex should be an overlay-style companion, not a terminal application that owns the screen. A full TUI increases corruption risk with Codex output. |
| Shell scripts | Cross-platform argument forwarding, quoting, signals, timers, and Windows support become fragile quickly. |
| Desktop notifications | Explicitly out of scope and weaker than terminal-local feedback for this workflow. |
| Token-usage or private Codex internals | Project scope already chose observable silence; internal markers are less stable and would couple DrunkCodex to Codex implementation details. |
| Heavy async runtime (`tokio`) for v1 | The workload is PTY IO plus a timer. Threads/channels are simpler and avoid async terminal/process edge cases. Add async only if future features require it. |
| YAML for config | TOML is common in Rust tooling, easier to document for this audience, and avoids YAML parsing surprises. |

## Node Fallback

Choose Node/TypeScript only if npm-first installation is more important than single-binary reliability. If so:

| Layer | Technology | Current Finding | Caveat |
|---|---:|---|---|
| Runtime | Node.js 24 LTS | Current LTS on 2026-06-16; Node 26 is Current, not LTS | Requires users to have Node or install via npm/npx. |
| CLI parser | `commander` 15.0.0 | Current package requires Node `>=22.12.0` | Fine for Node 24, but excludes older Node installs. |
| PTY | `node-pty` 1.1.0 | Cross-platform PTY bindings used by VS Code and others | Native addon/build tooling is the main risk. |
| Process utility | `execa` 9.6.1 | Good for non-interactive subprocesses | Not a replacement for PTY when wrapping Codex interactively. |
| Config | `conf` 15.1.0 or `c12` stable line | `conf` is simpler for user config; `c12` latest observed tag is beta | Avoid beta config tooling for v1. |

## Confidence Notes

| Area | Confidence | Notes |
|---|---|---|
| Rust as primary runtime | HIGH | Fits installable wrapper, process control, and cross-platform distribution better than Node for this product. |
| `clap`, `serde`, `toml`, `directories`, `crossterm` | HIGH | Current docs show active, documented crates with clear fit. |
| `portable-pty` | MEDIUM | Correct abstraction, but PTY behavior must be verified per OS/terminal, especially resize, Ctrl-C, and Windows ConPTY behavior. |
| Prompt overlay design | MEDIUM | Non-corruption depends more on implementation discipline than library choice. Roadmap should include terminal fixture/manual UAT early. |
| Release tooling | MEDIUM | GitHub Actions binary builds are standard; exact release automation can be chosen during packaging phase. |

## Sources

- Node.js Releases: https://nodejs.org/en/about/previous-releases
- Node.js Release Working Group schedule: https://github.com/nodejs/Release
- Rust install/rustup guidance: https://www.rust-lang.org/tools/install
- Rust release status reference: https://releases.rs/
- `clap` docs: https://docs.rs/clap/latest/clap/
- `portable-pty` docs: https://docs.rs/portable-pty/latest/portable_pty/
- `crossterm` docs: https://docs.rs/crossterm/latest/crossterm/
- `config` docs considered but not recommended for v1: https://docs.rs/config/latest/config/
- `directories` docs: https://docs.rs/directories/latest/directories/
- `serde` docs: https://docs.rs/serde/latest/serde/
- `toml` docs: https://docs.rs/toml/latest/toml/
- `anyhow` docs: https://docs.rs/anyhow/latest/anyhow/
- `assert_cmd` docs: https://docs.rs/assert_cmd/latest/assert_cmd/
- `insta` docs: https://docs.rs/insta/latest/insta/
- `node-pty` README/package metadata: https://github.com/microsoft/node-pty
- npm package metadata checked on 2026-06-16 for `commander`, `execa`, `c12`, `strip-ansi`, `tsx`, `node-pty`, and related packages.
