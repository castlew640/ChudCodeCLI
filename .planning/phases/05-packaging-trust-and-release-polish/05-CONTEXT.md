# Phase 5: Packaging, Trust, and Release Polish - Context

**Gathered:** 2026-06-28
**Status:** Ready for planning

<domain>
## Phase Boundary

This phase makes DrunkCodex v1 understandable, installable, and trustworthy enough for a first release. It covers GitHub release archives and checksums, release automation, Linux/macOS verification, README install and smoke-check guidance, credential-safety messaging, responsible-consumption copy, and platform caveats.

This phase does not add new runtime behavior, new prompt features, remote prompt sources, package-manager installs, credential handling, telemetry, or token/private-Codex integrations. It polishes the release surface around the existing terminal-first wrapper.

</domain>

<decisions>
## Implementation Decisions

### Install Surface

- **D-01:** v1 should make GitHub release archives with checksums the primary release-ready install path.
- **D-02:** Keep Cargo source install as a fallback/developer path, not the primary public install story after phase 5.
- **D-03:** Target Linux and macOS archives first. Do not include Windows artifacts in the first release set.
- **D-04:** Use `cargo-dist` in GitHub Actions for release archive generation, matching the stack guidance and avoiding hand-rolled release packaging unless the planner finds a strong blocker.
- **D-05:** Homebrew formulas, npm shims, and other package-manager installs remain out of v1. They may be documented as future options, but phase 5 should not implement them.

### Trust Posture

- **D-06:** Release trust should be framed as provenance plus checksums: source repository, tagged source, generated artifacts, checksum verification, and factual release process notes.
- **D-07:** README must include a strong no-token boundary: DrunkCodex wraps the user's existing `codex` command and never asks for OpenAI credentials, Codex credentials, API keys, or session tokens.
- **D-08:** Dependency trust language should stay minimal and factual. It may mention Rust/Cargo, the lockfile, core dependencies, and that release builds are generated from tagged source.
- **D-09:** Do not promise that the release is "safe," "audited," "malware-free," or otherwise security-guaranteed. Promise observable behavior, provenance, checksums, and no credential-handling design boundaries.

### Platform Claims

- **D-10:** README should claim Linux and macOS as the verified v1 platforms once phase 5 validation passes.
- **D-11:** Windows should be described as not included in the first release artifact or verification set. Avoid source-build support claims unless future work explicitly validates them.
- **D-12:** CI/release validation should run tests and generate release archives for both Linux and macOS before claiming those platforms as verified.
- **D-13:** README should include a brief platform/caveat matrix covering Linux/macOS verification, PTY prompt rendering, fallback/non-TTY prompt disabling, and Windows not release-verified.

### README Shape

- **D-14:** The top install story should become GitHub release archives first, with Cargo source install as the fallback/developer path.
- **D-15:** Responsible consumption should remain visible in a dedicated section and be tied to controls such as `--off`, non-alcoholic prompt packs, prompt caps, custom prompts, and config overrides.
- **D-16:** The no-credentials message should live in a dedicated "Security and Credentials" section that is easy to find and link.
- **D-17:** README examples must cover release archive install, checksum verification, normal `drunkcodex codex` usage, config examples, `--show-config`, dry-run diagnostics, and `--off`.

### the agent's Discretion

- The planner may choose exact `cargo-dist` configuration details, GitHub Actions workflow shape, archive names, checksum file names, and release trigger mechanics as long as D-01 through D-05 hold.
- The planner may choose exact README wording and section ordering as long as release archives are primary, credential safety is prominent, responsible-consumption copy remains visible, and security claims stay factual.
- The planner may choose how much release provenance detail belongs in README versus release notes, provided users can verify the archive/checksum path without guessing.

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Phase Scope

- `.planning/ROADMAP.md` - Phase 5 goal, requirements, success criteria, and phase boundary.
- `.planning/REQUIREMENTS.md` - Phase 5 requirement IDs: `PKG-01`, `PKG-02`, `PKG-03`, and `PKG-04`.
- `.planning/PROJECT.md` - Product intent, terminal-first constraints, key decisions, out-of-scope boundaries, and responsible-consumption posture.
- `.planning/STATE.md` - Current project state, recent phase decisions, and remaining packaging concerns.

### Prior Phase Context

