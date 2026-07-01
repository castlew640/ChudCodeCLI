# Phase 4: Config and Prompt Personalization - Context

**Gathered:** 2026-06-20
**Status:** Ready for planning

<domain>
## Phase Boundary

This phase turns Phase 3's hard-coded prompt controls into configurable behavior. It covers loading a documented user config file, applying one-run CLI overrides, validating config before launch, inspecting the resolved effective configuration, selecting local built-in prompt packs, and supplying custom prompts through config, inline CLI flags, or a prompt file.

Phase 4 must preserve the Phase 3 terminal safety boundary: prompt bytes are still written only through DrunkCodex parent-terminal output in interactive PTY mode, fallback/non-TTY sessions still avoid prompt rendering, and personalization must not parse or rewrite Codex output.

</domain>

<decisions>
## Implementation Decisions

### Config File Contract

- **D-01:** Use a grouped TOML config shape rather than only flat top-level keys. The exact table and field names are planner discretion, but expected groups should map naturally to silence behavior, prompt behavior, and terminal/color settings.
- **D-02:** Support both human duration strings and seconds-style numeric configuration where practical. The planner should keep this small and unambiguous, with actionable validation errors for unsupported formats.
- **D-03:** Store the persistent config at the platform config location resolved with `directories::ProjectDirs`, using a documented `drunkcodex.toml` filename.
- **D-04:** Phase 4 should not add an install-time config screen or setup wizard. It should focus on loading, validation, effective-config inspection, and documentation for manually editing the config file.

### Override and Inspect UX

- **D-05:** Add an explicit effective-config inspection path, such as `--show-config`, that prints resolved values and exits without launching Codex.
- **D-06:** Keep `--dry-run` launch-focused, but allow it to include enough resolved prompt/config detail to remain useful for troubleshooting.
- **D-07:** `--show-config` should print resolved values only by default. Do not include per-setting source attribution in the default output.
- **D-08:** Apply configuration precedence in this order: built-in defaults -> config file -> environment variables -> CLI flags.
- **D-09:** The exact breadth of one-run CLI overrides is planner discretion. Keep CLI help readable while covering the Phase 4 user-facing controls required by the roadmap.

### Prompt Personalization Model

- **D-10:** Ship a few small named local prompt packs in Phase 4, such as `classic`, `hydration`, and `focus`. Prompt packs are local built-ins, not remote downloads or marketplace content.
- **D-11:** Custom prompt behavior should be configurable: users can either replace the selected pack with custom prompts or append custom prompts to the selected pack.
- **D-12:** Support both repeatable inline prompt flags for quick one-run prompts and a prompt-file flag for reusable one-run catalogs.
- **D-13:** Prompt files should use plain text: one prompt per non-empty line.
- **D-14:** Continue deterministic prompt rotation. Personalization changes the catalog; it does not require random selection.

### Invalid Input Behavior

- **D-15:** Invalid scalar config values, such as bad intervals, counts, colors, prompt pack names, or append/replace modes, should fail before launching Codex with actionable errors.
- **D-16:** Unknown config keys should warn and continue. This keeps the v1 config tolerant of harmless future keys without hiding broken values.
- **D-17:** Missing or unreadable prompt files should warn and fall back to the selected prompt pack, even when this means personalization is skipped for that run.
- **D-18:** If the final prompt catalog is empty after applying pack/custom/append settings, warn and use the default pack.
- **D-19:** Warnings should be concise one-line messages written to stderr before launching Codex.

### the agent's Discretion

- The planner may choose exact grouped TOML table names, exact field names, and whether duration support uses paired fields, typed values, or a minimal parser, provided D-01 and D-02 remain true.
- The planner may choose the precise CLI override set and final flag names where not already implied, provided `--show-config` exists and CLI help stays readable.
- The planner may choose the exact built-in pack copy, but pack names and prompt language should avoid making the system permanently alcohol-only.
- The planner should decide how much config source detail to expose in non-default or test-only paths, if any. Default `--show-config` remains values-only.

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Phase Scope

- `.planning/ROADMAP.md` - Phase 4 goal, success criteria, and required behavior for config/prompt personalization.
- `.planning/REQUIREMENTS.md` - Phase 4 requirement IDs: `SIL-03`, `PROM-05`, `PROM-06`, `PROM-07`, `CONF-01`, `CONF-02`, `CONF-03`, `CONF-04`, and `CONF-05`.
- `.planning/PROJECT.md` - Product intent, terminal-first constraints, key decisions, and out-of-scope boundaries.
- `.planning/STATE.md` - Current project state and recent decisions from completed phases.

### Prior Phase Context

