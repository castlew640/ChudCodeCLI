# Retrospective

## v1.0 milestone

**Completed:** 2026-07-01

**Scope delivered:** DrunkCodex shipped its initial release as a transparent Codex wrapper with PTY relay support, silence tracking, conservative parent-terminal prompts, persistent and per-run configuration, prompt personalization, cargo-dist release automation, and README release guidance.

**What worked:**

- Keeping prompt behavior behind the wrapper trust boundary made the playful layer optional and kept Codex stdin/PTY traffic isolated.
- Phase-by-phase verification records made late release validation straightforward, especially when GitHub Actions became the source of truth for published artifacts.
- Regression tests around README promises helped keep install, credential, checksum, and responsible-use claims aligned with the code.

**What was inefficient:**

- Phase completion tracking drifted in a few planning artifacts and needed manual reconciliation before milestone closeout.
- Cross-platform artifact smoke testing was too manual for a no-Mac local environment. The release now documents conservative platform claims instead of pretending unperformed checks happened.

**Carry forward:**

- Keep release claims tied to evidence: local tests, GitHub Actions, published checksums, or explicit caveats.
- Add automated post-release download/checksum smoke checks before tightening platform claims further.
- Start the next milestone from a clean requirements file instead of editing archived v1.0 requirements in place.
