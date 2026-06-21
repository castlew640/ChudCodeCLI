---
phase: 04
slug: config-and-prompt-personalization
status: verified
threats_open: 0
asvs_level: 1
created: 2026-06-21
---

# Phase 04 - Security

> Per-phase security contract: threat register, accepted risks, and audit trail.

---

## Trust Boundaries

| Boundary | Description | Data Crossing |
|----------|-------------|---------------|
| CLI/env/config -> resolver | Local untrusted user input controls timing, color, prompt catalog, and launch/no-launch behavior. | CLI args, env vars, TOML values |
| prompt file path -> filesystem | User-provided prompt file path is read for one-run prompt lines. | local path and prompt text |
| resolved config -> runtime launch | Trusted typed runtime settings cross into runner and terminal relay. | `SilenceConfig`, `PromptConfig` |
| prompt catalog -> parent terminal | Resolved prompt text is rendered to the parent terminal only in PTY mode. | prompt strings |
| fallback relay -> redirected stdout/stderr | Non-TTY sessions forward child output but must remain prompt-free. | child stdout/stderr bytes |
| docs -> user behavior | README and verification records describe active behavior and limits. | examples and operational guidance |

---

## Threat Register

| Threat ID | Category | Component | Disposition | Mitigation | Status |
|-----------|----------|-----------|-------------|------------|--------|
| T-04-01-SC | Spoofing/Tampering | `serde`, `toml`, `directories` install | mitigate | Human package-legitimacy checkpoint completed before dependency installation; recorded in `04-01-SUMMARY.md`. | closed |
| T-04-01-T | Tampering | `src/config.rs` TOML parsing | mitigate | TOML parses through typed structs with explicit scalar validation; covered by `tests/config.rs`. | closed |
| T-04-01-R | Repudiation | unknown config keys | mitigate | Unknown keys emit ordered one-line warnings while valid settings continue; covered by `unknown_config_keys_warn_and_continue`. | closed |
| T-04-01-D | Denial of Service | invalid config values | mitigate | Invalid durations, counts, colors, packs, and modes fail before launch; covered by config and CLI tests. | closed |
| T-04-02-D | Denial of Service | `src/main.rs` launch order | mitigate | Config resolution and validation run before signal handler and child spawn; fake-child tests prove invalid config does not launch. | closed |
| T-04-02-R | Repudiation | `--show-config` output | mitigate | Values-only deterministic show-config output is covered by CLI tests. | closed |
| T-04-02-T | Tampering | CLI override precedence | mitigate | CLI parser returns raw `CliOverrides`; resolver enforces defaults -> file -> env -> CLI; covered by precedence tests. | closed |
| T-04-02-I | Information Disclosure | warning output | mitigate | Warnings name keys/paths only and do not dump config or prompt-file contents; covered by prompt-file warning tests. | closed |
| T-04-02-SC | Tampering | inherited Plan 04-01 dependencies | mitigate | No additional packages were added after the approved Plan 04-01 dependency checkpoint. | closed |
| T-04-03-S | Spoofing | custom prompt text | mitigate | Config and inline prompt text with control characters fails before launch; unsafe prompt-file lines are skipped with warnings. | closed |
| T-04-03-T | Tampering | `PromptCatalog` merge | mitigate | Pack names and merge modes are validated; append/replace and deterministic rotation are covered by tests. | closed |
| T-04-03-I | Information Disclosure | prompt-file errors | mitigate | Missing/unreadable prompt files warn without printing file contents. | closed |
| T-04-03-D | Denial of Service | empty prompt catalog | mitigate | Empty final catalogs warn and use the default `classic` pack. | closed |
| T-04-03-SC | Tampering | inherited dependencies | mitigate | No new dependencies beyond the Plan 04-01 checkpoint-approved crates. | closed |
| T-04-04-S | Spoofing | custom prompt runtime output | mitigate | Prompt text is validated and written through `ParentTerminalWriter`; terminal tests cover personalized prompt output. | closed |
| T-04-04-T | Tampering | PTY/fallback branch | mitigate | Runner tests assert resolved prompt config reaches PTY and fallback stays prompt-free. | closed |
| T-04-04-R | Repudiation | docs and verification | mitigate | `04-VERIFICATION.md`, `04-UAT.md`, README assertions, and CLI tests record exact outcomes and requirement coverage. | closed |
| T-04-04-I | Information Disclosure | prompt-file/docs errors | mitigate | README and warning behavior avoid dumping prompt-file contents; tests cover missing prompt-file warnings. | closed |
| T-04-04-D | Denial of Service | prompt timer/runtime config | mitigate | Max prompts, first/repeat intervals, stop/join lifecycle, and invalid scalar failures are covered by tests. | closed |
| T-04-04-SC | Tampering | dependency chain | mitigate | Phase 04 added no packages beyond the Plan 04-01 dependency checkpoint. | closed |

---

## Accepted Risks Log

No accepted risks.

---

## Security Audit Trail

| Audit Date | Threats Total | Closed | Open | Run By |
|------------|---------------|--------|------|--------|
| 2026-06-21 | 20 | 20 | 0 | Codex |

---

## Sign-Off

- [x] All threats have a disposition.
- [x] Accepted risks documented in Accepted Risks Log.
- [x] `threats_open: 0` confirmed.
- [x] `status: verified` set in frontmatter.

**Approval:** verified 2026-06-21
