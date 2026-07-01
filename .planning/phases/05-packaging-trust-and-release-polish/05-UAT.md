---
phase: 05-packaging-trust-and-release-polish
plan: "03"
artifact: uat
status: pending-human-archive-validation
updated: 2026-07-01
---

# Phase 05 UAT: Release Archive and Checksum Validation

This record separates local release planning/docs evidence from actual release archive validation. No GitHub Actions run, downloaded Linux archive, downloaded macOS archive, checksum result, or unpacked `drunkcodex --version` output was available in this executor.

## Task 1 Local Validation

| Check | Command | Result | Evidence |
|-------|---------|--------|----------|
| Full Rust suite | `cargo test` | PASS | 77 tests passed across CLI, config, prompt, runner, signals, silence, and terminal integration targets; lib/main/doc targets had 0 tests. |
| Phase 5 README trust-surface regression | `cargo test --test cli readme_documents_phase_five_release_trust_surface -- --exact` | PASS | 1 test passed, 27 filtered out. |
| Bare cargo-dist release plan | `dist plan` | FAIL in this executor | `cargo metadata` tried to download uncached crates from `static.crates.io`; network/DNS is blocked. No artifact validation was inferred from this failed run. |
| cargo-dist release plan with metadata-only workaround | `PATH="/tmp/gsd-05-03-bin:$PATH" dist plan` | PASS | Temporary `/tmp` cargo wrapper added `--no-deps` only for `cargo metadata`; cargo-dist announced `v0.1.0` and listed the archive/checksum names below. |
| Release workflow exists | `test -f .github/workflows/release.yml` | PASS | Workflow file exists and installs cargo-dist v0.32.0. |
| Dist config exists | `test -f dist-workspace.toml` | PASS | Config pins cargo-dist 0.32.0, `pr-run-mode = "plan"`, `checksum = "sha256"`, and Linux/macOS targets. |
| License exists | `test -f LICENSE` | PASS | MIT license file exists for release archives. |
| Cargo metadata evidence | `cargo metadata --no-deps --format-version 1` | PASS | Package name `drunkcodex`, version `0.1.0`, license `MIT`, binary target `drunkcodex`, repository `https://github.com/castlew640/ChudCodeCLI`. |
| Local archive files | `test -f target/distrib/...` | PENDING | No local release archives or checksum files were present under `target/distrib`; Task 2 must provide real workflow/dry-run artifacts. |

## Planned Release Artifacts from `dist plan`

| Platform | Archive | Checksum | Local Archive Present | Checksum Verified | `drunkcodex --version` Smoke |
|----------|---------|----------|-----------------------|-------------------|------------------------------|
| x64 Linux | `drunkcodex-x86_64-unknown-linux-gnu.tar.xz` | `drunkcodex-x86_64-unknown-linux-gnu.tar.xz.sha256` | PENDING - not present locally | PENDING Task 2 | PENDING Task 2 |
| Apple Silicon macOS | `drunkcodex-aarch64-apple-darwin.tar.xz` | `drunkcodex-aarch64-apple-darwin.tar.xz.sha256` | PENDING - not present locally | PENDING Task 2 | PENDING Task 2 |
| Intel macOS | `drunkcodex-x86_64-apple-darwin.tar.xz` | `drunkcodex-x86_64-apple-darwin.tar.xz.sha256` | PENDING - not present locally | PENDING Task 2 | PENDING Task 2 |
| Source archive | `source.tar.gz` | `source.tar.gz.sha256` | PENDING - not present locally | PENDING Task 2 if used | Not applicable |
| Aggregate checksum | `sha256.sum` | n/a | PENDING - not present locally | PENDING Task 2 if used | Not applicable |

## Requirement UAT Mapping

| Requirement | UAT Evidence | Status |
|-------------|--------------|--------|
| PKG-01 | Release workflow, `dist-workspace.toml`, Cargo metadata, and adapted `dist plan` prove planned Linux/macOS archives and SHA-256 checksum names. Actual downloaded archive checksum verification and unpacked binary version smoke remain pending. | PARTIAL - local evidence passed; Task 2 archive validation pending. |
| PKG-02 | README release install, checksum, wrapper usage, config, `--show-config`, `--dry-run`, `--off`, and smoke-check docs are covered by the Phase 5 README regression test. | PASS for docs contract; final platform wording still must match Task 2 evidence. |
| PKG-03 | README responsible-consumption section links optional theme controls to `--off`, `hydration`, `focus`, `--max-prompts`, custom prompts, and config overrides. | PASS via README regression test. |
| PKG-04 | README Security and Credentials section states DrunkCodex wraps the existing `codex` command and never asks for OpenAI credentials, Codex credentials, API keys, or session tokens. | PASS via README regression test. |

## Task 2 Evidence Required

Resume with evidence from the generated release workflow or an equivalent release dry run:

1. Workflow run URL or local artifact source for Linux and macOS artifacts.
2. For x64 Linux: archive filename, checksum filename, checksum command/output, unpack command/output, and `drunkcodex --version` output.
3. For Apple Silicon macOS and/or Intel macOS: archive filename, checksum filename, checksum command/output, unpack command/output, and `drunkcodex --version` output.
4. Any failed platform result, if present, so README platform wording can keep that platform unverified.

## Secret Handling

No OpenAI credentials, Codex credentials, API keys, session tokens, GitHub tokens, or workflow secrets are recorded in this UAT file.
