# Phase 1: Transparent Wrapper Core - Pattern Map

**Mapped:** 2026-06-16
**Files analyzed:** 8
**Analogs found:** 0 / 8

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|-------------------|------|-----------|----------------|---------------|
| `Cargo.toml` | config | build/package metadata | none | no-analog |
| `README.md` | documentation | reference/instructions | none | no-analog |
| `src/main.rs` | controller | request-response/process lifecycle | none | no-analog |
| `src/cli.rs` | utility | transform | none | no-analog |
| `src/runner.rs` | service | request-response/process I/O | none | no-analog |
| `src/signals.rs` | utility | event-driven | none | no-analog |
| `tests/cli.rs` | test | request-response | none | no-analog |
| `tests/runner.rs` | test | process I/O/event-driven | none | no-analog |

## Pattern Assignments

### `Cargo.toml` (config, build/package metadata)

**Analog:** none in codebase.

**Source pattern:** `.planning/phases/01-transparent-wrapper-core/01-RESEARCH.md` lines 88-128.

**Dependency pattern** (lines 92-106):
```text
| Rust stable | 1.96.0 docs current on 2026-06-16 | Language/runtime for first binary crate |
| `clap` | 4.6.1 | Parse `drunkcodex`, generate help/version, support forwarded command tail |
| `anyhow` | 1.0.102 | Application-level contextual errors |
| `ctrlc` | 3.5.2 with `termination` feature | Observe Ctrl-C and Unix termination intent |
| `which` | 8.0.2 | Resolve executable path for opt-in diagnostics and preflight errors |
```

**Install command pattern** (lines 117-124):
```bash
cargo add clap --features derive
cargo add anyhow
cargo add ctrlc --features termination
cargo add which
cargo add --dev assert_cmd tempfile predicates
```

**Planner note:** Research lines 126-147 require a human verification checkpoint before dependency installation because package legitimacy returned `SUS`.

---

### `README.md` (documentation, reference/instructions)

**Analog:** none in codebase.

**Source pattern:** `.planning/phases/01-transparent-wrapper-core/01-CONTEXT.md` lines 31-36 and `.planning/ROADMAP.md` lines 23-32.

**Content boundary pattern** (context lines 31-36):
```text
Phase 1 should produce a normal Rust crate binary that can be installed from the local repo with Cargo.
Add a minimal current README covering local Cargo install, wrapper usage, help/version, diagnostics,
and clear notes that prompts/config arrive later.
```

**Success criteria pattern** (roadmap lines 28-32):
```text
1. User can install and run `drunkcodex`, then use `--help` and `--version`.
2. User can run `drunkcodex codex ...` and observe forwarded arguments, cwd, and env.
3. User receives a non-zero, actionable error when Codex cannot be resolved or launched.
4. Ctrl-C or termination intent does not leave the Codex child running.
```

---

### `src/main.rs` (controller, request-response/process lifecycle)

**Analog:** none in codebase.

**Source pattern:** `.planning/phases/01-transparent-wrapper-core/01-RESEARCH.md` lines 149-189.

**Entrypoint responsibility pattern** (lines 173-187):
```text
src/
├── main.rs             # thin entrypoint; parse, run, map errors/status
├── cli.rs              # clap parser and command-tail normalization
├── runner.rs           # Command spawn/wait, cwd/env/stdio, status mapping
└── signals.rs          # Ctrl-C/SIGTERM coordination around a running child
```

**Lifecycle flow pattern** (lines 153-170):
```text
User shell
  -> drunkcodex CLI parser
  -> command resolver
       -> dry-run path: print resolved command, forwarded args, cwd, mode; exit 0
       -> launch path: build std::process::Command
  -> runner
       -> spawn child
            -> spawn failure: DrunkCodex stderr error; non-zero wrapper exit
            -> child exit code: wrapper exits same code
```

---

### `src/cli.rs` (utility, transform)

**Analog:** none in codebase.

**Source pattern:** `.planning/phases/01-transparent-wrapper-core/01-RESEARCH.md` lines 191-205.

**Command-tail normalization pattern** (lines 191-205):
```rust
// Source: https://docs.rs/clap/latest/clap/struct.Arg.html
Command::new("drunkcodex")
    .trailing_var_arg(true)
    .arg(
        Arg::new("command")
            .num_args(1..)
            .value_hint(ValueHint::CommandWithArguments),
    );
```

**Required behavior:** Normalize both `drunkcodex codex ...` and `drunkcodex -- codex ...` into a launch spec before dry-run or launch. Context lines 18-22 require the delimiter escape hatch and opt-in diagnostics.

---

### `src/runner.rs` (service, request-response/process I/O)

**Analog:** none in codebase.

**Source pattern:** `.planning/phases/01-transparent-wrapper-core/01-RESEARCH.md` lines 207-221.

**Spawn/wait pattern** (lines 207-221):
```rust
// Source: https://doc.rust-lang.org/std/process/struct.Command.html
let mut child = Command::new(&spec.program)
    .args(&spec.args)
    .current_dir(&cwd)
    .spawn()
    .with_context(|| format!("failed to launch {}", spec.program))?;

let status = child.wait().context("failed while waiting for child process")?;
```

