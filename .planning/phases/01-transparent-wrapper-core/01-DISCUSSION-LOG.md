# Phase 1: Transparent Wrapper Core - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-06-16
**Phase:** 1-Transparent Wrapper Core
**Areas discussed:** Launch contract, Lifecycle rules, Install baseline

---

## Launch Contract

### Command Boundary

| Option | Description | Selected |
|--------|-------------|----------|
| Explicit `codex` subcommand | `drunkcodex [drunkcodex flags] codex [codex args...]`; everything after `codex` is forwarded untouched. | |
| `--` delimiter primary | `drunkcodex [drunkcodex flags] -- codex [codex args...]`; explicit but less natural than the roadmap path. | |
| Support both | Document `drunkcodex codex ...` and also accept `drunkcodex -- codex ...` as an escape hatch. | yes |
| Other | Freeform grammar. | |

**User's choice:** Support both.
**Notes:** `drunkcodex codex ...` remains the primary documented path.

### Help Surface

| Option | Description | Selected |
|--------|-------------|----------|
| Implemented-only help | Show current wrapper behavior and label future config/prompt features as inactive. | yes |
| Full v1 help early | Show eventual prompt/config flags now, even if not implemented. | |
| Minimal help only | Show only wrapper usage and version. | |
| Other | Freeform help behavior. | |

**User's choice:** Implemented-only help.
**Notes:** Future features may be mentioned only when clearly marked as later-phase behavior.

### No-Arg Codex

| Option | Description | Selected |
|--------|-------------|----------|
| Launch plain Codex | Treat `drunkcodex codex` exactly like `codex` with no args. | yes |
| Show DrunkCodex help | Require at least one Codex arg after `codex`. | |
| Show a confirmation/error | Require a fuller command before launching. | |
| Other | Freeform behavior. | |

**User's choice:** Launch plain Codex.
**Notes:** Preserve normal interactive use.

### Diagnostics

| Option | Description | Selected |
|--------|-------------|----------|
| Opt-in debug only | Print resolved command, args, cwd, and wrapper mode without launching. | yes |
| No diagnostics yet | Keep Phase 1 to execution, help, and version only. | |
| Always show launch summary | Print command details before every launch. | |
| Other | Freeform diagnostics behavior. | |

**User's choice:** Opt-in debug only.
**Notes:** Useful for tests and troubleshooting without making normal sessions noisy.

---

## Lifecycle Rules

### Exit Result

| Option | Description | Selected |
|--------|-------------|----------|
| Preserve exact exit code, map signals clearly | Exit with the child code and report signal exits clearly. | yes |
| Preserve only numeric exit codes | Use a generic failure code for signals. | |
| Always normalize wrapper failures | Use one DrunkCodex error scheme for all child failures. | |
| Other | Freeform lifecycle behavior. | |

**User's choice:** Preserve exact exit code, map signals clearly.
**Notes:** Wrapper transparency is preferred.

### Launch Failure

| Option | Description | Selected |
|--------|-------------|----------|
| Actionable wrapper error before spawn | Print concise stderr error with attempted command and PATH/delimiter guidance. | yes |
| Mimic shell error closely | Keep error close to `command not found`. | |
| Fall back to showing help | Show usage plus missing command error. | |
| Other | Freeform failure behavior. | |

**User's choice:** Actionable wrapper error before spawn.
**Notes:** Failure should happen before any child process starts.

### Ctrl-C and Termination

| Option | Description | Selected |
|--------|-------------|----------|
| Forward intent and avoid orphans | Forward signal to child, wait briefly, then exit with signal-aware status. | yes |
| Let OS/default process group handle it | Minimal wrapper intervention. | |
| Terminate wrapper immediately | Exit DrunkCodex as soon as interrupted. | |
| Other | Freeform signal behavior. | |

**User's choice:** Forward intent and avoid orphans.
**Notes:** Tests should prove no child is left running.

### cwd/env Preservation

| Option | Description | Selected |
|--------|-------------|----------|
| Exact inherited cwd/env by default | Spawn with current cwd and inherited environment. | yes |
| Inherited cwd/env plus minimal filtering | Filter selected environment variables. | |
| Configurable cwd/env now | Add cwd/env override flags in Phase 1. | |
| Other | Freeform cwd/env behavior. | |

**User's choice:** Exact inherited cwd/env by default.
**Notes:** DrunkCodex should not request credentials or filter the environment in Phase 1.

---

## Install Baseline

### Installability

| Option | Description | Selected |
|--------|-------------|----------|
| Cargo install from local repo | Build/install a normal Rust crate binary locally with Cargo. | yes |
| Build-only binary | `cargo build` produces a runnable binary, but no install path is required. | |
| Full user install docs now | Pull release-like packaging into Phase 1. | |
| Other | Freeform install baseline. | |

**User's choice:** Cargo install from local repo.
**Notes:** Release packaging waits for Phase 5.

### Scaffolding

| Option | Description | Selected |
|--------|-------------|----------|
| Standard minimal Rust CLI crate | Add `Cargo.toml`, `src/main.rs`, focused modules, and tests. | yes |
| Full v1 module layout now | Create eventual config/prompt/terminal/PTY modules immediately. | |
| Single-file prototype | Put everything in `main.rs` initially. | |
| Other | Freeform scaffolding. | |

**User's choice:** Standard minimal Rust CLI crate.
**Notes:** Avoid speculative modules for later phases.

### README/docs

| Option | Description | Selected |
|--------|-------------|----------|
| Minimal current README | Document local install, wrapper usage, help/version, diagnostics, and later-phase notes. | yes |
| No README until Phase 5 | Keep docs in planning only until release polish. | |
| Full v1 README now | Document final prompt/config behavior in advance. | |
| Other | Freeform docs baseline. | |

**User's choice:** Minimal current README.
**Notes:** Current behavior should be clear for users trying Phase 1.

### Test Proof

| Option | Description | Selected |
|--------|-------------|----------|
| Fake child command tests | Verify args, cwd/env, exit code, missing command, and signals without real Codex. | yes |
| Real Codex required in tests | Use real Codex in automated tests. | |
| Manual verification only | Rely on manual commands after implementation. | |
| Other | Freeform verification proof. | |

**User's choice:** Fake child command tests.
**Notes:** Automated tests should not require a local Codex install.

---

## the agent's Discretion

- Choose the exact opt-in diagnostics flag/subcommand name.
- Choose the smallest testable Rust module split.

## Deferred Ideas

None.
