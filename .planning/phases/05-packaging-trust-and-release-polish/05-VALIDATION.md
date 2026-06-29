---
phase: 05
slug: packaging-trust-and-release-polish
status: draft
nyquist_compliant: true
wave_0_complete: false
created: 2026-06-28
---

# Phase 05 - Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust `cargo test` integration tests under `tests/*.rs`; cargo-dist release planning smoke checks |
| **Config file** | `Cargo.toml`; cargo-dist config to be generated or added during Wave 0 |
| **Quick run command** | `cargo test --test cli readme_documents_phase_five_release_trust_surface -- --exact` |
| **Full suite command** | `cargo test` plus `dist plan` after cargo-dist is human-verified and installed |
| **Estimated runtime** | ~30-120 seconds locally, excluding GitHub Actions release workflow validation |

---

## Sampling Rate

- **After every task commit:** Run the narrow command tied to the touched surface:
  - README/help/docs changes: `cargo test --test cli readme_documents_phase_five_release_trust_surface -- --exact`
  - packaging/release config changes: `dist plan` after cargo-dist installation
- **After every plan wave:** Run `cargo test` and `dist plan`
- **Before `$gsd-verify-work`:** Full suite must be green and release artifact generation must be validated locally or through GitHub Actions
- **Max feedback latency:** 120 seconds for local commands; remote release workflow validation is a manual gate

---

## Per-Requirement Verification Map

| Requirement | Behavior | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|-------------|----------|-----------------|-----------|-------------------|-------------|--------|
| PKG-01 | Release workflow/config exists and cargo-dist reports Linux/macOS archives plus checksums | Release workflow uses least-needed GitHub token permissions and does not request OpenAI/Codex credentials | release smoke | `dist plan`; generated GitHub Actions release dry run or tagged release validation | no - Wave 0 creates `.github/workflows/release.yml` and cargo-dist config | pending |
| PKG-02 | README documents install flow, `drunkcodex codex ...`, config examples, `--show-config`, `--dry-run`, `--off`, and common flags | README commands do not ask users to paste secrets | docs/unit | `cargo test --test cli readme_documents_phase_five_release_trust_surface -- --exact` | partial - extend `tests/cli.rs` | pending |
| PKG-03 | README responsible-consumption note frames the theme as optional and user-controlled | Docs include off switch, non-alcoholic prompt framing, prompt caps, and custom prompts | docs/unit | `cargo test --test cli readme_documents_phase_five_release_trust_surface -- --exact` | partial - existing README section needs Phase 5 control linkage | pending |
| PKG-04 | README states DrunkCodex wraps an existing Codex command and never requests OpenAI/Codex API keys, session tokens, or credentials | Trust copy prevents credential phishing and clarifies wrapper boundary | docs/unit | `cargo test --test cli readme_documents_phase_five_release_trust_surface -- --exact` | partial - promote existing copy into a dedicated section | pending |

---

## Wave 0 Requirements

- [ ] `.github/workflows/release.yml` - cargo-dist release workflow for PKG-01.
- [ ] Cargo-dist config in `Cargo.toml`, `dist.toml`, or `dist-workspace.toml` - generated or added for PKG-01.
- [ ] `LICENSE` - MIT license text matching `Cargo.toml`.
- [ ] `tests/cli.rs` - Phase 5 README assertion test covering PKG-02, PKG-03, and PKG-04.
- [ ] Human verification checkpoint for the `cargo-dist` package/tool before installing it locally or accepting generated CI fetch behavior.

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Human verifies cargo-dist before install or generated CI fetch behavior | PKG-01 | Local package legitimacy check returned `SUS`; installation should not be automated blindly | Inspect the exact cargo-dist install source/version and generated workflow before approving release config execution |
| Linux/macOS release artifacts install a `drunkcodex` binary | PKG-01 | macOS artifacts require GitHub-hosted validation or maintainer machine validation | Run the generated release workflow or release dry run, download Linux/macOS archives, verify checksums, unpack, and run `drunkcodex --version` |
| Public repository URL is correct before publishing Cargo metadata | PKG-01, PKG-04 | The current remote is SSH-only and the public URL may differ from local origin | Confirm the canonical public GitHub URL before setting `repository` metadata or README release links |

---

## Validation Sign-Off

- [x] All requirements have an automated verify command or a documented manual gate
- [x] Sampling continuity: no 3 consecutive tasks should proceed without `cargo test`, `dist plan`, or a documented manual release gate
- [x] Wave 0 covers all missing validation references
- [x] No watch-mode flags
- [x] Feedback latency target is under 120 seconds for local checks
- [x] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
