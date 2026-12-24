## 2026-12-24: straight-down shots beside the captures

- **Question**: why are some community shots drawn turned, and does taking the up vector from `ViewCamera::view_matrix` fix it without moving the reference films.
- **Method**: `mise run batch-parity -- --stages render,score --rerun render --software-only` on the named films, on `main` (`379710b`, community baseline figures) and with the fix at `cc1426c`; `mise run parity -- --software-only` on the seven reference films; cloud lavapipe.
- **Result**: mean SSIM `twars2-a` 0.663 to 0.850, `egalloc-egalloc1` 0.825 to 0.864, `collage5-col5-6` 0.895 to 0.928, `collage3-col3-1` 0.878 to 0.884.
  [community-scores.csv](community-scores.csv): the before column is `research/parity/community/scores.toml`, the after column the run at `cc1426c`.
  `twars2-t`, `twars2-u`, `twars2-b` and `ufoact2-devscn23` did not move (run at `6c489f6`).
  The seven reference films scored as pinned.
  [`twars2-a` tick 4918](images/twars2-a-4918-straight-down.png): capture, before (`main`'s `crates/`, `379710b`), after (the tree committed as `6c489f6`).
- **Verdict**: adopted: the capture's picture is restored and no reference film moved.
- **Lives in**: [`balloon-mask-iou.md`](../../../research/parity/film-scenes/balloon-mask-iou.md).
