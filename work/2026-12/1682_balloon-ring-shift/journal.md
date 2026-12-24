# Journal: why BALLOON's straight-down ring junctions sit off the capture's (#1682)

## 2026-12-03: the ring facets' junctions move as vertices, not by fill order

**Question.**
On `balloon`'s straight-down shot (ticks 606 to 793) the capture draws the hot-air balloon's ring boundaries about a pixel off ours while the silhouette matches.
Is it the polygon fill (which facet takes a shared boundary pixel), as #1682's plan put first, or where the vertices project?

**Method.**
`stuntreel film-slots` at tick 606: slot 10 is shape `0x412D` (the balloon, 63.9 m below the eye), slot 0 shape `0x7F08` (the paraglider, the striped card over its right side, 39.4 m below).
`stuntreel sod-trace` on `0x412D`: the rings are `GVPOLY16` quads, eight per ring, each in its own `IFVIS` section under two `SORT`s.
A never-committed switch `DBG_RANK_ALL` forced every shape's polygons into list order (`1`, the order our walk emits) or the reverse (`2`) through the list-rank depth (`tessellate.rs` `list_ranks`), and `mise run frame -- --film balloon --ticks 606,705,793 --software-only` drew each, scored with `mise run parity-probe -- edges`.

**Result.**
The decoder welds no ring corner across facets (the weld key holds the facet normal), so every facet edge is already outlined and every `GVPOLY16` is filled by `PLAYONE`'s edge walk ([ADR 0062](../../../docs/adr/0062-per-frame-gouraud-polygons-are-filled-by-playones-edge-walk.md)); no shared ring edge goes without its pixels.
Painting in list order changed the actor class's mismatched pixels from 3,305 to 3,436 at tick 606 and the reverse order to 3,599, 1,612 to 1,804 and 1,936 at 705, and 1,752 to 1,842 and 1,989 at 793: both orders lose, and neither moves the junctions.
A crop of tick 606 around the junction at (110, 47) shows the four facets meeting a pixel up and left in the capture in all three renders.

**Verdict.**
Ruled out, for #1682: the fill rule and the in-shape paint order.
The junctions move as vertices do; the next entry traces where `PLAYONE` projects them.
`[Bounded Observation]`: one film, three ticks, lavapipe.

**Lives in.**
[`balloon-mask-iou.md`](../../../research/parity/film-scenes/balloon-mask-iou.md), Ruled out.

## 2026-12-03: PLAYONE's register unit grows with the lens zoom

**Question.**
Where does `PLAYONE` project the balloon's vertices at one slot clock, against ours at that clock?

**Method.**
Plan [`balloon-ring-projection.toml`](../../../tools/dosbox-x/plans/balloon-ring-projection.toml) on `BALLOON.FLM` with its pinned `BALLOON.ALL` (`captures/vault-balloon/archives`), Patch #3, DOSBox-X 2026.10.01 built in this cloud container, armed at 604 and stopped at 650.
It breaks at each actor draw (`0x1D66`) and at `GVPOLY16`'s Gouraud route (`0x9A75`) and its call of the shade builder (`0x9AD3`), reading the register table `work:0x4450` (registers 0 to 80), `work:0x806E..0x80D1` and the centre.
The balloon's first draw caught is at slot clock 622 (fraction 53620/65536); [`raw/balloon-622-registers.json`](raw/balloon-622-registers.json) holds its registers as `[n, x, y, z, screen x, screen y, outcode]`.
Our side is a never-committed test that writes the balloon's vertices, world matrix and camera at tick 622.818; each register is paired with our vertex nearest its exact projection `160 + 256 x / (2044 + z)`, `92.5 + 256 y / (2044 + z)` (origin `(0, 0, 2044)`).
A second run of the same breaks on `BOMB.FLM` at ticks 1540 to 1600 read the hero aircraft's `0x806E`, origin and view matrix under the default lens.

**Result.**
* **The view and the shape agree.**
  `PLAYONE`'s draw matrix `0x808A` turns the balloon by the yaw ours does (`7032 / 22116 = 0.318` against our 0.316), its eye is ours (slot record and `DS:0x2A68` match `film-slots`), and its projection centre is (160, 92).
* **Its points sit up and left of ours.**
  Over the 77 registers that are the balloon's corners, `PLAYONE`'s exact point lies a mean 0.25 px left and 0.25 px up of ours with no floors (`0.249, 0.245`), the same on every ring, so the junction offset is not a perspective difference.
  The silhouette ring (`z = -81`) and the top ring (`z = -147`) move alike.
