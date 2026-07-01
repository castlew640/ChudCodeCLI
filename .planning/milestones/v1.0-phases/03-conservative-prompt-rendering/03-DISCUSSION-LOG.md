# Phase 3: Conservative Prompt Rendering - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md - this log preserves the alternatives considered.

**Date:** 2026-06-18
**Phase:** 3-Conservative Prompt Rendering
**Areas discussed:** Repeat cadence and caps, Prompt copy and variation, Disable and color controls

---

## Repeat Cadence and Caps

### Continued Silence Cadence

| Option | Description | Selected |
|--------|-------------|----------|
| Same interval | First prompt at 30s, then repeat every 30s until capped; simple and testable. | yes |
| Slower backoff | First at 30s, then slower repeats like 60s/90s; less annoying for long Codex runs. | |
| More playful escalation | First at 30s, then quicker or more noticeable repeats; funnier but higher corruption/annoyance risk. | |
| Other | Freeform cadence. | |

**User's choice:** Same interval.
**Notes:** If the configured quiet threshold changes later, repeat cadence follows that same interval.

### Default Max Prompt Count

| Option | Description | Selected |
|--------|-------------|----------|
| 3 prompts | Enough to be funny, unlikely to become annoying. | |
| 5 prompts | Gives longer sessions more personality before stopping. | |
| Unlimited unless user sets `--max-prompts` | Simple behavior, user controls caps explicitly. | yes |
| Other | Freeform cap. | |

**User's choice:** Unlimited unless user sets `--max-prompts`.
**Notes:** This intentionally leaves the default uncapped.

### Max Prompt Count Scope

| Option | Description | Selected |
|--------|-------------|----------|
| Whole session | `--max-prompts 3` means at most 3 prompts total before Codex exits. | |
| Each quiet stretch | Counter resets whenever Codex outputs again. | yes |
| You decide | Use the simplest behavior that fits tests and docs. | |
| Other | Freeform counting rule. | |

**User's choice:** Each quiet stretch.
**Notes:** The cap resets after child output resumes.

### Reset Behavior

| Option | Description | Selected |
|--------|-------------|----------|
| Full reset | Clear prompt state, restart the interval, and begin again from the first prompt. | yes |
| Keep escalation level | Restart the interval but continue from the next prompt in the sequence. | |
| Cooldown after output | Require a longer quiet period before showing another prompt. | |
| Other | Freeform reset behavior. | |

**User's choice:** Full reset.
**Notes:** The next quiet stretch behaves like a fresh stretch.

---

## Prompt Copy and Variation

### Default Tone

| Option | Description | Selected |
|--------|-------------|----------|
| Low-pressure drinking joke | "Take a sip" flavor, but casual and non-pushy. | yes |
| Mixed wellness + drinking | Include water/stretch/breathe prompts alongside sip prompts. | |
| Dry terminal humor | Funny quiet-status lines with little or no drinking language. | |
| Other | Freeform tone. | |

**User's choice:** Low-pressure drinking joke.
**Notes:** User also wants broader configurable prompt styles eventually. That is deferred to Phase 4.

### Built-in Prompt Set Size

| Option | Description | Selected |
|--------|-------------|----------|
| Small set, 6-8 lines | Enough variation for repeated prompts without over-investing before config. | yes |
| Medium set, 12-15 lines | More personality now, slightly more copy to review/test. | |
| Minimal set, 3-4 lines | Fastest and easiest to keep tasteful, but repeats sooner. | |
| Other | Freeform size. | |

**User's choice:** Small set, 6-8 lines.
**Notes:** Keep Phase 3 copy surface small before customization exists.

### Variation Order

| Option | Description | Selected |
|--------|-------------|----------|
| Deterministic rotation | Predictable, testable, and avoids adding randomness. | yes |
| Random choice with no immediate repeat | Feels less mechanical but needs RNG/test seams. | |
| Escalating copy levels | Prompts get progressively more dramatic during a quiet stretch. | |
| Other | Freeform variation behavior. | |

**User's choice:** Deterministic rotation.
**Notes:** Avoid immediate repeats without random selection.

### Copy Intensity

| Option | Description | Selected |
|--------|-------------|----------|
| Mild and workplace-safe | Funny enough to read, safe in recordings/pairing. | |
| Clearly silly drinking-game energy | More personality, but less meeting-safe. | yes |
| Configurable later, single line now | Phase 3 only needs the single "take a sip" style line. | |
| Other | Freeform intensity. | |

**User's choice:** Clearly silly drinking-game energy.
**Notes:** The copy should still stay low-pressure.

---

## Disable and Color Controls

### Disable Flag

| Option | Description | Selected |
|--------|-------------|----------|
| `--off` | Short, already named in Phase 3 success criteria. | yes |
| `--no-prompts` | Clearer behavior, but longer and not the roadmap wording. | |
| Support both aliases | Friendlier, but expands the public flag surface. | |
| Other | Freeform flag. | |

**User's choice:** `--off`.
**Notes:** Use the roadmap wording.

### `--off` Behavior

| Option | Description | Selected |
|--------|-------------|----------|
| Disable rendering only | Keep internal tracking available for tests/debug seams, but print no prompts. | yes |
| Disable all prompt-related runtime work | No renderer and no silence tick loop when `--off` is set. | |
| You decide | Use the simplest behavior that keeps tests clean. | |
| Other | Freeform behavior. | |

**User's choice:** Disable rendering only.
**Notes:** Silence tracking may still run internally, but must print no prompts.

### Color Controls

| Option | Description | Selected |
|--------|-------------|----------|
| `--no-color` plus `NO_COLOR` | Directly matches TERM-04 and common CLI convention. | yes |
| `--color auto|always|never` | More flexible, but a larger flag surface for Phase 3. | |
| `NO_COLOR` only | Minimal, but misses the roadmap's explicit CLI flag expectation. | |
| Other | Freeform color controls. | |

**User's choice:** `--no-color` plus `NO_COLOR`.
**Notes:** Phase 3 should not expand to a full color mode enum.

### Plain Rendering

| Option | Description | Selected |
|--------|-------------|----------|
| Prefix only | Example: `[drunkcodex] Take a sip.` Simple and robust. | |
| Symbols but no ANSI | Slightly more visual, still plain text. | yes |
| No distinction beyond the message | Plain prompt text only. | |
| Other | Freeform plain rendering style. | |

**User's choice:** Symbols but no ANSI.
**Notes:** Plain/no-color output should remain visually distinct without ANSI styling.

---

## the agent's Discretion

- Exact renderer write target, line-clearing mechanics, and module split.
- Exact built-in prompt wording, within the tone and size decisions above.

## Deferred Ideas

- Broader user-configurable prompt styles, prompt packs, custom prompt lists, and prompt files belong to Phase 4.
