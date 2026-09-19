---
status: complete
phase: milestone-v1.0-and-follow-up-quick-tasks
scope: Agent-operated Linux walkthrough of current checkout, with published-release checks recorded separately
source:
  - README.md
  - .planning/milestones/v1.0-REQUIREMENTS.md
  - .planning/milestones/v1.0-phases/01-transparent-wrapper-core/01-UAT.md
  - .planning/milestones/v1.0-phases/02-pty-relay-and-silence-state-machine/02-UAT.md
  - .planning/milestones/v1.0-phases/03-conservative-prompt-rendering/03-UAT.md
  - .planning/milestones/v1.0-phases/04-config-and-prompt-personalization/04-UAT.md
  - .planning/milestones/v1.0-phases/05-packaging-trust-and-release-polish/05-UAT.md
  - .planning/quick/260701-ita-we-need-to-improve-where-the-actual-take/260701-ita-SUMMARY.md
  - .planning/quick/260701-jb5-add-a-terminal-popup-style-silence-promp/260701-jb5-SUMMARY.md
  - .planning/quick/260701-jzv-were-gonna-adjust-some-of-the-messages-a/260701-jzv-SUMMARY.md
started: 2026-09-19T03:27:52Z
updated: 2026-09-19T03:41:39Z
baseline_commit: 0a3383f
---

# DrunkCodex Full User Walkthrough

## Current Test

[testing complete — 20 agent-operated checks passed on Linux]

## Tests

### 1. Build and open DrunkCodex help
expected: The current checkout builds, reports drunkcodex 0.1.0, and shows readable wrapper help without launching Codex.
result: pass
evidence: evidence/2026-09-18-checkout/results.json

### 2. Inspect configuration and preview a launch
expected: --show-config reports the config path and resolved settings without starting Codex; --dry-run codex --help reports the executable, working directory, and separate forwarded arguments without starting Codex.
result: pass
evidence: evidence/2026-09-18-checkout/results.json

### 3. Launch and exit a real Codex session
expected: The wrapper opens the user's normal Codex session, accepts keyboard input, streams a simple read-only response, and returns to a usable shell on normal exit without a wrapper preamble or additional credential request.
result: pass
evidence: evidence/2026-09-18-real-codex.json

### 4. Observe the first silence popup
expected: A controlled child in an allocated Linux PTY produces one readable popup after the configured quiet interval, with an intact border and prompt text; resumed child output remains readable.
result: pass
evidence: evidence/2026-09-18-checkout/results.json

### 5. Observe repeat timing, cap, and reset
expected: A controlled child produces prompts at the selected first/repeat intervals, stops at the per-stretch cap, then allows prompts again after child output starts a new quiet stretch.
result: pass
evidence: evidence/2026-09-18-checkout/results.json

### 6. Type while prompts appear
expected: Text typed during a quiet interactive child session arrives exactly as entered, with no DrunkCodex prompt text added to the child's input; popup placement leaves the interaction usable.
result: pass
evidence: evidence/2026-09-18-refined-checks/results.json

### 7. Check prompts with the real Codex interface
expected: During an actual quiet interval in Codex, popup placement and subsequent Codex redraws remain usable; typed text and resumed output remain readable. If no qualifying silence occurs, the result stays pending or blocked rather than being inferred as passing.
result: pass
evidence: evidence/2026-09-18-real-codex.json

### 8. Resize the terminal
expected: The interactive session remains usable when made narrower, wider, shorter, and taller, including after a popup; resizing does not terminate the wrapper.
result: pass
evidence: evidence/2026-09-18-checkout/results.json

### 9. Interrupt and recover the terminal
expected: Ctrl-C interrupts a controlled long-running child, the wrapper cleans up that child and exits nonzero, and the shell returns with normal echo and line editing.
result: pass
evidence: evidence/2026-09-18-checkout/results.json

### 10. Disable prompts
expected: --off keeps child input/output working and suppresses all popups through a known quiet interval longer than the configured threshold.
result: pass
evidence: evidence/2026-09-18-checkout/results.json

### 11. Check color controls
expected: Normal styling is readable; --no-color and NO_COLOR produce plain popup text without visible escape sequences; the documented explicit --color override behaves as described.
result: pass
evidence: evidence/2026-09-18-checkout/results.json

### 12. Switch prompt packs and verify rotation
expected: drinking, hydration, and focus show their selected local copy and rotate predictably; classic resolves to the drinking alias; the catalogs have 12 drinking, 8 hydration, and 8 focus entries.
result: pass
evidence: evidence/2026-09-18-checkout/results.json

### 13. Use custom inline prompts
expected: Repeated --prompt values with replace mode display only the supplied messages in order; append mode retains the selected pack and adds the supplied messages.
result: pass
evidence: evidence/2026-09-18-refined-checks/results.json

### 14. Load a prompt file and handle missing files
expected: Non-empty safe lines from a temporary prompt file become prompts; blank lines are ignored, unsafe lines warn and are skipped, and a missing file warns and falls back to the selected pack.
result: pass
evidence: evidence/2026-09-18-checkout/results.json

