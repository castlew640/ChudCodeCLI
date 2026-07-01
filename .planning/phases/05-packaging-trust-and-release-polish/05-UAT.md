---
phase: 05-packaging-trust-and-release-polish
plan: "03"
artifact: uat
status: accepted-conservative
updated: 2026-07-01
---

# Phase 05 UAT: Release Archive and Checksum Validation

This record separates local release planning/docs evidence from actual release archive validation. The generated GitHub Release workflow completed successfully and the `v0.1.0` release page listed Linux/macOS archives plus checksum assets. Local Linux and macOS checksum/version smoke tests were intentionally skipped after user approval because the browser/WSL download path was cumbersome and no Mac was available.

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
| Local archive files | `test -f target/distrib/...` | SKIPPED | No local release archives or checksum files were present under `target/distrib`; release evidence came from the successful GitHub workflow and release asset list instead. |

## Published Release Artifacts

Workflow evidence:

- GitHub Actions `Release` workflow for `v0.1.0` completed with a green check.
- User-provided workflow page: `https://github.com/castlew640/ChudCodeCLI/actions/workflows/release.yml`
- User confirmed the `v0.1.0` release assets listed below were visible on GitHub.

| Platform | Archive | Checksum | GitHub Asset Published | Local Checksum Verified | `drunkcodex --version` Smoke |
|----------|---------|----------|------------------------|-------------------------|------------------------------|
| x64 Linux | `drunkcodex-x86_64-unknown-linux-gnu.tar.xz` (`sha256:af092aaff03781b2138bfb4aeb9c81a2870e5f1cf6c24a1da7b8259cfbdad58f`) | `drunkcodex-x86_64-unknown-linux-gnu.tar.xz.sha256` (`sha256:4c99e9c9c305349b972791053bd21eed438d46f190c705a32e95f9d0bc0e1cde`) | PASS | SKIPPED - browser/WSL download friction accepted by user | SKIPPED - browser/WSL download friction accepted by user |
| Apple Silicon macOS | `drunkcodex-aarch64-apple-darwin.tar.xz` (`sha256:d4508e33880f55e221c45a519f1ee3bcb5f6ccf556d5117526c8f48849f03c58`) | `drunkcodex-aarch64-apple-darwin.tar.xz.sha256` (`sha256:d9f7a334b5f1905a3bf4c88ad1a5e093407d975df7e505ad42c358a65e74ba77`) | PASS | SKIPPED - no Mac available | SKIPPED - no Mac available |
| Intel macOS | `drunkcodex-x86_64-apple-darwin.tar.xz` (`sha256:767110c6bad6f59974bf9454c13ac0f211ef86c54fc30fb3e683015811c4ead3`) | `drunkcodex-x86_64-apple-darwin.tar.xz.sha256` (`sha256:89ba7d5235fd26b6f6634c90c751b396790f65a57219271b6c6880a554e21630`) | PASS | SKIPPED - no Mac available | SKIPPED - no Mac available |
| Source archive | `source.tar.gz` (`sha256:cb0c15ddc8a2f3bc769d65f5260ee6df3cfa02db8c0c96cd779fd4ba77259f5f`) | `source.tar.gz.sha256` (`sha256:8d0657a439787dd822d5c116b5b1e4b2fcf68f3c838af76568a578e97c09ba3d`) | PASS | SKIPPED | Not applicable |
| Aggregate checksum | `sha256.sum` (`sha256:8703922c504921744d95d50c4482ad31bc3385abe785410422ab1ece93d9b536`) | n/a | PASS | SKIPPED | Not applicable |

Other published asset:

- `dist-manifest.json` (`sha256:641dc243f27f908b11d578899cd5c93d062bd39db797d5dc2db28217faf490d9`)

## Requirement UAT Mapping

| Requirement | UAT Evidence | Status |
|-------------|--------------|--------|
| PKG-01 | Release workflow, `dist-workspace.toml`, Cargo metadata, adapted `dist plan`, green GitHub Release workflow, and visible `v0.1.0` release assets prove release-ready Linux/macOS archives and SHA-256 checksum files were published. Local checksum/version smoke tests were skipped and are not claimed. | PASS with documented skipped local smoke tests. |
| PKG-02 | README release install, checksum, wrapper usage, config, `--show-config`, `--dry-run`, `--off`, and smoke-check docs are covered by the Phase 5 README regression test. Platform wording says assets are published, not locally smoke-tested. | PASS. |
| PKG-03 | README responsible-consumption section links optional theme controls to `--off`, `hydration`, `focus`, `--max-prompts`, custom prompts, and config overrides. | PASS via README regression test. |
| PKG-04 | README Security and Credentials section states DrunkCodex wraps the existing `codex` command and never asks for OpenAI credentials, Codex credentials, API keys, or session tokens. | PASS via README regression test. |

## Task 2 Resolution

The user accepted a conservative release validation result:

- GitHub Release workflow: passed.
- Linux/macOS release assets and checksum files: published on `v0.1.0`.
- Linux local checksum and binary version smoke test: skipped due browser/WSL download friction.
- macOS local checksum and binary version smoke test: skipped because no Mac was available.
- README platform wording must not imply local binary smoke testing for Linux or macOS.

## Secret Handling

No OpenAI credentials, Codex credentials, API keys, session tokens, GitHub tokens, or workflow secrets are recorded in this UAT file.
