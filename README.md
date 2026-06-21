# DrunkCodex

DrunkCodex is a small terminal wrapper for Codex. It launches your normal
`codex` command, keeps the interactive session in a PTY when terminal handles
allow it, watches child-output silence, and renders conservative silence prompts
when Codex has been quiet.

The prompt surface is configurable in Phase 4: persistent TOML defaults,
environment overrides, one-run CLI overrides, local prompt packs, custom prompt
lists, prompt files, effective-config inspection, and the same PTY-only prompt
rendering boundary from earlier phases.

## Install From This Repository

DrunkCodex is currently installed only as a local Rust crate:

```sh
cargo install --path .
```

That command builds the binary from the checked-out repository and installs a
`drunkcodex` command through Cargo. Release archives, Homebrew formulas, npm
shims, and other package-manager installs are not active yet.

## Basic Usage

Show wrapper help:

```sh
drunkcodex --help
```

Show the installed version:

```sh
drunkcodex --version
```

Run Codex through the wrapper:

```sh
drunkcodex codex
drunkcodex codex -m gpt-5
```

Use the delimiter form when you want an explicit boundary between DrunkCodex
flags and the command being wrapped:

```sh
drunkcodex -- codex --help
```

Both forms normalize to the same launch contract: DrunkCodex treats the first
command token as the program to launch and forwards the remaining tokens as child
arguments.

## Prompt Controls

In interactive PTY mode, DrunkCodex renders conservative silence prompts after a
quiet interval with deterministic built-in rotation. By default, continued
silence repeats at the same quiet interval. You can configure the first prompt
delay with `quiet_after` and the continued-silence cadence with `repeat_after`.
When Codex output activity resumes, output activity resets prompt state so the
next quiet stretch starts fresh.

Implemented prompt controls include `--off`, `--quiet-after`, `--repeat-after`,
`--max-prompts`, `--no-color`, `--color`, `--prompt-pack`, `--prompt-mode`,
repeatable `--prompt`, and `--prompts-file`.

Codex output activity resets prompt state for the next quiet stretch.
Fallback note: fallback and non-TTY sessions do not render prompts.

Disable prompts for one run:

```sh
drunkcodex --off codex
```

Disable DrunkCodex prompt ANSI styling for one run:

```sh
drunkcodex --no-color codex
```

The `NO_COLOR=1` environment variable also disables prompt ANSI styling:

```sh
NO_COLOR=1 drunkcodex codex
```

Cap prompts during one quiet stretch:

```sh
drunkcodex --max-prompts 2 codex
```

`--max-prompts` is per quiet stretch. After Codex produces output, the counter
resets for the next quiet stretch. Without `--max-prompts`, Phase 3 does not set
a default prompt cap.

Built-in prompts use low-pressure drinking-game language. They are meant as
optional terminal flavor, not instructions or pressure to drink alcohol.

Choose a local built-in prompt pack:

```sh
drunkcodex --prompt-pack hydration codex
drunkcodex --prompt-pack focus codex
```

Built-in pack names are `classic`, `hydration`, and `focus`.

Use one custom prompt for a single run:

```sh
drunkcodex --prompt "Stretch break." codex
```

The inline form is `--prompt "Stretch break."`, and the flag can be repeated.

Use multiple inline prompts:

```sh
drunkcodex --prompt "Stretch break." --prompt "Review the diff." codex
```

Use a prompt file for one run:

```sh
drunkcodex --prompts-file ./prompts.txt codex
```

The prompt-file form is `--prompts-file ./prompts.txt`.

Prompt files are plain text with one prompt per non-empty line. Empty lines are
ignored. Prompt text containing terminal control characters is rejected for
config and inline CLI prompts; unsafe prompt-file lines are skipped with a
warning.

Prompt merge mode controls whether custom prompts are appended to the selected
pack or replace it:

```sh
drunkcodex --prompt-pack focus --prompt-mode append --prompt "Stretch break." codex
drunkcodex --prompt-mode replace --prompt "Stretch break." codex
```

No prompt packs are downloaded. There is no prompt marketplace or remote prompt
source in v1; prompt packs are local built-ins and custom prompts come only from
your config, CLI flags, or explicit prompt file path.

## Configuration

DrunkCodex reads `drunkcodex.toml` from the platform config directory resolved
with `directories::ProjectDirs`. On Linux this is usually:

```text
~/.config/drunkcodex/drunkcodex.toml
```

If `XDG_CONFIG_HOME` is set on Linux, the file lives under:

```text
$XDG_CONFIG_HOME/drunkcodex/drunkcodex.toml
```

Use `--show-config` to print the exact path and resolved values on your machine:

```sh
drunkcodex --show-config
```

Precedence is:

```text
defaults -> config file -> environment variables -> CLI flags
```

Example grouped TOML:

```toml
[silence]
quiet_after = "30s"

[prompts]
enabled = true
repeat_after = "30s"
max_prompts = 2
pack = "hydration"
mode = "append"
custom = [
  "Stretch break.",
  "Review the diff.",
]

[terminal]
color = "auto"
```

Duration values can be whole seconds such as `30`, or strings such as `500ms`,
`30s`, or `2m`. `max_prompts` must be greater than zero when set. `color` must
be `auto`, `always`, or `never`. `pack` must be `classic`, `hydration`, or
`focus`. `mode` must be `append` or `replace`.

