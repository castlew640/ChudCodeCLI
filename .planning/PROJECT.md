# DrunkCodex

## What This Is

DrunkCodex is a small command-line companion that turns waiting for Codex or OpenCode into a configurable drinking-game-style terminal experience. It wraps the selected CLI, keeps interactive sessions in a PTY when appropriate, watches observable child-output silence, and prints bounded prompts when the child has been quiet for a configurable interval.

The first version is for the developer running Codex locally. It is release-packaged for GitHub archives, keeps credential handling with the normal `codex` command, and remains easy to disable or tune without changing how the user normally launches Codex.

OpenCode is the first additional supported CLI, invoked as `drunkcodex opencode ...`.
It uses the same binary, config, prompt controls, and transparent relay, with
authentication managed by OpenCode. This expansion is present in source and has
fixture-based Linux verification; a live OpenCode TUI visual check remains open.

## Core Value

When the coding agent goes quiet, DrunkCodex makes the wait feel playful without getting in the way of the coding session.

## Requirements

### Validated

- Provide an installable `drunkcodex` CLI. - Phase 1
- Support `drunkcodex codex ...` as a wrapper that launches Codex with forwarded arguments. - Phase 1
- Include README usage examples and a responsible consumption note. - Phase 1
- Watch Codex stdout/stderr and detect silence after a configurable interval. - Phase 2
- Print terminal overlay prompts during silence without corrupting Codex output. - Phase 3
- Escalate or vary prompts over continued silence. - Phase 3
- Support funny built-in one-liners and user-configurable prompt lists. - Phase 4
- Support config file defaults plus CLI flag overrides. - Phase 4
- Publish GitHub release archives with checksums and factual trust/credential docs. - Phase 5
- Support `drunkcodex opencode ...` with command forwarding, shared prompt controls, and accurate CLI guidance. - Quick task 260918-x39 (Linux fixtures)

### Active

- Visually verify prompt behavior with a live OpenCode terminal UI; full-screen redraws may overwrite prompts and animations count as output activity.

### Out of Scope

- Enforced drinking limits or safety controls in the app - v1 keeps the runtime behavior configurable and documents responsible use instead.
- Token-usage-driven triggers - live token usage may not be reliably available, so v1 uses observable terminal silence.
- Desktop popups or OS notifications - terminal overlay is the chosen first surface.
- VS Code integration - useful later, but the first version targets the CLI workflow.
- Attaching to an already-running Codex session - v1 launches Codex through the wrapper.

## Context

The original idea is intentionally playful: "turn waiting for codex into a drinking game" with a little prompt that says "take a sip." The key product decision is that the prompt should live in the terminal rather than a desktop popup or editor extension.

The trigger should be practical rather than overfit to internal Codex data. Token usage was considered, but v1 should rely on a silence timer because stdout/stderr are observable from a wrapper process. Agent dispatch could be a later enhancement if GSD or Codex emits stable markers, but the first version should work for normal quiet periods too.

The experience should not require users to learn a separate workflow. The main path is a wrapper command such as `drunkcodex codex ...`, where DrunkCodex forwards arguments to Codex, monitors output, and injects prompts during quiet intervals.

v1.0 shipped as a Rust CLI with transparent wrapper behavior, PTY-backed relay, silence-triggered prompt rendering, config and prompt personalization, README trust docs, and cargo-dist GitHub release archives. Linux/macOS release assets are published for v0.1.0; local binary smoke testing was intentionally skipped and documented.

## Constraints

- **Interface**: Terminal-first CLI wrapper - the chosen v1 surface is terminal output, not desktop or editor UI.
- **Triggering**: Silence timer - v1 should not depend on live token usage or private Codex internals.
- **Behavior**: Non-disruptive overlay - prompts must not corrupt Codex output or make the terminal hard to read.
- **Configuration**: Config file plus CLI overrides - persistent defaults should exist, but one-off runs should be easy to tune.
- **Tone**: Funny and configurable - built-in prompts should have personality, and users should be able to supply their own.
- **Documentation**: Responsible consumption note - v1 does not enforce limits, so README must set expectations clearly.

## Key Decisions

| Decision | Rationale | Outcome |
|----------|-----------|---------|
| Build a wrapper command around Codex | Lets DrunkCodex observe terminal output without modifying Codex itself | Phase 1 validated transparent launch, argv forwarding, cwd/env inheritance, exit-code preservation, and cleanup |
| Use terminal overlay prompts for v1 | Matches the user's preferred surface and keeps implementation small | Phase 3 delivered parent-terminal prompt rendering |
| Trigger on output silence | More reliable for v1 than token usage or internal agent-dispatch events | Phase 2/3 delivered output-driven silence and prompt reset behavior |
| Provide config file defaults with CLI overrides | Supports personalized prompt lists while keeping one-off runs ergonomic | Phase 4 delivered config file, env, and CLI precedence |
| Document responsible consumption instead of enforcing app guardrails | Keeps v1 silly and configurable while acknowledging the drinking-game framing | Phase 1 README includes the note; runtime limits remain out of scope |
| Keep child command and args separate | Avoids shell-joining and preserves exact forwarded argv | Phase 1 implemented `LaunchSpec` and argv-based child spawning |
| Keep signal handlers state-only | Prevents child mutation inside the signal handler and leaves cleanup to runner-owned code | Phase 1 implemented `SignalState` with bounded child cleanup |
| Use PTY only for fully interactive terminal sessions | Prevents raw-mode or PTY behavior when output is redirected or running under CI | Phase 2 UAT and automated tests passed; security review pending |
| Keep silence tracking internal before prompt rendering | Lets the state machine be tested without risking terminal corruption | Phase 2 UAT and automated tests passed; Phase 3 prompt rendering now uses serialized parent-terminal output |
| Render prompts only through DrunkCodex parent-terminal output | Prevents prompt text from entering Codex stdin or the child PTY stream | Phase 3 verification and security review passed |
| Frame prompt lines with CRLF in PTY raw mode | Keeps prompts and resumed child output line-safe while raw mode is enabled | Phase 3 code review fix, tests, and PTY smoke passed |
| Keep release trust factual | Avoids broad security promises while giving users provenance, checksums, and no-credential boundaries | Phase 5 README and release validation records shipped with conservative platform caveats |
| Add OpenCode before Claude Code | User prioritized the open-source CLI | Quick task 260918-x39 documents and tests the existing transparent relay for OpenCode |
| Keep one wrapper/config and agent-neutral built-in jokes | Both tools can share the existing observable-silence contract | No new dependencies, provider credentials, executable aliases, or config migration |

## Evolution

This document evolves at phase transitions and milestone boundaries.

**After each phase transition** (via `$gsd-transition`):
1. Requirements invalidated? -> Move to Out of Scope with reason
2. Requirements validated? -> Move to Validated with phase reference
3. New requirements emerged? -> Add to Active
4. Decisions to log? -> Add to Key Decisions
5. "What This Is" still accurate? -> Update if drifted

**After each milestone** (via `$gsd-complete-milestone`):
1. Full review of all sections
2. Core Value check - still the right priority?
3. Audit Out of Scope - reasons still valid?
4. Update Context with current state

---
*Last updated: 2026-09-18 after OpenCode support quick task (America/New_York)*