- `.planning/phases/03-conservative-prompt-rendering/03-CONTEXT.md` - Prompt rendering, repeat cadence, deterministic rotation, `--off`, `--no-color`, and parent-terminal-only boundaries.
- `.planning/phases/02-pty-relay-and-silence-state-machine/02-CONTEXT.md` - PTY/fallback routing, silence tracking lifecycle, output-activity reset rules, and non-TTY behavior.
- `.planning/phases/01-transparent-wrapper-core/01-CONTEXT.md` - Wrapper launch contract, argv forwarding, dry-run diagnostics, and lifecycle behavior.

### Research and Stack

- `.planning/research/STACK.md` - Recommended `serde`, `toml`, and `directories` stack; config layering order; deterministic prompt rotation preference.
- `.planning/research/ARCHITECTURE.md` - Architecture guidance for keeping the wrapper, terminal relay, prompt rendering, and config concerns separated.
- `.planning/research/FEATURES.md` - Expected config, prompt, and CLI behavior for the v1 feature surface.
- `.planning/research/PITFALLS.md` - Risks around terminal corruption, prompt spam, alcohol-theme framing, and cross-platform behavior.

### Existing Source

- `Cargo.toml` - Current dependency set; Phase 4 likely adds config-related crates such as `serde`, `toml`, and `directories`.
- `src/cli.rs` - Current clap parser, `--dry-run`, `--off`, `--no-color`, `--max-prompts`, and dry-run rendering integration points.
- `src/prompt.rs` - Current static built-in prompts, `PromptConfig`, deterministic `PromptCatalog`, `PromptTracker`, color resolution, and prompt rendering helpers.
- `src/runner.rs` - Current path that passes `PromptConfig` into PTY relay and disables prompt rendering for fallback sessions.
- `src/terminal.rs` - Parent-terminal prompt writer, serialized prompt/child output, and PTY-only prompt thread.
- `README.md` - Current Phase 3 docs and Phase 4 limitation text to replace with active config/personalization behavior.
- `tests/cli.rs` - Current help, dry-run, README, prompt flag, and parser coverage.
- `tests/prompt.rs` - Current prompt cadence, catalog, cap, and rendering tests to extend for personalized catalogs.

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets

- `src/cli.rs` already normalizes the wrapped command tail and constructs `PromptConfig`; Phase 4 can layer loaded config before constructing the final resolved launch and prompt settings.
- `render_dry_run` already prints launch and prompt settings; it can remain launch-focused while sharing resolved-config formatting with a new config inspection path.
- `src/prompt.rs` already centralizes built-in prompt copy, deterministic catalog lookup, `PromptConfig`, prompt caps, and prompt color; it is the natural place to introduce named packs and runtime-owned prompt catalogs.
- `src/runner.rs` already ensures fallback sessions do not receive prompt renderer config; Phase 4 should preserve that behavior after config loading.
- `src/terminal.rs` already serializes prompt writes with child output through `ParentTerminalWriter`; Phase 4 should not change the output boundary.
- Existing tests cover parser behavior, prompt disabling, max prompts, color, deterministic rotation, and README claims; these are good anchors for Phase 4 regression coverage.

### Established Patterns

- Keep the runtime synchronous and small. No async runtime is needed for config loading or prompt catalog resolution.
- Favor typed structs and deterministic behavior over ad hoc string handling.
- Validate wrapper-owned inputs before launching Codex whenever a bad value would change runtime behavior.
- Keep help/docs honest about implemented behavior only; previous phases repeatedly avoided documenting future features as active.
- Preserve the explicit wrapper invocation path: `drunkcodex codex ...` and `drunkcodex -- codex ...`.

### Integration Points

- CLI parsing should produce raw CLI override intent separately from resolved config so precedence remains testable.
- Config loading should happen before child launch and before `--show-config`, `--dry-run`, or validation exits.
- Prompt catalog resolution should feed the existing `PromptTracker` without changing silence tracking semantics.
- README and help should document config path, precedence, examples, prompt packs, custom prompt file format, warning/error behavior, and effective-config inspection.

</code_context>

<specifics>
## Specific Ideas

- Built-in local packs should include names like `classic`, `hydration`, and `focus`.
- Prompt files should be plain text with one prompt per non-empty line.
- Default inspection output should be values-only rather than a source-attribution table.
- Future theme flexibility matters: Phase 4 names and structures should not hard-code the whole system around alcohol, even though broader non-drinking or alternate-vice themes are deferred.

</specifics>

<deferred>
## Deferred Ideas

- Install-time config screen or setup flow where users can select or adjust config after install belongs to Phase 5 packaging/install UX unless later reintroduced as an explicit command.
- Broader non-drinking themes, alternate vices, healthy break modes, and expanded mood/theme systems are V2 scope. Phase 4 should keep the data model open enough that those options are not awkward later.

</deferred>

---

*Phase: 4-Config and Prompt Personalization*
*Context gathered: 2026-06-20*
