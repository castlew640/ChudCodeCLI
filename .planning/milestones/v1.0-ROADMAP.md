# Roadmap: DrunkCodex

## Overview

DrunkCodex reaches v1 by first proving it can behave like a transparent Codex wrapper, then adding PTY-backed relay and lifecycle-aware silence detection, then rendering conservative prompts, then layering config and prompt personalization, and finally packaging the result with clear trust and usage docs. The phase order keeps the playful prompt layer behind the core trust boundary: the wrapper must not break normal Codex sessions.

## Phases

**Phase Numbering:**

- Integer phases (1, 2, 3): Planned milestone work
- Decimal phases (2.1, 2.2): Urgent insertions (marked with INSERTED)

Decimal phases appear between their surrounding integers in numeric order.

- [x] **Phase 1: Transparent Wrapper Core** - Users can install and invoke DrunkCodex with correct Codex argument forwarding, lifecycle errors, and exit behavior. UAT and security review passed. (completed 2026-06-17)
- [x] **Phase 2: PTY Relay and Silence State Machine** - Users can run interactive Codex through a terminal-compatible relay while DrunkCodex tracks output activity and quiet state. (completed 2026-07-01)
- [x] **Phase 3: Conservative Prompt Rendering** - Users see bounded, non-corrupting silence prompts that stay separate from the Codex session. (completed 2026-06-19)
- [x] **Phase 4: Config and Prompt Personalization** - Users can persist defaults, override behavior per run, inspect effective config, and customize prompts. (completed 2026-06-21)
- [x] **Phase 5: Packaging, Trust, and Release Polish** - Users can install, understand, and trust the v1 release without credential or safety confusion. (completed 2026-07-01)

## Phase Details

### Phase 1: Transparent Wrapper Core

**Goal:** Users can install and invoke DrunkCodex as a trustworthy wrapper that preserves normal Codex launch behavior.
**Mode:** mvp
**Depends on:** Nothing (first phase)
**Requirements:** CLI-01, CLI-02, CLI-03, CLI-04, CLI-05, WRAP-03, WRAP-04, WRAP-05
**Success Criteria** (what must be TRUE):

  1. User can install and run `drunkcodex`, then use `--help` and `--version` to confirm the wrapper command, key flags, config path, examples, and installed version.
  2. User can run `drunkcodex codex ...` and observe forwarded arguments, current working directory, and inherited environment in the launched Codex command.
  3. User receives a non-zero, actionable error when the Codex command cannot be resolved or launched.
  4. User sees DrunkCodex exit with the Codex child process exit code, and Ctrl-C or termination intent does not leave the Codex child running.

**Plans:** 3/3 plans complete
**Wave 1**

- [x] 01-01-PLAN.md - Rust crate, CLI parser, dry-run diagnostics, and transparent child launch.

**Wave 2** *(blocked on Wave 1 completion)*

- [x] 01-02-PLAN.md - Signal-aware child cleanup and orphan-prevention behavior.

**Wave 3** *(blocked on Wave 2 completion)*

- [x] 01-03-PLAN.md - README, local Cargo install proof, and final phase smoke checks.

### Phase 2: PTY Relay and Silence State Machine

**Goal:** Users can run interactive Codex through a terminal-compatible relay while DrunkCodex reliably tracks child activity and quiet state.
**Mode:** mvp
**Depends on:** Phase 1
**Requirements:** WRAP-01, WRAP-02, TERM-01, TERM-02, TERM-03, SIL-01, SIL-02, SIL-04
**Success Criteria** (what must be TRUE):

  1. User can interact with Codex in a PTY-backed session, with keyboard input forwarded and child output displayed live rather than after the session completes.
  2. User can resize the terminal during a wrapped Codex session without breaking the wrapped display.
  3. Output from either stdout-like or stderr-like child streams resets DrunkCodex's quiet-state clock.
  4. Silence tracking stops cleanly when Codex exits or launch fails, and redirected or non-TTY output avoids terminal-only behavior.

**Plans:** 3/3 plans complete
**Wave 1**

- [x] 02-01-PLAN.md - PTY relay, route selection, resize handling, and non-TTY fallback.

**Wave 2** *(blocked on Wave 1 completion)*

- [x] 02-02-PLAN.md - Internal silence state machine and child-output activity hooks.

**Wave 3** *(blocked on Wave 2 completion)*

- [x] 02-03-PLAN.md - Help/README updates, final regression checks, and manual terminal UAT.

### Phase 3: Conservative Prompt Rendering

**Goal:** Users see playful silence prompts that are conservative, bounded, and isolated from the Codex session.
**Mode:** mvp
**Depends on:** Phase 2
**Requirements:** TERM-04, SIL-05, SIL-06, PROM-01, PROM-02, PROM-03, PROM-04, PROM-08, PROM-09
**Success Criteria** (what must be TRUE):

  1. User sees a short, funny, low-pressure terminal prompt when Codex output has been quiet long enough.
  2. During continued silence, prompts repeat at a controlled cadence, respect the session max prompt count, and vary without immediately repeating the same line.
  3. When Codex output resumes, the prompt is cleared or followed cleanly so resumed output is readable and no stale fragments remain.
  4. Prompt text is written only to DrunkCodex's parent terminal output, never into Codex stdin or the child PTY stream.
  5. User can run with `--off`, `--no-color`, or `NO_COLOR` and see prompts disabled or rendered without ANSI color as requested.