* **The register unit.**
  The balloon's registers hold the depth in 1/32 m (origin `z` 2044 for 63.9 m; the top and silhouette rings 66 units apart for 2.06 m) and the screen axes in 5.79 mm (the silhouette ring's radius 680 units for 3.94 m).
  `0x806E` is 9 there and 15 for `BOMB`'s hero 0.67 m away, `16 − s` for the shift `s` our `register_unit` computes (7 and 1).
  On `BOMB` the view matrix's rows are all full scale and the origin is in `2^(s−15)` m, as `register_unit` has it.
  On the balloon's 5.4× lens the rows are 22115, 22116 and 4095: the screen rows times the lens mantissa 0.675, the depth row shifted right 3 ([`lod.md` § 2.2](../../../research/playone-exe/lod.md#22-how-the-lens-scales-the-projection)).
  So a register unit is `2^(s−15)` m times `2^c` along depth and times `2^c / zoom` across the screen, `c` the lens shift: 31.25 mm and 5.79 mm here, against the 3.9 mm our floors move by.
* **The floors in that unit.**
  Our floors (`SodVertex::floor_bias`, 1.0 to 3.3 units on the balloon's rings) moved by the zoomed unit leave a mean offset of `−0.033, −0.030` px and put 63 of the 77 corners on `PLAYONE`'s pixel, against `−0.103, −0.100` and 57 in today's unit and 47 with no floors.

**Verdict.**
Named, for #1682: the junctions sit off the capture's because our floors move each corner in a default lens's register unit, which `PLAYONE`'s zoomed lens makes 1.48 times larger across the screen; the floored corner then truncates onto the next pixel up or left.
`[Bounded Observation]` for the units: one balloon draw, one `BOMB` window, Patch #3.
The rule (`0x12DC`'s rescale of the rows) is `[Established]`.

**Lives in.**
[`sod-vm.md`](../../../research/playone-exe/sod-vm.md), the register unit; [`balloon-mask-iou.md`](../../../research/parity/film-scenes/balloon-mask-iou.md).

## 2026-12-03: floors in the lens's register unit, on the evidence track

**Question.**
Does moving each vertex's floors in the lens's register unit raise the reference films?

**Method.**
Switch [`DBG_LENS_UNIT`](switches/DBG_LENS_UNIT.diff): `1` scales `CameraUniform::floor_step`'s screen axes by `2^c / zoom` and its depth axis by `2^c`, `c = clamp(ceil(log2 zoom), 0, 3)` (the default lens keeps 1).
Track `evidence`, rule `0x12DC` (image `0x12E3..0x1303`).
Targets, quoted before the run: `--target balloon:606-793`.

```
mise run sweep -- --var DBG_LENS_UNIT=0,1 --track evidence --record work/2026-12/1682_balloon-ring-shift --topic lens-register-unit --target balloon:606-793 --images work/2026-12/1682_balloon-ring-shift/images
```

**Result.**
Lavapipe, figures [`sweeps/lens-register-unit.toml`](sweeps/lens-register-unit.toml):

| Film | `DBG_LENS_UNIT=0` | `=1` | Change |
|---|---|---|---|
| `ctry` | 0.97315 | 0.97315 | 0 |
| `intro` | 0.95988 | 0.96058 | +0.00070 |
| `land` | 0.96561 | 0.96560 | −0.00001 |
| `balloon` | 0.95021 | 0.95136 | +0.00115 |
| `traintnl` | 0.96147 | 0.96140 | −0.00007 |
| `bomb` | 0.96742 | 0.96742 | 0 |
| `location` | 0.94950 | 0.94949 | −0.00001 |

The winner line: `DBG_LENS_UNIT=1 adopts (evidence, film means; target idx +0.0053 attribution; worst target frame -0.0022 balloon:705; 3 frames down >0.005, listed)`.
The target's pooled SSIM rose 0.0068.
Three frames fall by more than 0.005: `location` 4170 (−0.0082), `intro` 1310 (−0.0074) and `location` 1805 (−0.0051); only `intro` (13 frames) and `location` (4) have frames outside the target that move by more than 0.005.
At `location` 4170 ([picture](images/location-4170-lens-register-unit-guard.png)) the platform's far edge and its outline move a row, and the props' mismatched pixels rise from 637 to 788; at `intro` 1310 ([picture](images/intro-1310-lens-register-unit-guard.png)) the biplanes' wing edges move a row, the actors' rising from 594 to 642.
Both are zoomed shots whose floored edges now cross onto the next pixel up or left, where the capture keeps the old row; whether the floor counts of those shapes are what moves them too far was not checked.
Pictures of the winner on the target: [606](images/balloon-606-lens-register-unit.png), [650](images/balloon-650-lens-register-unit.png), [705](images/balloon-705-lens-register-unit.png), [738](images/balloon-738-lens-register-unit.png), [782](images/balloon-782-lens-register-unit.png).

**Verdict.**
Adopted on the evidence track: the floor step scales by the lens per axis (`camera.rs` `lens_unit_scales`).
`[Bounded Observation]`: one adapter, one run.

**Lives in.**
[`sod-vm.md`](../../../research/playone-exe/sod-vm.md), the register unit; [`balloon-mask-iou.md`](../../../research/parity/film-scenes/balloon-mask-iou.md).
