# Phase 5: Packaging, Trust, and Release Polish - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md - this log preserves the alternatives considered.

**Date:** 2026-06-28
**Phase:** 5-Packaging, Trust, and Release Polish
**Areas discussed:** Install Surface, Trust Posture, Platform Claims, README Shape

---

## Install Surface

| Option | Description | Selected |
|--------|-------------|----------|
| GitHub Archives | CI-built release archives/checksums, with Cargo source install as the developer fallback. | yes |
| Cargo Source Only | Keep v1 intentionally local with `cargo install --path .` and polish docs/tests around that path. | |
| Package Managers | Add Homebrew or npm shim work now, increasing release scope and trust surface. | |
| Other | Describe preferred release path. | |

**User's choice:** GitHub Archives.
**Notes:** v1 should prepare GitHub release archives/checksums while preserving Cargo source install as fallback.

| Option | Description | Selected |
|--------|-------------|----------|
| Linux + macOS archives | Pragmatic first release set, fewer Windows PTY/release surprises. | yes |
| Linux-only archive | Smallest release scope, but weaker as a general v1. | |
| Linux + macOS + Windows archives | Broadest release set, but likely needs more platform validation. | |
| Other | Describe target artifact set. | |

**User's choice:** Linux + macOS archives.
**Notes:** Windows artifacts are not part of the first release target.

| Option | Description | Selected |
|--------|-------------|----------|
| `cargo-dist` in GitHub Actions | Standard Rust binary release path matching stack guidance. | yes |
| Hand-written GitHub Actions | More explicit control, more maintenance. | |
| Manual local release commands | Lowest setup cost, weakest repeatability. | |
| Other | Describe release automation. | |

**User's choice:** `cargo-dist` in GitHub Actions.
**Notes:** Prefer standard release automation over manual commands or hand-rolled workflows.

| Option | Description | Selected |
|--------|-------------|----------|
| Homebrew and npm shims | Document as future options, not current install paths. | yes |
| Only npm shim | Allow Homebrew now, defer npm. | |
| Nothing | Include package-manager installs in v1. | |
| Other | Describe boundary. | |

**User's choice:** Homebrew and npm shims remain out of v1.
**Notes:** Package-manager distribution is deferred.

---

## Trust Posture

| Option | Description | Selected |
|--------|-------------|----------|
| Provenance + checksums | Document source repo, generated release artifacts, checksums, no credential handling, and keep claims factual. | yes |
| README notes only | Rely on clear install/security copy, no artifact-level provenance beyond GitHub release files. | |
| Signed artifacts | Require signing in v1, increasing setup and key-management scope. | |
| Other | Describe trust posture. | |

**User's choice:** Provenance + checksums.
**Notes:** Trust should be factual and verifiable through release artifacts and checksums.

| Option | Description | Selected |
|--------|-------------|----------|
| Strong no-token boundary | DrunkCodex wraps your existing `codex`; it never asks for OpenAI/Codex credentials, API keys, or session tokens. | yes |
| Short warning only | Keep the existing note but avoid expanding the security section. | |
| Detailed threat model | Add a longer security section covering malicious lookalikes, logs, prompts, and credentials. | |
| Other | Describe wording/section depth. | |

**User's choice:** Strong no-token boundary.
**Notes:** Credential safety should be explicit and prominent.

| Option | Description | Selected |
|--------|-------------|----------|
| Minimal factual list | Mention Rust/Cargo lockfile, core dependencies, and that release builds are from the tagged source. | yes |
| No dependency discussion | Keep README focused on usage and credentials only. | |
| Full supply-chain audit claims | Document dependencies as audited/trusted, which would require stronger evidence. | |
| Other | Describe dependency trust language. | |

**User's choice:** Minimal factual dependency/source list.
**Notes:** Do not overstate dependency audit status.

| Option | Description | Selected |
|--------|-------------|----------|
| No security guarantees | Avoid safe, audited, or malware-free claims; promise observable behaviors and provenance only. | yes |
| Basic safe claim | Say it is safe because it does not handle credentials. | |
| Full trust guarantee | Present v1 as fully security-reviewed and safe to install. | |
| Other | Describe what not to promise. | |

**User's choice:** No security guarantees.
**Notes:** Avoid broad security claims.

---

## Platform Claims

