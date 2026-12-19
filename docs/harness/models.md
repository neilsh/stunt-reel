# Models and the routing labels

Maps vendor models and starting effort levels to `model-tier:` ([`triage-labels.md`](../agents/triage-labels.md#model-roles)) and `model-context:wide`; routing policy is in [`harness.md`](../harness.md#policy-any-agent).
Verified 2026-11-28 against vendor docs and this host's T3 catalog (the opencode row on 2026-12-18 against the OpenCode Go model list and live runs); refresh on model changes or quarterly, mapping by vendor tier and usable context window, not version number.
A refresh that changes a tier's model lists marks, in its PR, each `harness.md` bullet or § Notes trial whose evidence names a model as retain or retest, and a running trial whose builder changed restarts its count.

| Harness (effort knob) | `light` | `medium` | `heavy` | `wide` (usable window) |
| --- | --- | --- | --- | --- |
| Claude Code (`effort`) | `Haiku` (`medium`) | `Opus` (`medium`) | `Opus` (`high`) | `Opus` (1M) |
| Antigravity (`thought_level`) | `Gemini 4 Hydrogen` (`medium`) | `Orchestrator (Neon)` (fixed) | `Gemini 4 Neon` (`high`) | `Neon` (512K), `Hydrogen`, `Orchestrator (Neon)`; Claude `Sonnet`, `Opus` |
| [opencode](opencode.md) (`-m <model>#<variant>`) | `opencode-go/muse-ember-1.1` (`medium`) | `opencode-go/deepseek-v4.1-flash` (`high`), with a [detailed plan](../../.agents/skills/running-unattended/loop-and-bounds.md#a-detailed-plan-before-dsh) | — | `opencode-go/deepseek-v4.1-flash` (1M), `opencode-go/muse-ember-1.1` (1M) |
| [dsh](deepseek.md) (`reasoning_effort`), fallback | `deepseek-flash` (`high`) | `deepseek-flash` (`high`), with a [detailed plan](../../.agents/skills/running-unattended/loop-and-bounds.md#a-detailed-plan-before-dsh) | — | `deepseek-flash` (1M) |
| Codex (`reasoningEffort`) | `Luna` (`high`) | `Sol` (`medium`) | `Astra` (`high`) | `Sol` (500K; 1M via `model_context_window`) |

API windows are upper bounds; harnesses may cap or auto-compact earlier.
Parenthesised efforts are starting points: drop to `low` for purely mechanical edits, and step up for stuck diagnosis (`medium` → `high`; `high` → `xhigh` on Claude, Codex and Antigravity Gemini, `max` on dsh, capped at `high` on Antigravity's Claude models).
T3's defaults differ (`Sonnet` `high`, `Opus` `medium`, `Luna` `medium`, `Sol` and `Astra` `low`), so pass the effort explicitly, except to a fixed budget.

## Notes

* **Claude Code:** `medium` and `heavy` are both `Opus`, told apart by effort; `Fable`, above `Opus`, is unrouted, and `Sonnet` has no tier: its one route is the parity error readout's tie-break ([`error-readout.md`](../../.agents/skills/improving-render-parity/error-readout.md) step 5).
  Per million input/output tokens: `Haiku` $0.10/$0.50, `Sonnet` $2/$10, `Opus` $4/$20, `Fable` $8/$40.
  `Haiku` alone pays five times that once a request's prompt passes 100K tokens, cache reads and writes included, so despite its 1M window it stays off `wide` and stops near 100K.
* **Antigravity:** The Orchestrator pairs a planner (`Gemini 4 Neon` in the default `Orchestrator (Neon)`; or `Gemini 4 Carbon`, Claude `Opus`, or `Gemini 4 Argon`, marked leaving soon) with an executor (`Hydrogen` by default, or Claude `Sonnet`).
  Antigravity documents a fixed reasoning budget for it in its CLI; T3 still lists `thought_level` for it, untested.
  `heavy` takes standalone `Neon`, so its work is not executed by `Hydrogen` and its effort can be set; `Carbon` (paid plans) and `Orchestrator (Carbon)` are unrouted.
  Gemini 4 API context is 1M; Antigravity documents 512K for `Neon` and publishes no caps for `Hydrogen` or its Claude `Sonnet`/`Opus` subset (no `Haiku`/`Fable`).
* **opencode:** the preferred route for both OpenCode Go builders (Neil, 2026-12-18): Ember for `light`, DeepSeek Flash wherever dsh's `deepseek-flash` was routed.
  `opencode-go/deepseek-v4.1-flash` is served as DeepSeek V4.1 Flash 1214 (canonical `deepseek/deepseek-v4.1-flash-1214`, per `opencode.ai/inference/go/openai/v1/models` on 2026-12-18); `opencode-go/deepseek-ai/deepseek-v4.1-flash-1214` and `opencode-go/muse/ember-1.1` are not model ids there.
  The pinned opencode 2.6.3 catalogue lists Ember 1.1, and `-m opencode-go/muse-ember-1.1#medium` ran a turn on 2026-12-18; Ember is $0.07/$0.35 and Flash $0.15/$0.60 per million input/output tokens, doubled for Flash on weekdays 01:00-04:00 and 06:00-10:00 UTC.
* **dsh:** the fallback where opencode is unavailable: multi-provider harness configured here for `deepseek-official` / `deepseek-flash` (API also offers `deepseek-v4-pro`); `harness.md` gives it `light`, and `medium` with a detailed plan, only when opencode is unavailable.
* **Codex:** `Terra` sits between `Luna` and `Sol` for writing, vision, and computer use; `Astra` (272K default) stays off `wide`, and `model_context_window` lives in `config.toml`.
  OpenAI recommends starting `Luna` at `high`.
* **OpenCode Go (Orca):** unattended runs use paid models only; `-free` variants are not used (they hit free limits on 2026-12-16).
  A cloud session runs them headless through [`opencode.md`](opencode.md).
  `opencode-go/muse-ember-1.1` suits basic implementation and orchestration, `opencode-go/deepseek-v4.1-flash` bugfixing, debugging, basic planning and long-horizon work, and `opencode-go/claude-haiku-5-5#high` is the default reviewer in those runs when the Claude Code `Opus` reviewer agent is unavailable; the model choices are soft guidance, not hard rules.
  Neither builder is documented a tier below `Haiku`, so a Haiku review of either is same-tier and marks no alternative `apply` ([`review.md`](review.md#a-higher-tier-first-review-also-improves-the-code)).
  A 2026-12-19 trial backs the generator routes in [the recipe how-to](../howto/write-a-stunt-gen-recipe.md#delegate-the-code) and [`opencode.md`](opencode.md#delegating): from a piece table, Ember, Flash and an Opus subagent each rebuilt three merged `building` kinds with meshes identical to the merged code at 12 test sites (triangle counts, colours and corners to 0.001); on a pre-review commit with three clippy failures, Ember and Flash each turned the gate green with the branch's own lint fixes (one rewritten equivalently) and the stale link its review found later; Ember's cold-cache session, with its re-runs, took 28 minutes.
  As a blind-sheet grader, on 39 rows against a fresh Opus, Ember flagged 21 of the 31 rows Opus graded `ok`, so opencode's `light` model never grades sheets; Flash caught all 8 rows Opus flagged and over-flagged 6, mostly `too-close`, in 12 minutes.
  In #2802 Ember passed the clippy runs its brief listed and left a `stunt-core` lint, and its and Flash's builds drew pixel-identical sheets.

Sources: [Claude models](https://platform.claude.com/docs/en/models/overview) and [pricing](https://platform.claude.com/docs/en/about-claude/pricing), [Antigravity](https://antigravity.google/docs/models), [DeepSeek](https://api-docs.deepseek.com/quick_start/pricing), [Codex](https://learn.chatgpt.com/docs/models).
