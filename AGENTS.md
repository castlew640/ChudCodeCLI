# DrunkCodex

A Rust CLI (`drunkcodex`) that wraps Codex or OpenCode (any command works) and
prints playful prompts when the child has gone quiet. Users run it as
`drunkcodex codex ...` or `drunkcodex opencode ...`.

## Commands

- `cargo test --locked`: the full suite, which must pass before a commit.
- `cargo fmt --check`
- `cargo run -- --dry-run codex -m gpt-5`: shows how a launch resolves without starting the child.
- `cargo run -- --show-config`: shows the resolved config.

## Layout

- `src/cli.rs`: clap parsing, help text, the dry-run report, and `LaunchSpec` (command and argv kept separate).
- `src/config.rs`: config resolution in this order: built-ins, `drunkcodex.toml`, env, CLI flags.
- `src/runner.rs`: spawning the child, choosing between PTY and fallback, cleanup after signals, exit codes.
- `src/terminal.rs`: the PTY relay, raw mode, the parent-terminal writer, and the prompt thread.
- `src/silence.rs`: the output-silence tracker. `src/prompt.rs`: prompt packs, cadence, and popup rendering.
- `tests/`: integration tests, one file per module, plus `opencode.rs`.

## Rules

- Prompts go only to DrunkCodex's own terminal output. They never go to the child's stdin or into the PTY stream.
- Prompts render only when stdin, stdout and stderr are all terminals. Non-TTY fallback passes bytes through exactly and only tracks silence.
- Use CRLF line endings in prompt output, because the terminal is in raw mode.
- Never join the child's arguments into a shell string.
- Signal handlers only record state. Cleanup belongs to the runner.
- Reject prompt text that contains control characters.
- No telemetry, credential handling, remote prompt downloads, or new dependencies without the user's approval.
- `tests/cli.rs` checks for specific wording in README.md (the `readme_documents_*` tests). Change README wording and those tests together.
- Releases use cargo-dist 0.32.0 (`dist-workspace.toml`, `.github/workflows/release.yml`) and are triggered by pushing a version tag.

`.planning/` holds the v1.0 history. It is an archive and doesn't need to be kept up to date.
