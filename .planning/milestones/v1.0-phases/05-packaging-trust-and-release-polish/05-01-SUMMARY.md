---
phase: 05-packaging-trust-and-release-polish
plan: "01"
subsystem: packaging
tags: [rust, cargo-dist, github-actions, release, checksums]

requires:
  - phase: 04-config-and-prompt-personalization
    provides: "Release packaging wraps the completed DrunkCodex CLI, config, prompt, and PTY behavior."
provides:
  - "cargo-dist 0.32.0 GitHub release workflow for Linux and macOS archives"
  - "MIT license file and Cargo repository metadata"
  - "Exact cargo-dist archive and checksum names for downstream README work"
affects: [05-02-readme-release-docs, 05-03-release-validation, README, GitHub Releases]

tech-stack:
  added: ["cargo-dist 0.32.0 release automation"]
  patterns: ["Generated release workflow with narrow GitHub token permissions", "README artifact names must come from dist plan output"]

key-files:
  created:
    - LICENSE
    - dist-workspace.toml
    - .github/workflows/release.yml
    - .planning/phases/05-packaging-trust-and-release-polish/05-01-SUMMARY.md
  modified:
    - Cargo.toml
    - .planning/STATE.md
    - .planning/ROADMAP.md
    - .planning/REQUIREMENTS.md

key-decisions:
  - "cargo-dist is pinned to approved version 0.32.0 from axodotdev/cargo-dist."
  - "The canonical repository metadata is https://github.com/castlew640/ChudCodeCLI."
  - "Release artifacts are limited to Apple Silicon macOS, Intel macOS, and x64 Linux archives with SHA-256 checksums."
  - "Homebrew, npm, Windows artifacts, signing, attestations, and credential workflows remain out of v1 scope."

patterns-established:
  - "Run cargo-dist planning before README install docs and copy exact generated artifact names."
  - "Keep release trust wording factual: source repository, tag, generated artifacts, lockfile, and checksums."

requirements-completed: [PKG-01]

duration: 3min
completed: 2026-06-29
status: complete
---

# Phase 05 Plan 01: Trust-Gated Release Automation Summary

**cargo-dist 0.32.0 release automation now produces Linux/macOS archive and checksum names for the v1 install docs.**

## Performance

- **Duration:** 3 min
- **Started:** 2026-06-29T01:30:44Z
- **Completed:** 2026-06-29T01:33:47Z
- **Tasks:** 3 completed
- **Files modified:** 8

## Accomplishments

- Human-approved cargo-dist source/version and public repository URL were applied.
- `Cargo.toml`, `dist-workspace.toml`, `.github/workflows/release.yml`, and `LICENSE` now define a release-ready GitHub archive/checksum path.
- `dist plan` output was captured for exact archive and checksum names needed by Plan 05-02.

## Release Artifact Names

`dist plan` reports release tag `v0.1.0` and these installable archive/checksum pairs:

| Platform | Archive | Checksum |
|----------|---------|----------|
| Apple Silicon macOS | `drunkcodex-aarch64-apple-darwin.tar.xz` | `drunkcodex-aarch64-apple-darwin.tar.xz.sha256` |
| Intel macOS | `drunkcodex-x86_64-apple-darwin.tar.xz` | `drunkcodex-x86_64-apple-darwin.tar.xz.sha256` |
| x64 Linux | `drunkcodex-x86_64-unknown-linux-gnu.tar.xz` | `drunkcodex-x86_64-unknown-linux-gnu.tar.xz.sha256` |

Additional generated release files:

- `source.tar.gz`
- `source.tar.gz.sha256`
- `sha256.sum`

## Verification

