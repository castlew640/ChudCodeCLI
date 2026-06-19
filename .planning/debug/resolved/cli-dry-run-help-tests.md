---
status: resolved
trigger: "cargo test reported 4 failing CLI tests: help wording and dry-run forwarded args substring assertions"
created: "2026-06-17"
updated: "2026-06-17T12:19:07-04:00"
---

# Debug Session: CLI Dry-Run Help Tests

## Symptoms

- Expected behavior: `cargo test` passes for the Phase 1 CLI tests.
- Actual behavior: `help_shows_phase_one_wrapper_usage`, `dry_run_reports_each_forwarded_arg_boundary`, `dry_run_reports_normalized_command_args_cwd_and_mode`, and `delimiter_form_normalizes_like_direct_form` fail.
- Error messages: Help output does not contain `Wrap a Codex command`; dry-run output visibly shows the expected lines but substring matching fails.
- Timeline: Discovered during Phase 1 human Rust/Cargo verification.
- Reproduction: Run `cargo test` from the project root.

## Current Focus

- hypothesis: Full clap help uses `long_about`, which omits the asserted short phrase; dry-run formatting inserts a trailing space before newline after `forwarded args:`.
- test: Inspect `src/cli.rs` and `tests/cli.rs`.
- expecting: Help and dry-run formatting mismatch the tests, while the underlying launch behavior is correct.
- next_action: None - resolved.

## Evidence

- User pasted failing `cargo test` output showing full help text and dry-run stdout.
- `src/cli.rs` formats `forwarded args: {forwarded_args}` while non-empty forwarded args begin with `\n`, creating `forwarded args: \n...`.
- `src/cli.rs` has `ABOUT` containing `Wrap a Codex command...`, but full `--help` displays `LONG_ABOUT`, which begins with `DrunkCodex is...`.

## Eliminated

- No evidence of argument normalization failure; dry-run output shows the expected forwarded argv values.

## Resolution

- root_cause: Full clap help displays `LONG_ABOUT`, which omitted the asserted short phrase; non-empty dry-run forwarded args were formatted as `forwarded args: \n...` with an invisible trailing space before the newline.
- fix: Updated `LONG_ABOUT` to include the short wrapper phrase and changed dry-run rendering so `forwarded args:` has no trailing space before multi-line argv entries while preserving `forwarded args: <none>` for empty args.
- verification: User reported `cargo test --test cli` and full `cargo test` passing in WSL on 2026-06-17.
- files_changed: `src/cli.rs`
