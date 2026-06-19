# Phase 1: Transparent Wrapper Core - Context

**Gathered:** 2026-06-16
**Status:** Ready for planning

<domain>
## Phase Boundary

This phase delivers the first trustworthy `drunkcodex` command: a locally installable Rust CLI wrapper that can launch Codex, forward arguments without surprising rewrites, preserve cwd/env behavior, report launch failures clearly, forward termination intent, and exit with the wrapped child process result.

Prompt rendering, PTY relay, silence detection, config loading, prompt packs, and release packaging remain out of scope for this phase unless they are only represented as documented future behavior.

</domain>

<decisions>
## Implementation Decisions

### Launch Contract
- **D-01:** Support both `drunkcodex codex ...` and `drunkcodex -- codex ...`; document `drunkcodex codex ...` as the main path and treat the delimiter form as an escape hatch for ambiguous argument forwarding.
- **D-02:** `drunkcodex codex` with no additional Codex args must launch plain `codex` with no extra args.
- **D-03:** Phase 1 help should describe implemented behavior only: wrapper usage, `--help`, `--version`, examples, and opt-in diagnostics. Future prompt/config behavior may be mentioned only when clearly labeled as not active until later phases.
- **D-04:** Include opt-in diagnostics, likely a dry-run/debug-style path, that reports the resolved command, forwarded args, cwd, and wrapper mode without launching Codex. Normal sessions should not print a launch summary.

### Lifecycle Rules
- **D-05:** Preserve child exit codes exactly: if Codex exits with code `N`, DrunkCodex exits `N`.
- **D-06:** If Codex terminates by signal, report the signal clearly and use a conventional non-zero mapped status where the platform requires numeric process exits.
- **D-07:** If the Codex command cannot be found or launched, print a concise DrunkCodex stderr error before spawn, include the attempted command, suggest checking `PATH` or the delimiter form, and exit non-zero.
- **D-08:** On Ctrl-C/SIGTERM, forward termination intent to the child, wait briefly for child exit, then exit with a signal-aware status. Tests should prove no child is left running.
- **D-09:** Spawn Codex with the exact current working directory and inherited environment by default. DrunkCodex should not request credentials, filter credentials, or change env/path behavior in Phase 1.

### Install Baseline
- **D-10:** Phase 1 should produce a normal Rust crate binary that can be installed from the local repo with Cargo, producing a `drunkcodex` command. Release archives, Homebrew, npm shims, and polished distribution belong to Phase 5.
- **D-11:** Create a standard minimal Rust CLI crate with `Cargo.toml`, `src/main.rs`, focused modules as needed for CLI/runner behavior, and tests around parser, forwarding, and lifecycle behavior.
- **D-12:** Avoid speculative modules for later phases. Do not scaffold empty config, prompt, PTY, terminal rendering, or silence-state modules until those phases need them.
- **D-13:** Add a minimal current README covering local Cargo install, wrapper usage, help/version, diagnostics, and clear notes that prompts/config arrive later.
- **D-14:** Use fake child command tests/fixtures to verify argv forwarding, cwd/env preservation, exit status propagation, missing-command errors, and signal/orphan behavior without requiring real Codex in automated tests.

### the agent's Discretion
- The exact diagnostics flag/subcommand name is flexible, but it must be opt-in and suitable for tests/troubleshooting.
- The planner may choose the smallest module split that keeps parser and runner behavior testable without creating placeholder architecture for later phases.

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Phase Scope
- `.planning/ROADMAP.md` — Phase 1 goal, requirements, success criteria, and phase boundary.
- `.planning/REQUIREMENTS.md` — Requirement IDs mapped to Phase 1: CLI-01 through CLI-05, WRAP-03 through WRAP-05.
- `.planning/PROJECT.md` — Product intent, core value, constraints, active requirements, and out-of-scope boundaries.

### Stack and Wrapper Research
- `.planning/research/STACK.md` — Rust/clap recommendation, minimal synchronous implementation shape, defaults, and testing stack.
- `.planning/research/ARCHITECTURE.md` — Wrapper component boundaries, data flow, cleanup patterns, and roadmap implications.
- `.planning/research/PITFALLS.md` — Transparent wrapper pitfalls, lifecycle risks, PTY caveats, signal handling, and security boundary concerns.
- `.planning/research/FEATURES.md` — Table-stakes CLI wrapper expectations, anti-features, and suggested flag surface.

### Project Instructions
- `AGENTS.md` — Repository-level constraints, stack summary, and GSD workflow requirements.

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- No implementation source files exist yet. Phase 1 starts from a planning-only repository and should create the first Rust crate.

### Established Patterns
- Planning docs already establish Rust stable edition 2024, `clap` for CLI parsing, `anyhow` for application errors, and `assert_cmd`/`tempfile` style tests.
- GSD requires workflow artifacts to remain in `.planning/phases/01-transparent-wrapper-core/` and repo edits to stay within the active phase scope.

### Integration Points
- The new crate should integrate at the repository root with a normal `Cargo.toml` and `src/` tree.
- Automated tests should avoid depending on a real Codex install by launching fake child commands/fixtures.

</code_context>

<specifics>
## Specific Ideas

- Main user path: `drunkcodex codex ...`.
- Escape hatch path: `drunkcodex -- codex ...`.
- No-arg wrapper path: `drunkcodex codex` launches plain `codex`.
- Local install proof should be Cargo-based, such as installing the binary from the repo path.

</specifics>

<deferred>
## Deferred Ideas

None — discussion stayed within phase scope.

</deferred>

---

*Phase: 1-Transparent Wrapper Core*
*Context gathered: 2026-06-16*
