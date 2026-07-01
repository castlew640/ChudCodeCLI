---
phase: 03
slug: conservative-prompt-rendering
status: verified
threats_open: 0
asvs_level: 1
block_on: high
created: 2026-06-19
updated: 2026-06-19
register_authored_at_plan_time: true
---

# Phase 03 - Security

Per-phase security contract: threat register, accepted risks, and audit trail.

## Trust Boundaries

| Boundary | Description | Data Crossing |
|----------|-------------|---------------|
| Shell argv -> clap parser | Untrusted CLI strings determine prompt rendering options before child launch. | CLI flags and child command argv |
| Environment -> prompt color resolver | `NO_COLOR` controls whether ANSI styling may be emitted. | Environment variables |
| Prompt catalog -> terminal output | Built-in copy becomes wrapper-owned terminal text. | Prompt text |
| Phase gate -> implementation | Phase 2 security state decides whether Phase 3 source edits may proceed. | Security artifact status |
| Prompt timer -> parent terminal | Timer-driven wrapper text crosses into user-visible output. | Prompt events |
| Child PTY -> parent terminal | Untrusted child bytes are relayed to the same visible output surface. | Child output bytes |
| Parent stdin -> child PTY | User keystrokes cross into Codex through the PTY writer. | User input bytes |
| Terminal mode selection -> prompt renderer | TTY detection decides whether prompt rendering may run. | Terminal mode state |
| Documentation -> user expectation | Help and README shape what users believe prompt controls do. | User-facing behavior claims |
| Verification -> phase status | Automated and manual evidence determines whether Phase 3 can be accepted. | Test and UAT results |
| Real terminal -> UAT result | Human observation validates prompt readability not fully captured by fake IO tests. | Manual PTY observations |

## Threat Register

| Threat ID | Category | Component | Disposition | Mitigation | Status |
|-----------|----------|-----------|-------------|------------|--------|
| T-03-01-I | Information disclosure | `--max-prompts` parsing | mitigate | Positive parser is wired to `--max-prompts` in `src/cli.rs:76-78`; `parse_positive_usize` rejects non-numeric values and zero in `src/cli.rs:217-226`; invalid-value CLI coverage is in `tests/cli.rs:206-215`. | closed |
| T-03-02-T | Tampering | `render_prompt_line` plain mode | mitigate | Plain rendering emits `[drunkcodex]` with CRLF and no ANSI escape in `src/prompt.rs:215-219`; `tests/prompt.rs:139-147` asserts prefix and no ESC byte. | closed |
| T-03-03-D | Denial of service | `PromptTracker` repeat cadence | mitigate | Default has no cap in `src/prompt.rs:30-37`; cap enforcement is in `src/prompt.rs:111-114`; output reset is in `src/prompt.rs:96-104`; fake-time tests cover no default cap and cap/reset in `tests/prompt.rs:54-89`. | closed |
| T-03-04-R | Repudiation | Phase 2 security precondition | mitigate | Phase 2 security artifact is verified with zero open threats in `02-SECURITY.md:4-5`; git history shows the Phase 2 security commit at 2026-06-18T10:04:24-04:00 before Phase 3 source commits beginning at 2026-06-18T16:24:30-04:00; `03-01-SUMMARY.md:60` records the checkpoint. | closed |
| T-03-SC (03-01) | Tampering | cargo installs | mitigate | Phase 3 task commits `21dff85`, `37ecf54`, `18a45f7`, and `2e6bff7` did not modify `Cargo.toml` or `Cargo.lock`; current `git diff -- Cargo.toml Cargo.lock` is empty; manifests are unchanged on disk at `Cargo.toml:12-23`. | closed |
| T-03-04-T | Tampering | PTY writer / stdin thread | mitigate | Prompt output is exposed through `ParentTerminalWriter::write_prompt_line` in `src/terminal.rs:27-51`; prompt thread writes through `SharedParentTerminalWriter` in `src/terminal.rs:59-77`; the PTY writer from `master.take_writer()` is passed only to `spawn_stdin_thread` in `src/terminal.rs:284-321` and copied from stdin only in `src/terminal.rs:369-373`; tests cover parent-writer prompt output in `tests/terminal.rs:55-75` and prompt-thread parent-writer output in `tests/terminal.rs:154-181`. | closed |
| T-03-05-D | Denial of service | Parent terminal output | mitigate | Child output and prompt output share `ParentTerminalWriter` methods in `src/terminal.rs:41-51`; one `Arc<Mutex<ParentTerminalWriter<_>>>` is shared by output and prompt threads in `src/terminal.rs:301-318` and `src/terminal.rs:337-361`; prompt lines are CRLF-framed in `src/prompt.rs:215-219`; tests cover readable resumed output and same-writer serialization in `tests/terminal.rs:77-140`. | closed |
| T-03-06-I | Information disclosure | Fallback/non-TTY output | mitigate | Prompt config is attached only in the PTY branch in `src/runner.rs:143-153`; fallback calls `run_child_fallback_with_options` with silence config but no prompt config in `src/runner.rs:155-162`; docs state fallback/non-TTY sessions do not render prompts in `README.md:67-69` and `README.md:142`. | closed |
| T-03-07-R | Repudiation | Prompt lifecycle | mitigate | `join_prompt_thread` requests stop and joins in `src/terminal.rs:91-112`; normal child exit stops the prompt handle and joins the prompt thread in `src/terminal.rs:389-397`; termination cleanup does the same in `src/terminal.rs:400-405`; `tests/terminal.rs:183-208` verifies no late prompt output after stop/join. | closed |
| T-03-SC (03-02) | Tampering | cargo installs | mitigate | Phase 3 task commits `121b0ba`, `3f10085`, `7ed352a`, and `d7b75b7` did not modify `Cargo.toml` or `Cargo.lock`; current `git diff -- Cargo.toml Cargo.lock` is empty; manifests are unchanged on disk at `Cargo.toml:12-23`. | closed |
| T-03-08-R | Repudiation | `README.md` and help output | mitigate | CLI help marks persistent config, prompt packs, custom prompt files, and effective-config inspection as inactive in `src/cli.rs:34-50`; README keeps those behaviors in Phase 4 scope in `README.md:195-201`; `tests/cli.rs:144-154` asserts README does not claim custom prompt lists or prompt files are active; stale/active-claim `rg` checks returned no matches. | closed |
| T-03-09-S | Spoofing | Credential expectations | mitigate | README states DrunkCodex wraps an existing Codex command and does not ask for OpenAI/Codex credentials, API keys, or session tokens in `README.md:153-155`. | closed |
| T-03-10-D | Denial of service | Real terminal prompt rendering | mitigate | CRLF prompt framing is in `src/prompt.rs:215-219`; parent writer readability test is in `tests/terminal.rs:77-98`; allocated-PTY UAT recorded resumed output readability and post-review smoke as PASS in `03-VERIFICATION.md:125-132`; UAT checklist maps the check to T-03-10-D in `03-UAT.md:51-60`. | closed |
| T-03-11-T | Tampering | Child input boundary | mitigate | Source keeps prompt output on the parent writer and stdin on the PTY writer in `src/terminal.rs:301-321` and `src/terminal.rs:369-373`; README states prompt bytes never enter Codex stdin or the child PTY stream in `README.md:136-142`; allocated-PTY UAT recorded no `[drunkcodex]` text in child input in `03-VERIFICATION.md:124-128`; UAT checklist maps the check to T-03-11-T in `03-UAT.md:62-71`. | closed |
| T-03-SC (03-03) | Tampering | cargo installs | mitigate | Phase 3 task commits `609f38f`, `532909c`, and `8325acb` did not modify `Cargo.toml` or `Cargo.lock`; current `git diff -- Cargo.toml Cargo.lock` is empty; manifests are unchanged on disk at `Cargo.toml:12-23`. | closed |

