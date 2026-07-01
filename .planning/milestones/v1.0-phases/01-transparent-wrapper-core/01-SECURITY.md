---
phase: 01
slug: transparent-wrapper-core
status: verified
threats_open: 0
asvs_level: 1
block_on: high
register_authored_at_plan_time: true
created: 2026-06-17
---

# Phase 01 - Security

Per-phase security contract for the completed transparent wrapper core.

## Source Artifacts

| Artifact | Use |
|----------|-----|
| `01-01-PLAN.md` | Plan-time trust boundaries and threats T-01-01-S through T-01-05-D plus T-01-SC. |
| `01-02-PLAN.md` | Plan-time signal and cleanup threats T-01-06-D through T-01-08-T plus T-01-SC. |
| `01-03-PLAN.md` | Plan-time documentation threats T-01-09-S through T-01-11-R plus T-01-SC. |
| `01-01-SUMMARY.md`, `01-02-SUMMARY.md`, `01-03-SUMMARY.md` | Threat flag checks; all three report no additional threat flags. |
| `01-VERIFICATION.md` | Human dependency identity approval, Cargo install, smoke checks, and full test verification completed 2026-06-17. |

## Trust Boundaries

| Boundary | Description | Data Crossing |
|----------|-------------|---------------|
| shell args -> DrunkCodex parser | User-supplied argv crosses into wrapper parsing. | Program path and child argv values. |
| DrunkCodex -> child process | Wrapper launches an external executable found through PATH or an explicit program path. | Program path, argv, inherited stdio, exit status. |
| environment -> child process | Parent cwd/env is inherited by the child process. | Current directory and environment variables. |
| OS signal -> DrunkCodex handler | External terminal/process signal enters wrapper control flow. | Termination intent only. |
| DrunkCodex runner -> child process | Wrapper may terminate a child process after termination intent. | Child process id, termination request, child exit status. |
| README user -> shell commands | User copies install and wrapper commands from docs into a shell. | Local Cargo install and wrapper invocation commands. |
| DrunkCodex docs -> credential expectations | Documentation must not imply users should paste credentials into DrunkCodex. | Credential-handling expectations. |

## Threat Register

| Threat ID | Category | Component | Disposition | Mitigation | Status |
|-----------|----------|-----------|-------------|------------|--------|
| T-01-01-S | Spoofing | PATH command resolution | mitigate | Dry-run reports attempted command and resolved executable; missing-command failures preflight PATH and include attempted command plus delimiter guidance; tests use controlled PATH fixtures. | closed |
| T-01-02-T | Tampering | Forwarded argv | mitigate | `LaunchSpec` keeps program and args separate as `OsString` values; `Command::new(...).args(...)` launches without shell joining; tests assert exact argv including spaces and Unix non-UTF-8 bytes. | closed |
| T-01-03-R | Repudiation | Dry-run diagnostics | mitigate | `--dry-run` reports attempted command, resolved executable, forwarded args, cwd, wrapper mode, and that launch was not executed; CLI tests assert these diagnostics. | closed |
| T-01-04-I | Information disclosure | Normal launch diagnostics | mitigate | Normal launch path prints no wrapper preamble and does not dump cwd/env/argv; dry-run is the opt-in diagnostic path. Runner tests assert normal fake-child launch has empty wrapper stderr. | closed |
| T-01-05-D | Denial of service | Child wait | accept | Phase 1 intentionally waits for the child like a transparent wrapper. This accepted risk is documented below; termination cleanup is separately mitigated by T-01-06-D. | closed |
| T-01-06-D | Denial of service | Signal cleanup wait | mitigate | Runner polls child status with a bounded sleep, observes termination intent, requests child termination, waits briefly, then force-kills if needed; signal tests verify no orphan remains. | closed |
| T-01-07-R | Repudiation | Signal-terminated child | mitigate | Unix signal exits are reported on stderr and mapped to `128 + signal`; tests verify SIGTERM maps to 143 and reports signal 15. | closed |
| T-01-08-T | Tampering | Signal handler shared state | mitigate | Signal handler only sets an atomic termination flag; runner-owned code performs child mutation and waiting. | closed |
| T-01-09-S | Spoofing | Install docs | mitigate | README documents local `cargo install --path .` from this repository and avoids release, package-manager, Homebrew, and npm install claims for Phase 1. | closed |
| T-01-10-I | Information disclosure | Credential docs | mitigate | README states DrunkCodex wraps an existing Codex command and does not ask for OpenAI credentials, Codex credentials, API keys, or session tokens. | closed |
| T-01-11-R | Repudiation | Lifecycle behavior docs | mitigate | README documents exit-code preservation, Unix signal mapping, cwd/env inheritance, missing-command errors, delimiter usage, and termination cleanup. | closed |
| T-01-SC | Tampering | Cargo dependencies | mitigate | Dependency identities were flagged for human review in research; `01-VERIFICATION.md` records human dependency identity approval completed on 2026-06-17, and local `cargo test` passed during this security audit. | closed |

## Accepted Risks Log

| Risk ID | Threat Ref | Rationale | Accepted By | Date |
|---------|------------|-----------|-------------|------|
| AR-01 | T-01-05-D | A transparent wrapper should wait for its child command during normal operation; adding an arbitrary timeout would disrupt legitimate Codex sessions. Termination-intent cleanup is covered by T-01-06-D. | Phase 01 plan | 2026-06-16 |

Accepted risks do not resurface in future audit runs unless the underlying boundary changes.

## Verification Evidence

| Check | Evidence | Result |
|-------|----------|--------|
| Plan-time threat register present | All three PLAN files contain parseable `<threat_model>` blocks. | pass |
| Summary threat flags | All three SUMMARY files state no additional threat flags. | pass |
| Runtime mitigation scan | `src/cli.rs`, `src/runner.rs`, `src/signals.rs`, and README contain the planned controls. | pass |
| Automated test suite | `cargo test` run on 2026-06-17 in this workspace: 12 integration tests passed, 0 failed. | pass |
| Human dependency approval | `01-VERIFICATION.md` records dependency identity approval, local Cargo install, and smoke checks completed 2026-06-17. | pass |

## Security Audit 2026-06-17

| Metric | Count |
|--------|-------|
| Threats found | 12 |
| Closed | 12 |
| Open | 0 |

## Security Audit Trail

| Audit Date | Threats Total | Closed | Open | Run By |
|------------|---------------|--------|------|--------|
| 2026-06-17 | 12 | 12 | 0 | Codex via `$gsd-secure-phase 1` |

## Sign-Off

- [x] All threats have a disposition (mitigate / accept / transfer)
- [x] Accepted risks documented in Accepted Risks Log
- [x] `threats_open: 0` confirmed
- [x] `status: verified` set in frontmatter

**Approval:** verified 2026-06-17
