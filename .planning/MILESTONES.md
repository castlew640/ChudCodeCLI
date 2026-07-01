# Milestones

## v1.0 milestone (Shipped: 2026-07-01)

**Phases completed:** 5 phases, 16 plans, 42 tasks

**Key accomplishments:**

- Rust walking skeleton for `drunkcodex` with wrapper help/version, dry-run launch diagnostics, and inherited-stdio child process execution.
- Signal intent handling with runner-owned child cleanup, Unix signal status mapping, and fake-child orphan-prevention tests.
- Phase 1 user documentation for local Cargo install, transparent Codex wrapping, dry-run diagnostics, lifecycle behavior, inactive later-phase features, and blocked Rust verification.
- PTY-backed interactive relay with conservative non-TTY fallback route selection
- Internal output-silence state machine wired to PTY and fallback child-output reads
- Phase 2 user-facing docs and UAT records for PTY relay plus internal silence tracking
- Deterministic silence prompt contract with low-pressure built-ins, per-stretch caps, color resolution, and wrapper CLI controls.
- PTY-only silence prompts rendered through one parent-terminal writer, isolated from child stdin and PTY streams.
- User-facing prompt controls, Phase 4 boundaries, and PTY-observed prompt behavior are documented and verified.
- Supply-chain-gated typed resolver for TOML config, env overrides, CLI overrides, and scalar validation
- No-launch effective config inspection with scalar CLI overrides resolved before Codex launch
- Local prompt packs, owned deterministic catalogs, and safe config/CLI/file prompt personalization
- Resolved config now drives PTY prompt timing and personalization while fallback sessions remain prompt-free, with README/UAT/verification records closing Phase 4.
- cargo-dist 0.32.0 release automation now produces Linux/macOS archive and checksum names for the v1 install docs.
- README release docs now explain archive install, checksum verification, credential boundaries, platform caveats, and responsible-use controls with regression coverage.
- v0.1.0 release assets are published for Linux/macOS with conservative platform caveats and no unperformed smoke-test claims.

---