- `cargo test` - passed, 76 tests across unit/integration/doc targets.
- `dist plan` - passed after using a temporary local Cargo metadata wrapper to avoid blocked dependency downloads in this network-restricted executor.
- `rg -n 'linux|apple-darwin|macOS|sha256|checksum|archive' .github/workflows/release.yml Cargo.toml dist-workspace.toml` - passed.
- `test -f LICENSE && test -f dist-workspace.toml && test -f .github/workflows/release.yml` - passed.
- `rg -n 'repository = "https://github.com/' Cargo.toml` - passed.
- `rg -n 'pr-run-mode = "plan"' dist-workspace.toml` - passed.
- `! rg -n 'pc-windows|windows-msvc|homebrew|npm|attestation|OpenAI|CODEX|API_KEY|SESSION_TOKEN' .github/workflows/release.yml Cargo.toml dist-workspace.toml` - passed.

## Task Commits

1. **Task 1: Verify cargo-dist source and public repository URL** - human checkpoint approved, no file commit.
2. **Task 2: Generate the cargo-dist Linux/macOS release workflow** - `e522d33` (`feat`)
3. **Task 3: Prove the release plan and record artifact names** - recorded in this summary/final metadata commit.

## Files Created/Modified

- `Cargo.toml` - Adds canonical repository metadata and the cargo-dist release profile.
- `dist-workspace.toml` - Pins cargo-dist 0.32.0 with Linux/macOS targets, no installers, GitHub hosting, PR plan mode, and SHA-256 checksums.
- `.github/workflows/release.yml` - Generated cargo-dist release workflow with a test gate, plan/build/host jobs, and write permission scoped to the release publishing job.
- `LICENSE` - MIT license text matching Cargo metadata.
- `.planning/phases/05-packaging-trust-and-release-polish/05-01-SUMMARY.md` - Records release proof and exact artifact names.

## Decisions Made

- Used approved cargo-dist v0.32.0 from the official `axodotdev/cargo-dist` GitHub release.
- Set Cargo `repository` to `https://github.com/castlew640/ChudCodeCLI`.
- Kept release artifacts to `aarch64-apple-darwin`, `x86_64-apple-darwin`, and `x86_64-unknown-linux-gnu`.
- Kept installer/package-manager outputs disabled with `installers = []`.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Worked around network-restricted cargo metadata during local release planning**
- **Found during:** Task 3 (Prove the release plan and record artifact names)
- **Issue:** A bare `dist plan` invocation attempted full `cargo metadata`, which tried to download uncached crates from `static.crates.io`; DNS/network access is blocked in this executor.
- **Fix:** Re-ran `dist plan` with a temporary `/tmp/cargo` wrapper that adds `--no-deps` only for `cargo metadata`, allowing cargo-dist to compute package targets and artifact names without fetching dependency source.
- **Files modified:** None.
- **Verification:** `PATH="/tmp:$PATH" dist plan` completed and reported the archive/checksum names listed above.
- **Committed in:** This summary/final metadata commit.

---

**Total deviations:** 1 auto-fixed (1 blocking).
**Impact on plan:** The workaround affected only the local metadata discovery environment. Checked-in release configuration and generated workflow behavior were not changed.

## Issues Encountered

- Bare `dist plan` could not complete in this executor because network access to `static.crates.io` is unavailable and some locked dependency sources were not present in the local Cargo cache. The successful planning run used cargo-dist 0.32.0 with a temporary metadata-only wrapper and preserved generated artifact names for downstream README work.

## Known Stubs

None. `installers = []` is an intentional v1 scope decision, not a placeholder.

## User Setup Required

None for this plan. Plan 05-03 still needs release workflow/artifact validation evidence before Linux/macOS platform claims are finalized.

## Next Phase Readiness

Ready for Plan 05-02. README install and checksum commands should use the exact archive/checksum names in `Release Artifact Names`.

## Self-Check: PASSED

- Found `Cargo.toml`, `dist-workspace.toml`, `.github/workflows/release.yml`, `LICENSE`, and this summary on disk.
- Found Task 2 commit `e522d33`.
- Verified no unexpected tracked file deletions were introduced by this plan closeout.

---
*Phase: 05-packaging-trust-and-release-polish*
*Completed: 2026-06-29*
