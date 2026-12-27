# Journal

## 2026-12-27: close coarse actors drawn on whole-number corners

- **Question**: does drawing a close coarse actor's corners from `PLAYONE`'s registers, rather than from average floors, close the seam between `twars2-b`'s ground sheets without costing a reference film?
- **Method**: lavapipe, `f8dd37b` against it with the change; share of equal palette indices over rows 0 to 184, pages paired on `render_tick`; `mise run parity -- --software-only` for the reference films, against the lavapipe pins (measured on `crates/` `db8817b`).
  The page sets are tick 892, every 12th page of `twars2-b`, the 43 pages of [#3639's fault](../3639_actor-register-unit/pages.csv), `egalloc5` ticks 7150-7920 and every 8th page of `egalloc5`.
- **Result**:

  | Pages | before | after | pages down / up by over 0.001 |
  |---|--:|--:|--:|
  | `twars2-b` tick 892 | 0.9822 | 0.9966 | 0 / 1 |
  | `twars2-b`, 43 pages | 0.9682 | 0.9710 | 2 / 39 |
  | `twars2-b`, every 12th (111) | 0.9713 | 0.9752 | 26 / 61 |
  | `egalloc5` 7150-7920 (70) | 0.9704 | 0.9766 | 15 / 48 |
  | `egalloc5`, every 8th (130) | 0.9831 | 0.9849 | 4 / 42 |

  The worst page falls by 0.019 (`egalloc5` 7217).
  The 43 pages average 0.97103 against the issue's "at least 0.971".
  No reference film's SSIM falls below its pin.
  `intro`'s three frames the planning trial lowered, before and after (equal indices, frame SSIM): 2817 0.9902/0.9843 to 0.9926/0.9855, 2916 0.9904/0.9747 to 0.9917/0.9797, 2938 0.9903/0.9768 to 0.9897/0.9723.
  Giving pen lines and dots their corners raised the 111 pages from 0.9742 to 0.9752 and the tunnel's 70 from 0.9762 to 0.9766.
  Whole renders of the 70 tunnel pages took 2.29 to 2.66 s before and 2.41 to 2.66 s after, three runs of each, so the extra decode per close actor is inside the run-to-run spread.
  Tick 892's seam, the capture, before and after: [`images/twars2-b-892-seam.png`](images/twars2-b-892-seam.png).
- **The word for 1.0**: the draw matrix is now `V · R` in Q15 words, as `0x060A` forms it, so no entry reaches 1.0 and a view straight along an axis has words.
  Clamping a float 32768 to 32767, as the planning trial did, was not used.
- **The origin**: turning it by `V`, as `0x1AC4` does, takes tick 892 from 0.9938 to 0.9966 over the float view's origin, and the 43 pages from 0.9703 to 0.9710 (both before pen lines had corners).
- Ruled out here: flooring the object's offset to whole register units before `V` turns it: tick 892 falls to 0.9701 and the 43 pages to 0.9676 (also before pen lines had corners).
- **Lives in**: `scene-walk-actors.md` § 7.