**Error/status requirements:** Context lines 24-29 require exact child exit codes, clear signal reporting, actionable launch failure errors, termination forwarding, and inherited cwd/env.

---

### `src/signals.rs` (utility, event-driven)

**Analog:** none in codebase.

**Source pattern:** `.planning/phases/01-transparent-wrapper-core/01-RESEARCH.md` lines 223-235.

**Signal flag pattern** (lines 223-235):
```rust
// Source: https://docs.rs/ctrlc/latest/ctrlc/
let interrupted = Arc::new(AtomicBool::new(false));
let flag = interrupted.clone();
ctrlc::set_handler(move || {
    flag.store(true, Ordering::SeqCst);
})?;
```

**Planner note:** Keep child mutation and cleanup in runner-owned code, not inside the signal handler. Research lines 225-226 call this out explicitly.

---

### `tests/cli.rs` (test, request-response)

**Analog:** none in codebase.

**Source pattern:** `.planning/phases/01-transparent-wrapper-core/01-RESEARCH.md` lines 100-106 and 183-186.

**Test dependency pattern** (lines 102-106):
```text
assert_cmd: Integration tests for CLI binary, output, stdin, env, cwd, timeouts, and exit code assertions
tempfile: Isolated temporary directories and files for fake child scripts and cwd/env assertions
predicates: Readable stdout/stderr assertions with assert_cmd
```

**CLI test scope pattern** (lines 183-185):
```text
tests/
├── cli.rs              # help/version/parse/dry-run tests
```

---

### `tests/runner.rs` (test, process I/O/event-driven)

**Analog:** none in codebase.

**Source pattern:** `.planning/phases/01-transparent-wrapper-core/01-CONTEXT.md` lines 31-36 and `.planning/phases/01-transparent-wrapper-core/01-RESEARCH.md` lines 183-186.

**Fixture strategy pattern** (context line 36):
```text
Use fake child command tests/fixtures to verify argv forwarding, cwd/env preservation,
exit status propagation, missing-command errors, and signal/orphan behavior without
requiring real Codex in automated tests.
```

**Runner test scope pattern** (research lines 183-186):
```text
tests/
├── runner.rs           # fake child forwarding, cwd/env, missing command, exit code tests
└── fixtures/           # tiny fake child programs/scripts created or generated by tests
```

## Shared Patterns

### Phase Boundary

**Source:** `.planning/phases/01-transparent-wrapper-core/01-CONTEXT.md` lines 7-11.
**Apply to:** All implementation and docs files.

```text
This phase delivers the first trustworthy `drunkcodex` command: a locally installable Rust CLI wrapper
that can launch Codex, forward arguments without surprising rewrites, preserve cwd/env behavior,
report launch failures clearly, forward termination intent, and exit with the wrapped child process result.

Prompt rendering, PTY relay, silence detection, config loading, prompt packs, and release packaging remain out of scope.
```

### Minimal Module Split

**Source:** `.planning/phases/01-transparent-wrapper-core/01-RESEARCH.md` lines 173-189.
**Apply to:** `src/main.rs`, `src/cli.rs`, `src/runner.rs`, `src/signals.rs`, tests.

```text
Cargo.toml
README.md
src/main.rs
src/cli.rs
src/runner.rs
src/signals.rs
tests/cli.rs
tests/runner.rs
```

### Do Not Add Future Modules

**Source:** `.planning/phases/01-transparent-wrapper-core/01-CONTEXT.md` lines 31-36 and research line 189.
**Apply to:** Entire phase.

```text
Do not scaffold empty config, prompt, PTY, terminal rendering, or silence-state modules until those phases need them.
```

### Avoid Transparent Wrapper Pitfalls

**Source:** `.planning/phases/01-transparent-wrapper-core/01-RESEARCH.md` lines 237-240.
**Apply to:** `src/runner.rs`, `src/cli.rs`.

```text
Do not use Command::output for the wrapped child; it captures output and closes stdin.
Do not build one shell command string; use argv-based Command::new(...).args(...).
```

## No Analog Found

This repository currently has planning artifacts only. Search scope found no `Cargo.toml`, `src/`, `tests/`, `README`, Rust files, controllers, services, components, or local project skills.

| File | Role | Data Flow | Reason |
|------|------|-----------|--------|
| `Cargo.toml` | config | build/package metadata | First crate; no manifest exists. |
| `README.md` | documentation | reference/instructions | No README exists. |
| `src/main.rs` | controller | request-response/process lifecycle | No source tree exists. |
| `src/cli.rs` | utility | transform | No CLI parser analog exists. |
| `src/runner.rs` | service | request-response/process I/O | No process runner analog exists. |
| `src/signals.rs` | utility | event-driven | No signal-handling analog exists. |
| `tests/cli.rs` | test | request-response | No tests exist. |
| `tests/runner.rs` | test | process I/O/event-driven | No tests exist. |

## Metadata

**Analog search scope:** repository root excluding `.git`; checked `Cargo.toml`, `*.rs`, `*.toml`, `README*`, source/test directories, `.codex/skills`, and `.agents/skills`.
**Files scanned:** 14 project/planning files plus repository file listing.
**Pattern extraction date:** 2026-06-16
