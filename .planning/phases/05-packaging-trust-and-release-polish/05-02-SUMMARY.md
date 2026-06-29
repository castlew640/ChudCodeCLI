---
phase: 05-packaging-trust-and-release-polish
plan: "02"
subsystem: documentation
tags: [readme, release-docs, checksums, credentials, responsible-consumption]

requires:
  - phase: 05-01-release-automation
    provides: "cargo-dist archive and checksum names for Linux/macOS release install docs"
provides:
  - "README release archive install and checksum verification guidance"
  - "README Security and Credentials section for the no-credential boundary"
  - "README platform/support matrix covering Linux, macOS, PTY/fallback behavior, and Windows caveats"
  - "README responsible-consumption controls tied to --off, hydration/focus packs, prompt caps, custom prompts, and config overrides"
  - "Regression tests guarding Phase 5 README trust wording"
affects: [README, release-validation, 05-03-release-uat, packaging-trust]

tech-stack:
  added: []
  patterns:
    - "README release trust claims are tested as exact documentation contract assertions."
    - "Security wording stays factual: provenance, checksums, tagged source, lockfile, and no credential handling."

key-files:
  created:
    - .planning/phases/05-packaging-trust-and-release-polish/05-02-SUMMARY.md
  modified:
    - README.md
    - tests/cli.rs
    - .planning/STATE.md
    - .planning/ROADMAP.md
    - .planning/REQUIREMENTS.md

key-decisions:
  - "GitHub release archives with SHA-256 checksums are the primary README install path; Cargo source install remains the developer fallback."
  - "README trust copy stays limited to provenance/checksum evidence and the no-credential boundary, with broad security guarantees blocked by tests and rg checks."
  - "Windows remains not release-verified for v1; Homebrew and npm install paths remain out of scope."
  - "README drift tests assert the current live-token-accounting/internal-signal boundary without using the forbidden token-usage trigger phrase."

patterns-established:
  - "Phase 5 README docs are guarded by a dedicated integration test plus negative rg checks for credential, package-manager, Windows artifact, and broad guarantee wording."
  - "Release install docs must use artifact names copied from the 05-01 dist plan summary."

requirements-completed: [PKG-02, PKG-03, PKG-04]

duration: 2min
completed: 2026-06-29
status: complete
---

# Phase 05 Plan 02: README Release Trust Documentation Summary

**README release docs now explain archive install, checksum verification, credential boundaries, platform caveats, and responsible-use controls with regression coverage.**

## Performance

- **Duration:** 2 min resumed closeout
- **Started:** 2026-06-29T01:49:53Z
- **Completed:** 2026-06-29T01:51:20Z
- **Tasks:** 3 completed
- **Files modified:** 6

## Accomplishments

- Added a Phase 5 README regression test that covers release archives, checksums, wrapper usage, config inspection, dry-run diagnostics, credential boundaries, platform caveats, and responsible-consumption controls.
- Reworked README install/trust sections around the exact cargo-dist artifact names from Plan 05-01.
- Hardened README trust wording so it avoids credential-pasting, token/private-Codex integration, Windows artifact availability, Homebrew/npm install paths, and broad security guarantees.

## Verification

- `cargo test --test cli readme_documents_phase_five_release_trust_surface -- --exact` - passed.
- `cargo test --test cli -- --nocapture` - passed, 28 integration tests.
- `rg -n 'Install From GitHub Releases|Verify Checksums|Security and Credentials|Release Provenance|Platform Support|Responsible Consumption' README.md` - passed.
- `! rg -n 'paste .*credential|token-usage trigger|private Codex internals|Homebrew|npm shim|Windows archive|Windows artifact' README.md` - passed.
- `! rg -n 'audited|malware-free|guaranteed secure' README.md` - passed.

## Task Commits

1. **Task 1: Add the Phase 5 README trust-surface regression test** - `262d673` (`test`)
2. **Task 2: Revise README release install and trust docs in place** - `a9fcf8a` (`docs`)
3. **Task 3: Harden README trust wording and docs drift checks** - pending manual commit because this executor cannot write `.git/index.lock`

## Files Created/Modified

- `README.md` - Documents GitHub release archive install, checksum verification, security/credential boundaries, release provenance, platform support, smoke checks, and responsible consumption controls.
- `tests/cli.rs` - Adds and hardens README assertions for the Phase 5 release trust surface.
- `.planning/phases/05-packaging-trust-and-release-polish/05-02-SUMMARY.md` - Records plan outcome, verification, deviations, and manual commit status.
- `.planning/STATE.md` - Updated by execute-plan state handlers for Plan 05-02 completion.
- `.planning/ROADMAP.md` - Updated by execute-plan roadmap progress handler for Phase 05.
- `.planning/REQUIREMENTS.md` - Updated to mark PKG-02, PKG-03, and PKG-04 complete.

## Decisions Made

- GitHub release archives and checksum files are the primary install story; `cargo install --path .` remains a developer/source fallback.
- Security wording is limited to factual provenance, checksums, tagged source, `Cargo.lock`, and no credential handling.
- Windows is explicitly not release-verified for v1 and package-manager installs remain out of scope.
- The Phase 4 README test now asserts the live-token-accounting/internal-signal boundary without requiring the forbidden `token-usage trigger` phrase.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Fixed conflicting README drift assertion**
- **Found during:** Task 3 (Harden README trust wording and docs drift checks)
- **Issue:** `cargo test --test cli -- --nocapture` failed because the Phase 4 README test required `does not use token-usage triggers`, while Task 3's negative README check explicitly forbids `token-usage trigger`.
- **Fix:** Updated the test to assert the equivalent current README boundary, `live token accounting or unstable internal Codex signals`.
- **Files modified:** `tests/cli.rs`
- **Verification:** Full CLI target and all README positive/negative drift checks passed.
- **Committed in:** Pending manual commit due read-only `.git` metadata.

---

**Total deviations:** 1 auto-fixed (1 bug).
**Impact on plan:** The fix removed an internal test/documentation conflict without changing the README release claims or expanding scope.

## Issues Encountered

- This executor cannot write `.git/index.lock`; the Task 3 and final metadata commits need to be run manually in a writable git environment.

## Known Stubs

None.

## Authentication Gates

None.

## User Setup Required

None for documentation. Plan 05-03 still needs release artifact validation evidence before final release sign-off.

## Next Phase Readiness

Ready for Plan 05-03 once the pending Task 3 and metadata commits are created. The README now gives Plan 05-03 concrete install/checksum/platform claims to validate against generated release artifacts.

## Self-Check: PASSED

- Found `README.md`, `tests/cli.rs`, and this summary on disk.
- Found prior task commits `262d673` and `a9fcf8a`.
- Verified no stub placeholders or unexpected tracked deletions were introduced.
- Manual git commits remain pending because `.git` is read-only in this executor.

---
*Phase: 05-packaging-trust-and-release-polish*
*Completed: 2026-06-29*
