# Judge a candidate against a baseline

With `--track`, the sweep and `mise run judge` apply the adoption rule to a candidate render and print a verdict.
The loop that produces a candidate is [`score-a-render-change.md`](score-a-render-change.md); what each step measures is [`research/parity/measurement/method.md`](../../research/parity/measurement/method.md) § 1.

The adoption rule ([`loop-rules.md`](../../.agents/skills/improving-render-parity/loop-rules.md#adoption-rule)) is applied by the sweep, from each variant's per-frame scores held in memory once every variant has finished; the join and the rule live in [`parity_judge.py`](../../python/stunt_reel/parity_judge.py).

```bash
mise run sweep -- --var DBG_X=0,1 --track heuristic --record work/<YYYY-MM>/<folder> --topic <words> \
    --target intro:3279-3301 [--target ctry:859-881 ...]
```

* **The baseline** is the variant of each `--var`'s first value (`DBG_X=0` here).
  It is listed in the table and, with `--track`, never wins.
* `--track evidence|heuristic` names the round's track; with it the winner line gives the verdict, and it needs `--record`.
  Without `--track` the sweep ranks by mean SSIM, as it always has, and gives no verdict, but still prints each variant's change against the baseline and the stderr lines below.
* `--target <film>:<lo>-<hi>` names an inclusive range of film ticks on one reference film, repeatable, and needs `--track`.
  Quote the flags in the journal entry before the sweep runs; the sweep echoes them as its first stdout line (`targets: --target intro:3279-3301`).
* Both flags refuse a `--films` subset, `--reuse` and a single variant, since they judge every reference film against a baseline; `--retime` is allowed.
  Before rendering, the sweep stops on a `--target` range holding no tick of the film's reference capture.
  After rendering, a range holding no tick the baseline scores gives `winner: no verdict (...)`, naming it.
* `--record <work folder>` writes the figures file described under **Figures** below, named by `--topic <words>`, which it needs.
* `--images <dir>` draws the pictures described under **Pictures** below; it needs `--topic` and `--target`, and `--crop x0,y0,x1,y1` crops every picture to that box, enlarged 3 times.
* `--keep-best` with `--track` keeps the top-ranked variant other than the baseline, the winner when one adopts; without `--track` it keeps the top-ranked variant.

**The table** adds, per variant against the baseline: `target dSSIM` and `target dIdx`, the pooled target mean in SSIM and in index agreement; `worst target`, the worst target frame's change in SSIM, which the 0.025 guard reads; `worst frame`, the worst change in SSIM over every scored frame of every film; and `down>0.005`, the count of frames down by more than 0.005.
The baseline's row shows `-`.
Variants that adopt rank first, then by `target dIdx` (with `--target`) and mean SSIM.

**The winner line** names the branch the winner adopts on, or why the best variant other than the baseline does not:

```
winner: DBG_X=1 adopts (heuristic target idx +0.0213, 18/24 frames up; films ok; worst target frame -0.0041 intro:3302)
winner: DBG_X=1 adopts (evidence, film means; target idx +0.0071 attribution; worst target frame +0.0012 intro:3290; 3 frames down >0.005, listed)
winner: none adopts (best DBG_X=1: target-frame guard ctry:871 -0.0639)
winner: no verdict (baseline film ctry failed)
```

The failing reason is the first guard or test the variant fails: `film <film> failed`, `lost ticks`, `target-frame guard`, `film-mean guard`, `no film rises` (evidence-backed), or the film-mean branch falling short followed by the target branch's first failed condition (heuristic).
On an adopting winner line, `thin evidence: 3 target frames` marks a verdict at the 3-frame minimum and `target branch not run` a heuristic round with fewer; a heuristic rejection with fewer says `target branch needs 3 scored target frames`.
The note on a lead under 0.002 over the next variant stays.

**Stderr** describes the winner, or the best variant other than the baseline when none adopts: one line lists every frame down by more than 0.005 (`ctry:871 -0.0639, ...`), one counts per film the frames outside the target that moved by more than 0.005 (the side effects), and one more flags each edge frame, the baseline's nearest scored tick before or after a range, when it fell by more than 0.010 in SSIM.
An edge frame is a report and never changes the verdict.

**Pictures.**
`--images <dir> --topic <words>` (normally `work/<YYYY-MM>/<folder>/images` and a few words such as `conifer edge`) draw, once the verdict is in, one PNG per chosen tick of the winner, or of the best variant when none adopts: the capture, the baseline and the winner, left to right, with a magenta divider, then under each render its overlay and index-mismatch map against the capture and a key ([`error-readout.md`](../../.agents/skills/improving-render-parity/error-readout.md) describes them), named `<film>-<tick>-<topic>.png` as [`work/README.md`](../../work/README.md#images) asks.
Only those ticks are re-rendered, with `--at-ticks`, as `mise run frame --var` does; stdout is unchanged and the paths go to stderr.
Without `--crop` a picture is the whole 320x200 frame.

* **Which ticks.**
  For each targeted film, up to 5 target frames: the lowest change in whole-frame SSIM first, then the rest in descending change, each at least 50 ticks from every tick already chosen; if fewer than 5 are chosen, the spacing falls to 25 and the list is gone down again, so a film may get fewer than 5.
  Outside that cap, each film whose worst frame fell by more than 0.005 gets one picture of that frame, `<film>-<tick>-<topic>-guard.png` (not drawn twice when it is already a pick).
* **Refusals.**
  The sweep stops before rendering when `--images` lacks `--topic` or `--target`, when `--crop` lacks `--images` or is not a box on the 320x200 screen, when `--images` is not a directory, or when it already holds a picture of that topic (`<film>-<tick>-<topic>.png`, with or without `-guard`), since a picture is never replaced: name another `--topic`.
  A sweep that gives no verdict draws nothing and says so on stderr.
* **Citing.**
  Commit the pictures with the journal entry, which cites each one and names the commit each render panel came from; a round that is not adopted commits its pictures too.
  [`NOTICE.md`](../../NOTICE.md#illustrative-comparison-images-and-videos) sets the limits.

**Figures.**
`--record <work folder> --topic <words>` writes, once the verdict is in, `<work folder>/sweeps/<topic>.toml`, the topic slugged as in a picture's name ([`parity_figures.py`](../../python/stunt_reel/parity_figures.py) has the layout).
It holds, per variant, each film's headline SSIM and IoU and, per frame, the `film_tick`, SSIM, index agreement and `scored` the judge reads from `report.json`; then the `--track` and `--target` flags, the baseline, the bounds the adoption rule applied, and the winner line as printed, without `--keep-best`'s `; kept` note.
Its path goes to stderr.

* **Who needs it.**
  `--track` refuses to run without `--record`: a verdict's figures are committed with its journal entry.
  An untracked, exploratory sweep may record too, and need not.
* **Refusals.**
  Before rendering, the sweep refuses `--record` without `--topic` or with `--reuse`, `--topic` with neither `--record` nor `--images`, a directory that is not a work folder, a work folder whose README has an `outcome` (it is frozen), and a figures file of that topic that exists, since a figures file is never replaced: name another `--topic`.
* **Citing.**
  Commit the file with the journal entry, which links it, beside the round's pictures.
  Scores are this project's own measurements ([`NOTICE.md`](../../NOTICE.md#scores-and-metrics)).

**Rechecking a verdict.**
`mise run judge -- --recheck <work folder>/sweeps/<topic>.toml` reads that file and nothing else.
It judges the variants again by the bounds the file records and prints what the sweep printed: the targets line, the table and the winner line on stdout, the listed frames on stderr.
It exits 1, naming the recorded line, when its winner line differs from the recorded one, and 2 on a file it cannot read.
When today's bounds in [`parity_judge.py`](../../python/stunt_reel/parity_judge.py) would give another verdict (another winner, or none), it adds a note on stderr naming each changed bound and today's winner line, and still exits 0, so a frozen record stays reproducible.
A reviewer recomputing a quoted sweep verdict ([`AGENTS.md`](../../AGENTS.md#committing) § 3, Committing, rule 5) runs it and compares its output with what the diff quotes.

**Two existing report trees.**
`mise run judge -- <baseline report dir> <candidate report dir> [--target ...] [--track ...]` prints the same table and winner line for two `stuntreel parity` runs, the rows labelled `run=baseline` and `run=candidate`.
A report dir holds each film's report as `<film>_report/report.json` (a sweep variant kept by `--keep-best`), `<film>_current/report.json` (`build/parity/report`) or `<film>/report.json`; a film without one counts as failed on that side.
On stderr it also prints, per film, both reports' `mean_index_agreement_scored` and the counts of frames where the candidate's `index_agreement` is better, equal or worse than the baseline's, pairing frames by `ordinal` over those scored in both reports (every frame when a report predates fade scoring).
These counts are information for a tie fix, whose SSIM may hide a few moved pixels; the verdict and `--recheck` ignore them.
It then prints one line per film with the candidate's change in each class's `mean_loss_by_class_scored` from the baseline's and, in parentheses, from the class losses pinned in `[<film>.loss]` of `research/parity/expected/<class>.toml` for the renderer class of the candidate's adapter.
A class moving less than 0.00005 on both comparisons is left out; a report or pin with no class losses, or one naming other classes than the rest, gets a line saying so.
This shows where an adoption moved the loss when the film mean nets out, and it is information too.
To judge two commits, copy `build/parity/report` aside after `mise run parity` on the first, then run it on the second.