**Plans:** 3/3 plans complete

**Wave 1**

- [x] 03-01-PLAN.md - Prompt behavior contract, CLI controls, and Phase 2 security precondition.

**Wave 2** *(blocked on Wave 1 completion)*

- [x] 03-02-PLAN.md - PTY-only prompt rendering through serialized parent-terminal output.

**Wave 3** *(blocked on Wave 2 completion)*

- [x] 03-03-PLAN.md - Help/README updates, verification records, and manual PTY UAT.

### Phase 4: Config and Prompt Personalization

**Goal:** Users can personalize DrunkCodex behavior persistently or per session without ambiguity.
**Mode:** mvp
**Depends on:** Phase 3
**Requirements:** SIL-03, PROM-05, PROM-06, PROM-07, CONF-01, CONF-02, CONF-03, CONF-04, CONF-05
**Success Criteria** (what must be TRUE):

  1. User can place settings in the documented config file path and have them loaded as defaults.
  2. User can override config values for a single run with CLI flags, using a documented precedence order.
  3. User receives actionable validation errors for invalid config before Codex launches.
  4. User can inspect the resolved effective configuration without launching Codex.
  5. User can select a built-in prompt pack, configure custom prompt text, or provide custom prompts through a CLI flag or prompts file for one run.

**Plans:** 4/4 plans complete

**Wave 1**

- [x] 04-01-PLAN.md - Supply-chain-gated config resolver foundation.

**Wave 2** *(blocked on Wave 1 completion)*

- [x] 04-02-PLAN.md - Effective-config inspection and scalar one-run overrides.

**Wave 3** *(blocked on Wave 2 completion)*

- [x] 04-03-PLAN.md - Prompt pack, custom prompt, inline prompt, and prompt-file personalization.

**Wave 4** *(blocked on Wave 3 completion)*

- [x] 04-04-PLAN.md - Runtime safety integration, README updates, and Phase 4 verification records.

### Phase 5: Packaging, Trust, and Release Polish

**Goal:** Users can trust, install, and understand the v1 release without credential or safety confusion.
**Mode:** mvp
**Depends on:** Phase 4
**Requirements:** PKG-01, PKG-02, PKG-03, PKG-04
**Success Criteria** (what must be TRUE):

  1. User can build or use release-ready artifacts that install a `drunkcodex` command-line binary.
  2. User can follow README install instructions, `drunkcodex codex ...` examples, config examples, and common flag examples to run DrunkCodex.
  3. User can read a clear responsible consumption note that frames the drinking-game theme as optional and user-controlled.
  4. User understands from the README that DrunkCodex wraps an existing Codex command and does not ask users to paste OpenAI credentials.

**Plans:** 3/3 plans complete

**Wave 1**

- [x] 05-01-PLAN.md - Trust-gated cargo-dist release workflow, package metadata, license, and artifact-name proof.

**Wave 2** *(blocked on Wave 1 completion)*

- [x] 05-02-PLAN.md - README release install, checksum, credential, platform, and responsible-consumption documentation with regression tests.

**Wave 3** *(blocked on Wave 2 completion)*

- [x] 05-03-PLAN.md - Linux/macOS artifact validation, final platform claims, UAT, and verification records.

## Progress

**Execution Order:**
Phases execute in numeric order: 1 -> 2 -> 3 -> 4 -> 5

| Phase | Plans Complete | Status | Completed |
|-------|----------------|--------|-----------|
| 1. Transparent Wrapper Core | 3/3 | Complete    | 2026-06-17 |
| 2. PTY Relay and Silence State Machine | 3/3 | Complete    | 2026-07-01 |
| 3. Conservative Prompt Rendering | 3/3 | Complete    | 2026-06-19 |
| 4. Config and Prompt Personalization | 4/4 | Complete    | 2026-06-21 |
| 5. Packaging, Trust, and Release Polish | 3/3 | Complete    | 2026-07-01 |

## Coverage

| Phase | Requirements |
|-------|--------------|
| 1. Transparent Wrapper Core | CLI-01, CLI-02, CLI-03, CLI-04, CLI-05, WRAP-03, WRAP-04, WRAP-05 |
| 2. PTY Relay and Silence State Machine | WRAP-01, WRAP-02, TERM-01, TERM-02, TERM-03, SIL-01, SIL-02, SIL-04 |
| 3. Conservative Prompt Rendering | TERM-04, SIL-05, SIL-06, PROM-01, PROM-02, PROM-03, PROM-04, PROM-08, PROM-09 |
| 4. Config and Prompt Personalization | SIL-03, PROM-05, PROM-06, PROM-07, CONF-01, CONF-02, CONF-03, CONF-04, CONF-05 |
| 5. Packaging, Trust, and Release Polish | PKG-01, PKG-02, PKG-03, PKG-04 |

**v1 coverage:** 38/38 requirements mapped. No orphaned requirements. No duplicate mappings.
