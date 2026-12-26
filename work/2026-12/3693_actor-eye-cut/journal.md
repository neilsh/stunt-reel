# Journal

## 2026-12-26: cut a close actor at the eye before the snap

- **Question**: does cutting a game actor at the eye, as ADR 0063 cuts the world, draw `egalloc5`'s tunnel as the game does, without costing a reference film?
- **Method**: lavapipe, `c0c1e1a` against it with the cut; share of equal palette indices over rows 0 to 184, pages paired on `render_tick`; `mise run parity -- --software-only` for the reference films.
  The extra work was timed as whole renders of the 70 tunnel pages, three of each build in turn.
- **Result**: the 70 pages of `egalloc5` ticks 7150-7920 average 0.9383 (was 0.8560), 63 rising and 3 falling by over 0.001, the worst by 0.0043; tick 7316 goes from 0.720 to 0.978.
  Every 8th page of `egalloc5` averages 0.9583 (was 0.9518) and every 12th of `twars2-b` 0.9713 (was 0.9712): [`equal-index.csv`](equal-index.csv).
  Six reference films' means are unchanged or rise; `traintnl` falls by 0.0002, nine frames (ticks 1013-1101) by up to 0.0047: [`reference-ssim.csv`](reference-ssim.csv).
  On 1035 and 1101, the two looked at, the changed pixels are one-pixel steps along two long wall edges: [`images/traintnl-1035-eye-cut.png`](images/traintnl-1035-eye-cut.png) (ticks 1035 and 1101, one row each; the capture, `main`, then the cut).
  A whole render of the 70 pages took 19 ms a page against `main`'s 20, so the cut's cost is inside the run-to-run spread.
- **Verdict**: adopted (evidence track): the clipper's order is `PLAYONE`'s ([`sod-vm-spans.md`](../../../research/playone-exe/sod-vm-spans.md#the-clip-volume-has-no-near-plane)), one film rises and none falls by 0.002.
- Ruled out here: moving the side planes out by 0.01% or 0.1% to hold a crossing on its pixel raises `traintnl` 1035's share of equal palette indices by only 0.0005 of the 0.0015 it lost; no side planes at all recovers it, and lowers the 70 tunnel pages' mean by 0.0015.
- **Lives in**: `truncated-vertices.md` § 2 and ADR 0063.
