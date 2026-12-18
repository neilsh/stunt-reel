# Models and the routing labels

Maps vendor models and starting effort levels to `model-tier:` ([`triage-labels.md`](../agents/triage-labels.md#model-roles)) and `model-context:wide`; routing policy is in [`harness.md`](../harness.md#policy-any-agent).
Verified 2026-11-28 against vendor docs and this host's T3 catalog; refresh on model changes or quarterly, mapping by vendor tier and usable context window, not version number.
A refresh that changes a tier's model lists marks, in its PR, each `harness.md` bullet whose evidence names a model as retain or retest, and a running trial whose builder changed restarts its count.

| Harness (effort knob) | `light` | `medium` | `heavy` | `wide` (usable window) |
| --- | --- | --- | --- | --- |
| Claude Code (`effort`) | `Haiku` (`medium`) | `Opus` (`medium`) | `Opus` (`high`) | `Opus` (1M) |
| Antigravity (`thought_level`) | `Gemini 4 Hydrogen` (`medium`) | `Orchestrator (Neon)` (fixed) | `Gemini 4 Neon` (`high`) | `Neon` (512K), `Hydrogen`, `Orchestrator (Neon)`; Claude `Sonnet`, `Opus` |
| [dsh](deepseek.md) (`reasoning_effort`) | `deepseek-flash` (`high`) | `deepseek-flash` (`high`), with a [detailed plan](../../.agents/skills/running-unattended/loop-and-bounds.md#a-detailed-plan-before-dsh) | — | `deepseek-flash` (1M) |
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
* **dsh:** Multi-provider harness configured here for `deepseek-official` / `deepseek-flash` (API also offers `deepseek-v4-pro`); `harness.md` gives dsh `light`, and `medium` with a detailed plan.
* **Codex:** `Terra` sits between `Luna` and `Sol` for writing, vision, and computer use; `Astra` (272K default) stays off `wide`, and `model_context_window` lives in `config.toml`.
  OpenAI recommends starting `Luna` at `high`.
* **OpenCode Go (Orca):** unattended runs use paid models only; `-free` variants are not used (they hit free limits on 2026-12-16).
  A cloud session runs them headless through [`opencode.md`](opencode.md).
  `opencode-go/muse-ember-1.1` suits basic implementation and orchestration, `opencode-go/deepseek-v4.1-flash` bugfixing, debugging, basic planning and long-horizon work, and `opencode-go/claude-haiku-5-5#high` is the default reviewer in those runs when the Claude Code `Opus` reviewer agent is unavailable; the model choices are soft guidance, not hard rules.
  Neither builder is documented a tier below `Haiku`, so a Haiku review of either is same-tier and marks no alternative `apply` ([`harness.md`](../harness.md#policy-any-agent)).

Sources: [Claude models](https://platform.claude.com/docs/en/models/overview) and [pricing](https://platform.claude.com/docs/en/about-claude/pricing), [Antigravity](https://antigravity.google/docs/models), [DeepSeek](https://api-docs.deepseek.com/quick_start/pricing), [Codex](https://learn.chatgpt.com/docs/models).
