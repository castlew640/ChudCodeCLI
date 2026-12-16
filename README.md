# DrunkCodex

DrunkCodex is a small terminal wrapper for Codex and OpenCode. It launches your
normal `codex` or `opencode` command, keeps the interactive session in a PTY when
terminal handles allow it, and renders playful prompts while you wait on the agent:
while Codex reports that it is working, or after output silence for commands that
don't report it.

The prompt surface is configurable: persistent TOML defaults,
environment overrides, one-run CLI overrides, local prompt packs, custom prompt
lists, prompt files, effective-config inspection, and the same PTY-only prompt
rendering boundary.

## Install From GitHub Releases

The v1 install path is the GitHub Release archive for your platform. Release
assets are attached to tagged releases at:

```text
https://github.com/castlew640/ChudCodeCLI/releases
```

Download the archive and matching `.sha256` file for your platform:

| Platform | Archive | Checksum |
|----------|---------|----------|
| x64 Linux | `drunkcodex-x86_64-unknown-linux-gnu.tar.xz` | `drunkcodex-x86_64-unknown-linux-gnu.tar.xz.sha256` |
| Apple Silicon macOS | `drunkcodex-aarch64-apple-darwin.tar.xz` | `drunkcodex-aarch64-apple-darwin.tar.xz.sha256` |
| Intel macOS | `drunkcodex-x86_64-apple-darwin.tar.xz` | `drunkcodex-x86_64-apple-darwin.tar.xz.sha256` |

Then verify the checksum, unpack the archive, and put the `drunkcodex` binary on
your `PATH`.

## Verify Checksums

On Linux:

```sh
sha256sum -c drunkcodex-x86_64-unknown-linux-gnu.tar.xz.sha256
tar -xf drunkcodex-x86_64-unknown-linux-gnu.tar.xz
```

On macOS:

```sh
shasum -a 256 -c drunkcodex-aarch64-apple-darwin.tar.xz.sha256
tar -xf drunkcodex-aarch64-apple-darwin.tar.xz
```

For Intel macOS, use the Intel archive and checksum instead:

```sh
shasum -a 256 -c drunkcodex-x86_64-apple-darwin.tar.xz.sha256
tar -xf drunkcodex-x86_64-apple-darwin.tar.xz
```

Checksums help detect a mismatched or corrupted download. They are provenance
evidence alongside the tagged source and generated release assets, not a broad
security promise.

## Install From Source

For development, or when you want to build from the checked-out source, install
with Cargo:

```sh
cargo install --path .
```

That command builds the binary from this repository and installs a `drunkcodex`
command through Cargo. Treat it as the source/developer fallback; release
archives and checksums are the public install path.

## Security and Credentials

DrunkCodex wraps the existing `codex` or `opencode` command on your `PATH`. It
launches the command with forwarded argv values and inherits the same environment
your shell already provides.

DrunkCodex never asks for OpenAI credentials, Codex credentials, OpenCode provider
credentials, API keys, or session tokens. Authentication remains whatever your
normal `codex` or `opencode` command already uses.

## Release Provenance

Release trust is based on observable provenance:

- source repository: `https://github.com/castlew640/ChudCodeCLI`
- tagged source for each GitHub Release
- Cargo dependency graph locked by `Cargo.lock`
- cargo-dist generated release archives and matching SHA-256 checksums
- local smoke checks such as `drunkcodex --version`, `drunkcodex --help`,
  `drunkcodex --show-config`, and `drunkcodex --dry-run codex --help`

DrunkCodex does not add credential workflows, telemetry, remote prompt packs, or
shell alias mutation to the release surface.

## Platform Support

