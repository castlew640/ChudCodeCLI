# Requirements: DrunkCodex

**Defined:** 2026-06-16
**Core Value:** When Codex goes quiet, DrunkCodex makes the wait feel playful without getting in the way of the coding session.

## v1 Requirements

Requirements for the initial release. This is the polished v1 scope: reliable wrapper behavior, silence-triggered prompts, personalization, disable controls, debug visibility, and install/docs.

### CLI

- [x] **CLI-01**: User can install and run a `drunkcodex` command from the shell.
- [x] **CLI-02**: User can run `drunkcodex --help` and see the wrapper command, key flags, config path, and examples.
- [x] **CLI-03**: User can run `drunkcodex --version` and see the installed version.
- [x] **CLI-04**: User can run `drunkcodex codex ...` and have all arguments after `codex` forwarded to the Codex command.
- [x] **CLI-05**: User receives an actionable non-zero error when the Codex command cannot be resolved or launched.

### Wrapper

- [ ] **WRAP-01**: User input is forwarded to Codex during an interactive wrapped session.
- [ ] **WRAP-02**: Codex terminal output is relayed without rewriting or buffering complete sessions before display.
- [x] **WRAP-03**: DrunkCodex exits with the Codex child process exit code when Codex exits normally.
- [x] **WRAP-04**: DrunkCodex forwards interrupt/termination intent so Ctrl-C does not leave an orphaned Codex process.
- [x] **WRAP-05**: DrunkCodex preserves the current working directory and inherited environment for the wrapped Codex command.

### Terminal

- [ ] **TERM-01**: Codex runs in a terminal-compatible session for normal interactive use.
- [ ] **TERM-02**: DrunkCodex handles terminal resize events without breaking the wrapped Codex display.
- [ ] **TERM-03**: DrunkCodex disables or downgrades prompt rendering when stdout/stderr is redirected or not attached to a TTY.
- [x] **TERM-04**: User can disable ANSI styling with `--no-color` and DrunkCodex respects `NO_COLOR`.

### Silence

- [ ] **SIL-01**: DrunkCodex detects silence based on observable Codex output activity.
- [ ] **SIL-02**: Output on either stdout-like or stderr-like child streams resets the silence timer.
- [x] **SIL-03**: User can configure the first silence interval through config and override it for one run with a CLI flag.
- [ ] **SIL-04**: Silence timers stop when Codex exits or launch fails, so prompts do not appear after the child process is closed.
- [x] **SIL-05**: DrunkCodex can repeat prompts during continued silence using a controlled cadence.
- [x] **SIL-06**: User can set a max prompt count for a session to prevent endless prompt spam.

### Prompts

- [x] **PROM-01**: User sees a short terminal prompt during qualifying silence, such as a "take a sip" style message.
- [x] **PROM-02**: DrunkCodex prompt text is never written into Codex stdin or into the child process PTY stream.
- [x] **PROM-03**: Prompt rendering does not corrupt resumed Codex output or leave visible stale prompt fragments.
- [x] **PROM-04**: Built-in prompt copy is funny, low-pressure, and usable immediately after install.
- [x] **PROM-05**: User can choose a built-in prompt pack for a session.
- [x] **PROM-06**: User can provide custom prompt text through config.
- [x] **PROM-07**: User can provide custom prompts for a single run through a CLI flag or prompts file.
- [x] **PROM-08**: Prompt selection varies across repeated prompts without immediately repeating the same line.
- [x] **PROM-09**: User can disable prompts for one run with `--off` or an equivalent flag.

### Config

- [x] **CONF-01**: DrunkCodex loads defaults from a documented user config file path.
- [x] **CONF-02**: DrunkCodex applies a documented precedence order where CLI flags override config file values.
- [x] **CONF-03**: DrunkCodex validates config values before launching Codex and exits with actionable errors for invalid config.
- [x] **CONF-04**: User can inspect the resolved effective configuration without launching Codex.
- [x] **CONF-05**: User can configure prompt interval, repeat behavior, max prompts, color mode, prompt pack, and custom prompt list.

### Packaging

- [x] **PKG-01**: The repository includes a release-ready build for an installable command-line binary.
- [x] **PKG-02**: The README shows install instructions, `drunkcodex codex ...` examples, config examples, and common flags.
- [x] **PKG-03**: The README includes a clear responsible consumption note that frames the drinking-game theme as optional and user-controlled.
- [x] **PKG-04**: The README states that DrunkCodex wraps an existing Codex command and does not need users to paste OpenAI credentials.