Status: open / closed

Disposition: mitigate (implementation required) / accept (documented risk) / transfer (third-party)

## Accepted Risks Log

No accepted risks.

## Summary Threat Flags

| Summary | Threat Flags |
|---------|--------------|
| `03-01-SUMMARY.md` | None (`03-01-SUMMARY.md:118-120`) |
| `03-02-SUMMARY.md` | None (`03-02-SUMMARY.md:127-129`) |
| `03-03-SUMMARY.md` | None (`03-03-SUMMARY.md:154-156`) |

No unregistered threat flags were found.

## Verification Commands

| Command | Result |
|---------|--------|
| `cargo test --test cli --test prompt --test terminal -- --nocapture` | passed: CLI 15, prompt 9, terminal 10 |
| `cargo test` | passed: CLI 15, prompt 9, runner 3, signals 3, silence 6, terminal 10, doctests 0 |
| `rg -n "does not render prompts yet\|prompt rendering.*not active\|color controls such as\|custom prompt lists are active\|prompt files are active" README.md src/cli.rs` | no matches |
| `git diff -- Cargo.toml Cargo.lock` | no diff |
| `git show --name-only --oneline --no-renames <Phase 3 task commits>` | no `Cargo.toml` or `Cargo.lock` modifications in Phase 3 task commits |

## Security Audit Trail

| Audit Date | Threats Total | Closed | Open | Run By |
|------------|---------------|--------|------|--------|
| 2026-06-19 | 15 | 15 | 0 | Codex gsd-secure-phase |

## Sign-Off

- [x] All threats have a disposition (mitigate / accept / transfer)
- [x] Accepted risks documented in Accepted Risks Log
- [x] `threats_open: 0` confirmed
- [x] `status: verified` set in frontmatter

Approval: verified 2026-06-19
