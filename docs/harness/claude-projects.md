# Claude Projects

How the repository is worked from a Claude Project: a coordinator session in the project chat, and one thread session per piece of work.
Routing, review and the gate are the [harness policy](../harness.md#policy-any-agent); this page adds only what differs in a project.

## Roles

* **The coordinator** talks with the owner in the project chat, starts threads, and relays.
  It has no GitHub API access, so it delegates issue picking to a thread ("pick the top ready-for-agent issue").
  Before starting a thread for an issue or PR, it checks that the issue is still open and no merged PR already ships the work.
* **A thread** works one issue, or one owner request, end to end, and never a queue: the next issue goes to a fresh thread, so each thread's context stays small.
  Six long-lived queue and planning threads reported about three quarters of the usage of the 21 threads the 2026-12-23 retro read.
  An issue whose plan needs several PRs may stay on one thread; past about 150k tokens of context, the thread finishes the PR in hand and hands the rest to a fresh one.
  A thread working an issue is titled `#<id> <goal>`, for example `#1608 Map the .SET event record fields`.

## Concurrency

Three or four Claude threads run at once when their `area:` labels are disjoint, plus more when the extra work runs on dsh or Haiku.
An unattended run starts a fresh thread for each item (open PRs first, then issues, in priority order) within this cap, each beside threads whose areas it does not share.
An issue with several `area:` labels waits until no running thread holds any of them, and one with no `area:` label runs alone.
When the owner asks for more threads than the cap, that request wins.
dsh tasks may run in parallel with each other where their files do not overlap.

## Planning threads

An hourly check on Sonnet looks for issues that need a plan or a plan review and for issues whose blockers have closed, writes no plan itself, and stays quiet when it finds nothing.
It names the issues to the coordinator, which starts a fresh `Opus` thread for each batch of up to about five related issues; that thread writes and reviews the plans, reports the issues that are ready, and resolves.

## Device threads

Work that needs the RTX 4070 waits as open issues labelled `env:local-only` and `status:ready-for-agent`, each with a comment giving the exact commands and the pass bars.
One thread runs everything on that list in one session while the laptop is online, one GPU timing at a time, instead of one session per issue.
The coordinator asks the owner to keep the laptop awake only while the list has entries.

A thread that drives a session on the owner's device (a Remote Control session) restarts that session itself after 2 missed status checks in a row.
A detached run, one started in the background on the device, is left alone, since a silent status check does not show that it stopped.
Estimate a long device run's time and cost from its run ledger, not from one sample.

## Waiting on a machine

A background run stops soon after its thread's turn ends, and a cloud container can restart under it.
A thread therefore stays in its turn while an opencode run is going, and resumes a run that died with `-s <sessionID>` ([opencode headless](opencode.md#running-a-turn)).
Before any wait on a run, CI or the owner's laptop, a thread also schedules a self-check 30 minutes out (`send_later`), and schedules the next one at each check until the wait ends (Neil, 2026-12-25).
This backs up PR events: on 2026-12-25 the CI-finished notice for PR 3629 never arrived.

## Models

The [routing policy](../harness.md#policy-any-agent) applies, with these project defaults:

* `light` work goes to Ember through opencode (dsh where opencode is unavailable), or to a Haiku thread or subagent for lookups, sweeps, filing and mechanical edits.
* `medium` work goes to DeepSeek Flash through opencode (dsh where it is unavailable) when its issue holds a [detailed plan](../../.agents/skills/running-unattended/loop-and-bounds.md#a-detailed-plan-before-dsh) (an `## Implementer brief (dsh-ready)` comment is one), otherwise to `Sonnet` at `medium`.
* Plans are written by `Opus`, or by `Fable` when the owner names it.

## Pull requests

* The thread that opens a PR reviews it, fixes the findings, and merges it once CI is green and the review is clean, without waiting for the owner.
* Auto-merge is armed only after the reviewer's clean verdict; a docs-only PR merges as soon as CI is green.
* Which ADR edits wait for the owner is in step 5 of [`pr-and-filing.md`](../../.agents/skills/running-unattended/pr-and-filing.md).
* After its last merge a thread resolves itself, and sends the coordinator one message naming the next ready-for-agent issue in priority order (step 6 of [`pr-and-filing.md`](../../.agents/skills/running-unattended/pr-and-filing.md)).

## Talking with the owner

* Questions pending across threads, and plan-review issues, go out as one daily digest from the coordinator ([plan-review-clearance](../agents/plan-review-clearance.md#daily-digest)), each with a recommended answer.
* A PR that needs the owner's approval of what it looks like gets at most one final card before it merges, after any sample card, posted once grading and review fixes are done, and that card lists the visible changes and every grader or critique doubt first (Neil, 2026-12-25).
  An approved row whose drawing changes after that card is still shown to the owner again ([three sample rows](../open-models/README.md#three-sample-rows-first)).
* Render images are attached as PNGs in the thread, so the owner can annotate them, not only linked on GitHub.
* A choice between visual options comes with a short animation of each option and of the original.
* Before asking the owner to choose between looks, a fresh `Opus` subagent critiques what the owner will see, and the thread fixes what it finds, or says why not, before posting the question.
  It also checks that the options are compared on equal terms: the same views and settings apart from what is being chosen.
  A new family's sample gets the same critique ([three sample rows](../open-models/README.md#three-sample-rows-first)).
* Before asking the owner to allow a host, a thread follows the whole download path, every host the tool fetches from, redirects and mirrors included, and asks for all of them in one request.
  The allowance applies to new threads only, so a running session keeps its old network policy.
* Facts a later thread needs go in the project's memory or, when they are repository facts, in the repository.
