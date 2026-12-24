# Journal: whether PLAYONE's explosion cel lags its sprite square (#1566)

## 2026-12-02: PLAYONE's explosion square is its own view's, at a slot clock with no lag

**Question.**
At `INTRO` pages 2740 and 1508 the capture's explosion square is 1 to 2 px larger and 1.5 to 2 px further left than ours at the paired tick, about where ours is a tick later ([#1548's entry](../1548_intro-2740-explosion-cel/journal.md#2026-12-02-the-paired-render-draws-the-captures-cel-the-square-is-about-a-tick-later)).
Does the cel's word lag the slot's position by a tick in `PLAYONE`, or do `0x8073`'s rounding and the size formula draw the square larger and further left than our quad ([#1566](https://github.com/neilsh/stunt-reel/issues/1566))?

**Method.**
Plan [`intro-explosion-blit.toml`](../../../tools/dosbox-x/plans/intro-explosion-blit.toml) on `INTRO.FLM` with its pinned `INTRO.ALL` (`captures/vault-intro/archives`, SHA-256 `2dc8f628…`), Patch #3, DOSBox-X 2026.10.01 built in this cloud container (`mise run dosbox-x-build`), at `de7de12`.
It breaks at `0x1D66` (Patch #3 `0x1E79`), where each actor draw copies its slot record's `+0x16` to `work:0x8124`, reading the record at `DS:SI`, the view eye `DS:0x2A68`, the slot pass's clock `DS:0x489A` and the fraction `DS:0x22E0`; and at `OP_ANIMATE`'s call of `0x8073` (`0xAA2D`, Patch #3 `0x9C38`), reading the id `AX`, the size `DX`, the point `CX`, `BX`, `work:0x806E..0x80D1` (the origin `0x8084..0x8088` and the view matrix `0x80C0`), the bank `work:0x810E..0x812B` and registers 0 to 31.
Runs armed at film tick 2696 and 2713, stopped at 2760, and at 1460, stopped at 1530, give the figures below; two earlier runs armed at 2690 and 1460 read only `work:0x806E..0x808B`, and agree with them where they caught the same slot clock.
Each run catches a draw every 2 to 5 ticks, since the clock runs while the controller reads.
Our side is the never-committed test in [`switches/DBG_DUMP.diff`](switches/DBG_DUMP.diff) (`DBG_OUT=$PWD/build/scratch/1566/ours.jsonl cargo test -p stunt-cli --release dbg_dump -- --ignored`): our camera's eye and `rotation_proj` and each sprite's image, centre and size at scene ticks 1480 to 1525 and 2700 to 2750 in quarter ticks.
[`trace.py`](trace.py) pairs each `OP_ANIMATE` hit with the actor hit before it and our frame at that hit's slot clock, projects our square's centre and side (view rows 0..184, centre row 92.5), applies `PLAYONE`'s own `0x80C0` to the slot's position less the eye, and compares the two views' yaw and pitch: [`raw/trace-1508.txt`](raw/trace-1508.txt), [`raw/trace-2740.txt`](raw/trace-2740.txt).
Run as `mise exec -- uv run python work/2026-12/1566_explosion-square-trace/trace.py build/scratch/1566/ours.jsonl <trace>.jsonl …`.

**Result.**
20 draws at 18 slot clocks: 1487 to 1516 (slot 12, shape `0x0106`) and 2716 to 2741 (shapes `0x0106` and `0x0107`).

* **No lag.**
  At every draw `work:0x8124` equals the slot record's `+0x16`, and that word is the slot's keys interpolated at the slot pass's clock `0x489A`, by the fraction `0x22E0` that clock gives within its slice (for example 21760 at clock 2741, fraction 0.625, five eighths of the fall from 51200 at 2736 to 4096 at 2744).
  The eye at each draw is ours at that same clock to 0.2 mm, and the drawn cel is the one our render draws at that clock, on all 20.
  The explosions do not move (slot position `-3450.689, -0.300, 2488.100` at 2716 to 2741, ours too), so their squares move on screen by the camera alone, and the camera is at the word's clock: the square cannot be a tick ahead of the cel.
* **Size.**
  `PLAYONE`'s size is ours less 0.04 to 0.86 px on 18 draws and 0.05 and 0.08 px more on two (clocks 1490 and 2726), never larger by a pixel, as the handler's truncating `div` of `(size × 0x8070) >> 8` by the depth gives (§ 3 of the note).
  The two larger draws are more than a floor of our exact size allows; that `PLAYONE`'s 16-bit origin and depth cause them is `[Hypothesis]`, not measured.
* **Point.**
  The shapes' `OP_ANIMATE` register is register 0, which holds `(0, 0, 0)` at all 20 draws (`register 0` in the output), so the drawn point is the projected origin: `160 + trunc(256 o.x / o.z)`, `92 + trunc(256 o.y / o.z)` of `work:0x8084..0x8088`, on all 20 (`gate ok`).
  The untruncated projection of the slot's position by `PLAYONE`'s own `0x80C0` lies 0.09 to 1.74 px left of our centre (mean 1.02) and from 1.96 px up to 0.42 px down of it (mean 1.02 up), with the centre rows aligned (92 against 92.5).
  That is the view's rotation: `PLAYONE`'s view yaw and pitch lie -0.3 to +12.7 and -1.0 to +14.2 BAM from ours, and its lens makes each BAM 0.1325 px (`0x80C0`'s rows scale 1.35, 1.35 and 0.25, so 256 × 1.35 / 0.25 = 1382 px per radian); taking that away leaves -0.57 to +0.06 px in columns and -0.33 to +0.29 in rows.
  The angle differences follow how far our angles, negated as the view words run, lie below the next multiple of 16 BAM: after wrapping, the difference less that distance is -2.2 to +0.1 BAM in yaw and -2.5 to -0.2 in pitch, so the low 4 bits `PLAYONE`'s 12-bit angle lookup clears ([#1553](https://github.com/neilsh/stunt-reel/issues/1553)) account for most of it, with about 1 BAM, nearly always one way, left over; the angles here are measured from the forward vector, not read from the words, and what leaves that BAM is unexplained.
  The truncation toward the view centre then moves the point by up to a pixel more: always up here, since the explosion lies below row 92, and left at 1487 to 1516 and 2716 to 2726, where it lies right of column 160, but right at 2731 to 2741, where it lies left of it (149.29 becomes 150 at 2736).
* **The square drawn.**
  So against our quad's edges `PLAYONE`'s square sits left by 0.16 to 2.67 px (mean 1.30) and up by 0.18 to 2.65 (mean 1.28) at 1487 to 1516, and from 1.16 left to 1.39 right (mean 0.28 left) and 0.45 to 2.76 up (mean 2.01) at 2716 to 2741, its far edges further left and up by the size's floor.
  On the explosion's paths a pixel or two left and up is where our square is a tick later: it moves about 1 to 2 px left per tick at 2740 and grows about 1.1 px per tick, which is why #1548's fit found ours a tick later in place.
* **Against the capture.**
  The capture's square at page 1508 (state 1507), 218 px at (54, -9), lies between this trace's 1505 (213 px at (56, -7)) and 1508 (220 at (52, -10)); our quad at 1507 is 217.99 px at (56.13, -7.06).
  At page 2740 (state 2738) the capture's 172 px at (60, 20) lies between the trace's 2736 (170 at (65, 19)) and 2739 (173 at (61, 20)), against our quad's 172.72 at (61.60, 20.81).
  #1548's fit of our render, 171 px at (62, 21) and 216 at (57, -7) at those states, puts our drawn square 1 to 2 px smaller than its geometry, so part of "the capture's is larger" is our raster or the fit, not `PLAYONE`'s formula (`[Hypothesis]`: not checked here).

**Verdict.**
Control, for #1566: neither reading as the issue put it.
The cel does not lag: the word and the eye come from one slot clock, and the explosions do not move.
The size formula does not draw larger: it truncates, and came out larger than ours by under 0.1 px twice.
The square sits left and up mainly because `PLAYONE` projects it through its own view, whose angles differ from ours as a cleared low nibble does, which on `INTRO`'s zoomed lens (0.13 px per BAM) is up to about 2 px, then truncates the point toward the centre, up and left or right by up to a pixel; the fix for the view is #1553, and the integer square is [#1569](https://github.com/neilsh/stunt-reel/issues/1569).
`[Bounded Observation]`: one film, two shapes, 18 slot clocks, Patch #3.

**Lives in.**
[`sod-animate.md`](../../../research/playone-exe/sod-animate.md) § 2 (the word against its slot clock), § 3 (size and point, live), § 4, Ruled out and Open questions.
