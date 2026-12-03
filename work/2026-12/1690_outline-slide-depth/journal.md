# Journal: the canopy's ticks, dark mark and grey edge on BALLOON 749

## 2026-12-03: the ticks and the dark mark are outline quads slid off their depth

- **Question**: which primitive draws the white ticks and the dark diagonal mark inside the red stripes of the paraglider's canopy at `balloon` 749 (columns 190 to 212, rows 84 to 114), and which one `PLAYONE` draws as the grey pole along its right edge ([#1690](https://github.com/neilsh/stunt-reel/issues/1690)).
- **Method**: `mise run frame -- --film balloon --ticks 749 --crop 150,40,245,130 --software-only` on the canonical lavapipe, `main` `38a95bf`, with the index plane of each render store read over the box, then:
  - #1689's `DBG_FACE_ID.diff` (`work/2026-12/1689_decal-slope-leak/switches/`), `DBG_VWEIGHT=face`, which paints each polygon its display-list ordinal plus one;
  - #1628's `DBG_NOOUTLINE.diff` with the shader constant at 1, which drops the outline quads;
  - a scratch switch that gives a line corner the depth of its floored point before `playone_vertex` slides it along its polygon's plane to its pixel's ray ([`switches/DBG_LINEDEPTH.diff`](switches/DBG_LINEDEPTH.diff), value 1);
  - a scratch dump of the canopy shape's decoded polygons (171 at this view), and scratch switches that turn off the winding cull and the outline cull, pass every `FacesEye` gate, and draw the shape in list order (ADR 0056's rank, forced on).
- **Result**:
  - The stripes are Gouraud quads of the canopy, red ordinals 16, 20 and 25 against white 18, 22 and 24, two columns of them; each tick lies on the one row where two of them share an edge (rows 86, 97 and 110), and the face-ordinal render alternates the two faces along that row.
  - Without outline quads the ticks and the dark mark go, and so does the face alternation: each shared-edge row belongs to one face.
    The dark mark is outline quads of the pilot's polygons (ordinals 82, 94, 108, 134), which lie under the canopy.
  - With the outline corners' depth unslid (value 1) the ticks and the dark mark go too, while the outline quads stay.
    `playone_vertex` moves a vertex along its polygon's plane to the ray through its snapped pixel; an outline corner takes that slide, and on a polygon seen nearly edge-on, as the pilot's sides are from straight above, the slide runs far along the plane, so the quad's depth is no longer its edge's.
    On the canopy's shared edges the two faces' quads are slid differently, so neither wins the row cleanly.
  - The capture gives each shared-edge row to the later face in the list (rows 86, 97, 110: ordinals 18, 25, 22).
    With value 1 row 86 matches; rows 97 and 110 go to the earlier face, whole rows, so value 1 adds actor mismatches at 749 (1,024 to 1,035 in the crop) while it clears the ticks.
  - The grey pole is the canopy's two end walls, ordinals 161 to 170 (shades 32 to 45, the gray family), the airfoil's leading and trailing faces, nearly edge-on from the eye above.
    They draw only with every `FacesEye` gate passed and the shape in list order: with the gates passed in depth order a part of the pole draws (rows 100 to 122), and in list order with the gates as they are none does.
    So our gate `n · (b − eye) < 0` rejects a face `PLAYONE`'s `REJ` (`0x9567`) passes at this grazing angle, about 1.4 degrees, and `PLAYONE` paints the walls after the top faces, over the top's edge column, where our depth test hides them.
    Why `REJ` passes it is a `[Hypothesis]`: its registers carry the lens zoom (z shifted right by `work:0x810C`, [`sod-vm-facing.md`](../../../research/playone-exe/sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis)), and at a field of view of 8.3 degrees the rounding of the depth word could flip a dot product this small.