### 15. Persist configuration and check override precedence
expected: A disposable TOML config is reflected in --show-config and runtime behavior; environment values override the file and CLI flags override the environment. Existing personal configuration is preserved.
result: pass
evidence: evidence/2026-09-18-checkout/results.json

### 16. Reject invalid settings and missing commands
expected: Invalid durations, zero prompt caps, invalid packs/modes, malformed config, and unsafe inline text fail before the child starts with useful errors; a missing executable reports the attempted command and launch guidance.
result: pass
evidence: evidence/2026-09-18-checkout/results.json

### 17. Verify argument forwarding, environment, and exit status
expected: A controlled child receives quoted arguments including spaces unchanged through direct and delimiter forms, sees the expected working directory and a non-secret test environment variable, and its chosen exit code is preserved.
result: pass
evidence: evidence/2026-09-18-checkout/results.json

### 18. Redirect output and verify fallback
expected: A redirected controlled child produces clean separate stdout/stderr with no DrunkCodex popup or terminal styling, preserves exit status, and does not leave the terminal altered.
result: pass
evidence: evidence/2026-09-18-checkout/results.json

### 19. Install and smoke-test the current source
expected: Cargo installs the current checkout into a disposable installation root; the installed binary runs help/version/config/dry-run checks and the same controlled prompt scenario successfully. The user's existing installation is preserved.
result: pass
evidence: evidence/2026-09-18-source-install/results.json

### 20. Verify the published release installation
expected: The published archive for an available supported platform passes its accompanying checksum, extracts successfully, and runs version/help/config/dry-run plus a controlled interactive smoke. Record the release tag and platform separately from checkout results; unavailable macOS platforms remain explicitly untested.
result: pass
evidence: evidence/2026-09-18-release.json

## Summary

total: 20
passed: 20
issues: 0
pending: 0
skipped: 0
blocked: 0

## Automated Baseline

- 2026-09-19 UTC: `cargo test --locked` passed: 77 tests, 0 failures, 0 ignored.
- `cargo fmt --check` passed.
- These results support the agent-operated walkthrough; no human visual approval is claimed.
- Baseline includes existing modifications to `tests/runner.rs` and `tests/terminal.rs`.
- Existing untracked Phase 5 handoff and quick-task artifacts were preserved.

## Execution Notes

- Started through GSD verify-work; adapted from single-phase UAT to a milestone-wide session because v1.0 phases are archived and the user requested a full walkthrough including subsequent changes.
- Keep archived UAT records intact; record new observations here.
- User explicitly asked the agent to run the walkthrough instead of requiring manual commands. All 20 checks were performed through CLI execution and allocated PTYs.
- Use the just-built checkout binary for tests 1-18. Use controlled child commands for deterministic silence, timing, input, signal, and forwarding checks, and the real Codex session for actual interface checks.
- Keep fixtures in a dedicated temporary directory. Do not replace the user's Codex command or permanently change PATH, aliases, or config. Do not print inherited environment contents.
- Before an actual Codex session, use a scratch directory and a read-only task for the walkthrough. No provider/model changes are required.
- Prepare disposable config fixtures when test 15 is reached. Do not override HOME; isolate the platform config directory for the individual process.
- Release testing is separate because the published v0.1.0 binary may predate the follow-up quick tasks. Record only behavior supported by the tested build.
- Unavailable hardware or downloads are recorded as blocked/skipped with a reason; do not claim cross-platform testing from Linux-only results.
- Record observed CLI and PTY results directly; machine evidence is separate from human visual approval.

## Results and Limits

- All 20 walkthrough checks passed on Linux; see [combined results](./evidence/2026-09-18-results.json).
- The real Codex session (v0.155.1) accepted input following hydration popups, returned `WALKTHROUGH_OK` without tool use, and exited with status 0 using `/quit`. Tested in inline mode (`--no-alt-screen`).
- Controlled PTYs verified border/text framing, output continuation, first/repeat timing, per-stretch caps, prompt rotation, typed-input isolation, child resize propagation (100x30, 120x40, 35x12), Ctrl-C child cleanup, and restoration of terminal attributes.
- `cargo install --path . --locked --root /tmp/drunkcodex-uat-5sGdyGBd/install` passed. Freshly installed source binary passed version/help/config/dry-run and popup smoke checks.
- Published x64 Linux `v0.1.0` archive downloaded, passed SHA-256 verification, extracted, and passed version/help/config/dry-run plus interactive prompt smoke. SHA-256: `af092aaff03781b2138bfb4aeb9c81a2870e5f1cf6c24a1da7b8259cfbdad58f`.
- The published release predates the follow-up quick tasks: it still reports `classic` with seven prompts and uses single-line rendering. This is a release-versus-checkout difference, not a failed release smoke test.
- Initial outer sandbox blocked network downloads and Codex session DB writes. Approved escalation allowed the install, release download, and real Codex run; no database repair was needed.
- Two initial harness assertions were corrected after reading transcripts: terminal echo resets the silence clock, and a 50ms timer can fire before child startup output. Refined cases passed. Original evidence remains available; the combined results and this record are authoritative.
- No macOS/Windows run, default alternate-screen run, or human visual sign-off is claimed. Emulator-specific visual approval remains outside the machine-verified result.
- Application source and pre-existing modified tests were preserved.

## Gaps

[]
