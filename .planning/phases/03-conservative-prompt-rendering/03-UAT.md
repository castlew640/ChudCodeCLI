---
status: complete
phase: 03-conservative-prompt-rendering
source: 03-VERIFICATION.md
updated: 2026-06-19
---

# Phase 03 Manual PTY UAT

**Status:** completed via allocated PTY terminal on 2026-06-19
**Created:** 2026-06-18

This checklist must be run in a real interactive terminal, not through redirected output. It validates the manual-only Phase 3 requirements for `PROM-01`, `PROM-02`, `PROM-03`, `TERM-04`, `SIL-05`, `SIL-06`, `PROM-08`, and `PROM-09`.

## Setup

Create a temporary fake `codex` executable that prints startup text, stays quiet long enough to trigger DrunkCodex prompts, accepts typed input, and then resumes output.

```sh
tmpdir=$(mktemp -d)
cat > "$tmpdir/codex" <<'SH'
#!/bin/sh
printf 'fake-codex: ready\n'
printf 'fake-codex: type something, then wait\n'
IFS= read -r typed || typed=''
printf 'fake-codex: received:%s\n' "$typed"
sleep 35
printf 'fake-codex: resumed after silence\n'
sleep 35
printf 'fake-codex: second resume\n'
SH
chmod +x "$tmpdir/codex"
PATH="$tmpdir:$PATH"
```

Expected setup result: `command -v codex` points inside `$tmpdir`.

## UAT-01: Prompt Appears After Quiet PTY Silence

Command:

```sh
PATH="$tmpdir:$PATH" cargo run -- codex
```

Steps:

1. Wait for `fake-codex: ready`.
2. Type `hello from human` and press Enter.
3. Wait roughly 30 seconds after the `received` line.

Expected:

- A `[drunkcodex]` prompt appears after qualifying silence.
- Prompt copy is short, readable, and low-pressure.
- This confirms `PROM-01`, `PROM-04`, and `PROM-08`.

## UAT-02: Resumed Child Output Stays Readable

Use the same command as UAT-01 and wait for the delayed fake output.

Expected:

- `fake-codex: resumed after silence` appears on a readable line after the prompt.
- `fake-codex: second resume` appears on a readable line after any later prompt.
- No stale prompt fragments obscure resumed child output.
- This confirms `PROM-03` and `T-03-10-D`.

## UAT-03: Prompt Text Does Not Enter Child Input

Use the same command as UAT-01.

Expected:

- The only child echo of typed input is `fake-codex: received:hello from human`.
- No `[drunkcodex]` prompt text appears in the child-received input.
- Shell history contains the command that launched DrunkCodex, not prompt text entered as a command.
- This confirms `PROM-02` and `T-03-11-T`.

## UAT-04: Max Prompt Cap Is Per Quiet Stretch

Command:

```sh
PATH="$tmpdir:$PATH" cargo run -- --max-prompts 2 codex
```

Steps:

1. Type `cap check` and press Enter.
2. Wait through the first long quiet stretch.
3. Continue waiting into the second quiet stretch after resumed child output.

Expected:

- No more than two DrunkCodex prompts appear in one uninterrupted quiet stretch.
- After child output resumes, the prompt counter resets for the next quiet stretch.
- This confirms `SIL-05` and `SIL-06`.

## UAT-05: Off Suppresses Prompts

Command:

```sh
PATH="$tmpdir:$PATH" cargo run -- --off codex
```

Expected:

- Fake Codex output appears normally.
- No `[drunkcodex]` prompt appears during the quiet stretch.
- This confirms `PROM-09`.

## UAT-06: No Color Flag Uses Plain Prompt Output

Command:

```sh
PATH="$tmpdir:$PATH" cargo run -- --no-color codex
```

Expected:

- Prompt output remains visually distinct.
- Prompt output is plain `[drunkcodex] ...` text without ANSI color styling.
- This confirms `TERM-04`.

## UAT-07: NO_COLOR Uses Plain Prompt Output

Command:

```sh
PATH="$tmpdir:$PATH" NO_COLOR=1 cargo run -- codex
```

Expected:

- Prompt output remains visually distinct.
- Prompt output is plain `[drunkcodex] ...` text without ANSI color styling.
- This confirms `TERM-04`.

## Result Template

Copy the result into `03-VERIFICATION.md` Task 3 Manual PTY UAT Results.

```md
### Manual PTY UAT Results

- **Date:** YYYY-MM-DD
- **Terminal:** [terminal emulator, shell, OS]
- **Commands run:** [commands]
- **UAT-01 prompt after silence:** PASS/FAIL - [notes]
- **UAT-02 resumed output readability:** PASS/FAIL - [notes]
- **UAT-03 prompt isolation from child input:** PASS/FAIL - [notes]
- **UAT-04 max prompt cap:** PASS/FAIL - [notes]
- **UAT-05 --off:** PASS/FAIL - [notes]
- **UAT-06 --no-color:** PASS/FAIL - [notes]
- **UAT-07 NO_COLOR=1:** PASS/FAIL - [notes]
- **Residual risks:** [none or details]
```
