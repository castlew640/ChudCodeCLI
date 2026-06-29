# Phase 05: packaging-trust-and-release-polish - Research

**Researched:** 2026-06-28
**Domain:** Rust CLI release packaging, GitHub Releases, cargo-dist, README trust documentation
**Confidence:** MEDIUM

<user_constraints>
## User Constraints (from CONTEXT.md)

All content in this section is copied from `.planning/phases/05-packaging-trust-and-release-polish/05-CONTEXT.md`. [VERIFIED: codebase grep]

### Locked Decisions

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

### Deferred Ideas (OUT OF SCOPE)

## Deferred Ideas

- Homebrew formula distribution.
- npm shim distribution.
- Windows release artifacts and Windows release-verified platform claims.
- Signed artifact/key-management workflow beyond checksums and GitHub release provenance.
</user_constraints>

## Project Constraints (from AGENTS.md)

- DrunkCodex is a terminal-first CLI wrapper around Codex, and Phase 5 must not shift the v1 surface to desktop/editor UI. [VERIFIED: AGENTS.md]
- v1 triggering is observable silence, not live token usage or private Codex internals, so release docs must not imply token/private-Codex integration. [VERIFIED: AGENTS.md]
- Prompt behavior must stay non-disruptive and must not corrupt Codex output or terminal readability. [VERIFIED: AGENTS.md]
- Configuration is config file plus CLI overrides, so README examples must include both persistent config and one-run flags. [VERIFIED: AGENTS.md]
- Tone should be funny and configurable, and responsible-consumption documentation must set expectations because v1 does not enforce limits. [VERIFIED: AGENTS.md]
- Rust is the project stack, with `cargo-dist` recommended for release archives and GitHub Actions release builds. [VERIFIED: AGENTS.md]
- Homebrew, npm shims, Windows release artifacts, token/private Codex internals, desktop notifications, full TUI behavior, shell scripts, and heavy async runtime are out of v1 scope. [VERIFIED: AGENTS.md]
- GSD workflow enforcement says repo edits should happen through GSD entry points unless explicitly bypassed. [VERIFIED: AGENTS.md]
- No project-defined skills were found under `.codex/skills/` or `.agents/skills/`. [VERIFIED: find .codex .agents]

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| PKG-01 | The repository includes a release-ready build for an installable command-line binary. [VERIFIED: .planning/REQUIREMENTS.md] | Use `cargo-dist` to generate GitHub release archives and checksum files, with CI building Linux/macOS artifacts before README platform claims. [CITED: https://axodotdev.github.io/cargo-dist/book/quickstart/rust.html] |
| PKG-02 | The README shows install instructions, `drunkcodex codex ...` examples, config examples, and common flags. [VERIFIED: .planning/REQUIREMENTS.md] | Revise the existing README rather than replacing it; it already contains usage, config, smoke checks, and current boundaries. [VERIFIED: README.md] |
| PKG-03 | The README includes a clear responsible consumption note that frames the drinking-game theme as optional and user-controlled. [VERIFIED: .planning/REQUIREMENTS.md] | Keep the note visible and connect it to controls such as `--off`, `hydration`/`focus`, prompt caps, custom prompts, and config overrides. [VERIFIED: 05-CONTEXT.md] |
| PKG-04 | The README states that DrunkCodex wraps an existing Codex command and does not need users to paste OpenAI credentials. [VERIFIED: .planning/REQUIREMENTS.md] | Promote the existing no-credential paragraph into a dedicated "Security and Credentials" section. [VERIFIED: README.md] |
</phase_requirements>

## Summary

Phase 5 should add a factual release surface around the existing Rust binary, not new runtime behavior. The current repository already defines the `drunkcodex` binary in `Cargo.toml`, has a README with usage/config/smoke-check material, and has tests that assert README content. [VERIFIED: Cargo.toml] [VERIFIED: README.md] [VERIFIED: cargo test -- --list]

The primary implementation path is `cargo-dist` plus GitHub Actions: run `dist init`, review the generated config/workflow, constrain artifacts to Linux/macOS targets, let dist generate archives and SHA-256 checksum files, and use tag-triggered GitHub Releases. [CITED: https://axodotdev.github.io/cargo-dist/book/quickstart/rust.html] [CITED: https://axodotdev.github.io/cargo-dist/book/artifacts/checksums.html] [CITED: https://axodotdev.github.io/cargo-dist/book/ci/index.html]

Trust copy must be narrow: source repository, tagged source, generated artifacts, checksum verification, no credential handling, and no broad safety guarantees. [VERIFIED: 05-CONTEXT.md] The current repo has no `.github/workflows` directory, no git tags, no `LICENSE*` file, and no `repository` field in Cargo metadata, so the planner should include tasks for release workflow creation, release metadata, and archive trust polish. [VERIFIED: find .github] [VERIFIED: git tag --list] [VERIFIED: find LICENSE] [VERIFIED: cargo metadata]

**Primary recommendation:** Use `cargo-dist` [WARNING: flagged as suspicious - verify before using.] for release archives/checksums and update README/tests around the generated artifact names; do not hand-roll packaging or add package-manager installs. [VERIFIED: 05-CONTEXT.md] [CITED: https://axodotdev.github.io/cargo-dist/book/quickstart/rust.html] [VERIFIED: package-legitimacy check]

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|--------------|----------------|-----------|
| Release artifact generation | CI / Release Automation | Cargo build system | `cargo-dist` generates CI and build artifacts for GitHub Releases, while Cargo owns the Rust binary build. [CITED: https://axodotdev.github.io/cargo-dist/book/ci/index.html] |
| Archive/checksum verification docs | Documentation | CI / Release Automation | README must describe the concrete archive and checksum names produced by CI, so docs depend on generated release outputs. [VERIFIED: 05-CONTEXT.md] |
| Binary install command | Cargo build system | Documentation | `Cargo.toml` defines the `drunkcodex` binary and Cargo can install binaries from a local path; README should present release archives first and Cargo source install second. [VERIFIED: Cargo.toml] [CITED: https://doc.rust-lang.org/cargo/commands/cargo-install.html] |
| Credential safety messaging | Documentation | Runtime boundary | README must state that DrunkCodex wraps the existing `codex` command and does not ask for OpenAI/Codex credentials; runtime already inherits environment and does not implement credential prompts. [VERIFIED: README.md] [VERIFIED: src/main.rs] |
| Responsible-consumption messaging | Documentation | CLI/config controls | README owns the health/safety framing, while implemented controls such as `--off`, prompt packs, max prompts, and config overrides make the message actionable. [VERIFIED: README.md] [VERIFIED: src/cli.rs] |
| Platform support claims | CI / Release Automation | Documentation | Linux/macOS claims should be made only after CI builds/tests those artifacts; Windows remains out of the release artifact set. [VERIFIED: 05-CONTEXT.md] |

## Standard Stack

### Core

| Library / Tool | Version | Purpose | Why Standard |
|----------------|---------|---------|--------------|
| Rust/Cargo | `rustc 1.96.0`, `cargo 1.96.0` locally | Build and test the Rust CLI binary. | The project is already a Rust binary crate with `edition = "2024"` and a `[[bin]]` named `drunkcodex`. [VERIFIED: rustc --version] [VERIFIED: cargo --version] [VERIFIED: Cargo.toml] |
| `cargo-dist` [WARNING: flagged as suspicious - verify before using.] / `dist` | Latest observed GitHub release `v0.32.0` on 2026-05-21; local install absent | Generate release config, GitHub Actions workflow, archives, checksums, and release manifests. | Locked Phase 5 decision D-04 chooses `cargo-dist`, official docs describe `dist init`, `dist plan`, and `dist build`, and the GSD legitimacy seam returned `SUS` because registry signals were unavailable. [VERIFIED: 05-CONTEXT.md] [CITED: https://github.com/axodotdev/cargo-dist/releases/latest] [CITED: https://axodotdev.github.io/cargo-dist/book/quickstart/rust.html] [VERIFIED: package-legitimacy check] |
| GitHub Actions | GitHub-hosted CI | Build Linux/macOS release artifacts and publish GitHub Releases. | `cargo-dist` supports GitHub CI and uploads artifacts to GitHub Releases. [CITED: https://axodotdev.github.io/cargo-dist/book/ci/index.html] |
| GitHub Releases | GitHub repository release hosting | Host archives and checksum files attached to a tagged release. | GitHub Releases support tags and attaching binary files such as compiled programs. [CITED: https://docs.github.com/en/repositories/releasing-projects-on-github/managing-releases-in-a-repository] |

### Supporting

| Library / Tool | Version | Purpose | When to Use |
|----------------|---------|---------|-------------|
| `sha256sum` | GNU coreutils 9.4 locally | Verify downloaded `.sha256` files on Linux. | Use in README checksum examples for Linux. [VERIFIED: sha256sum --version] |
| `shasum` | 6.04 locally | Verify SHA-256 checksums on macOS-style environments. | Use as macOS fallback example with `shasum -a 256 -c`. [VERIFIED: shasum --version] |
| `tar` | GNU tar 1.35 locally | Unpack `.tar.xz` release archives. | `cargo-dist` defaults to `.tar.xz` for non-Windows archives. [VERIFIED: tar --version] [CITED: https://axodotdev.github.io/cargo-dist/book/artifacts/archives.html] |
| GitHub CLI `gh` | 2.45.0 locally | Optional manual release inspection or attestation verification examples. | Keep optional; Phase 5 does not require signed/attested artifacts beyond checksums. [VERIFIED: gh --version] [VERIFIED: 05-CONTEXT.md] |
| `cargo install --path .` | Cargo command | Developer/source-install fallback. | Official Cargo docs state `cargo install --path .` installs a local binary crate; keep it behind release archives in README. [CITED: https://doc.rust-lang.org/cargo/commands/cargo-install.html] |

### Alternatives Considered

| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| `cargo-dist` release archives | Hand-written tar/checksum scripts | Avoid: Phase 5 locked `cargo-dist`, and hand-rolled packaging is easier to drift from actual CI outputs. [VERIFIED: 05-CONTEXT.md] |
| GitHub release archives | Homebrew formula | Out of scope for v1 by D-05; can be future docs only. [VERIFIED: 05-CONTEXT.md] |
| GitHub release archives | npm shim | Out of scope for v1 by D-05; would add Node/native install trust issues not needed for the Rust binary release. [VERIFIED: 05-CONTEXT.md] |
| Checksums only | Artifact attestations/signing | Deferred by D-09 and Deferred Ideas; mention only as future trust hardening if at all. [VERIFIED: 05-CONTEXT.md] [CITED: https://docs.github.com/en/actions/security-guides/using-artifact-attestations-to-establish-provenance-for-builds] |

**Installation:**

Do not install release tooling until the planner inserts a human verification checkpoint for `cargo-dist`, because local registry verification failed and the GSD legitimacy seam returned `SUS`. [VERIFIED: cargo search cargo-dist --limit 3] [VERIFIED: package-legitimacy check]

```bash
# checkpoint: human-verify cargo-dist package/tool before installing
cargo install cargo-dist --locked
dist init
dist plan
dist build
```

**Version verification:** `cargo-dist` latest was checked from the official GitHub release page as `v0.32.0`; `cargo search cargo-dist --limit 3` failed because the sandbox could not resolve `crates.io`, so registry freshness and downloads remain unresolved. [CITED: https://github.com/axodotdev/cargo-dist/releases/latest] [VERIFIED: cargo search cargo-dist --limit 3]

## Package Legitimacy Audit

| Package | Registry | Age | Downloads | Source Repo | Verdict | Disposition |
|---------|----------|-----|-----------|-------------|---------|-------------|
| `cargo-dist` [WARNING: flagged as suspicious - verify before using.] | crates.io / GitHub release tool | Unknown from local registry due DNS failure; latest GitHub release observed `v0.32.0` on 2026-05-21 | Unknown from local registry due DNS failure | `github.com/axodotdev/cargo-dist` from official docs/release page | SUS | Flagged: planner must add `checkpoint:human-verify` before installing or pinning release tooling. [VERIFIED: package-legitimacy check] [CITED: https://github.com/axodotdev/cargo-dist/releases/latest] |

**Packages removed due to [SLOP] verdict:** none. [VERIFIED: package-legitimacy check]

**Packages flagged as suspicious [SUS]:** `cargo-dist`; the seam returned `SUS` because registry signals were unknown, not because an official source reported compromise. [VERIFIED: package-legitimacy check]

*Packages discovered via WebSearch or training data that have not been verified against an authoritative source are tagged `[ASSUMED]` and the planner must gate each install behind a `checkpoint:human-verify` task.* [VERIFIED: package_legitimacy_protocol]

## Architecture Patterns

### System Architecture Diagram

```text
Developer updates version/docs
  -> cargo-dist config in repo
  -> Pull request CI
      -> cargo test
      -> dist plan
      -> optional temporary dist upload/build smoke check
  -> Merge to main
  -> Create git tag vX.Y.Z
  -> GitHub Actions release workflow
      -> plan release
      -> build Linux artifact
      -> build macOS artifacts
      -> generate archives
      -> generate .sha256 checksum files
      -> upload assets to GitHub Release
  -> User README path
      -> download archive + checksum
      -> verify checksum
      -> unpack archive
      -> run drunkcodex --version / --help / --dry-run
      -> run drunkcodex codex ...
```

This flow matches `cargo-dist`'s documented plan/build/host/announce model and the Phase 5 requirement that README examples follow the actual install surface. [CITED: https://axodotdev.github.io/cargo-dist/book/ci/index.html] [VERIFIED: 05-CONTEXT.md]

### Recommended Project Structure

```text
.
├── Cargo.toml                         # package metadata, dist config generated/reviewed by dist init
├── Cargo.lock                         # locked dependency graph referenced by trust docs
├── LICENSE                            # add MIT license text so archives can include it
├── README.md                          # primary install, trust, credential, usage, config, smoke-check docs
├── .github/
│   └── workflows/
│       └── release.yml                # generated/reviewed cargo-dist release workflow
└── tests/
    └── cli.rs                         # README/help assertion tests extended for Phase 5 claims
```

`Cargo.toml`, `Cargo.lock`, `README.md`, and `tests/cli.rs` already exist; `.github/workflows/release.yml` and `LICENSE` do not currently exist. [VERIFIED: Cargo.toml] [VERIFIED: Cargo.lock] [VERIFIED: README.md] [VERIFIED: tests/cli.rs] [VERIFIED: find .github] [VERIFIED: find LICENSE]

### Pattern 1: Generated Release Pipeline, Then Review

**What:** Run `dist init` to generate the release config/workflow, then review and edit only as needed for locked Phase 5 decisions. [CITED: https://axodotdev.github.io/cargo-dist/book/quickstart/rust.html]

**When to use:** Use for PKG-01 because it creates a release-ready build path without custom tar/checksum scripts. [VERIFIED: .planning/REQUIREMENTS.md]

**Example:**

```toml
# Source: https://axodotdev.github.io/cargo-dist/book/reference/config.html
# Let `dist init` generate the canonical file/section, then ensure these choices are represented.
[dist]
targets = [
  "x86_64-unknown-linux-gnu",
  "x86_64-apple-darwin",
  "aarch64-apple-darwin",
]
pr-run-mode = "plan"
fail-fast = false
```

The exact generated file may be `Cargo.toml`, `dist.toml`, or `dist-workspace.toml` depending on the installed `cargo-dist` version and migration state, so the planner should prefer `dist init` output over hand-authored config. [CITED: https://axodotdev.github.io/cargo-dist/book/quickstart/rust.html] [CITED: https://axodotdev.github.io/cargo-dist/book/reference/config.html]

### Pattern 2: README Claims Follow Generated Artifact Names

**What:** First generate/plan artifacts, then write README download/checksum commands using actual names from `dist plan` or the release workflow output. [CITED: https://axodotdev.github.io/cargo-dist/book/quickstart/rust.html]

**When to use:** Use for PKG-02 so install docs do not invent archive names or checksum names. [VERIFIED: .planning/REQUIREMENTS.md]

**Example:**

```bash
# Source: cargo-dist checksums docs, adapt filenames after `dist plan`
sha256sum -c drunkcodex-x86_64-unknown-linux-gnu.tar.xz.sha256
tar -xf drunkcodex-x86_64-unknown-linux-gnu.tar.xz
./drunkcodex --version
```

`cargo-dist` generates a matching `.sha256` file per archive by default, but exact artifact names should be copied from generated output. [CITED: https://axodotdev.github.io/cargo-dist/book/artifacts/checksums.html]

### Pattern 3: Trust Copy Is Boundary Copy

**What:** State observable boundaries, not guarantees: wraps existing `codex`, never asks for credentials, release artifacts are generated from tagged source, and checksums catch integrity mismatches. [VERIFIED: 05-CONTEXT.md]

**When to use:** Use in README "Security and Credentials", "Release Provenance", and platform/caveat sections. [VERIFIED: 05-CONTEXT.md]

**Example:**

```markdown
DrunkCodex wraps the `codex` command already on your PATH. It does not ask you
to paste OpenAI credentials, Codex credentials, API keys, or session tokens.
Release archives are attached to tagged GitHub Releases with matching SHA-256
checksum files. Checksums help you detect download corruption or mismatch; they
are not a promise that the program has been independently audited.
```

This wording follows the locked D-07 and D-09 boundaries. [VERIFIED: 05-CONTEXT.md]

### Anti-Patterns to Avoid

- **Hand-written release packaging:** Avoid custom tarball/checksum/upload scripts because D-04 chose `cargo-dist` and release assets should come from one generated pipeline. [VERIFIED: 05-CONTEXT.md]
- **README before artifact plan:** Avoid documenting guessed artifact names; use `dist plan`/generated release output first. [CITED: https://axodotdev.github.io/cargo-dist/book/quickstart/rust.html]
- **Security overclaims:** Avoid "safe", "audited", "malware-free", or "secure" claims because D-09 explicitly forbids them. [VERIFIED: 05-CONTEXT.md]
- **Credential workflows:** Avoid any install/docs path that asks for OpenAI credentials, Codex credentials, API keys, or session tokens. [VERIFIED: 05-CONTEXT.md]
- **Windows support hints:** Avoid Windows artifact or support claims until a future phase validates Windows artifacts and PTY behavior. [VERIFIED: 05-CONTEXT.md]
- **Package-manager install instructions:** Avoid Homebrew/npm install instructions except as future work because D-05 defers them. [VERIFIED: 05-CONTEXT.md]

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Release archive generation | Custom shell scripts that call `cargo build`, `tar`, and `gh release upload` | `cargo-dist` [WARNING: flagged as suspicious - verify before using.] generated release workflow | `cargo-dist` handles release planning, archives, manifests, and GitHub Release upload flow after human verification. [CITED: https://axodotdev.github.io/cargo-dist/book/ci/index.html] [VERIFIED: package-legitimacy check] |
| Checksum creation | Manual checksum naming conventions | `cargo-dist` [WARNING: flagged as suspicious - verify before using.] default per-archive `.sha256` output | `cargo-dist` documents matching SHA-256 checksum files for generated archives by default after the package/tool is verified. [CITED: https://axodotdev.github.io/cargo-dist/book/artifacts/checksums.html] [VERIFIED: package-legitimacy check] |
| Artifact name docs | Guessed README filenames | `dist plan` output and release workflow artifacts | Generated output is the source of truth for README install commands. [CITED: https://axodotdev.github.io/cargo-dist/book/quickstart/rust.html] |
| Credential onboarding | Token-paste instructions or setup wizard | Existing `codex` authentication boundary | DrunkCodex wraps the user's existing `codex` command and does not need pasted credentials. [VERIFIED: 05-CONTEXT.md] |
| Responsible-use enforcement | Runtime drinking limits or safety rules | README note plus `--off`, prompt packs, prompt caps, custom prompts, config overrides | v1 explicitly uses documentation and controls, not runtime-enforced drinking policy. [VERIFIED: AGENTS.md] [VERIFIED: 05-CONTEXT.md] |

**Key insight:** Phase 5 is mostly release-process trust and documentation alignment; custom packaging or credential flows would expand the trusted surface without helping the v1 CLI wrapper. [VERIFIED: 05-CONTEXT.md]

## Common Pitfalls

### Pitfall 1: Generated Artifacts Do Not Match README

**What goes wrong:** README lists archive/checksum names that are not produced by CI. [VERIFIED: 05-CONTEXT.md]

**Why it happens:** Docs are written before `dist plan` or release workflow output is inspected. [CITED: https://axodotdev.github.io/cargo-dist/book/quickstart/rust.html]

**How to avoid:** Add a plan task that runs `dist plan`, captures expected artifact names, and updates README/tests from those names. [CITED: https://axodotdev.github.io/cargo-dist/book/quickstart/rust.html]

**Warning signs:** README contains placeholder version strings, guessed target triples, or checksum filenames that do not appear in `dist plan`. [VERIFIED: README.md]

### Pitfall 2: Platform Claims Outrun Validation

**What goes wrong:** README says Linux/macOS are verified before CI builds and smoke checks both platforms. [VERIFIED: 05-CONTEXT.md]

**Why it happens:** Platform rows are written as intent rather than release gate results. [VERIFIED: 05-CONTEXT.md]

**How to avoid:** Keep platform matrix language conditional until `cargo test`, `dist plan`, and release artifact generation pass for Linux/macOS. [VERIFIED: 05-CONTEXT.md] [CITED: https://axodotdev.github.io/cargo-dist/book/ci/index.html]

**Warning signs:** Windows appears in install commands, or Linux/macOS are called verified before workflow artifacts exist. [VERIFIED: 05-CONTEXT.md]

### Pitfall 3: Trust Copy Sounds Like a Security Audit

**What goes wrong:** README implies artifacts are "safe", "audited", "malware-free", or guaranteed secure. [VERIFIED: 05-CONTEXT.md]

**Why it happens:** Provenance, checksums, and dependency facts are over-marketed as guarantees. [VERIFIED: 05-CONTEXT.md]

**How to avoid:** Use factual claims only: tagged source, GitHub release assets, checksum files, lockfile, no credential prompts, and user-controlled wrapper behavior. [VERIFIED: 05-CONTEXT.md]

**Warning signs:** Any broad adjective that cannot be directly verified by source, CI, checksum, or runtime behavior. [VERIFIED: 05-CONTEXT.md]

### Pitfall 4: `cargo-dist` Init Blocks On Metadata

**What goes wrong:** `dist init` can error when repository URLs in `Cargo.toml` are missing or unsuitable. [CITED: https://axodotdev.github.io/cargo-dist/book/quickstart/rust.html]

**Why it happens:** Current Cargo metadata has `repository: null`, even though git remote `origin` points to a GitHub SSH alias. [VERIFIED: cargo metadata] [VERIFIED: git remote -v]

**How to avoid:** Add or confirm the public repository URL in `Cargo.toml` before final release docs. [CITED: https://doc.rust-lang.org/cargo/reference/manifest.html]

**Warning signs:** `dist init` prompts/errors about repository metadata or README provenance cannot link a canonical source URL. [CITED: https://axodotdev.github.io/cargo-dist/book/quickstart/rust.html]

### Pitfall 5: License Metadata Is Not Included In Archives

**What goes wrong:** `Cargo.toml` says `license = "MIT"` but archives cannot auto-include a `LICENSE*` file because none exists. [VERIFIED: Cargo.toml] [VERIFIED: find LICENSE]

**Why it happens:** Cargo package metadata and archive contents are separate. [CITED: https://doc.rust-lang.org/cargo/reference/manifest.html] [CITED: https://axodotdev.github.io/cargo-dist/book/artifacts/archives.html]

**How to avoid:** Add a `LICENSE` file that matches the Cargo metadata before release archives are generated. [VERIFIED: Cargo.toml]

**Warning signs:** `cargo-dist` archive contents include README but no license text. [CITED: https://axodotdev.github.io/cargo-dist/book/artifacts/archives.html]

## Code Examples

Verified patterns from official sources and the codebase:

### Cargo Source Install Fallback

```bash
# Source: https://doc.rust-lang.org/cargo/commands/cargo-install.html
cargo install --path .
```

Cargo installs executable `[[bin]]` targets into the installation root's `bin` folder, and this repo defines a `drunkcodex` binary target. [CITED: https://doc.rust-lang.org/cargo/commands/cargo-install.html] [VERIFIED: Cargo.toml]

### Release Verification Commands For README

```bash
# Source: cargo-dist checksum docs; adjust filenames after `dist plan`.
sha256sum -c drunkcodex-x86_64-unknown-linux-gnu.tar.xz.sha256
tar -xf drunkcodex-x86_64-unknown-linux-gnu.tar.xz
./drunkcodex --version
./drunkcodex --help
./drunkcodex --show-config
./drunkcodex --dry-run codex --help
```

The smoke commands match implemented CLI surfaces and existing README examples. [VERIFIED: src/cli.rs] [VERIFIED: README.md]

### README Assertion Test Shape

```rust
// Source: tests/cli.rs existing pattern
#[test]
fn readme_documents_phase_five_release_trust_surface() {
    let readme = std::fs::read_to_string("README.md").unwrap();

    assert_contains(&readme, "GitHub release");
    assert_contains(&readme, "sha256");
    assert_contains(&readme, "drunkcodex codex");
    assert_contains(&readme, "Security and Credentials");
    assert_contains(&readme, "does not ask");
    assert_contains(&readme, "Responsible Consumption");
}
```

`tests/cli.rs` already uses README assertion helpers, so Phase 5 should extend the existing pattern. [VERIFIED: tests/cli.rs]

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| Local `cargo install --path .` as the only install story | GitHub release archives with checksums first; Cargo source install as fallback | Locked for Phase 5 on 2026-06-28 | README top install section must be rewritten. [VERIFIED: 05-CONTEXT.md] |
| Manual release tarballs/checksums | `cargo-dist` generated CI and artifacts | `cargo-dist` docs current as of latest observed release `v0.32.0` on 2026-05-21 | Planner should create/review generated workflow instead of scripts. [CITED: https://github.com/axodotdev/cargo-dist/releases/latest] |
| Broad security promises | Provenance plus checksums plus no-credential design boundary | Locked for Phase 5 on 2026-06-28 | README must avoid audit/malware-free guarantees. [VERIFIED: 05-CONTEXT.md] |
| Platform-neutral v1 docs | Linux/macOS verified only after CI validation; Windows not release-verified | Locked for Phase 5 on 2026-06-28 | README needs a platform/caveat matrix. [VERIFIED: 05-CONTEXT.md] |

**Deprecated/outdated:**

- "Release archives are not active yet" in README is outdated once Phase 5 lands and must be replaced by the GitHub release archive path. [VERIFIED: README.md] [VERIFIED: 05-CONTEXT.md]
- "Signed release packaging" remains out of v1; do not replace checksums with a signing/attestation scope unless the user reopens the deferred decision. [VERIFIED: 05-CONTEXT.md]

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | None. | All sections | All claims were either copied from phase context, verified from repo commands, or cited from official/current docs; unresolved items are listed as open questions. |

## Open Questions

1. **What exact public repository URL should be written into `Cargo.toml` and README?**
   - What we know: git remote `origin` is `git@github.com-castlew640:castlew640/ChudCodeCLI.git`. [VERIFIED: git remote -v]
   - What's unclear: the SSH host alias does not prove the exact public HTTPS URL to publish in Cargo metadata. [VERIFIED: git remote -v]
   - Recommendation: planner should add a human confirmation task before setting `repository = "https://github.com/..."`. [VERIFIED: cargo metadata]

2. **Should Phase 5 temporarily enable `pr-run-mode = "upload"` for artifact smoke testing?**
   - What we know: `cargo-dist` defaults PR checks to `plan`; `upload` builds artifacts and uploads them to the PR workflow summary but is slower. [CITED: https://axodotdev.github.io/cargo-dist/book/quickstart/rust.html] [CITED: https://axodotdev.github.io/cargo-dist/book/reference/config.html]
   - What's unclear: whether the project wants the extra CI cost during Phase 5 validation. [VERIFIED: 05-CONTEXT.md]
   - Recommendation: use `plan` by default; enable `upload` only in a temporary validation commit or manual branch run if Linux/macOS artifact verification is otherwise hard. [CITED: https://axodotdev.github.io/cargo-dist/book/reference/config.html]

3. **How should `cargo-dist` be installed/pinned in CI after human verification?**
   - What we know: official docs list prebuilt installer scripts and `cargo install cargo-dist --locked`; latest observed GitHub release is `v0.32.0`. [CITED: https://axodotdev.github.io/cargo-dist/book/install.html] [CITED: https://github.com/axodotdev/cargo-dist/releases/latest]
   - What's unclear: local registry verification failed and the GSD legitimacy seam returned `SUS` due unknown registry signals. [VERIFIED: cargo search cargo-dist --limit 3] [VERIFIED: package-legitimacy check]
   - Recommendation: require a `checkpoint:human-verify` before installing the tool locally or accepting generated CI that fetches it. [VERIFIED: package-legitimacy check]

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|-------------|-----------|---------|----------|
| Rust `rustc` | Build/test | yes | 1.96.0 | GitHub Actions runner Rust toolchain if local version changes. [VERIFIED: rustc --version] |
| Cargo | Build/test/source install | yes | 1.96.0 | GitHub Actions runner Cargo. [VERIFIED: cargo --version] |
| `cargo-dist` [WARNING: flagged as suspicious - verify before using.] / `dist` | Release workflow init/plan/build | no | - | Install only after human verification; generated GitHub Actions can run remotely. [VERIFIED: command -v dist] [VERIFIED: command -v cargo-dist] [VERIFIED: package-legitimacy check] |
| Git | Tag-triggered release flow | yes | 2.43.0 | None for release tagging. [VERIFIED: git --version] |
| GitHub Actions | Linux/macOS artifact build | remote service | - | Local `dist build` only covers current host; macOS artifacts require CI. [CITED: https://axodotdev.github.io/cargo-dist/book/ci/index.html] |
| GitHub CLI `gh` | Optional release/attestation inspection | yes | 2.45.0 | Browser/GitHub UI. [VERIFIED: gh --version] |
| `sha256sum` | Linux checksum verification examples | yes | GNU coreutils 9.4 | `shasum -a 256 -c` where available. [VERIFIED: sha256sum --version] |
| `shasum` | macOS checksum verification examples | yes | 6.04 | `sha256sum` on Linux. [VERIFIED: shasum --version] |
| `tar` | Unpack `.tar.xz` archives | yes | GNU tar 1.35 | Platform tar implementation on macOS/Linux. [VERIFIED: tar --version] |
| `unzip` | Windows/zip archive handling | no | - | Not needed for Phase 5 because Windows artifacts are out of v1. [VERIFIED: command -v unzip] [VERIFIED: 05-CONTEXT.md] |

**Missing dependencies with no fallback:**

- None for writing the plan; however, executing local `dist init`/`dist plan` is blocked until `cargo-dist` is installed after human verification. [VERIFIED: command -v dist] [VERIFIED: package-legitimacy check]

**Missing dependencies with fallback:**

- `cargo-dist` is missing locally; fallback is a planner task to human-verify and install it, then run generated GitHub Actions remotely. [VERIFIED: command -v dist] [CITED: https://axodotdev.github.io/cargo-dist/book/install.html]
- `unzip` is missing; fallback is to avoid `.zip` artifacts in Phase 5 because Windows artifacts are deferred. [VERIFIED: command -v unzip] [VERIFIED: 05-CONTEXT.md]

## Validation Architecture

### Test Framework

| Property | Value |
|----------|-------|
| Framework | Rust `cargo test` with integration tests under `tests/*.rs`. [VERIFIED: cargo test -- --list] |
| Config file | `Cargo.toml`; no separate test config found. [VERIFIED: Cargo.toml] |
| Quick run command | `cargo test --test cli readme_documents_phase_five_release_trust_surface -- --exact` after adding the Phase 5 README assertion test. [VERIFIED: tests/cli.rs] |
| Full suite command | `cargo test` [VERIFIED: cargo test -- --list] |

### Phase Requirements -> Test Map

| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|--------------|
| PKG-01 | Release workflow/config exists and `dist plan` reports Linux/macOS archives/checksums. [VERIFIED: .planning/REQUIREMENTS.md] | CI/smoke | `dist plan` plus generated GitHub Actions run | no, Wave 0 creates `.github/workflows/release.yml` and dist config. [VERIFIED: find .github] |
| PKG-02 | README includes release install, `drunkcodex codex ...`, config examples, `--show-config`, dry-run, `--off`, and common flags. [VERIFIED: .planning/REQUIREMENTS.md] | docs/unit | `cargo test --test cli readme_documents_phase_five_release_trust_surface -- --exact` | partial, existing README tests need extension. [VERIFIED: tests/cli.rs] |
| PKG-03 | README responsible-consumption note frames the theme as optional and user-controlled. [VERIFIED: .planning/REQUIREMENTS.md] | docs/unit | `cargo test --test cli readme_documents_phase_five_release_trust_surface -- --exact` | partial, existing README has section but needs Phase 5 controls linkage. [VERIFIED: README.md] |
| PKG-04 | README states DrunkCodex wraps existing Codex and does not request OpenAI/Codex credentials/API keys/session tokens. [VERIFIED: .planning/REQUIREMENTS.md] | docs/unit | `cargo test --test cli readme_documents_phase_five_release_trust_surface -- --exact` | partial, existing paragraph should become dedicated section. [VERIFIED: README.md] |

### Sampling Rate

- **Per task commit:** `cargo test --test cli` for README/help changes, and `dist plan` for release config changes once `cargo-dist` is installed. [VERIFIED: tests/cli.rs] [CITED: https://axodotdev.github.io/cargo-dist/book/quickstart/rust.html]
- **Per wave merge:** `cargo test` plus `dist plan`; if artifact validation is needed, run generated release workflow in PR upload/dry-run mode. [VERIFIED: cargo test -- --list] [CITED: https://axodotdev.github.io/cargo-dist/book/reference/config.html]
- **Phase gate:** Full suite green, `dist plan` clean, release artifact names reflected in README, and Linux/macOS archive/checksum generation verified before platform claims. [VERIFIED: 05-CONTEXT.md]

### Wave 0 Gaps

- [ ] `.github/workflows/release.yml` - generated/reviewed cargo-dist release workflow for PKG-01. [VERIFIED: find .github]
- [ ] Cargo-dist config in `Cargo.toml`, `dist.toml`, or `dist-workspace.toml` - generated by `dist init` for PKG-01. [CITED: https://axodotdev.github.io/cargo-dist/book/quickstart/rust.html]
- [ ] `LICENSE` - MIT license text matching `Cargo.toml` metadata for release archive trust polish. [VERIFIED: Cargo.toml] [VERIFIED: find LICENSE]
- [ ] `tests/cli.rs` Phase 5 README assertion test - covers PKG-02, PKG-03, and PKG-04. [VERIFIED: tests/cli.rs]
- [ ] Human verification checkpoint for `cargo-dist` package/tool before installing or accepting generated CI fetch behavior. [VERIFIED: package-legitimacy check]

## Security Domain

### Applicable ASVS Categories

| ASVS Category | Applies | Standard Control |
|---------------|---------|------------------|
| V2 Authentication | no for DrunkCodex runtime; yes for CI token use | Do not request OpenAI/Codex credentials; use GitHub `GITHUB_TOKEN` only inside release workflow with least required permissions. [VERIFIED: 05-CONTEXT.md] [CITED: https://docs.github.com/en/actions/tutorials/authenticate-with-github_token] |
| V3 Session Management | no | DrunkCodex has no user session system in Phase 5. [VERIFIED: src/main.rs] |
| V4 Access Control | yes for release workflow | Set workflow/job permissions narrowly; GitHub docs recommend least required `GITHUB_TOKEN` permissions. [CITED: https://docs.github.com/en/actions/tutorials/authenticate-with-github_token] |
| V5 Input Validation | yes for workflow/docs boundaries | Avoid untrusted inline shell interpolation, keep tag-triggered release flow simple, and write README commands with quoted filenames where needed. [CITED: https://docs.github.com/en/actions/reference/security/secure-use] |
| V6 Cryptography | yes for checksums | Use `cargo-dist` SHA-256 checksum files; do not hand-roll crypto or claim signatures/attestations unless a future scope adds them. [CITED: https://axodotdev.github.io/cargo-dist/book/artifacts/checksums.html] [VERIFIED: 05-CONTEXT.md] |

### Known Threat Patterns for Rust CLI Release Packaging

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Credential phishing through install/docs | Spoofing / Information Disclosure | Dedicated "Security and Credentials" README section: DrunkCodex wraps existing `codex` and never asks for pasted OpenAI/Codex credentials, API keys, or session tokens. [VERIFIED: 05-CONTEXT.md] |
| Artifact tampering or wrong download | Tampering | Attach checksums next to GitHub release archives and document `sha256sum -c` / `shasum -a 256 -c`; avoid claiming checksums are a full security audit. [CITED: https://axodotdev.github.io/cargo-dist/book/artifacts/checksums.html] [VERIFIED: 05-CONTEXT.md] |
| Overprivileged release workflow token | Elevation of Privilege | Use minimum `GITHUB_TOKEN` permissions and avoid broad secrets; GitHub docs recommend least required access. [CITED: https://docs.github.com/en/actions/tutorials/authenticate-with-github_token] |
| Third-party action compromise | Tampering / Elevation of Privilege | Prefer generated minimal workflow, inspect generated actions, and pin third-party actions to full commit SHA where practical. [CITED: https://docs.github.com/en/actions/reference/security/secure-use] |
| Misleading platform support | Spoofing / Repudiation | State Linux/macOS verified only after artifact generation and validation pass; state Windows is not release-verified. [VERIFIED: 05-CONTEXT.md] |
| Unsafe alcohol-theme pressure | Safety / Misuse | Keep responsible-consumption note visible and frame prompts as optional/user-controlled, with `--off`, non-alcoholic packs, caps, custom prompts, and config overrides. [VERIFIED: 05-CONTEXT.md] [CITED: https://www.cdc.gov/alcohol/about-alcohol-use/index.html] |

## Sources

### Primary (HIGH confidence)

- Project phase context `.planning/phases/05-packaging-trust-and-release-polish/05-CONTEXT.md` - locked decisions, scope, deferred items, code context. [VERIFIED: codebase grep]
- Project requirements `.planning/REQUIREMENTS.md` - PKG-01 through PKG-04 descriptions. [VERIFIED: codebase grep]
- Local code/docs: `Cargo.toml`, `Cargo.lock`, `README.md`, `src/cli.rs`, `src/main.rs`, `tests/cli.rs` - current binary metadata, README content, CLI surfaces, and tests. [VERIFIED: codebase grep]
- Local commands: `cargo metadata`, `cargo test -- --list`, `git remote -v`, `git tag --list`, `find .github`, `find LICENSE` - current repo/test/release state. [VERIFIED: local command]

### Secondary (MEDIUM confidence)

- cargo-dist book - Rust quickstart, install, artifacts, archives, checksums, CI, config, CLI manual. [CITED: https://axodotdev.github.io/cargo-dist/book/]
- cargo-dist GitHub release `v0.32.0` - latest observed release and artifact/checksum pattern. [CITED: https://github.com/axodotdev/cargo-dist/releases/latest]
- GitHub Docs - GitHub Releases, `GITHUB_TOKEN` permissions, secure workflow use, artifact attestations. [CITED: https://docs.github.com/en/repositories/releasing-projects-on-github/managing-releases-in-a-repository] [CITED: https://docs.github.com/en/actions/tutorials/authenticate-with-github_token] [CITED: https://docs.github.com/en/actions/reference/security/secure-use] [CITED: https://docs.github.com/en/actions/security-guides/using-artifact-attestations-to-establish-provenance-for-builds]
- Cargo Book - `cargo install --path` and manifest metadata. [CITED: https://doc.rust-lang.org/cargo/commands/cargo-install.html] [CITED: https://doc.rust-lang.org/cargo/reference/manifest.html]
- CDC Alcohol Use and Your Health - responsible-use framing. [CITED: https://www.cdc.gov/alcohol/about-alcohol-use/index.html]
- Command Line Interface Guidelines - help/docs/distribution expectations for CLI docs. [CITED: https://clig.dev/]

### Tertiary (LOW confidence)

- None used as authoritative support. [VERIFIED: research process]

## Metadata

**Confidence breakdown:**

- Standard stack: MEDIUM - `cargo-dist` is locked and documented, but local install/registry verification failed and the legitimacy seam returned `SUS`. [VERIFIED: 05-CONTEXT.md] [VERIFIED: package-legitimacy check]
- Architecture: HIGH - release responsibility boundaries come directly from locked Phase 5 decisions and existing repo surfaces. [VERIFIED: 05-CONTEXT.md] [VERIFIED: Cargo.toml] [VERIFIED: README.md]
- Pitfalls: MEDIUM - main pitfalls are grounded in official docs and current repo gaps, but exact `cargo-dist` generated files must be verified after installation. [CITED: https://axodotdev.github.io/cargo-dist/book/quickstart/rust.html] [VERIFIED: command -v dist]
- Security: MEDIUM - GitHub and project trust boundaries are clear, but workflow permissions must be reviewed after `dist init` generates concrete YAML. [CITED: https://docs.github.com/en/actions/tutorials/authenticate-with-github_token] [VERIFIED: find .github]

**Research date:** 2026-06-28
**Valid until:** 2026-07-05 for cargo-dist/GitHub Actions details; 2026-07-28 for stable project constraints and README requirements.

**Research seam notes:** `research-plan` routed cargo-dist docs to Context7, but Context7 MCP and `ctx7` CLI were unavailable; official cargo-dist docs were fetched through built-in web browsing. [VERIFIED: command -v ctx7] The `websearch` seam returned unavailable because `BRAVE_API_KEY` is not set, so GitHub/Cargo/CDC/CLI docs were fetched directly by URL. [VERIFIED: gsd-tools query websearch] Two curated cache writes failed due read-only `/home/castlewr/.gsd`, then succeeded as project web-source cache entries. [VERIFIED: research-store put]
