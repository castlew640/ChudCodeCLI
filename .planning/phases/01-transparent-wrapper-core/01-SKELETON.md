# Walking Skeleton - DrunkCodex

**Phase:** 1
**Generated:** 2026-06-16

## Capability Proven End-to-End

A local Codex user can install a `drunkcodex` binary from the repository, inspect help/version output, dry-run the resolved launch contract, and run `drunkcodex codex ...` while preserving Codex argv, cwd/env, child exit status, and termination cleanup.

## Architectural Decisions

| Decision | Choice | Rationale |
|---|---|---|
| Framework | Rust binary crate, edition 2024 | Single-binary CLI wrapper matches the terminal-first product and the docs-backed stack. |
| CLI parser | `clap` derive/builder boundary in `src/cli.rs` | Provides help/version behavior and keeps command-tail normalization testable. |
| Process boundary | `std::process::Command::spawn` with inherited stdio in `src/runner.rs` | Phase 1 proves transparent launch without PTY relay, output capture, silence tracking, or prompt rendering. |
| Signal handling | `ctrlc` with termination support coordinated through `src/signals.rs` | Captures Ctrl-C/SIGTERM intent so the runner can clean up the child and avoid orphaned Codex processes. |
| Diagnostics | Opt-in `--dry-run` | Reports resolved command, forwarded args, cwd, and wrapper mode without launching Codex and without adding noise to normal sessions. |
| Configuration | Not loaded in Phase 1 | Help/README may label the eventual config path as inactive, but no config parser or config module exists in this phase. |
| Data layer | None | DrunkCodex is a CLI wrapper with no database; the external process boundary is the meaningful end-to-end integration point. |
| Deployment target | Local Cargo build/install | Phase 1 proves `cargo install --path .` from the repo; release archives and package managers are Phase 5 scope. |
| Directory layout | `Cargo.toml`, `src/main.rs`, `src/cli.rs`, `src/runner.rs`, `src/signals.rs`, `tests/*.rs` | Small module split from the research and pattern map; no empty modules for config, prompts, PTY, terminal rendering, or silence state. |

## Stack Touched in Phase 1

- [ ] Project scaffold: Rust package manifest, binary entrypoint, dependency declarations, test harness.
- [ ] CLI route: `--help`, `--version`, `--dry-run`, `drunkcodex codex ...`, and `drunkcodex -- codex ...`.
- [ ] Process integration: one real child process spawn, inherited cwd/env/stdio, child wait, status mapping.
- [ ] Diagnostics: one interactive-free command path wired through parser and launch-spec normalization.
- [ ] Termination cleanup: Ctrl-C/SIGTERM intent reaches the child cleanup path and tests prove no fake child remains.
- [ ] Local run/install: documented Cargo commands exercise the full CLI wrapper from the repository.

## Out of Scope For This Skeleton

- PTY relay and terminal resize handling.
- Silence timers or output-activity state.
- Prompt rendering, prompt packs, prompt cadence, or prompt disable/color controls.
- Config file loading, config validation, or effective-config inspection.
- Release archives, Homebrew formulas, npm shims, signed binaries, or CI release automation.
- Runtime credential handling or credential prompts.
- Token usage, private Codex internals, desktop notifications, editor integrations, or attaching to an existing Codex session.

## Subsequent Slice Plan

Each later phase adds one vertical capability on top of this skeleton without renegotiating the Phase 1 wrapper contract:

- Phase 2: PTY relay and silence state machine.
- Phase 3: Conservative prompt rendering.
- Phase 4: Config and prompt personalization.
- Phase 5: Packaging, trust, and release polish.
