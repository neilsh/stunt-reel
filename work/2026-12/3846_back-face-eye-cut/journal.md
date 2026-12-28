# Journal

## 2026-12-28: egalloc-egalloc0's black square fits the clipper's clockwise corners

- **Question**: does filling a back face cut at the eye with the corners `0xC65A` adds reproduce the capture's black in `egalloc-egalloc0`?
- **Method**: [`back_face.rs`](../../../crates/stunt-render/src/back_face.rs) on this branch, lavapipe.
  The `egalloc-egalloc0` base figures are `d1929575`'s; the reference films and `location` pages are compared with `20f13370`, the branch's base.
  `mise run batch-parity -- --films egalloc-egalloc0 --stages render,score --rerun render --software-only` on each.
  Per captured tick from 826 to 1541, the share of the page's top 168 rows that is black (RGB 0,0,0) in the capture and not in our render ([`black-826-1541.csv`](black-826-1541.csv), and [`black-826-1541-base.csv`](black-826-1541-base.csv) for the base).
  On the branch and on `20f13370`, `mise run parity -- --software-only`, and `mise run frame -- --film location --ticks 820,837,860,881 --look mode13h --software-only`, comparing the two render stores' pages.
- **Result**: `egalloc-egalloc0`'s mean scored SSIM went from 0.9325 to 0.9667 (IoU 0.9564 to 0.9875).
  On the 66 captured ticks, 56 of them scored and 10 under credits, the capture's black that ours lacks is at most 0.73% of the rows; on the base it was up to 50.4%, over 10% on every one.
  The seven reference films' mean SSIM is the same to four places as on `20f13370`, and the four `location` pages are identical.
  Tick 903, the original left, then ours before and after:
  ![egalloc-egalloc0 tick 903: original, ours before, ours after](images/egalloc-egalloc0-903-black-square.png)
- **Verdict**: adopted: the capture's black is reproduced and no reference film moves.
  One film supports the corner rule, and no live trace of `0xC65A` was taken.
- **Lives in**: [`sod-vm-facing.md`](../../../research/playone-exe/sod-vm-facing.md#back-faces-the-span-test).