- **Verdict**: ticks and mark found (`[Bounded Observation]`, one frame, one shape): outline quads slid off their edge's depth; swept in the next entry.
  The pole needs a facing gate in `REJ`'s integers and the painter's order within the shape, two changes outside this round; filed as [#1703](https://github.com/neilsh/stunt-reel/issues/1703).
- **Lives in**: [`balloon-mask-iou.md`](../../../research/parity/film-scenes/balloon-mask-iou.md).

## 2026-12-03: sweep the outline corner's depth

- **Question**: does giving an outline corner its unslid depth clear the canopy's ticks without losing outline pixels elsewhere?
- **Track**: heuristic: no `PLAYONE` rule sets a depth; the painter has none.
- **Flags**, quoted before the sweep runs: `--var DBG_LINEDEPTH=0,1,2 --track heuristic --target balloon:606-793 --topic outline-slide-depth`.
  Value 1 unslides every line corner's depth, `ZLINETO` lines included; value 2 only the outline quads' corners.
- **Method**: `mise run sweep -- --var DBG_LINEDEPTH=0,1,2 --track heuristic --target balloon:606-793 --record work/2026-12/1690_outline-slide-depth --topic outline-slide-depth --images work/2026-12/1690_outline-slide-depth/images --crop 150,40,245,130 --jobs 4` with [`switches/DBG_LINEDEPTH.diff`](switches/DBG_LINEDEPTH.diff) on `main` `38a95bf`, canonical lavapipe (llvmpipe), all seven reference films; then the same with `--var DBG_LINEDEPTH=0,2 --topic outline-corner-depth --no-build`, to judge value 2 against the baseline alone.
  Figures: [`sweeps/outline-slide-depth.toml`](sweeps/outline-slide-depth.toml), [`sweeps/outline-corner-depth.toml`](sweeps/outline-corner-depth.toml).
- **Result**:
  - Three-way sweep: `winner: DBG_LINEDEPTH=1 adopts (heuristic, film means; target idx +0.0033; worst target frame +0.0090 balloon:771; 21 frames down >0.005, listed) (noise floor +/-0.002; winner is ~within noise)`.
    Values 1 and 2 have the same mean SSIM over the seven films to four places (0.9640 each, baseline 0.9623) and the same target figures; value 1 has 21 frames down by more than 0.005 (9 `traintnl`, 11 `location`, 1 `bomb`), value 2 has 2.
  - Two-way sweep: `winner: DBG_LINEDEPTH=2 adopts (heuristic, film means; target idx +0.0033; worst target frame +0.0090 balloon:771; 2 frames down >0.005, listed)`.
    Every film's mean rises: `balloon` 0.9514 to 0.9583, `intro` 0.9617 to 0.9637, `land` 0.9702 to 0.9716, `traintnl` 0.9612 to 0.9619, `bomb` 0.9677 to 0.9681, `ctry` 0.9734 to 0.9736, `location` 0.9505 to 0.9506.
  - The two frames down: `bomb` 2234 (−0.0067) and 2048 (−0.0053).
    At 2234 the sweep's crop misses the change; a full render ([`images/bomb-2234-full-crop-fix.png`](images/bomb-2234-full-crop-fix.png), capture | fix) changes 185 pixels, of which the capture matched 116 before and 68 after: the dark edge the capture draws where two of the aircraft's faces meet now goes to the lighter face along most of its run.
    That is the shared-edge row of the first entry, which the depth order gives to a face by geometry, not to the later face the capture shows (`[Hypothesis]` for the cause at 2234: its faces' ordinals were not read).
  - At `balloon` 749 and 771 the ticks and the dark mark are gone ([`images/balloon-771-outline-corner-depth.png`](images/balloon-771-outline-corner-depth.png) and [`images/balloon-628-outline-corner-depth.png`](images/balloon-628-outline-corner-depth.png): capture | baseline | value 2); the index mismatches in the crop rise a little (1,433 to 1,450 at 771), from shared-edge rows that now go whole to the earlier face.
- **Verdict**: value 2 adopted on its own sweep's winner line: an outline quad's corner keeps its floored point's depth (`mode13h.wgsl` `vertex_output`); `ZLINETO` lines keep the slide.
  Value 1 also adopts and heads the three-way table, though the mean over the seven films is the same to four places and its per-film means differ from value 2's by at most 0.0007, with ten times as many frames down; the narrower change is the one the cause names.
  The shared-edge row (later face in `PLAYONE`'s list, the depth order's choice here) is left open in [`balloon-mask-iou.md`](../../../research/parity/film-scenes/balloon-mask-iou.md#open-questions).
- **Lives in**: [`truncated-vertices.md` § 2](../../../research/parity/drawing/truncated-vertices.md#2-the-slide-plane), [`balloon-mask-iou.md`](../../../research/parity/film-scenes/balloon-mask-iou.md).
- **Pictures** of each other film's frame that rose most in the two-way sweep (capture | `main` `d94ec9b` | the fix, whole frame, 2x, lavapipe): [`ctry` 441](images/ctry-441-capture-main-fix.png), [`intro` 3367](images/intro-3367-capture-main-fix.png), [`land` 288](images/land-288-capture-main-fix.png), [`traintnl` 243](images/traintnl-243-capture-main-fix.png), [`location` 210](images/location-210-capture-main-fix.png).
