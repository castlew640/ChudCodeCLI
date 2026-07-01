---
phase: 04-config-and-prompt-personalization
status: complete
executed: 2026-06-21
tester: codex allocated PTY plus redirected fallback smoke
---

# Phase 04 UAT: Config and Prompt Personalization

Manual-style PTY smoke was executed with fake `codex` commands so no real Codex install or account was required. PTY scenarios used an allocated terminal (`tty=true`) and fallback verification used redirected stdout/stderr.

## Requirements Referenced

This UAT record references all Phase 4 requirement IDs: SIL-03, PROM-05, PROM-06, PROM-07, CONF-01, CONF-02, CONF-03, CONF-04, and CONF-05.

## UAT Matrix

| ID | Requirement(s) | Scenario | Result |
|----|----------------|----------|--------|
| UAT-01 | SIL-03, PROM-05, CONF-05 | Low `--quiet-after 1s`, `--repeat-after 1s`, `--prompt-pack hydration`, `--max-prompts 2`, `--color never` in PTY mode | PASS |
| UAT-02 | PROM-06, PROM-07 | Inline custom prompt with `--prompt-mode replace --prompt "Custom inline checkpoint."` in PTY mode | PASS |
| UAT-03 | PROM-07, CONF-03 | Missing `--prompts-file` warns and falls back to selected `focus` pack in PTY mode | PASS |
| UAT-04 | PROM-03 | Child output after prompt lines remains readable and on clean lines | PASS |
| UAT-05 | TERM-03, PROM-02 | Redirected fallback session remains prompt-free even with prompts enabled and low timers | PASS |

## Evidence

### UAT-01: Low Quiet Interval and Pack Selection

Command shape:

```sh
PATH="$tmp:$PATH" cargo run -- --quiet-after 1s --repeat-after 1s --prompt-pack hydration --max-prompts 2 --color never codex
```

Observed:

- Fake child printed `fake-codex: start`.
- Hydration prompts appeared after the configured low interval.
- Two prompts appeared during the first quiet stretch, then output resumed cleanly.
- After resumed child output and another quiet stretch, the prompt counter reset as expected.

Result: PASS.

### UAT-02: Custom Inline Prompt

Command shape:

```sh
PATH="$tmp:$PATH" cargo run -- --quiet-after 1s --repeat-after 5s --prompt-mode replace --prompt "Custom inline checkpoint." --max-prompts 1 --color never codex
```

Observed:

- Fake child printed `fake-codex: custom-start`.
- DrunkCodex rendered `[drunkcodex] Custom inline checkpoint.`.
- Fake child resumed with `fake-codex: custom-resumed` on a readable line.

Result: PASS.

### UAT-03: Prompt File Fallback

Command shape:

```sh
PATH="$tmp:$PATH" cargo run -- --quiet-after 1s --repeat-after 5s --prompt-pack focus --prompt-mode replace --prompts-file "$tmp/missing-prompts.txt" --max-prompts 1 --color never codex
```

Observed:

- DrunkCodex printed one concise warning that the prompt file could not be read.
- The fallback prompt came from the selected local `focus` pack.
- Fake child resumed on a readable line.

Result: PASS.

### UAT-04: Output Resume Readability

Covered by UAT-01 through UAT-03. In each PTY run, prompt lines used the normal `[drunkcodex]` prefix and fake child output resumed on readable lines without stale prompt fragments.

Result: PASS.

### UAT-05: Redirected Fallback Prompt-Free Behavior

Command shape:

```sh
PATH="$tmp:$PATH" target/debug/drunkcodex --quiet-after 1ms --repeat-after 1ms --prompt-mode replace --prompt "Should not appear in fallback." codex > "$tmp/out" 2> "$tmp/err"
```

Observed:

- stdout contained only fake child output:
  - `fake-codex: redirected-start`
  - `fake-codex: redirected-done`
- stderr was empty.
- No `[drunkcodex]` prompt prefix and no custom prompt text appeared in redirected output.

Result: PASS.

## Manual Blockers

None. The checks were run in an allocated PTY/fallback environment with fake child commands. A real Codex session can still be used for release-candidate smoke, but it is not required to verify Phase 4 behavior.
