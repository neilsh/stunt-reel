# Claude Projects

How the repository is worked from a Claude Project: a coordinator session in the project chat, and one thread session per piece of work.
Routing, review and the gate are the [harness policy](../harness.md#policy-any-agent); this page adds only what differs in a project.

## Roles

* **The coordinator** talks with the owner in the project chat, starts threads, and relays.
  It has no GitHub API access, so it delegates issue picking to a thread ("pick the top ready-for-agent issue").
  Before starting a thread for an issue or PR, it checks that the issue is still open and no merged PR already ships the work.
* **A thread** works one issue, or one owner request, end to end; an unattended run's [area thread](#concurrency) works its area's items one at a time.
  Different areas go on separate threads, so each thread's context stays small.
  A thread working an issue is titled `#<id> <goal>`, for example `#1608 Map the .SET event record fields`.

## Concurrency

Three or four Claude threads run at once when their `area:` labels are disjoint, plus more when the extra work runs on dsh or Haiku.
An unattended run gives each `area:` its own thread, an area thread: it works that area's queue items (open PRs first, then issues) one after another in priority order, and different areas run in parallel within this cap.
An issue with several `area:` labels waits until no other area thread holds any of them and runs on the first of its area threads to reach it (the others skip it), and one with no `area:` label runs on a thread of its own, alone.
dsh tasks may run in parallel with each other where their files do not overlap.

## Device threads

A thread that drives a session on the owner's device (a Remote Control session) restarts that session itself after 2 missed status checks in a row.
A detached run, one started in the background on the device, is left alone, since a silent status check does not show that it stopped.
Estimate a long device run's time and cost from its run ledger, not from one sample.

## Models

The [routing policy](../harness.md#policy-any-agent) applies, with these project defaults:

* `light` work goes to Ember through opencode (dsh where opencode is unavailable), or to a Haiku thread or subagent for lookups, sweeps, filing and mechanical edits.
* `medium` work goes to DeepSeek Flash through opencode (dsh where it is unavailable) when its issue holds a [detailed plan](../../.agents/skills/running-unattended/loop-and-bounds.md#a-detailed-plan-before-dsh) (an `## Implementer brief (dsh-ready)` comment is one), otherwise to `Opus` at `medium`.
* Plans are written by `Opus`, or by `Fable` when the owner names it.

## Pull requests

* The thread that opens a PR reviews it, fixes the findings, and merges it once CI is green and the review is clean, without waiting for the owner.
* Auto-merge is armed only after the reviewer's clean verdict; a docs-only PR merges as soon as CI is green.
* After its last merge a thread resolves itself (an area thread when its area's queue is empty), and sends the coordinator one message naming the next ready-for-agent issue in priority order (step 6 of [`pr-and-filing.md`](../../.agents/skills/running-unattended/pr-and-filing.md)).

## Talking with the owner

* Questions pending across threads, and plan-review issues, go out as one daily digest from the coordinator ([plan-review-clearance](../agents/plan-review-clearance.md#daily-digest)), each with a recommended answer.
* Render images are attached as PNGs in the thread, so the owner can annotate them, not only linked on GitHub.
* A choice between visual options comes with a short animation of each option and of the original.
* Before asking the owner to allow a host, a thread follows the whole download path, every host the tool fetches from, redirects and mirrors included, and asks for all of them in one request.
  The allowance applies to new threads only, so a running session keeps its old network policy.
* Facts a later thread needs go in the project's memory or, when they are repository facts, in the repository.
