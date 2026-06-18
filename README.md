# DrunkCodex

DrunkCodex is a small terminal wrapper for Codex. It launches your normal
`codex` command, keeps the interactive session in a PTY when terminal handles
allow it, watches child-output silence, and renders conservative silence prompts
when Codex has been quiet.

The prompt surface is intentionally small in Phase 3: built-in, low-pressure
drinking-game copy; deterministic built-in rotation; a repeat cadence tied to the
quiet interval; and one-run CLI controls for disabling prompts, disabling ANSI
styling, and limiting prompt count.

## Install From This Repository

DrunkCodex is currently installed only as a local Rust crate:

```sh
cargo install --path .
```

That command builds the binary from the checked-out repository and installs a
`drunkcodex` command through Cargo. Release archives, Homebrew formulas, npm
shims, and other package-manager installs are not active in Phase 3.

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
quiet interval with deterministic built-in rotation. Continued silence repeats at
the same quiet interval. When Codex output activity resumes, output activity
resets prompt state so the next quiet stretch starts fresh.

Implemented prompt controls are `--off`, `--no-color`, `NO_COLOR=1`, and
`--max-prompts`.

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
- prompt color mode
- max prompt cap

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

After installing, these checks exercise the current Phase 3 surface:

```sh
drunkcodex --help
drunkcodex --version
drunkcodex --dry-run codex --help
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

## Current Limitations

Persistent config files, prompt packs, custom prompt lists, prompt files, and effective-config inspection are Phase 4 behavior.

Persistent config files, prompt packs, custom prompt lists, prompt files, and
effective-config inspection are Phase 4 behavior. They are not implemented in
Phase 3.

These features are also planned for later phases or remain out of scope:

- configurable prompt catalogs
- configurable silence intervals from a config file
- release archives, Homebrew formulas, npm shims, or signed release packaging
- token-usage triggers or private Codex internals
- attaching to an already-running Codex session

## Responsible Consumption

The drinking-game theme is optional flavor. DrunkCodex does not enforce limits,
track consumption, or decide what you drink. Use non-alcoholic drinks freely, set
your own boundaries, and stop whenever the joke stops being useful.
