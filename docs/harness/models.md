# Models and the routing labels

Maps vendor models and starting effort levels to `model-tier:` ([`triage-labels.md`](../agents/triage-labels.md#model-roles)) and `model-context:wide`; routing policy is in [`harness.md`](../harness.md#policy-any-agent).
Verified 2026-12-30 against vendor docs, this host's T3 caches (`~/.t3/caches/*.json`), `~/.codex/models_cache.json` (`0.180.0`), and local `opencode v2.7.0 models`; refresh on model changes or quarterly, mapping by vendor tier and usable context window, not version number.
A refresh that changes a tier's model lists marks, in its PR, each `harness.md` bullet or § Notes trial whose evidence names a model as retain or retest, and a running trial whose builder changed restarts its count.

| Harness (effort knob) | `light` | `medium` | `heavy` | `wide` (usable window) |
| --- | --- | --- | --- | --- |
| Claude Code (`effort`) | `Haiku` (`claude-haiku-5-5`, `medium`) | `Sonnet` (`claude-sonnet-5-6`, `medium`) | `Opus` (`claude-opus-5-6`, `high`) | `Sonnet` (1M), `Opus` (1M) |
| Antigravity (`thought_level`) | `Gemini Helium` (`gemini-helium`, `medium`) | `Gemini Helium` (`gemini-helium`, `high`) | `Gemini 4 Neon` (`gemini-4-neon`, `medium`) | `Neon` (512K), `Helium` (1M API), `Hydrogen`; Claude `Sonnet`, `Opus` (5.5) |
| [opencode](opencode.md) (CLI `-m <model>#<variant>`; T3 `variant`) | `opencode-go/muse-ember-1.1` (`medium`); `opencode-go/subq-savant-1.5` (`high`, untested) | `opencode-go/deepseek-v4.1-flash` (`high`), with a [detailed plan](../../.agents/skills/running-unattended/loop-and-bounds.md#a-detailed-plan-before-dsh) | — | `opencode-go/subq-savant-1.5` (4M, untested), `opencode-go/deepseek-v4.1-flash` (1M), `opencode-go/muse-ember-1.1` (1M) |
| [dsh](deepseek.md) (`reasoning_effort`), fallback | `deepseek-flash` (`high`) | `deepseek-flash` (`high`), with a [detailed plan](../../.agents/skills/running-unattended/loop-and-bounds.md#a-detailed-plan-before-dsh) | — | `deepseek-flash` (1M) |
| Codex (`reasoningEffort`) | `Luna` (`gpt-6-luna`, `high`) | `Sol` (`gpt-6.2-sol`, `medium`) | `Astra` (`gpt-6.3-astra`, `high`) | `Sol` (500K; 872K via `model_context_window` in `0.180.0`) |

API windows are upper bounds; harnesses may cap or auto-compact earlier.
Parenthesised efforts are starting points: drop to `low` for purely mechanical edits, and step up for stuck diagnosis (`medium` → `high`; `high` → `xhigh` on Claude, Codex and Antigravity Gemini, `max` on dsh, Codex and opencode `Ember`/`Flash`/`SubQ Savant`, capped at `high` on Antigravity's Claude models).
Codex `0.180.0` also exposes `ultra` (multi-agent mode on `Astra`/`Sol`/`Terra`) and `persistent` (`gpt-6.3-astra` only); Claude Code's T3 cache (`2.1.358`) exposes `max`, `ultrathink` and `ultracode`.

## Host dispatch (Orca and T3)

* **T3 Code** ([`t3.md`](../../.agents/skills/running-unattended/t3.md)): call `orchestrator_capabilities`, then pass `target:{providerInstanceId, model, options}` using the slugs above and each provider's option key (`effort`, `thought_level`, `variant`, `reasoning_effort`, `reasoningEffort`).
  T3 defaults differ from starting efforts (`Luna` `medium`; `Sol`, `Terra` and `Astra` `low`; `dsh-acp-interactive.json` v2.0.2 defaults to `deepseek-v4-pro`, not `deepseek-flash`; `claudeAgent.json` v2.1.358 omits `currentValue`/`None` while setting `options[*].isDefault` to `medium` on `claude-opus-5-6`, `claude-sonnet-5-6`, `claude-haiku-5-5` and `claude-fable-5-2`, and `high` on `claude-sonnet-5-5`, with `auth.status: unauthenticated` on this host), so pass the model and effort explicitly.
* **Orca** ([`coordinator.md`](../../.agents/skills/running-unattended/coordinator.md#orca-orchestration-flags)): pass `--agent <agent>` and `--model <id>` as two separate flags to `orca orchestration worker-start`; Orca's per-agent effort defaults are not recorded here, so pass effort explicitly where the agent exposes one.
  For headless opencode CLI runs, append `#<variant>` to `-m` ([`opencode.md`](opencode.md#running-a-turn)).

## Notes

* **Claude Code:** `Sonnet 5.6` (`medium`, 1M window) takes the `medium` tier (including Haiku-redo escalation and the `light`+`wide` >100K fallback); `Opus 5.6` stays `heavy` (`high`), while the default [reviewer agent](../../.claude/agents/reviewer.md) and the `heavy`-at-`medium` trial remain on `Opus` at `medium` ([`harness.md`](../harness.md#policy-any-agent)).
  For higher-tier review marks, `Opus` at `medium` (the `reviewer` agent) is documented above `light` (`Haiku`, `Ember`, `SubQ Savant 1.5`, `dsh` `light`) and `medium` (`Sonnet`, `DeepSeek Flash`, `dsh` `medium`) builders; a `heavy` reviewer runs `Opus` at `high`.
  `Fable 5.2`, above `Opus`, is unrouted; the parity error readout is graded by `opencode-go/deepseek-v4.1-flash#high` ([`error-readout.md`](../../.agents/skills/improving-render-parity/error-readout.md)), and `Sonnet` remains banned from blind sheets (#2509, #2739).
  Per million input/output tokens: `Haiku` $0.10/$0.50, `Sonnet` $2/$10, `Opus` $4/$20, `Fable` $8/$40.
  `Haiku` alone pays five times that once a request's prompt passes 100K tokens, cache reads and writes included, so despite its 1M window it stays off `wide` and stops near 100K.
* **Antigravity:** `Gemini Helium` (`gemini-helium`, released 2026-12-18; omits `4` in its slug and display name) replaces `Gemini 4 Hydrogen` for `light` (`medium` effort) and takes `medium` (`high` effort); `Gemini 4 Neon` (`medium` effort) takes `heavy`.
  `Orchestrator (Neon)`, `Orchestrator (Carbon)` and `Gemini 4 Carbon` (`thought_level`: `low`/`medium`/`high` only, no `xhigh`) are unrouted.
  `Orchestrator` pairs a planner (`Neon` or `Carbon`, Claude `Opus`) with a fast executor (`Hydrogen` or `Helium`, or Claude `Sonnet`) under a fixed reasoning budget in Antigravity's docs; T3 still lists `thought_level` for it, untested.
  `gemini-4-argon` is no longer present in `antigravity.json` v1.6.7.
  Helium, Neon and Carbon each have a 1M unified API context window; Antigravity documents 512K for `Neon` and publishes no caps for `Helium`, `Hydrogen` or its Claude subset.
  Antigravity's Claude subset in `antigravity.json` v1.6.7 is still `claude-sonnet-5-5` and `claude-opus-5-5` (default `medium`, capped at `high`; no `Haiku`/`Fable`), one minor version behind Claude Code's `5.6`.
* **opencode:** the preferred route for OpenCode Go builders (Neil, 2026-12-18): `Ember` (`opencode-go/muse-ember-1.1`) stays default `light`, `SubQ Savant 1.5` (`opencode-go/subq-savant-1.5`, `#high`, **untested**) joins it for `light`+`wide`, and `DeepSeek Flash` (`opencode-go/deepseek-v4.1-flash`, `default=True` in T3) takes `medium` wherever dsh's `deepseek-flash` was routed.
  In `opencode v2.7.0`, `deepseek-v4.1-flash` offers variants `low`/`high`/`max` (no `medium`), `muse-ember-1.1` offers `minimal`/`low`/`medium`/`high`/`xhigh`/`max`, and `subq-savant-1.5` offers `low`/`high`/`max` (no `medium`).
  `opencode-go/deepseek-v4.1-flash` is served as DeepSeek V4.1 Flash 1214 (canonical `deepseek/deepseek-v4.1-flash-1214`, per `opencode.ai/inference/go/openai/v1/models` on 2026-12-18); `opencode-go/deepseek-ai/deepseek-v4.1-flash-1214` and `opencode-go/muse/ember-1.1` are not model ids there.
  Ember is $0.07/$0.35 and Flash $0.15/$0.60 per million input/output tokens, doubled for Flash on weekdays 01:00-04:00 and 06:00-10:00 UTC; SubQ Savant 1.5 lists a 4M-token context window at ~$0.10/$0.50 base ($0.01 cached input) with 30-day retention and no training on prompts.
  Other `opencode-go/*` models present in `v2.7.0` (e.g. `gpt-6-luna`, `glm-5.4`, `kimi-k3.1-pro`, `kimi-k3.2-flash`, `minimax-m4`, `qwen4-max`, `subq-savant-1.4`; 24 `opencode-go/*` entries total, with `qwen3.8-max` marked legacy) are untested and unrouted.
* **dsh:** the fallback where opencode is unavailable: multi-provider harness configured here for `deepseek-official` / `deepseek-flash` (API also offers `deepseek-v4-pro`, $0.66/$1.98 off-peak, $1.32/$3.96 peak, no vision); `harness.md` gives it `light`, and `medium` with a detailed plan, only when opencode is unavailable.
  Because T3's `dsh-acp-interactive.json` (v2.0.2) sets `deepseek-v4-pro` as default, pass `deepseek-flash` explicitly.
* **Codex:** `Terra` (`gpt-6.1-terra`, 500K default window) sits between `Luna` and `Sol` for writing, vision, and computer use; `Astra` (`gpt-6.3-astra`, 272K default) and `Luna` (`gpt-6-luna`, 272K default) stay off `wide`, while `Sol` (`gpt-6.2-sol`) and `Terra` default to 500K.
  `models_cache.json` (`0.180.0`) caps `max_context_window` at 872K (95% effective) via `model_context_window` in `config.toml` (vs 1.05M API).
  OpenAI recommends starting `Luna` at `high`.
* **OpenCode Go (Orca and T3):** unattended runs use paid models only; `-free` variants are not used (they hit free limits on 2026-12-16).
  A cloud session runs them headless through [`opencode.md`](opencode.md).
  `opencode-go/muse-ember-1.1` suits basic implementation and orchestration, `opencode-go/subq-savant-1.5` is an untested `light`+`wide` option (4M window), `opencode-go/deepseek-v4.1-flash` suits bugfixing, debugging, basic planning and long-horizon work, and `opencode-go/deepseek-v4.1-flash#high` is the default fallback reviewer when the Claude Code `Opus` reviewer agent is unavailable (`opencode-go/claude-haiku-5-5` is absent from both T3's `opencode.json` v2.7.0 cache and local `opencode v2.7.0 models`); the model choices are soft guidance, not hard rules.
  `deepseek-v4.1-flash` is documented a tier above `light` opencode builders (`Ember` and `SubQ Savant 1.5`), so its review of a `light` opencode PR may mark alternatives `apply`; its review of another `Flash` PR is same-tier and marks no alternative `apply` ([`review.md`](review.md#a-higher-tier-first-review-also-improves-the-code)).
  `SubQ Savant 1.5` stays off blind sheets until trialed (like `Ember`).
  A 2026-12-19 trial (**retain** for `Ember` and `Flash`; `SubQ Savant 1.5` is untested) backs the generator routes in [the recipe how-to](../howto/write-a-stunt-gen-recipe.md#delegate-the-code) and [`opencode.md`](opencode.md#delegating): from a piece table, Ember, Flash and an Opus subagent each rebuilt three merged `building` kinds with meshes identical to the merged code at 12 test sites (triangle counts, colours and corners to 0.001); on a pre-review commit with three clippy failures, Ember and Flash each turned the gate green with the branch's own lint fixes (one rewritten equivalently) and the stale link its review found later; Ember's cold-cache session, with its re-runs, took 28 minutes.
  As a blind-sheet grader (**retain**), on 39 rows against a fresh Opus, Ember flagged 21 of the 31 rows Opus graded `ok`, so opencode's `light` model never grades sheets; Flash caught all 8 rows Opus flagged and over-flagged 6, mostly `too-close`, in 12 minutes.
  In #2802 (**retain**) Ember passed the clippy runs its brief listed and left a `stunt-core` lint, and its and Flash's builds drew pixel-identical sheets.

Sources: [Claude models](https://platform.claude.com/docs/en/models/overview) and [pricing](https://platform.claude.com/docs/en/about-claude/pricing), [Antigravity](https://antigravity.google/docs/models), [DeepSeek](https://api-docs.deepseek.com/quick_start/pricing), [Codex](https://learn.chatgpt.com/docs/models), [SubQ Savant 1.5](https://subq.ai/).
