# Evidence for a rendering PR

Part of the [`improving-render-parity`](SKILL.md) skill.

A PR that changes rendered output — anything that moves a pixel `stuntreel` draws, from `crates/stunt-render/`, the SOD VM, the world builder, the palette or the timeline — shows it: one picture per film it moves, the capture beside the render before and after, in the PR body's **Evidence** section with that film's `mise run parity` line before and after.
Every comparison you post in a thread or attach to a PR (sheet, film-frame pair or video) puts the original game on the left and ours on the right, each labelled, one you compose by hand included.
`mise run parity --compare`'s own sheets keep that order (capture, before, after) but carry no labels yet.
An open-model PR also posts the `mise run open-compare` sheets of the groups it changes in its project thread ([how-to](../../../docs/howto/render-quick-stills.md#open-model-comparison-for-a-pr)); `mise run open-model-stills` stays a quick look at five fixed ticks.
Before its review, an open-model PR's implementer also has a fresh blind grader judge the changed rows on blind sheets (the final round by Opus, #2739) and writes the `## Blind grades` section ([how-to](../../../docs/howto/blind-grade-open-models.md); a new family's three-row sample takes one cheaper grade and then a fresh Opus critique before Neil sees it, § Three sample rows first).
An open-model PR whose models change the load also carries the `mise run open-model-budget -- --wasm` table in its body ([budget](../../../docs/open-models/budget.md)).

```
- [ ] 1. Pick the ticks where the change shows most (the frames the parity score moved, or the ones the PR is about); CTRY and INTRO at least, plus any batch film the PR targets
- [ ] 2. Add --crop x0,y0,x1,y1 --scale 3 to every frame run below when the whole frame hides the change
- [ ] 3. Render before and after, and copy the PNGs from build/scratch/frame/<film>/ (the next run replaces them):
       behind a DBG_* switch, one picture holds both: mise run frame -- --film <film> --ticks <t,t> --var DBG_X=0,1, copied to build/scratch/pr/; render every film's pictures this way while the switch still exists, and remove it only after step 4
       otherwise two pictures: mise run frame on the base commit (git switch --detach <base>) copied to build/scratch/pr/before/, then on the PR head copied to build/scratch/pr/after/
- [ ] 4. Score before and after on the same films: behind a DBG_* switch, mise run sweep -- --var DBG_X=0,1 prints both in one table; otherwise mise run parity on the base commit and on the PR head, keeping each [parity] line
- [ ] 5. Write the body to build/scratch/pr/body.md: under ## Evidence, each film's two scores from step 4, then its pictures, referenced by path relative to that file:
       DBG: ![INTRO tick 48: capture, before, after](./intro_48.png)
       otherwise: ![INTRO tick 48 before](./before/intro_48.png) ![INTRO tick 48 after](./after/intro_48.png)
- [ ] 6. gh pr create (or gh pr edit <n>) --body-file build/scratch/pr/body.md, then one --attach per picture the body references:
       DBG: --attach build/scratch/pr/intro_48.png
       otherwise: --attach build/scratch/pr/before/intro_48.png --attach build/scratch/pr/after/intro_48.png
       cloud session, which has no --attach: commit each picture as work/<YYYY-MM>/<issue>_<slug>/images/<film>-<tick>-<topic>.png (mise run work -- new <slug> --issue <n> makes the folder when the issue has none), cite it from a journal entry there, open or edit the PR through the REST routes in working-in-an-environment/cloud.md, and link each picture in the body at its commit: https://github.com/<owner>/<repo>/blob/<commit>/<path>?raw=true; then read back the body the write returns, and make each picture the proxy rewrote into inline code a plain link (working-in-an-environment/cloud.md § GitHub: REST only)
- [ ] 7. A non-zero exit that still printed the PR URL means the PR exists but some uploads failed: re-run as gh pr edit <n> with the same --body-file and --attach flags until it exits 0 (no URL printed means nothing was created). Then confirm gh pr view <n> --json body --jq .body holds no ](./ reference
```

A targeted round, one that quoted `--target` flags and ran `mise run sweep --images`, already has its pictures: capture, baseline and winner side by side, committed in its work folder's `images/` with the journal entry that cites them.
Its PR attaches those pictures under **Evidence** in place of step 3's renders: skip step 3 (the sweep chose the ticks and drew them), take step 4's scores from the sweep's table and winner line (its figures file, committed beside the pictures, lets a reviewer recheck them), and in steps 5 and 6 reference and `--attach` each committed file (its path relative to the body file) instead of a copy.
The sweep pictures the targeted films and each film whose worst frame fell by more than 0.005; a film the change moves that it did not picture still gets step 3's render.
A change with no target frames keeps the steps above.

`gh` uploads each `--attach` file and rewrites the body's reference to its hosted URL, so this step commits nothing; attached pictures and clips follow the limits of [`NOTICE.md`](../../../NOTICE.md#illustrative-comparison-images-and-videos) (a still is a single screen or a crop of one, never a run of frames; a composite clip holds at most 10 s of captured footage per clip; a video of our render alone has no length limit; a committed clip is at most 5 MB).
A video you commit or attach is silent: export it with `stuntreel --video FILE --no-sound`, since a film's sounds are the game's.
A change meant to leave every pixel alone shows that instead: the `mise run parity` lines before and after, identical.
Where the session has no data root, the PR says so under **Evidence** and the reviewer renders the picture.
**Evidence** names the commit each run used; when the PR head moves after a run, it says what changed since.
