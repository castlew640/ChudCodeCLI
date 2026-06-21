# Phase 4: Config and Prompt Personalization - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md - this log preserves the alternatives considered.

**Date:** 2026-06-20
**Phase:** 4-Config and Prompt Personalization
**Areas discussed:** Config file contract, Override and inspect UX, Prompt personalization model, Invalid input behavior

---

## Config File Contract

| Question | Option | Description | Selected |
|---|---|---|---|
| TOML shape | Flat keys | Simple top-level keys like `quiet_after`, `max_prompts`, `color`, `prompt_pack`, and `prompts`. | |
| TOML shape | Grouped tables | Sections like `[silence]`, `[prompts]`, and `[terminal]`. | yes |
| TOML shape | You decide | Planner chooses the smallest maintainable shape. | |
| Duration values | Human strings | `quiet_after = "30s"` and maybe `"2m"`. | |
| Duration values | Seconds integers | `quiet_after_seconds = 30`. | |
| Duration values | Support both | Friendlier, with more validation surface. | yes |
| Config path | Platform config dir | Use `directories::ProjectDirs` and document `drunkcodex.toml`. | yes |
| Config path | Repo/current-dir config | Look for `./drunkcodex.toml`. | |
| Config path | Explicit path only | Require a flag like `--config path`. | |
| Config creation | Manual init command | Add a command like `drunkcodex config init`. | |
| Config creation | Document manual editing only | Show the path and example TOML. | |
| Config creation | Defer setup screen | Keep Phase 4 to loading, validation, inspection, and docs. | yes |

**User's choice:** grouped TOML tables; support both human duration strings and seconds-style numeric config where practical; platform config dir; defer install-time setup/config screen.

**Notes:** User raised an install-time config screen where users could choose or adjust their config after install. This was treated as Phase 5 packaging/install UX, not Phase 4.

---

## Override and Inspect UX

| Question | Option | Description | Selected |
|---|---|---|---|
| Effective config inspection | Dedicated flag | `drunkcodex --show-config codex` prints resolved config and exits. | |
| Effective config inspection | Dry-run includes it | `--dry-run` always includes effective config details. | |
| Effective config inspection | Both | Keep `--dry-run` launch-focused; add explicit `--show-config`. | yes |
| Source detail | Values only | Print resolved settings only. | yes |
| Source detail | Values plus source | Show built-in/config/env/CLI source per setting. | |
| Source detail | Verbose on request | Values by default, sources under `--verbose`. | |
| CLI override breadth | All user-facing settings | Override every setting from the CLI. | |
| CLI override breadth | Core controls only | Override quiet interval, max prompts, color, prompt pack, and off switch. | |
| CLI override breadth | You decide | Planner chooses based on help readability. | yes |
| Precedence | Built-ins -> config -> env -> CLI | CLI flags are strongest. | yes |
| Precedence | Built-ins -> env -> config -> CLI | Config can override env defaults. | |
| Precedence | No env config except `NO_COLOR` | Simpler v1. | |

**User's choice:** support both `--dry-run` and explicit `--show-config`; default inspection prints values only; planner chooses CLI override breadth; precedence is built-ins -> config -> env -> CLI.

**Notes:** User emphasized future config should allow other vices or healthy things, not just drinking. This was deferred to V2 while preserving model flexibility now.

---

## Prompt Personalization Model

| Question | Option | Description | Selected |
|---|---|---|---|
| Built-in packs | Small named packs | Ship local packs like `classic`, `hydration`, and `focus`. | yes |
| Built-in packs | Only one built-in pack | Keep current prompts and focus on custom prompts. | |
| Built-in packs | Pack plumbing now, extra packs later | Implement model and `classic`, defer more content. | |
| Custom behavior | Replace pack | Custom prompts become the full catalog. | |
| Custom behavior | Append to pack | Custom prompts are added after the selected built-in pack. | |
| Custom behavior | Configurable mode | Support replace vs append. | yes |
| One-run prompts | Repeatable inline flag | `--prompt "text"` can appear multiple times. | |
| One-run prompts | Prompt file flag | `--prompts-file path`. | |
| One-run prompts | Both | Inline prompts and prompt files. | yes |
| Prompt file format | Plain text lines | One prompt per non-empty line. | yes |
| Prompt file format | TOML list | Same syntax as config. | |
| Prompt file format | Support both by extension | `.txt` line format and `.toml` list format. | |

**User's choice:** ship small named local packs; make custom prompt replace/append behavior configurable; support inline prompts and prompt files; prompt files are plain text one-prompt-per-line.

**Notes:** Prompt packs are local built-ins for v1. Remote packs, marketplaces, broader themes, and advanced mood systems remain outside this phase.

---

## Invalid Input Behavior

| Question | Option | Description | Selected |
|---|---|---|---|
| Config validation | Fail before launch | Print actionable errors and do not start Codex. | |
| Config validation | Warn and use defaults | Continue when possible. | |
| Config validation | Strict invalid values, lenient unknown keys | Invalid values fail; unknown keys warn/continue. | yes |
| Prompt file missing | Fail before launch | Error with the path. | |
| Prompt file missing | Warn and fall back to selected pack | Keep Codex launching. | yes |
| Prompt file missing | Fail only for CLI file, warn for config file | Stricter for one-run flags. | |
| Empty final catalog | Fail before launch | Treat no prompts as broken config. | |
| Empty final catalog | Warn and use default pack | Keep the session working. | yes |
| Empty final catalog | Disable prompts for the run | Treat empty as intentional silence. | |
| Warning output | Print concise warnings to stderr | One line per issue before launch. | yes |
| Warning output | Print warnings only in `--show-config` | Quieter normal launches. | |
| Warning output | Warn once per config issue | Track state to avoid repeated warnings. | |

**User's choice:** invalid values fail before launch while unknown keys warn; missing prompt files warn and fall back to the selected pack; empty final catalog warns and uses the default pack; warnings are concise one-line stderr messages.

**Notes:** The initial preference to warn/use defaults for invalid config was adjusted because Phase 4 requirement `CONF-03` locks actionable validation errors before launch. The final boundary keeps invalid scalar values strict and harmless unknown keys lenient.

---

## the agent's Discretion

- Exact grouped TOML table and field names.
- Exact implementation shape for supporting both human duration strings and numeric seconds.
- Exact breadth of one-run CLI overrides, with help readability as a constraint.
- Exact built-in pack copy and final flag names where not already implied by discussion.
- Strict invalid-values/lenient-unknown-keys boundary and empty-catalog fallback were chosen by the agent after user delegated the choice.

## Deferred Ideas

- Install-time config screen after install where users can select or adjust config.
- V2 prompt themes that support non-drinking options, other vices, healthy breaks, or broader mood systems.
