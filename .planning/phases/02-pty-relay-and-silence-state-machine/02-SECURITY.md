---
phase: 02
slug: pty-relay-and-silence-state-machine
status: verified
threats_open: 0
asvs_level: 1
created: 2026-06-18
updated: 2026-06-18
register_authored_at_plan_time: true
---

# Phase 02 - Security

Per-phase security contract: threat register, accepted risks, and audit trail.

## Trust Boundaries

| Boundary | Description | Data Crossing |
|----------|-------------|---------------|
| Parent terminal -> DrunkCodex relay | User keystrokes and terminal mode cross into wrapper-owned relay code. | Terminal mode state and user input bytes |
| DrunkCodex relay -> child PTY | Wrapper writes user input to the child PTY and reads merged child output. | User input bytes, child output bytes, exit status |
| Terminal resize -> child PTY | Resize observations become PTY resize calls. | Terminal dimensions |
| Child output -> silence tracker | Untrusted child bytes become activity signals. | Output activity timestamps |
| Timer tick -> wrapper behavior | Time-based state transitions may later trigger prompts. | Quiet-state events |
| Child lifecycle -> tracker stop | Process lifecycle decides whether timers may emit events. | Child status and wrapper termination intent |
| Documentation -> user expectation | Help and README shape what users believe the wrapper does. | User-facing behavior claims |
| Verification -> milestone state | Automated and manual evidence determines phase completion status. | Test results and UAT status |

## Threat Register

| Threat ID | Category | Component | Disposition | Mitigation | Status |
|-----------|----------|-----------|-------------|------------|--------|
| T-02-01-I | Information disclosure | Non-TTY fallback | mitigate | PTY/raw-mode behavior is selected only when stdin, stdout, and stderr are all terminals; non-TTY sessions use fallback behavior. Evidence: `src/terminal.rs` route selection and `tests/terminal.rs` all-handle coverage. | closed |
| T-02-02-D | Denial of service | Raw mode lifecycle | mitigate | Raw mode is guarded by `RawModeGuard`, and `Drop` restores terminal mode on relay exit paths. Evidence: `src/terminal.rs` raw-mode guard and PTY relay acquisition. | closed |
| T-02-03-T | Tampering | Forwarded stdin bytes | mitigate | stdin is copied only into the PTY writer, while wrapper output and diagnostics use stdout/stderr paths. No Phase 3 prompt rendering is present in runtime code. Evidence: `src/terminal.rs` stdin/output threads and `02-VERIFICATION.md` source checks. | closed |
| T-02-04-D | Denial of service | Resize handling | accept | Resize remains best-effort and non-fatal. Resize failures are ignored instead of aborting the wrapped session, and terminal resize UAT passed. See accepted risk AR-02-01. | closed |
| T-02-SC | Tampering | New crate dependencies | mitigate | Phase 2 uses stack-approved direct dependencies `portable-pty = 0.9.0` and `crossterm = 0.29.0`; dependency choices are recorded in research and `Cargo.toml`. | closed |
| T-02-05-D | Denial of service | Silence timer | mitigate | The silence state machine emits one quiet-start event per quiet period and stops on lifecycle shutdown. Evidence: `src/silence.rs` state transitions and `tests/silence.rs` quiet/stop coverage. | closed |
| T-02-06-T | Tampering | Activity source | mitigate | Only child output reads record output activity; stdin activity is a no-op for the tracker. Evidence: PTY/fallback output read hooks in `src/terminal.rs` and `src/runner.rs`, plus `tests/silence.rs`. | closed |
| T-02-07-I | Information disclosure | Quiet events | mitigate | Quiet events are internal only. Help and README explicitly state prompt rendering is future work, and source checks found no prompt-rendering runtime behavior. | closed |
| T-02-08-R | Repudiation | Lifecycle shutdown | mitigate | `SilenceSession` stops the tracker on drop, and tests prove stopped trackers cannot emit late events. | closed |
| T-02-09-R | Repudiation | Verification evidence | mitigate | `02-VERIFICATION.md` records automated command outcomes, resolved blockers, manual source review, and passed manual UAT items. | closed |
| T-02-10-I | Information disclosure | Documentation | mitigate | README states DrunkCodex wraps the existing Codex command, does not ask for OpenAI or Codex credentials, and leaves authentication to the normal `codex` command. | closed |
| T-02-11-T | Tampering | User expectations | mitigate | Help, README, and CLI tests distinguish active PTY/silence behavior from future prompt/config/release behavior. | closed |

Status: open / closed

Disposition: mitigate (implementation required) / accept (documented risk) / transfer (third-party)

## Accepted Risks Log

| Risk ID | Threat Ref | Rationale | Accepted By | Date |
|---------|------------|-----------|-------------|------|
| AR-02-01 | T-02-04-D | Terminal resize support is intentionally best-effort for v1. A failed resize should not terminate the wrapped Codex session; manual resize UAT passed and future hardening can add richer platform coverage. | Phase 02 plan disposition, verified by Codex secure-phase | 2026-06-18 |

## Summary Threat Flags

No standalone `## Threat Flags` sections were present in the Phase 02 summary files. The secure-phase audit used the plan-time STRIDE registers plus execution summaries, `02-UAT.md`, and `02-VERIFICATION.md` as evidence.

## Security Audit 2026-06-18

| Metric | Count |
|--------|-------|
| Threats found | 12 |
| Closed | 12 |
| Open | 0 |

## Security Audit 2026-06-18 Reverification

| Metric | Count |
|--------|-------|
| Threats found | 12 |
| Closed | 12 |
| Open | 0 |

Evidence:

- Plan-time threat register is present across `02-01-PLAN.md`, `02-02-PLAN.md`, and `02-03-PLAN.md`.
- `rg -n "^## Threat Flags|Threat Flags" .planning/phases/02-pty-relay-and-silence-state-machine/*-SUMMARY.md` found no summary threat-flag sections.
- Source review re-verified PTY route selection, raw-mode guard restoration, stdin/output separation, non-fatal resize handling, silence lifecycle stop behavior, internal-only quiet events, and documentation scope.
- `cargo test` passed on 2026-06-18.

## Security Audit Trail

| Audit Date | Threats Total | Closed | Open | Run By |
|------------|---------------|--------|------|--------|
| 2026-06-18 | 12 | 12 | 0 | Codex gsd-secure-phase |
| 2026-06-18 | 12 | 12 | 0 | Codex gsd-secure-phase re-audit; `cargo test` passed |
| 2026-06-18 | 12 | 12 | 0 | Codex gsd-secure-phase reverify; summary threat flags absent; `cargo test` passed |

## Sign-Off

- [x] All threats have a disposition (mitigate / accept / transfer)
- [x] Accepted risks documented in Accepted Risks Log
- [x] `threats_open: 0` confirmed
- [x] `status: verified` set in frontmatter

Approval: verified 2026-06-18