| Option | Description | Selected |
|--------|-------------|----------|
| Linux + macOS verified | Align claims with chosen release artifacts and avoid Windows confidence until validated. | yes |
| Linux only verified | Safest claim, but inconsistent with macOS release archives. | |
| Linux + macOS + Windows supported | Broad claim, but would need Windows release and PTY validation. | |
| Other | Describe platform claim. | |

**User's choice:** Linux + macOS verified.
**Notes:** README claims should follow completed CI/release verification.

| Option | Description | Selected |
|--------|-------------|----------|
| Not included yet | Windows is not part of the first release artifact/verification set. | yes |
| Source-build experimental | Windows may work from source but is not release-verified. | |
| Fully supported from source | Claim Windows support without binary artifacts. | |
| Other | Describe Windows wording. | |

**User's choice:** Windows not included yet.
**Notes:** Do not imply Windows support in v1.

| Option | Description | Selected |
|--------|-------------|----------|
| Build/test/release archive jobs for both | `cargo test` plus release artifact generation on Linux and macOS. | yes |
| Build-only release jobs | Generate artifacts but skip full tests on macOS. | |
| Manual smoke only | Document local checks without CI matrix enforcement. | |
| Other | Describe validation bar. | |

**User's choice:** Build/test/release archive jobs for Linux and macOS.
**Notes:** Verification bar includes tests and artifact generation.

| Option | Description | Selected |
|--------|-------------|----------|
| Brief caveat matrix | PTY prompt rendering verified on Linux/macOS, fallback/non-TTY mode disables prompts, Windows not release-verified. | yes |
| Keep caveats in prose only | Shorter README, less scannable. | |
| Avoid platform caveats | Simpler docs, but risks overclaiming behavior. | |
| Other | Describe caveat style. | |

**User's choice:** Brief caveat matrix.
**Notes:** Platform limitations should be scannable.

---

## README Shape

| Option | Description | Selected |
|--------|-------------|----------|
| Release archives first | GitHub release archive install is primary, Cargo source install is fallback/developer path. | yes |
| Cargo first | Keep `cargo install --path .` as the primary path, release archives as optional. | |
| Both equal | Present archives and Cargo side by side. | |
| Other | Describe README install priority. | |

**User's choice:** Release archives first.
**Notes:** README should shift away from local-source-only install as the primary story.

| Option | Description | Selected |
|--------|-------------|----------|
| Dedicated section plus prompt controls nearby | Keep it visible and tie it to `--off`, non-alcoholic packs, caps, and custom prompts. | yes |
| Short footnote near the top | Visible early, less complete. | |
| Only at the bottom | Keeps usage docs cleaner, but weaker safety visibility. | |
| Other | Describe placement. | |

**User's choice:** Dedicated responsible-consumption section plus nearby prompt controls.
**Notes:** Keep the safety framing visible and practical.

| Option | Description | Selected |
|--------|-------------|----------|
| Dedicated Security and Credentials section | Explicit enough for a Codex-adjacent wrapper and easy to link. | yes |
| Inline in Launch Contract only | Keep existing flow, less prominent. | |
| Warning callout at top | Most prominent, but may make the tool feel riskier than needed. | |
| Other | Describe structure. | |

**User's choice:** Dedicated Security and Credentials section.
**Notes:** The no-credentials message should be easy to find.

| Option | Description | Selected |
|--------|-------------|----------|
| Install + smoke + normal Codex + config | Release archive install, checksum verification, `drunkcodex codex`, config examples, `--show-config`, dry-run, `--off`. | yes |
| Minimal quickstart only | Shorter README, but weaker self-service trust/debuggability. | |
| Exhaustive flag catalog | Highly complete, but risks README bloat and duplicating help output. | |
| Other | Describe required examples. | |

**User's choice:** Install + smoke + normal Codex + config examples.
**Notes:** README should stay self-service without becoming a full flag catalog.

---

## the agent's Discretion

- Exact `cargo-dist` configuration and GitHub Actions layout.
- Exact README wording and section ordering within the locked content priorities.
- Exact checksum/provenance presentation between README and GitHub release notes.

## Deferred Ideas

- Homebrew formula distribution.
- npm shim distribution.
- Windows release artifacts and verified Windows support claims.
- Signed artifacts or key-management workflow beyond checksums and GitHub release provenance.