- `.planning/phases/04-config-and-prompt-personalization/04-CONTEXT.md` - Config, prompt personalization, prompt pack, prompt-file, warning, and README behavior already delivered.
- `.planning/phases/03-conservative-prompt-rendering/03-CONTEXT.md` - Prompt rendering, `--off`, `--no-color`, deterministic rotation, and parent-terminal-only safety boundaries.
- `.planning/phases/02-pty-relay-and-silence-state-machine/02-CONTEXT.md` - PTY/fallback routing, silence tracking lifecycle, resize behavior, and non-TTY behavior.
- `.planning/phases/01-transparent-wrapper-core/01-CONTEXT.md` - Wrapper launch contract, argv forwarding, cwd/env inheritance, exit-code behavior, and child lifecycle guarantees.

### Research and Release Guidance

- `.planning/research/STACK.md` - `cargo-dist` release recommendation, Rust single-binary distribution guidance, and package-manager deferral context.
- `.planning/research/PITFALLS.md` - Packaging trust, credential handling, responsible-consumption, and cross-platform caveats.
- `.planning/research/FEATURES.md` - v1 expectation for install/help/examples/responsible-consumption docs.
- `.planning/research/ARCHITECTURE.md` - Architecture boundaries around wrapper behavior, config, PTY relay, and terminal prompt rendering.

### Existing Source and Docs

- `Cargo.toml` - Package metadata, binary name, dependency set, and likely cargo-dist integration point.
- `Cargo.lock` - Locked dependency graph for factual release/provenance docs and repeatable CI builds.
- `README.md` - Current install, usage, config, credential, smoke-check, boundary, and responsible-consumption documentation to revise.
- `src/cli.rs` - Help text, examples, wrapper command grammar, and dry-run output surface.
- `src/config.rs` - Effective-config rendering and config path behavior used in README examples.
- `src/main.rs` - `--show-config`, `--dry-run`, warning, and launch ordering that README examples should match.
- `tests/cli.rs` - Existing README/help/config assertion tests to extend for phase 5 docs and packaging claims.

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets

- `README.md` already documents local Cargo install, `drunkcodex codex`, config examples, `--show-config`, dry-run diagnostics, no credential requests, current boundaries, and responsible consumption. Phase 5 should revise rather than replace this foundation.
- `Cargo.toml` already defines the `drunkcodex` binary, version, description, license, and runtime dependencies. It is the natural place for package metadata or cargo-dist-compatible release configuration.
- `src/cli.rs` already keeps help examples close to implemented behavior and includes config path, prompt controls, and command grammar.
- `src/config.rs` and `src/cli.rs` already render resolved effective config and dry-run diagnostics, which should anchor README examples and smoke checks.
- `tests/cli.rs` already contains README assertion helpers and config-path expectations; phase 5 can extend these to prevent docs from drifting into unsupported install/trust claims.

### Established Patterns

- Documentation should describe implemented behavior only. Earlier phases deliberately removed or avoided claims for future features until they were active.
- The project uses explicit wrapper invocation: `drunkcodex codex ...` and `drunkcodex -- codex ...`; phase 5 docs should preserve that grammar.
- Trust boundaries are behavior-based and factual: parent-terminal-only prompts, no child PTY prompt injection, no remote prompt packs, no credential requests, and no private Codex internals.
- Runtime remains a small synchronous Rust binary. Phase 5 packaging should not introduce runtime services, setup wizards, shell mutation, or credential flows.

### Integration Points

- GitHub Actions and cargo-dist release config are the main new packaging integration points.
- README install and release sections must align with actual artifact names, checksum files, and verified platforms generated by CI.
- Smoke checks should cover `drunkcodex --help`, `--version`, `--show-config`, `--dry-run`, `drunkcodex codex`, config examples, and prompt-disable behavior.
- Platform claims should be backed by CI output and should avoid Windows claims until Windows artifacts and PTY validation exist.

</code_context>

<specifics>
## Specific Ideas

- Present GitHub release archives/checksums before Cargo source install.
- Include a dedicated "Security and Credentials" section.
- Include a brief platform/caveat matrix rather than burying caveats in prose.
- Keep responsible-consumption copy visible and connect it to practical controls: `--off`, prompt packs, prompt caps, custom prompts, and config overrides.
- Use factual provenance language instead of broad security guarantees.

</specifics>

<deferred>
## Deferred Ideas

- Homebrew formula distribution.
- npm shim distribution.
- Windows release artifacts and Windows release-verified platform claims.
- Signed artifact/key-management workflow beyond checksums and GitHub release provenance.

</deferred>

---

*Phase: 5-Packaging, Trust, and Release Polish*
*Context gathered: 2026-06-28*
