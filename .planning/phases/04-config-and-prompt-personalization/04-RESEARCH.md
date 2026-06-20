# Phase 04: config-and-prompt-personalization - Research

**Researched:** 2026-06-20
**Domain:** Rust CLI configuration loading and prompt catalog personalization
**Confidence:** MEDIUM - API guidance is cited from official docs and repo integration points are verified, but `cargo` is unavailable in this environment and the package-legitimacy seam returned `SUS` for new crates. [VERIFIED: environment audit] [VERIFIED: gsd-tools package-legitimacy check]

<user_constraints>
## User Constraints (from CONTEXT.md)

The following constraints are copied verbatim from `.planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md`. [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md]

### Locked Decisions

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

### Deferred Ideas (OUT OF SCOPE)

- Install-time config screen or setup flow where users can select or adjust config after install belongs to Phase 5 packaging/install UX unless later reintroduced as an explicit command.
- Broader non-drinking themes, alternate vices, healthy break modes, and expanded mood/theme systems are V2 scope. Phase 4 should keep the data model open enough that those options are not awkward later.
</user_constraints>

## Project Constraints (from AGENTS.md)

- DrunkCodex is a terminal-first CLI wrapper; Phase 4 must not introduce desktop UI, editor UI, or a setup wizard. [VERIFIED: AGENTS.md]
- Triggering remains observable silence timing; Phase 4 must not depend on live token usage or private Codex internals. [VERIFIED: AGENTS.md]
- Prompt behavior must remain non-disruptive and must not corrupt Codex output or terminal readability. [VERIFIED: AGENTS.md]
- Persistent config plus CLI overrides are required v1 behavior. [VERIFIED: AGENTS.md]
- Built-in prompt tone should be funny and configurable, and user-supplied prompts must be supported without making the product permanently alcohol-only. [VERIFIED: AGENTS.md] [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md]
- README must include a responsible consumption note because v1 does not enforce runtime limits. [VERIFIED: AGENTS.md]
- Use the established Rust stack and existing module style; do not introduce a full TUI, async runtime, YAML config, token-internal trigger, shell-script wrapper, or prompt marketplace for Phase 4. [VERIFIED: AGENTS.md] [VERIFIED: .planning/research/STACK.md]
- Follow the GSD workflow; this research file is written as the active Phase 4 planning artifact. [VERIFIED: AGENTS.md]

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| SIL-03 | User can configure the first silence interval through config and override it for one run with a CLI flag. [VERIFIED: .planning/REQUIREMENTS.md] | Add `silence.quiet_after` to typed config, parse duration strings or numeric seconds, and pass resolved `SilenceConfig` plus prompt timing into `runner.rs`. [VERIFIED: src/silence.rs] [VERIFIED: src/runner.rs] |
| PROM-05 | User can choose a built-in prompt pack for a session. [VERIFIED: .planning/REQUIREMENTS.md] | Add local packs `classic`, `hydration`, and `focus`; validate pack names before launch. [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md] |
| PROM-06 | User can provide custom prompt text through config. [VERIFIED: .planning/REQUIREMENTS.md] | Add `[prompts].custom = [...]` and a replace/append mode, then feed an owned catalog into `PromptTracker`. [VERIFIED: src/prompt.rs] |
| PROM-07 | User can provide custom prompts for a single run through a CLI flag or prompts file. [VERIFIED: .planning/REQUIREMENTS.md] | Add repeatable `--prompt` and `--prompts-file <PATH>` CLI overrides; prompt files are one non-empty prompt per line. [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md] [CITED: https://docs.rs/clap/latest/clap/enum.ArgAction.html] |
| CONF-01 | DrunkCodex loads defaults from a documented user config file path. [VERIFIED: .planning/REQUIREMENTS.md] | Use `directories::ProjectDirs::from(...).config_dir().join("drunkcodex.toml")`; document the path. [CITED: https://docs.rs/directories/latest/directories/struct.ProjectDirs.html] |
| CONF-02 | DrunkCodex applies a documented precedence order where CLI flags override config file values. [VERIFIED: .planning/REQUIREMENTS.md] | Implement resolver order: defaults -> config file -> env vars -> CLI flags. [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md] |
| CONF-03 | DrunkCodex validates config values before launching Codex and exits with actionable errors for invalid config. [VERIFIED: .planning/REQUIREMENTS.md] | Resolve and validate config in `main.rs` before signal handler install and before `run_child_with_signal_cleanup`. [VERIFIED: src/main.rs] |
| CONF-04 | User can inspect the resolved effective configuration without launching Codex. [VERIFIED: .planning/REQUIREMENTS.md] | Add `--show-config`; make command optional when this flag is present and print values-only effective config. [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md] [CITED: https://docs.rs/clap/latest/clap/struct.Arg.html] |
| CONF-05 | User can configure prompt interval, repeat behavior, max prompts, color mode, prompt pack, and custom prompt list. [VERIFIED: .planning/REQUIREMENTS.md] | Extend `PromptConfig` from interval/max/color to include first/repeat timing and an owned prompt catalog. [VERIFIED: src/prompt.rs] |
</phase_requirements>

## Summary

Phase 4 should add one new resolver module, `src/config.rs`, that owns config path discovery, TOML parsing, unknown-key warnings, environment overrides, CLI override merging, validation, and effective-config rendering. [VERIFIED: src/cli.rs] [VERIFIED: src/main.rs] `src/cli.rs` should parse raw override intent instead of constructing the final `PromptConfig`, because final values depend on the locked precedence order defaults -> config file -> env vars -> CLI flags. [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md]

Prompt personalization should be implemented by changing `src/prompt.rs` from a static `&'static str` catalog to an owned deterministic catalog, while leaving `src/terminal.rs` responsible only for serialized parent-terminal writes. [VERIFIED: src/prompt.rs] [VERIFIED: src/terminal.rs] This preserves the Phase 2/3 boundary: fallback/non-TTY launches still avoid prompt rendering, prompt bytes still never enter Codex stdin or the child PTY stream, and Codex output is not parsed or rewritten. [VERIFIED: .planning/phases/02-pty-relay-and-silence-state-machine/02-CONTEXT.md] [VERIFIED: .planning/phases/03-conservative-prompt-rendering/03-VERIFICATION.md]

**Primary recommendation:** Implement a typed `ResolvedConfig` pipeline first, then wire prompt-pack/custom-catalog ownership into `PromptTracker`, then update runner/docs/tests around the unchanged PTY safety boundary. [VERIFIED: codebase grep]

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|--------------|----------------|-----------|
| Config path discovery | CLI Entrypoint / Config Loader | OS filesystem | `directories::ProjectDirs` owns platform-correct config paths; runner and terminal code should not know config locations. [CITED: https://docs.rs/directories/latest/directories/struct.ProjectDirs.html] |
| TOML parsing and validation | Config Loader | CLI Entrypoint | Config values must be validated before launch, and `main.rs` currently decides dry-run vs launch. [VERIFIED: src/main.rs] |
| Env and CLI override precedence | Config Loader | CLI parser | `src/cli.rs` should expose raw override values; the resolver should merge them in the locked precedence order. [VERIFIED: src/cli.rs] [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md] |
| Prompt pack and custom catalog resolution | Prompt Catalog | Config Loader | `prompt.rs` already owns prompt rotation and rendering text; config should select catalog inputs, not render terminal bytes. [VERIFIED: src/prompt.rs] |
| Prompt rendering | Parent terminal writer | PTY relay | `ParentTerminalWriter` serializes prompt and child bytes; Phase 4 must not move prompt output into config or runner. [VERIFIED: src/terminal.rs] |
| Child process launch | Runner / PTY relay | Config Loader | Runner should consume resolved runtime structs and preserve the child lifecycle, cwd/env, PTY/fallback routing, and exit status. [VERIFIED: src/runner.rs] |
| Docs and effective-config display | CLI Entrypoint | Config Loader | `--show-config` and `--dry-run` are CLI-visible inspection paths, but both should format the same resolved values. [VERIFIED: src/cli.rs] |

## Standard Stack

### Core

| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| `serde` [WARNING: flagged as suspicious - verify before using.] | 1.0.228 docs current; publish date unavailable in this runtime. [CITED: https://docs.rs/serde/latest/serde/derive.Deserialize.html] | Derive `Deserialize` for typed grouped config structs. [CITED: https://serde.rs/field-attrs.html] | Serde derives support defaults and optional fields; `serde = { version = "1.0.228", features = ["derive"] }` is needed because derive is feature-gated. [CITED: https://docs.rs/crate/serde/latest/features] |
| `toml` [WARNING: flagged as suspicious - verify before using.] | 1.1.2+spec-1.1.0 docs current; publish date unavailable in this runtime. [CITED: https://docs.rs/toml/latest/toml/fn.from_str.html] | Parse `drunkcodex.toml` into typed structs and inspect `toml::Value` for unknown-key warnings. [CITED: https://docs.rs/toml/latest/toml/enum.Value.html] | Its default features include `parse` and `serde`, and `toml::from_str` deserializes a TOML document into `T: Deserialize`. [CITED: https://docs.rs/crate/toml/latest/features] |
| `directories` [WARNING: flagged as suspicious - verify before using.] | 6.0.0 docs current; publish date unavailable in this runtime. [CITED: https://docs.rs/directories/latest/directories/struct.ProjectDirs.html] | Resolve platform config directory and append `drunkcodex.toml`. [CITED: https://docs.rs/directories/latest/directories/struct.ProjectDirs.html] | `ProjectDirs::from` follows OS standards on Linux, macOS, and Windows; this avoids hand-built path rules. [CITED: https://docs.rs/directories/latest/directories/struct.ProjectDirs.html] |
| Existing `clap` | 4.6.1 in `Cargo.toml`. [VERIFIED: Cargo.toml] | Parse `--show-config`, `--quiet-after`, `--repeat-after`, `--prompt-pack`, repeatable `--prompt`, `--prompts-file`, and color/mode enums. [VERIFIED: src/cli.rs] | `ArgAction::Append` supports repeated values and current code already uses derive parser plus trailing command args. [CITED: https://docs.rs/clap/latest/clap/enum.ArgAction.html] [VERIFIED: src/cli.rs] |

### Supporting

| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| Existing `anyhow` | 1.0.102 in `Cargo.toml`. [VERIFIED: Cargo.toml] | Add context to config file reads, parse errors, and prompt-file warnings/errors. [VERIFIED: src/cli.rs] | Keep app-level errors concise and actionable before launch. [VERIFIED: src/main.rs] |
| Existing `tempfile` | 3.27.0 in `Cargo.toml`. [VERIFIED: Cargo.toml] | Isolate config-path and prompt-file tests. [VERIFIED: tests/runner.rs] | Use for tests that should not touch the developer's real config directory. [VERIFIED: tests/runner.rs] |
| Rust standard library | Existing code uses `std::time::Duration`, `Instant`, filesystem, env, threads. [VERIFIED: src/prompt.rs] [VERIFIED: src/runner.rs] | Duration parser, file reads, env vars, deterministic prompt rotation. [VERIFIED: codebase grep] | Do not add `humantime`, `config`, or async runtime for Phase 4. [VERIFIED: .planning/research/STACK.md] |

### Alternatives Considered

| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| Minimal in-house merge logic | `config` crate | Project stack explicitly recommends in-house merge logic for defaults -> config -> env -> CLI because v1 has a small schema. [VERIFIED: .planning/research/STACK.md] |
| Minimal duration parser | `humantime` or `humantime-serde` | Extra dependency is not needed for an intentionally small grammar of integer seconds plus `ms`/`s`/`m` suffix strings. [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md] |
| Deterministic rotation | `rand` | Context locks deterministic prompt rotation for Phase 4, so RNG is out of scope. [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md] |
| TOML | YAML | Project stack explicitly avoids YAML for v1 config. [VERIFIED: .planning/research/STACK.md] |

**Installation:**

```bash
cargo add serde --features derive
cargo add toml
cargo add directories
```

The planner must insert a human verification checkpoint before running these commands because the package-legitimacy seam returned `SUS` for all three new crates and `cargo` is unavailable here for registry verification. [VERIFIED: gsd-tools package-legitimacy check] [VERIFIED: environment audit]

**Version verification:** Official docs pages verified `serde` 1.0.228, `toml` 1.1.2+spec-1.1.0, and `directories` 6.0.0 on 2026-06-20. [CITED: https://docs.rs/serde/latest/serde/derive.Deserialize.html] [CITED: https://docs.rs/toml/latest/toml/fn.from_str.html] [CITED: https://docs.rs/directories/latest/directories/struct.ProjectDirs.html] `cargo search` and `cargo metadata` could not run because `cargo` is not installed in this environment. [VERIFIED: environment audit]

## Package Legitimacy Audit

> Required because Phase 4 adds external crates directly to `Cargo.toml`. [VERIFIED: Cargo.toml]

| Package | Registry | Age | Downloads | Source Repo | Verdict | Disposition |
|---------|----------|-----|-----------|-------------|---------|-------------|
| `serde` [WARNING: flagged as suspicious - verify before using.] | crates.io | Unknown - seam metadata unavailable. [VERIFIED: gsd-tools package-legitimacy check] | Unknown - seam metadata unavailable. [VERIFIED: gsd-tools package-legitimacy check] | `https://github.com/serde-rs/serde`. [CITED: https://docs.rs/crate/serde/latest/source/Cargo.toml.orig] | SUS | Flagged - planner must add `checkpoint:human-verify` before install. [VERIFIED: gsd-tools package-legitimacy check] |
| `toml` [WARNING: flagged as suspicious - verify before using.] | crates.io | Unknown - seam metadata unavailable. [VERIFIED: gsd-tools package-legitimacy check] | Unknown - seam metadata unavailable. [VERIFIED: gsd-tools package-legitimacy check] | `https://github.com/toml-rs/toml`. [CITED: https://docs.rs/toml/latest/toml/fn.from_str.html] | SUS | Flagged - planner must add `checkpoint:human-verify` before install. [VERIFIED: gsd-tools package-legitimacy check] |
| `directories` [WARNING: flagged as suspicious - verify before using.] | crates.io | Unknown - seam metadata unavailable. [VERIFIED: gsd-tools package-legitimacy check] | Unknown - seam metadata unavailable. [VERIFIED: gsd-tools package-legitimacy check] | `https://github.com/soc/directories-rs`. [CITED: https://docs.rs/crate/directories/latest/source/Cargo.toml.orig] | SUS | Flagged - planner must add `checkpoint:human-verify` before install. [VERIFIED: gsd-tools package-legitimacy check] |

**Packages removed due to [SLOP] verdict:** none. [VERIFIED: gsd-tools package-legitimacy check]
**Packages flagged as suspicious [SUS]:** `serde`, `toml`, `directories`. [VERIFIED: gsd-tools package-legitimacy check]

*Packages discovered from official docs but not returning an `OK` legitimacy verdict are tagged with warnings, and the planner must gate installation behind human verification.* [VERIFIED: gsd-tools package-legitimacy check]

## Architecture Patterns

### System Architecture Diagram

```text
User CLI args / env / optional config file
  -> src/cli.rs parses command tail plus raw override intent
  -> src/config.rs resolves config path with ProjectDirs
     -> missing config: defaults
     -> present config: read TOML
        -> toml::Value unknown-key scan -> one-line warnings
        -> typed FileConfig deserialize -> scalar validation
     -> env overrides -> scalar validation
     -> CLI overrides -> scalar validation
  -> ResolvedConfig
     -> --show-config: print values and exit
     -> --dry-run: print launch plus resolved prompt/config summary and exit
     -> normal launch
        -> runner receives LaunchSpec + SilenceConfig + PromptConfig
        -> terminal chooses PTY or fallback
           -> PTY: PromptSession owns deterministic catalog and parent writer renders prompts
           -> fallback/non-TTY: no prompt config is passed; child output relay remains prompt-free
```

### Recommended Project Structure

```text
src/
+-- cli.rs          # clap parser and raw CLI override structs
+-- config.rs       # ProjectDirs path, TOML/env/CLI merge, validation, warnings, show-config rendering
+-- prompt.rs       # prompt packs, owned catalog, deterministic tracker, render helpers
+-- runner.rs       # launch lifecycle; consumes resolved silence/prompt config
+-- terminal.rs     # PTY relay and serialized parent-terminal writes
+-- silence.rs      # silence interval config and internal activity tracker
tests/
+-- cli.rs          # help, --show-config, dry-run, precedence, README claims
+-- config.rs       # config path injection, TOML parse, unknown key warnings, validation
+-- prompt.rs       # pack/custom catalog resolution and deterministic rotation
+-- terminal.rs     # existing PTY safety regressions
```

### Pattern 1: Typed File Config Plus Separate Resolver

**What:** Deserialize a partial grouped TOML shape into optional structs, then merge into a complete `ResolvedConfig`. [CITED: https://serde.rs/field-attrs.html]

**When to use:** Use for config file and env/CLI layering so missing fields inherit defaults and every final value has exactly one resolved representation. [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md]

**Example:**

```rust
// Source: Serde defaults and toml::from_str docs.
// https://serde.rs/field-attrs.html
// https://docs.rs/toml/latest/toml/fn.from_str.html
#[derive(Debug, Default, serde::Deserialize)]
struct FileConfig {
    silence: Option<FileSilence>,
    prompts: Option<FilePrompts>,
    terminal: Option<FileTerminal>,
}

#[derive(Debug, Default, serde::Deserialize)]
struct FileSilence {
    quiet_after: Option<DurationValue>,
}

#[derive(Debug, Default, serde::Deserialize)]
struct FilePrompts {
    repeat_after: Option<DurationValue>,
    max_prompts: Option<usize>,
    pack: Option<String>,
    mode: Option<PromptMergeMode>,
    custom: Option<Vec<String>>,
    enabled: Option<bool>,
}
```

### Pattern 2: Unknown-Key Warning Before Typed Deserialization

**What:** Parse the config text as `toml::Value`, traverse allowed top-level tables and keys, emit one-line warnings for unknown keys, then deserialize the same text into `FileConfig`. [CITED: https://docs.rs/toml/latest/toml/enum.Value.html]

**When to use:** Use because Serde can error on unknown fields with `deny_unknown_fields`, but Phase 4 requires unknown keys to warn and continue. [CITED: https://serde.rs/container-attrs.html] [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md]

**Example:**

```rust
// Source: toml::Value table inspection and Serde unknown-field behavior.
// https://docs.rs/toml/latest/toml/enum.Value.html
// https://serde.rs/container-attrs.html
fn warn_unknown_keys(value: &toml::Value, warnings: &mut Vec<String>) {
    let allowed = [
        ("silence", &["quiet_after"][..]),
        ("prompts", &["enabled", "repeat_after", "max_prompts", "pack", "mode", "custom"][..]),
        ("terminal", &["color"][..]),
    ];

    let Some(root) = value.as_table() else {
        return;
    };

    for (section, section_value) in root {
        let Some((_, keys)) = allowed.iter().find(|(name, _)| name == section) else {
            warnings.push(format!("warning: unknown config table [{section}] ignored"));
            continue;
        };

        if let Some(table) = section_value.as_table() {
            for key in table.keys() {
                if !keys.contains(&key.as_str()) {
                    warnings.push(format!("warning: unknown config key {section}.{key} ignored"));
                }
            }
        }
    }
}
```

### Pattern 3: Owned Prompt Catalog

**What:** Replace static-only catalog storage with `Vec<String>` or `Arc<[String]>`, and let `PromptEvent` carry an owned `String` or cloneable `Arc<str>`. [VERIFIED: src/prompt.rs]

**When to use:** Required because config, inline flags, and prompt files produce runtime-owned strings. [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md]

**Example:**

```rust
// Source: Existing PromptCatalog rotates by index modulo catalog length.
// src/prompt.rs
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptCatalog {
    prompts: Vec<String>,
}

impl PromptCatalog {
    pub fn prompt_at(&self, index: usize) -> Option<&str> {
        (!self.prompts.is_empty()).then(|| self.prompts[index % self.prompts.len()].as_str())
    }
}
```

### Pattern 4: Values-Only Effective Config Output

**What:** Add a deterministic renderer for `ResolvedConfig` and reuse a short form in `--dry-run`. [VERIFIED: src/cli.rs]

**When to use:** Use for `--show-config` so users can debug config without launching Codex. [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md]

**Example:**

```text
DrunkCodex effective config
config file: /home/alice/.config/drunkcodex/drunkcodex.toml
prompt rendering: on
quiet after: 30s
repeat after: 30s
max prompts: unlimited per quiet stretch
prompt pack: classic
prompt merge mode: replace
effective prompt count: 7
color: auto
launch: not executed (--show-config)
```

### Anti-Patterns to Avoid

- **Building config path by hand:** Use `ProjectDirs::from(...).config_dir()` instead of manual `$HOME/.config` joins because Phase 4 must be cross-platform. [CITED: https://docs.rs/directories/latest/directories/struct.ProjectDirs.html]
- **Using `serde(deny_unknown_fields)`:** That would turn unknown keys into errors, contradicting D-16. [CITED: https://serde.rs/container-attrs.html] [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md]
- **Letting `src/cli.rs` construct final runtime config:** CLI flags are only one precedence layer, and current `parsed_from_cli` resolves `PromptConfig` too early for Phase 4. [VERIFIED: src/cli.rs]
- **Keeping `PromptCatalog` static-only:** Config and prompt files create runtime strings, so `&'static [&'static str]` cannot represent the Phase 4 catalog. [VERIFIED: src/prompt.rs]
- **Writing prompt-file text without validation:** User text can include control bytes; reject or skip prompt strings containing control characters so custom prompts cannot emit terminal control sequences. [VERIFIED: .planning/research/PITFALLS.md]

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| TOML parser | Ad hoc string parser for `drunkcodex.toml` | `toml::from_str` and `toml::Value` [WARNING: flagged as suspicious - verify before using.] | TOML has tables, arrays, strings, integers, and parse errors that are already handled by the crate. [CITED: https://docs.rs/toml/latest/toml/fn.from_str.html] |
| Platform config path | Manual Linux/macOS/Windows path branching | `directories::ProjectDirs` [WARNING: flagged as suspicious - verify before using.] | `ProjectDirs::from` computes OS-standard project config dirs and can return `None` when no valid home exists. [CITED: https://docs.rs/directories/latest/directories/struct.ProjectDirs.html] |
| CLI repeatable prompts | Manual argv scanning after clap | `clap` `Vec<String>` or `ArgAction::Append` | Existing parser already uses clap; Append stores repeated flag values. [VERIFIED: src/cli.rs] [CITED: https://docs.rs/clap/latest/clap/enum.ArgAction.html] |
| Prompt randomization | RNG/shuffle logic | Existing deterministic index rotation | D-14 locks deterministic prompt rotation. [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md] |
| Full config framework | `config` crate or live reload | Small resolver module | Project stack recommends in-house merge logic for this small v1 schema. [VERIFIED: .planning/research/STACK.md] |

**Key insight:** Hand-roll only the narrow Phase 4 policy layer: duration grammar, merge order, prompt-catalog rules, and validation messages. Do not hand-roll TOML syntax, OS config paths, clap parsing, or terminal rendering boundaries. [VERIFIED: .planning/research/STACK.md] [CITED: https://docs.rs/toml/latest/toml/fn.from_str.html] [CITED: https://docs.rs/directories/latest/directories/struct.ProjectDirs.html]

## Common Pitfalls

### Pitfall 1: Config Precedence Becomes Untestable

**What goes wrong:** `--max-prompts`, env vars, and TOML values are resolved in different modules, so users cannot predict which value wins. [VERIFIED: .planning/research/PITFALLS.md]

**Why it happens:** Current `src/cli.rs` constructs `PromptConfig` directly from CLI and `NO_COLOR`, which was correct for Phase 3 but too early for Phase 4. [VERIFIED: src/cli.rs]

**How to avoid:** Add `CliOverrides`, `EnvOverrides`, `FileConfig`, and `ResolvedConfig`; unit-test merge order field by field. [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md]

**Warning signs:** Tests assert parser values but not final resolved values; `--show-config` and `--dry-run` disagree. [VERIFIED: tests/cli.rs]

### Pitfall 2: Prompt Catalog Ownership Breaks Existing Tracker Tests

**What goes wrong:** Existing tests compare `&'static str` prompt values, but custom prompts require owned strings. [VERIFIED: tests/prompt.rs] [VERIFIED: src/prompt.rs]

**Why it happens:** `PromptEvent.prompt` is currently `&'static str` and `PromptCatalog` stores `&'static [&'static str]`. [VERIFIED: src/prompt.rs]

**How to avoid:** Convert catalog storage and events in one slice, then update tests to compare `&str` content rather than static references. [VERIFIED: tests/prompt.rs]

**Warning signs:** Planner tries to add custom prompts only to config without changing `PromptTracker::new`. [VERIFIED: src/prompt.rs]

### Pitfall 3: Prompt Files Accidentally Expand the Terminal Attack Surface

**What goes wrong:** A prompt file line containing ESC, CR, or other control bytes can clear the terminal, spoof output, or break readability. [VERIFIED: .planning/research/PITFALLS.md]

**Why it happens:** `render_prompt_line` currently interpolates prompt text directly into terminal output. [VERIFIED: src/prompt.rs]

**How to avoid:** Trim lines, ignore empty lines, reject or skip control-character lines, cap prompt length, and warn once per skipped line or file. [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md]

**Warning signs:** Tests only cover missing files, not prompt text containing `\x1b` or `\r`. [VERIFIED: tests/prompt.rs]

### Pitfall 4: `--show-config` Still Requires a Wrapped Command

**What goes wrong:** Users cannot inspect config unless they provide `codex`, even though no launch will happen. [VERIFIED: src/cli.rs]

**Why it happens:** `Cli.command` is currently `required = true` with trailing var args. [VERIFIED: src/cli.rs]

**How to avoid:** Make the command required unless neither `--show-config` nor future no-launch diagnostics are present; keep normal launch and dry-run command requirements intact. [CITED: https://docs.rs/clap/latest/clap/struct.Arg.html]

**Warning signs:** `drunkcodex --show-config` fails with "missing command to wrap." [VERIFIED: src/cli.rs]

### Pitfall 5: Fallback Mode Starts Rendering Prompts

**What goes wrong:** Redirected or non-TTY sessions start receiving DrunkCodex prompt text. [VERIFIED: .planning/phases/03-conservative-prompt-rendering/03-VERIFICATION.md]

**Why it happens:** Passing resolved `PromptConfig` too broadly can erase the Phase 3 branch where fallback receives only silence config. [VERIFIED: src/runner.rs]

**How to avoid:** Keep the `TerminalMode::Fallback` branch prompt-free, even when resolved config enables prompts. [VERIFIED: src/runner.rs]

**Warning signs:** Tests for fallback relay or README claims start seeing `[drunkcodex]` in piped output. [VERIFIED: tests/terminal.rs] [VERIFIED: README.md]

## Code Examples

### Duration Parsing Contract

```rust
// Source: Phase 4 D-02 plus TOML Value integer/string support.
// https://docs.rs/toml/latest/toml/enum.Value.html
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(untagged)]
enum DurationValue {
    Seconds(u64),
    Human(String),
}

fn parse_duration(input: &str) -> Result<std::time::Duration, String> {
    let value = input.trim();
    let (number, multiplier) = value
        .strip_suffix("ms").map(|n| (n, 1_u64))
        .or_else(|| value.strip_suffix('s').map(|n| (n, 1_000)))
        .or_else(|| value.strip_suffix('m').map(|n| (n, 60_000)))
        .unwrap_or((value, 1_000));

    let amount: u64 = number.parse().map_err(|_| {
        "use whole-number durations like 30, 30s, 2m, or 500ms".to_owned()
    })?;
    if amount == 0 {
        return Err("duration must be greater than zero".to_owned());
    }
    let millis = amount
        .checked_mul(multiplier)
        .ok_or_else(|| "duration is too large".to_owned())?;
    Ok(std::time::Duration::from_millis(millis))
}
```

### Prompt Catalog Resolution

```rust
// Source: Phase 4 D-10 through D-18 and existing deterministic rotation.
// src/prompt.rs
fn resolve_catalog(pack: &[&str], custom: Vec<String>, mode: PromptMergeMode) -> (Vec<String>, Vec<String>) {
    let mut warnings = Vec::new();
    let mut prompts: Vec<String> = match mode {
        PromptMergeMode::Append => pack.iter().map(|line| (*line).to_owned()).collect(),
        PromptMergeMode::Replace => Vec::new(),
    };

    prompts.extend(custom.into_iter().filter(|line| !line.trim().is_empty()));

    if prompts.is_empty() {
        warnings.push("warning: final prompt catalog was empty; using default pack".to_owned());
        prompts = classic_pack().iter().map(|line| (*line).to_owned()).collect();
    }

    (prompts, warnings)
}
```

### Main Flow Integration

```rust
// Source: Existing main.rs launch flow plus Phase 4 --show-config decision.
// src/main.rs
fn try_main() -> anyhow::Result<i32> {
    let parsed = parse_cli_raw()?;
    let resolved = drunkcodex::config::resolve(parsed)?;

    for warning in &resolved.warnings {
        eprintln!("{warning}");
    }

    if resolved.actions.show_config {
        print!("{}", resolved.render_effective_config());
        return Ok(0);
    }

    if resolved.actions.dry_run {
        print!("{}", render_dry_run(&resolved.launch, &resolved.runtime)?);
        return Ok(0);
    }

    let signals = install_signal_handler().context("failed to install DrunkCodex signal handler")?;
    let status = run_child_with_signal_cleanup(&resolved.launch, &signals, resolved.runtime)?;
    Ok(status.code())
}
```

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| Static built-in prompt list only. [VERIFIED: src/prompt.rs] | Local named packs plus owned custom catalog. [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md] | Phase 4 | Requires changing `PromptCatalog`/`PromptEvent` ownership while preserving deterministic rotation. [VERIFIED: src/prompt.rs] |
| CLI flags directly create `PromptConfig`. [VERIFIED: src/cli.rs] | CLI produces raw overrides and config resolver creates final runtime structs. [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md] | Phase 4 | Makes precedence testable and supports config/env/CLI layering. [VERIFIED: .planning/research/PITFALLS.md] |
| `--dry-run` is the only no-launch inspection path. [VERIFIED: src/cli.rs] | `--show-config` prints resolved values without launch; dry-run stays launch-focused. [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md] | Phase 4 | Users can debug config independently from command resolution. [VERIFIED: .planning/REQUIREMENTS.md] |

**Deprecated/outdated:**
- README and help text that says persistent config, prompt packs, custom prompt files, and effective-config inspection are inactive must be replaced during Phase 4. [VERIFIED: README.md] [VERIFIED: src/cli.rs]
- Static-only prompt catalog APIs are not sufficient after config and prompt files are implemented. [VERIFIED: src/prompt.rs]

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | A 30-day validity window is reasonable for these crate/API recommendations. [ASSUMED] | Metadata | If crate versions change quickly, the planner should refresh docs before execution. |
| A2 | A minimal duration grammar of integer seconds plus `ms`/`s`/`m` suffixes is sufficient for v1 users. [ASSUMED] | Code Examples | If users expect richer formats like `1.5s` or `1h30m`, the parser will need discussion before implementation. |
| A3 | Environment variables should cover scalar controls only, while custom prompt lists remain config/CLI/file based. [ASSUMED] | Open Questions | If the user wants prompt lists in env vars, the config model and docs need a decision. |

## Open Questions (RESOLVED)

1. **Exact public flag names**
   - What we know: `--show-config`, repeatable inline prompts, and a prompt-file flag are required or implied. [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md]
   - RESOLVED: Plans use `--show-config`, `--quiet-after <DURATION>`, `--repeat-after <DURATION>`, `--color <auto|always|never>`, `--prompt-pack <classic|hydration|focus>`, `--prompt-mode <append|replace>`, repeatable `--prompt <TEXT>`, and `--prompts-file <PATH>`, plus existing `--dry-run`, `--off`, `--no-color`, and `--max-prompts <COUNT>`. These names map directly to the grouped config keys and keep help readable. [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-01-PLAN.md] [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-02-PLAN.md] [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-03-PLAN.md]

2. **Environment variable breadth**
   - What we know: Env vars sit between config file and CLI flags in precedence. [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md]
   - RESOLVED: Plans support scalar env vars only: `DRUNKCODEX_QUIET_AFTER`, `DRUNKCODEX_REPEAT_AFTER`, `DRUNKCODEX_MAX_PROMPTS`, `DRUNKCODEX_PROMPTS_ENABLED`, `DRUNKCODEX_PROMPT_PACK`, `DRUNKCODEX_PROMPT_MODE`, `DRUNKCODEX_COLOR`, and existing `NO_COLOR`. Custom prompt lists remain config/CLI/file inputs, not environment variables. [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-01-PLAN.md]

3. **Prompt validation severity**
   - What we know: Invalid scalar config values fail before launch, while unreadable prompt files warn and fall back. [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md]
   - RESOLVED: Plans fail before launch for invalid config prompt strings and invalid inline CLI prompt strings, warn/drop invalid prompt-file lines, warn/fall back for missing or unreadable prompt files, and warn/use the default pack if the final catalog is empty. [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-03-PLAN.md]

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|-------------|-----------|---------|----------|
| `git` | Repo inspection and optional commit | yes | 2.43.0 [VERIFIED: environment audit] | none needed |
| `node` + `gsd-tools.cjs` | GSD init, research-plan, legitimacy, cache, commit | yes | gsd-tools executed successfully. [VERIFIED: gsd-tools init.phase-op] | none needed |
| `cargo` | Tests, registry verification, dependency install | no | unavailable [VERIFIED: environment audit] | Planner/executor must run in a Rust toolchain environment. [VERIFIED: Cargo.toml] |
| `rustc` | Rust compilation | no | unavailable [VERIFIED: environment audit] | Planner/executor must run in a Rust toolchain environment. [VERIFIED: Cargo.toml] |
| `ctx7` / Context7 MCP | Preferred docs lookup | no | unavailable [VERIFIED: environment audit] | Official docs.rs, serde.rs, and freedesktop.org pages were used. [CITED: https://docs.rs/] |
| `.planning/graphs/graph.json` | Optional graph context | no | absent [VERIFIED: environment audit] | Codebase grep and phase docs were used. [VERIFIED: codebase grep] |

**Missing dependencies with no fallback:**
- `cargo` and `rustc` are required for implementation verification and registry checks; this research could not run `cargo test`, `cargo metadata`, or `cargo search`. [VERIFIED: environment audit]

**Missing dependencies with fallback:**
- Context7/`ctx7` was unavailable; official web docs were used and digests were cached through GSD after approval. [VERIFIED: environment audit] [CITED: https://docs.rs/serde/latest/serde/derive.Deserialize.html]

## Validation Architecture

### Test Framework

| Property | Value |
|----------|-------|
| Framework | Rust integration/unit tests through Cargo; current tests use `assert_cmd`, `predicates`, and `tempfile`. [VERIFIED: Cargo.toml] [VERIFIED: tests/cli.rs] |
| Config file | none; tests are integration files under `tests/`. [VERIFIED: codebase grep] |
| Quick run command | `cargo test --test config --test prompt --test cli -- --nocapture` [VERIFIED: Cargo.toml] |
| Full suite command | `cargo test` [VERIFIED: Cargo.toml] |

### Phase Requirements -> Test Map

| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|--------------|
| SIL-03 | Config and CLI override first silence interval. [VERIFIED: .planning/REQUIREMENTS.md] | unit/integration | `cargo test --test config quiet_after_precedence -- --nocapture` | no - Wave 0 |
| PROM-05 | Built-in pack selection. [VERIFIED: .planning/REQUIREMENTS.md] | unit | `cargo test --test prompt prompt_pack_selection -- --nocapture` | existing file, new tests needed |
| PROM-06 | Custom prompts through config. [VERIFIED: .planning/REQUIREMENTS.md] | unit/integration | `cargo test --test config custom_prompts_from_config -- --nocapture` | no - Wave 0 |
| PROM-07 | Inline `--prompt` and `--prompts-file`. [VERIFIED: .planning/REQUIREMENTS.md] | integration | `cargo test --test cli prompt_cli_and_file_overrides -- --nocapture` | existing file, new tests needed |
| CONF-01 | Load documented config path. [VERIFIED: .planning/REQUIREMENTS.md] | unit | `cargo test --test config project_dirs_config_path -- --nocapture` | no - Wave 0 |
| CONF-02 | Precedence CLI > env > file > defaults. [VERIFIED: .planning/REQUIREMENTS.md] | unit | `cargo test --test config precedence_order_is_stable -- --nocapture` | no - Wave 0 |
| CONF-03 | Invalid config fails before launch. [VERIFIED: .planning/REQUIREMENTS.md] | integration | `cargo test --test cli invalid_config_exits_before_launch -- --nocapture` | existing file, new tests needed |
| CONF-04 | `--show-config` exits without launch. [VERIFIED: .planning/REQUIREMENTS.md] | integration | `cargo test --test cli show_config_does_not_require_command -- --nocapture` | existing file, new tests needed |
| CONF-05 | Configure intervals, repeat, max, color, pack, custom list. [VERIFIED: .planning/REQUIREMENTS.md] | unit/integration | `cargo test --test config resolved_config_covers_phase_four_fields -- --nocapture` | no - Wave 0 |

### Sampling Rate

- **Per task commit:** `cargo test --test config --test prompt --test cli -- --nocapture`. [VERIFIED: Cargo.toml]
- **Per wave merge:** `cargo test`. [VERIFIED: Cargo.toml]
- **Phase gate:** Full suite plus manual PTY smoke for prompt rendering after config changes. [VERIFIED: .planning/phases/03-conservative-prompt-rendering/03-VERIFICATION.md]

### Wave 0 Gaps

- [ ] `tests/config.rs` - covers CONF-01, CONF-02, CONF-03, CONF-05. [VERIFIED: tests directory]
- [ ] New `tests/cli.rs` cases - covers `--show-config`, optional command for `--show-config`, README/help updates, dry-run resolved config detail, prompt CLI overrides. [VERIFIED: tests/cli.rs]
- [ ] New `tests/prompt.rs` cases - covers named packs, owned custom catalogs, append/replace, empty catalog fallback, control-character validation. [VERIFIED: tests/prompt.rs]
- [ ] Rust toolchain availability - `cargo` and `rustc` are missing in this research environment. [VERIFIED: environment audit]

## Security Domain

### Applicable ASVS Categories

| ASVS Category | Applies | Standard Control |
|---------------|---------|------------------|
| V2 Authentication | no | DrunkCodex must not request or store Codex/OpenAI credentials; child env inheritance remains the existing launch contract. [VERIFIED: README.md] [VERIFIED: .planning/phases/01-transparent-wrapper-core/01-CONTEXT.md] |
| V3 Session Management | no | No user sessions or auth tokens are introduced. [VERIFIED: .planning/REQUIREMENTS.md] |
| V4 Access Control | no | Local user config and prompt files are read from user-provided or platform-resolved paths only. [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md] |
| V5 Input Validation | yes | Validate durations, counts, color modes, pack names, append/replace modes, prompt text control characters, and prompt file lines before launch or before use. [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md] |
| V6 Cryptography | no | No cryptography is needed for local config/prompt personalization. [VERIFIED: .planning/REQUIREMENTS.md] |

### Known Threat Patterns for Rust CLI Config

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Terminal control injection through custom prompts | Tampering / Spoofing | Reject or skip prompt strings containing ASCII control characters, especially ESC, CR, and LF; keep prompt files one prompt per non-empty line. [VERIFIED: .planning/research/PITFALLS.md] [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md] |
| Untrusted prompt-file path surprises | Information Disclosure | Read only the explicit user-specified prompt file; on missing/unreadable file, warn and fall back without dumping file contents. [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md] |
| Config parse error after child spawn | Denial of Service | Resolve and validate config before installing launch path or spawning Codex. [VERIFIED: src/main.rs] |
| Unknown-key typo hides broken user intent | Repudiation | Warn on unknown keys while continuing, as locked by D-16. [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md] |
| Supply-chain confusion around new crates | Spoofing / Tampering | Add human verification checkpoint because the package-legitimacy seam returned `SUS`. [VERIFIED: gsd-tools package-legitimacy check] |

## Work-Splitting Recommendation

| Slice | Files | Purpose | Depends On |
|-------|-------|---------|------------|
| 04-01 Config resolver foundation | `Cargo.toml`, `src/config.rs`, `src/lib.rs`, `tests/config.rs` | Add crates after checkpoint, config path, typed TOML parse, duration/count/color/pack/mode validation, unknown-key warnings, env/CLI merge structs. [VERIFIED: Cargo.toml] | Human package verification |
| 04-02 CLI inspection and docs surface | `src/cli.rs`, `src/main.rs`, `README.md`, `tests/cli.rs` | Add raw overrides, `--show-config`, optional command for show-config, dry-run resolved summary, help/README config examples. [VERIFIED: src/cli.rs] | 04-01 |
| 04-03 Prompt packs and owned catalog | `src/prompt.rs`, `tests/prompt.rs` | Add `classic`/`hydration`/`focus`, append/replace, prompt-file and custom-list resolution, catalog fallback, deterministic rotation over owned strings. [VERIFIED: src/prompt.rs] | 04-01 |
| 04-04 Runner integration and PTY safety regression | `src/runner.rs`, `src/terminal.rs`, `tests/terminal.rs`, `tests/runner.rs` | Pass resolved silence/prompt config into PTY only, preserve fallback prompt-free behavior, add manual PTY smoke checklist. [VERIFIED: src/runner.rs] [VERIFIED: src/terminal.rs] | 04-02 and 04-03 |

## Sources

### Primary (MEDIUM confidence)

- `serde` docs - derive feature, field defaults, unknown-field behavior. [CITED: https://docs.rs/serde/latest/serde/derive.Deserialize.html] [CITED: https://serde.rs/field-attrs.html] [CITED: https://serde.rs/container-attrs.html]
- `toml` docs - `from_str`, default features, `toml::Value`. [CITED: https://docs.rs/toml/latest/toml/fn.from_str.html] [CITED: https://docs.rs/crate/toml/latest/features] [CITED: https://docs.rs/toml/latest/toml/enum.Value.html]
- `directories` docs - `ProjectDirs::from`, `config_dir`, OS-standard paths. [CITED: https://docs.rs/directories/latest/directories/struct.ProjectDirs.html]
- `clap` docs - repeated values and command-tail handling. [CITED: https://docs.rs/clap/latest/clap/enum.ArgAction.html] [CITED: https://docs.rs/clap/latest/clap/struct.Arg.html]
- XDG Base Directory Specification v0.8 - config home semantics. [CITED: https://specifications.freedesktop.org/basedir-spec/latest/]

### Secondary (MEDIUM confidence)

- `.planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md` - locked Phase 4 decisions. [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md]
- `.planning/REQUIREMENTS.md` - Phase 4 requirement IDs and descriptions. [VERIFIED: .planning/REQUIREMENTS.md]
- `.planning/research/STACK.md`, `.planning/research/ARCHITECTURE.md`, `.planning/research/FEATURES.md`, `.planning/research/PITFALLS.md` - project stack and risk guidance. [VERIFIED: codebase grep]
- Phase 1/2/3 context and Phase 3 verification - launch, PTY, prompt-safety boundaries. [VERIFIED: .planning/phases/03-conservative-prompt-rendering/03-VERIFICATION.md]

### Tertiary (LOW confidence)

- Assumptions about exact flag names, environment-variable breadth, prompt validation severity, and validity window are listed in the Assumptions Log. [ASSUMED]

## Metadata

**Confidence breakdown:**
- Standard stack: MEDIUM - official docs confirm APIs and versions, but package-legitimacy returned `SUS` and `cargo` is unavailable for registry verification. [VERIFIED: gsd-tools package-legitimacy check] [VERIFIED: environment audit]
- Architecture: HIGH - integration points and PTY/prompt safety boundaries are verified from current source and prior phase verification. [VERIFIED: src/cli.rs] [VERIFIED: src/prompt.rs] [VERIFIED: src/runner.rs] [VERIFIED: src/terminal.rs] [VERIFIED: .planning/phases/03-conservative-prompt-rendering/03-VERIFICATION.md]
- Pitfalls: HIGH - risks map directly to documented phase decisions, existing source constraints, and prior terminal safety findings. [VERIFIED: .planning/research/PITFALLS.md] [VERIFIED: .planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md]

**Research date:** 2026-06-20
**Valid until:** 2026-07-20 for API guidance; refresh package versions and legitimacy before implementation if planning slips. [ASSUMED]
