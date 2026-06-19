<!-- GSD:project-start source:PROJECT.md -->

## Project

**DrunkCodex**

DrunkCodex is a small command-line companion that turns waiting for Codex into a drinking-game-style terminal experience. It runs as a wrapper command around Codex, watches the terminal stream, and prints "take a sip" style prompts when Codex has been quiet for a configurable interval.

The first version is for the developer running Codex locally. It should feel lightweight, funny, and easy to install without changing how the user normally launches Codex.

**Core Value:** When Codex goes quiet, DrunkCodex makes the wait feel playful without getting in the way of the coding session.

### Constraints

- **Interface**: Terminal-first CLI wrapper - the chosen v1 surface is terminal output, not desktop or editor UI.
- **Triggering**: Silence timer - v1 should not depend on live token usage or private Codex internals.
- **Behavior**: Non-disruptive overlay - prompts must not corrupt Codex output or make the terminal hard to read.
- **Configuration**: Config file plus CLI overrides - persistent defaults should exist, but one-off runs should be easy to tune.
- **Tone**: Funny and configurable - built-in prompts should have personality, and users should be able to supply their own.
- **Documentation**: Responsible consumption note - v1 does not enforce limits, so README must set expectations clearly.

<!-- GSD:project-end -->

<!-- GSD:stack-start source:research/STACK.md -->

## Technology Stack

## Recommendation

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

<!-- GSD:stack-end -->

<!-- GSD:conventions-start source:CONVENTIONS.md -->

## Conventions

Conventions not yet established. Will populate as patterns emerge during development.
<!-- GSD:conventions-end -->

<!-- GSD:architecture-start source:ARCHITECTURE.md -->

## Architecture

Architecture not yet mapped. Follow existing patterns found in the codebase.
<!-- GSD:architecture-end -->

<!-- GSD:skills-start source:skills/ -->

## Project Skills

No project skills found. Add skills to any of: `.claude/skills/`, `.agents/skills/`, `.cursor/skills/`, `.github/skills/`, or `.codex/skills/` with a `SKILL.md` index file.
<!-- GSD:skills-end -->

<!-- GSD:workflow-start source:GSD defaults -->

## GSD Workflow Enforcement

Before using Edit, Write, or other file-changing tools, start work through a GSD command so planning artifacts and execution context stay in sync.

Use these entry points:

- `/gsd-quick` for small fixes, doc updates, and ad-hoc tasks
- `/gsd-debug` for investigation and bug fixing
- `/gsd-execute-phase` for planned phase work

Do not make direct repo edits outside a GSD workflow unless the user explicitly asks to bypass it.
<!-- GSD:workflow-end -->

<!-- GSD:profile-start -->

## Developer Profile

> Profile not yet configured. Run `/gsd-profile-user` to generate your developer profile.
> This section is managed by `generate-claude-profile` -- do not edit manually.
<!-- GSD:profile-end -->