| Surface | Status | Caveat |
|---------|--------|--------|
| Linux | x64 GNU Linux archive is published in the first release set. | Verify with `sha256sum -c` before unpacking; local binary smoke testing was skipped for v0.1.0. |
| macOS | Apple Silicon and Intel macOS archives are published in the first release set. | Verify with `shasum -a 256 -c` before unpacking; local binary smoke testing was skipped for v0.1.0. |
| PTY prompt rendering | Enabled when stdin, stdout, and stderr are terminals. | Prompts render as a corner box on full-screen programs and as popup-style terminal bubbles otherwise, written only to DrunkCodex parent-terminal output. |
| fallback/non-TTY | fallback and non-TTY sessions do not render prompts. | The wrapper still forwards argv, cwd, environment, output, and exit status. |
| Windows | Not included in the first release set. | Windows is not release-verified for v1. |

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

## OpenCode Usage

Install and configure OpenCode using its [official documentation](https://opencode.ai/docs/).
Check `opencode --version` and run `opencode` once to finish your provider setup.
OpenCode manages its own authentication, including `opencode auth login`.

Launch its interactive terminal UI through DrunkCodex:

```sh
drunkcodex opencode
drunkcodex opencode ./my-project
drunkcodex --quiet-after 5s --prompt-pack hydration opencode
drunkcodex -- opencode --help
```

OpenCode arguments go after `opencode`; wrapper options go before it. For a
specific model, use `drunkcodex opencode --model provider/model`, replacing
`provider/model` with an ID from `opencode models`. Subcommands work too:

```sh
drunkcodex opencode run "Explain this project"
drunkcodex opencode run --format json "Explain this project" > events.json
drunkcodex --dry-run opencode --help
```

See the [OpenCode CLI reference](https://opencode.ai/docs/cli/) for its options.
Redirecting output disables DrunkCodex prompts, so the JSON stream in the example
is passed through unchanged. Without redirects, prompt rendering follows the
same terminal-handle rules as any other wrapped command.

The `drunkcodex` binary, `drunkcodex.toml`, and `DRUNKCODEX_*` environment
variables configure both integrations. All prompt packs and custom prompts
work with either CLI; built-in jokes refer to the agent. Custom prompts remain
user-defined.

OpenCode coverage uses local CLI fixtures to check argument forwarding, inherited
environment, input, exit codes, and silence prompts in a PTY. Its live terminal
UI has not been visually verified, and it has not been checked for a working
spinner in its window title. Without one, prompts follow output silence, which
any animation resets. Use `drunkcodex --off opencode` to disable prompts.

## Prompt Controls

In interactive PTY mode, DrunkCodex renders playful prompts while you wait on
the agent.

**When prompts appear.** Codex puts a spinner at the start of its window title
while it works (for example `⠋ Fix the tests | repo`) and removes it when it
finishes. Once DrunkCodex sees that spinner, prompts follow the agent's work:
the first appears after `quiet_after` of continuous work, more follow every
`repeat_after`, and none appear while the agent waits for you. Each new task
starts a fresh stretch. Commands that never show the spinner fall back to output
silence: the first prompt appears after `quiet_after` without output, continued
silence repeats every `repeat_after`, and output activity resets prompt state so
the next quiet stretch starts fresh. Silence alone does not work for Codex: it
redraws its status line several times a second while it works and goes quiet
while it waits for you. If a future Codex release drops the title spinner,
prompts fall back to silence timing.

**How prompts look.** On full-screen programs, including Codex's default
interface, each prompt is a small box in the top-right corner. It is drawn in
place without scrolling anything, drawn again if the program draws over it, and
erased after 10 seconds by redrawing exactly what was underneath. Everywhere
else, including Codex's inline mode (`--no-alt-screen`) and ordinary commands,
prompts print as popup-style terminal bubbles between lines of output. Either
way, prompt bytes are only written between complete escape sequences.

The built-in catalog has expanded local prompt variety with
deterministic built-in rotation: `drinking` keeps the rowdy drinking-game jokes,
while `hydration` and `focus` keep non-alcoholic framing. `classic` remains
accepted as a legacy alias for `drinking`. By default, prompts repeat at the
same interval as the first one.

Implemented prompt controls include `--off`, `--quiet-after`, `--repeat-after`,
`--max-prompts`, `--no-color`, `--color`, `--prompt-pack`, `--prompt-mode`,
repeatable `--prompt`, and `--prompts-file`.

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

Cap prompts during one stretch:

```sh
drunkcodex --max-prompts 2 codex
```

`--max-prompts` caps each stretch: one stretch of agent work, or one quiet
stretch for commands without the working spinner. The counter resets when the
next stretch starts. Without `--max-prompts`, there is no prompt cap.

The default `drinking` pack is terminal flavor for the drinking-game premise,
not an instruction or pressure to drink alcohol. Use `hydration`, `focus`, or
custom prompts when you want a different framing.

Choose a local built-in prompt pack:

```sh
drunkcodex --prompt-pack drinking codex
drunkcodex --prompt-pack hydration codex
drunkcodex --prompt-pack focus codex
```

Built-in pack names are `drinking`, `hydration`, and `focus`; `classic` is
accepted as a legacy alias for `drinking`.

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
be `auto`, `always`, or `never`. `pack` must be `drinking`, `hydration`, or
`focus`; `classic` is still accepted as a legacy alias. `mode` must be `append`
or `replace`.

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

`--show-config` prints resolved values only and exits without launching a child:

```sh
drunkcodex --show-config
```

The output includes the config path, prompt rendering on/off, first silence
interval, repeat interval, max prompt cap, prompt pack, prompt mode, effective
prompt count, and color mode. It does not print per-setting source attribution.

## Dry Run Diagnostics

Use `--dry-run` to inspect the launch contract without starting the child:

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
- `drunkcodex opencode ...` launches an existing `opencode` command found on `PATH`.
- Arguments after the command are forwarded as argv values, not joined into a shell
  string.
- The child process inherits the current working directory.
- The child process inherits the parent environment by default.
- When stdin, stdout, and stderr are all terminals, the child runs inside a
  PTY-compatible session.
- Keyboard input is forwarded to the PTY writer during interactive sessions.
- Child PTY output is copied to wrapper stdout as bytes are read.
- In interactive PTY mode, prompts are serialized with child output through
  DrunkCodex parent-terminal output, and only written between complete escape
  sequences.
- Prompt bytes are never sent to child stdin or the child PTY stream.
- Initial PTY size comes from the current terminal size, with an 80x24 fallback.
- Terminal resize is handled best-effort and is not treated as a fatal session
  error.
- Fallback and non-TTY sessions do not render prompts.
- For commands without a working spinner in the window title, observable child
  output resets the silence clock and prompt state.
- If the child exits with an exit code, DrunkCodex exits with that same code.
- If the child terminates by signal on Unix, DrunkCodex reports the signal and
  maps it to a conventional non-zero status.
- If the wrapper receives Ctrl-C or termination intent, it requests child
  termination, waits briefly, and then force-cleans the child if needed.
- If the command cannot be found or launched, DrunkCodex exits non-zero and
  prints guidance that includes the attempted command, `PATH`, and the delimiter
  form.

## Smoke Checks

After installing, these checks exercise the release surface:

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

- package-manager installers beyond the GitHub release archives and Cargo
  source fallback
- live token accounting or unstable internal Codex signals
- attaching to an already-running Codex session
- setup wizards or automatic config-file mutation
- remote prompt downloads or a prompt marketplace

DrunkCodex does not use live token accounting or unstable internal Codex
signals. It reads only what Codex already writes to your terminal: the window
title's working spinner, with observable child-output silence as the fallback.

## Responsible Consumption

The drinking-game theme is optional flavor. DrunkCodex does not enforce limits,
track consumption, or decide what you drink. Use non-alcoholic drinks freely, set
your own boundaries, and stop whenever the joke stops being useful.

The controls are yours: use `--off` to disable prompts for a run, choose the
`hydration` or `focus` packs for non-alcoholic framing, set `--max-prompts` to
cap each stretch, provide custom prompts, or use config overrides for your
own defaults.