## v2 Requirements

Deferred to future releases. Tracked but not in the current roadmap.

### Integrations

- **INT-01**: User can trigger prompts from Codex token usage if Codex exposes a reliable live token signal.
- **INT-02**: User can trigger prompts from stable Codex or GSD agent-dispatch events.
- **INT-03**: User can receive desktop notifications instead of terminal prompts.
- **INT-04**: User can use DrunkCodex from a VS Code extension or editor integration.
- **INT-05**: User can attach DrunkCodex to an already-running Codex session.

### Experience

- **EXP-01**: User can choose from a broader set of mood packs, including non-alcoholic packs.
- **EXP-02**: User can choose advanced escalation modes beyond the v1 repeated-prompt cadence.
- **EXP-03**: User can opt into richer single-line overlay rendering after newline/status prompts are proven reliable.
- **EXP-04**: User can share or import prompt packs from a trusted local or remote source.

## Out of Scope

Explicitly excluded. Documented to prevent scope creep.

| Feature | Reason |
|---------|--------|
| Runtime-enforced drinking limits | v1 keeps the app behavior configurable and uses README guidance for responsible consumption. |
| Token-usage-based v1 triggers | Live token usage is not a stable observable wrapper signal for v1. |
| Desktop popups or OS notifications | Terminal overlay/status prompts are the chosen first surface. |
| VS Code integration | Adds a separate product surface before the CLI wrapper is validated. |
| Attach-to-existing-session mode | Launch wrapping is simpler and more reliable for v1. |
| Semantic parsing or rewriting of Codex output | Fragile against Codex changes and risks corrupting terminal output. |
| Prompt marketplace or remote prompt downloads | Adds trust, moderation, and network scope before the local tool is proven. |
| Telemetry by default | A wrapper around coding sessions should not collect data unexpectedly. |
| Shell alias mutation that changes `codex` globally | Explicit `drunkcodex codex ...` usage avoids surprising shell changes. |

## Traceability

Which phases cover which requirements. Updated during roadmap creation.

| Requirement | Phase | Status |
|-------------|-------|--------|
| CLI-01 | Phase 1 | Complete |
| CLI-02 | Phase 1 | Complete |
| CLI-03 | Phase 1 | Complete |
| CLI-04 | Phase 1 | Complete |
| CLI-05 | Phase 1 | Complete |
| WRAP-01 | Phase 2 | Verified |
| WRAP-02 | Phase 2 | Verified |
| WRAP-03 | Phase 1 | Complete |
| WRAP-04 | Phase 1 | Complete |
| WRAP-05 | Phase 1 | Complete |
| TERM-01 | Phase 2 | Verified |
| TERM-02 | Phase 2 | Verified |
| TERM-03 | Phase 2 | Verified |
| TERM-04 | Phase 3 | Complete |
| SIL-01 | Phase 2 | Verified |
| SIL-02 | Phase 2 | Verified |
| SIL-03 | Phase 4 | Complete |
| SIL-04 | Phase 2 | Verified |
| SIL-05 | Phase 3 | Complete |
| SIL-06 | Phase 3 | Complete |
| PROM-01 | Phase 3 | Complete |
| PROM-02 | Phase 3 | Complete |
| PROM-03 | Phase 3 | Complete |
| PROM-04 | Phase 3 | Complete |
| PROM-05 | Phase 4 | Complete |
| PROM-06 | Phase 4 | Complete |
| PROM-07 | Phase 4 | Complete |
| PROM-08 | Phase 3 | Complete |
| PROM-09 | Phase 3 | Complete |
| CONF-01 | Phase 4 | Complete |
| CONF-02 | Phase 4 | Complete |
| CONF-03 | Phase 4 | Complete |
| CONF-04 | Phase 4 | Complete |
| CONF-05 | Phase 4 | Complete |
| PKG-01 | Phase 5 | Complete |
| PKG-02 | Phase 5 | Complete |
| PKG-03 | Phase 5 | Complete |
| PKG-04 | Phase 5 | Complete |

**Coverage:**

- v1 requirements: 38 total
- Mapped to phases: 38
- Unmapped: 0
- Duplicate mappings: 0

---
*Requirements defined: 2026-06-16*
*Last updated: 2026-06-17 after Phase 1 transition*