Environment overrides sit between the config file and CLI flags:

```sh
DRUNKCODEX_QUIET_AFTER=5s drunkcodex codex
DRUNKCODEX_REPEAT_AFTER=10s drunkcodex codex
DRUNKCODEX_MAX_PROMPTS=2 drunkcodex codex
DRUNKCODEX_PROMPTS_ENABLED=false drunkcodex codex
DRUNKCODEX_PROMPT_PACK=focus drunkcodex codex
DRUNKCODEX_PROMPT_MODE=replace drunkcodex codex
DRUNKCODEX_COLOR=never drunkcodex codex
NO_COLOR=1 drunkcodex codex
```

CLI flags override both config-file and environment values:

```sh
drunkcodex --quiet-after 5s --repeat-after 15s --max-prompts 2 codex
drunkcodex --color never --prompt-pack focus --prompt-mode replace codex
```

There is no setup wizard. Edit the TOML file directly, or use CLI flags for
one-run changes.

## Effective Config Inspection

`--show-config` prints resolved values only and exits without launching Codex:

```sh
drunkcodex --show-config
```

The output includes the config path, prompt rendering on/off, first silence
interval, repeat interval, max prompt cap, prompt pack, prompt mode, effective
prompt count, and color mode. It does not print per-setting source attribution.

## Dry Run Diagnostics

Use `--dry-run` to inspect the launch contract without starting Codex:

```sh
drunkcodex --dry-run codex --help
```

The dry run prints:

- attempted command
- resolved executable path, or `<not found on PATH>`
- forwarded arguments as indexed argv entries
- current working directory
- wrapper mode
- prompt rendering on/off
- config file path
- first silence interval
- repeat prompt interval
- max prompt cap
- prompt pack and merge mode
- effective prompt count
- prompt color mode

Normal launches do not print a DrunkCodex preamble before starting the child
command.

## Launch Contract

Current behavior:

- `drunkcodex codex ...` launches an existing `codex` command found on `PATH`.
- Arguments after `codex` are forwarded as argv values, not joined into a shell
  string.
- The child process inherits the current working directory.
- The child process inherits the parent environment by default.
- When stdin, stdout, and stderr are all terminals, the child runs inside a
  PTY-compatible session.
- Keyboard input is forwarded to the PTY writer during interactive sessions.
- Child PTY output is copied to wrapper stdout as bytes are read.
- In interactive PTY mode, prompt output is serialized with child output through
  DrunkCodex parent-terminal output.
- Prompt bytes are never sent to Codex stdin or the child PTY stream.
- Initial PTY size comes from the current terminal size, with an 80x24 fallback.
- Terminal resize is handled best-effort and is not treated as a fatal session
  error.
- Fallback and non-TTY sessions do not render prompts.
- Observable child output resets the silence clock and prompt state.
- If the child exits with an exit code, DrunkCodex exits with that same code.
- If the child terminates by signal on Unix, DrunkCodex reports the signal and
  maps it to a conventional non-zero status.
- If the wrapper receives Ctrl-C or termination intent, it requests child
  termination, waits briefly, and then force-cleans the child if needed.
- If the command cannot be found or launched, DrunkCodex exits non-zero and
  prints guidance that includes the attempted command, `PATH`, and the delimiter
  form.

DrunkCodex wraps an existing Codex command. It does not ask you to paste OpenAI
credentials, Codex credentials, API keys, or session tokens into DrunkCodex.
Authentication remains whatever your normal `codex` command already uses.

## Smoke Checks

After installing, these checks exercise the current local surface:

```sh
drunkcodex --help
drunkcodex --version
drunkcodex --show-config
drunkcodex --dry-run codex --help
drunkcodex --quiet-after 5s --repeat-after 10s --dry-run codex
drunkcodex --prompt-pack hydration --dry-run codex
drunkcodex --prompt "Stretch break." --show-config
drunkcodex --prompts-file ./prompts.txt --dry-run codex
drunkcodex --off --dry-run codex
drunkcodex --no-color --dry-run codex
NO_COLOR=1 drunkcodex --dry-run codex
drunkcodex --max-prompts 2 --dry-run codex
```

To verify forwarding without requiring a real Codex session, put a fake `codex`
command earlier on `PATH` and run:

```sh
drunkcodex codex -m model --flag "value with spaces"
```

The expected contract is that the fake command receives `-m`, `model`, `--flag`,
and `value with spaces` as separate argv values, runs in the same working
directory, sees the inherited environment, streams output live, and controls the
final `drunkcodex` exit code.

With a real Codex install, the normal launch form is:

```sh
drunkcodex codex
```

or with Codex arguments:

```sh
drunkcodex codex -m gpt-5
```

## Current Boundaries

These features are planned for later phases or remain out of scope:

- release archives, Homebrew formulas, npm shims, or signed release packaging
- token-usage triggers or private Codex internals
- attaching to an already-running Codex session
- setup wizards or automatic config-file mutation
- remote prompt downloads or a prompt marketplace

DrunkCodex does not use token-usage triggers or private Codex internals. The v1
trigger remains observable child-output silence.

## Responsible Consumption

The drinking-game theme is optional flavor. DrunkCodex does not enforce limits,
track consumption, or decide what you drink. Use non-alcoholic drinks freely, set
your own boundaries, and stop whenever the joke stops being useful.
