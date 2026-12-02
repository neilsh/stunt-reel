# Journal

## 2026-12-01: where the modern look depends on the 320x200 raster

- **Question**: which code makes the modern look draw on the Mode 13h raster whatever the page size (issue #1477's inventory).
- **Method**: the planner's list on the issue, rechecked at `4fd9937` with `rg -n '320|200\.0|line_half_ndc' crates/stunt-render/src crates/stunt-core/src` and a read of every hit.
- **Result**: the issue's 15 items stand, at these lines of `4fd9937`'s `mode13h.wgsl` (the plan's links name `c4f596b`; #1471 and #1482 moved them):
  1. `line_half_ndc = [1 / 320, y_scale / 200]` (`camera.rs` 234): items 2 to 7, 9 and `widen_line` (8) derive their pixel from it; `edge_brush` (8) and the hatch (12) scale by `view width / 320`, and `sky_camera` (11) uses its own 320-column literals.
  2. `playone_vertex` (266) truncates each vertex to a Mode 13h pixel centre and slides it along that pixel's ray; called for every vertex and a line corner's other end from `vertex_output` (458), which `vs_modern`, `vs_modern_edge` and `vs_diagnostic` call.
  3. `slide_normal` (328) picks the slide plane.
  4. Terrain: `snap_edges` (679) and the per-fragment depth `terrain_depth` (731), ADR 0059, reused by `fs_modern_terrain*` and `fs_diagnostic_terrain*`.
  5. `modern_surface_point` (1157) re-intersects the pixel's ray with the facet's plane only because the snapped clip position and `eye_pos` disagree.
  6. `snap_disc` (95): an `OP_PERFDISK`'s centre truncated, its rim half a pixel short.
  7. `sphere_corner` (364): the centre truncated, the radius floored, a centre 256 or more Mode 13h pixels off the axis dropped; `in_circle` and `outside_sphere` (421, 433) cut in Mode 13h pixels.
     New since the plan: #1482's `modern_disc` (1184) centres the modern look's round crown on the parity disc's box, "on the pixel grid the rest of the frame snaps to"; its radius is already unfloored.
  8. `widen_line` (123) and `edge_brush` (555): lines one Mode 13h pixel wide (a style, kept in every variant).
  9. `is_back_facing` (42): under one Mode 13h pixel of area is edge-on (kept in every variant).
  10. Decals' biased `GreaterEqual` pass and flat ground's `Always` (`pipeline.rs`): not raster-based, but a decal holds its base today because both slide in one plane (item 3).
  11. Sky: `modern_sky` (1305) maps NDC through `line_half_ndc` and a ray basis from `sky_camera` (`camera.rs` 551), which is 320 columns wide.
  12. The diagnostic hatch (1548) scales by `view width / 320`; labels (`labels.rs`) and credits (`credits.rs`) are drawn on the 320x200 raster.
  13. The projection's `MODE13H_PROJECTION_ASPECT = 1.6` and #1385's 4:3 letterbox (`Offscreen::frame`).
  14. `stunt-core`'s cull bounds: `CORNER_DEPTH_FLOOR = 0.804` (`crates/stunt-core/src/world/scenery/mod.rs` 354) and `min_corner_depth`'s `3.56 = 1.6² + 1` (`projection.rs` 290), the corner of a 16:10 frame.
  15. The sphere's 256-pixel drop of item 7, in Mode 13h pixels from the axis.
- **Verdict**: control; the list is complete for the code `rg` reaches.
- **Lives in**: [`truncated-vertices.md` § 5](../../../research/parity/drawing/truncated-vertices.md#5-the-viewer-looks-on-unsnapped-vertices).

## 2026-12-01: the unsnapped switch, and variant 0 against `main`

- **Question**: can one switch draw the modern look unsnapped without touching the Mode 13h look?
- **Method**: [`unsnap-draft.diff`](unsnap-draft.diff), applied on `4fd9937` (never on `main`).
  `STUNT_UNSNAP_DRAFT` is read once on the CPU and passed in `ModernUniform.detail.w`, which only the modern and diagnostic looks write, so the parity look reads 0.
  - `0`: today.
  - `1`: `playone_vertex` and `snap_edges` return their input; everything else as today, terrain's per-fragment depth included.
  - `2`: `1` without terrain's per-fragment depth (`vs_terrain` leaves `plane` zero).
  - `3`: `1` with `snap_disc` returning its input and `sphere_corner` centring the box on the true projected centre, so the round modern disc is centred there.
  - `4`: `1`, Hor+: a 16:9 page drawn edge to edge, the projection's aspect, the raster width behind `line_half_ndc.x` (320) and the sky basis widened by `(16/9) / (4/3)`.
  - `5`: `4` with `stunt-core`'s cull bounds widened to the same 16:9 frame (`CORNER_DEPTH_FLOOR` 0.736, `min_corner_depth`'s 3.56 raised to 5.551).
  The draft also lifts, while the variable is set, the CLI's refusal of `--look modern --out-dir` and the store's check that the picture is `palette[index]`, so a modern render writes its index, layer and shape planes to a store.
  Byte identity: `--look modern -o` stills at 640x480 on lavapipe (llvmpipe, LLVM 20.1.2) of `ctry` 300, `intro` 1340, `land` 200, `balloon` 540, `traintnl` 1145, `bomb` 300 and `location` 2050, from `main` (`mise run build-at -- HEAD`) and from the draft at `STUNT_UNSNAP_DRAFT=0`.
- **Result**: all seven pairs byte-identical ([`counts/plane-identity.txt`](counts/plane-identity.txt), the sha256 of each still).
- **Verdict**: control.
- **Lives in**: this folder (the diff); the handoff in the [README](README.md).

## 2026-12-01: what breaks on unsnapped vertices

- **Question**: what does the modern look lose or gain on the seven reference films when its vertices, terrain, discs and spheres stop snapping to the 320x200 raster?
- **Method**: the draft at `4fd9937`, lavapipe, `--look modern --software-only --width 640 --height 480 --out-dir`, one process per span and variant (`0` to `3`), over the 17 spans of [`counts/spans.txt`](counts/spans.txt): the plan's spans, with `bomb`'s opening shot taken as ticks 12 to 420 every 4th.
  A one-off script (not committed) reads each store's layer and shape planes as a key per pixel, marks the pixels whose key differs between variant `0` and variant `v`, drops those within `s` = 2 page pixels (one Mode 13h pixel) of a key edge in either variant, and lists the 4-connected regions at least `2s` x `2s` (box and area); it also sums, per span, the interior pixels whose key changes from one tick to the next ("flicker").
  Each region class was cropped from `-o` stills of both variants at 640x480; the by-eye clips are 1280x960, `--fps 50`, variant `0` left and `1` right.
  The whole 640x480 batch took 2 min 19 s on the 4-vCPU container; a 1280x960 clip 3 to 17 s.
- **Result** ([`counts/v1-against-v0.txt`](counts/v1-against-v0.txt), [`v2`](counts/v2-against-v0.txt), [`v3`](counts/v3-against-v0.txt), [`v3` against `v1`](counts/v3-against-v1.txt)): variant `1` differs from `0` in 305 regions on six spans; `balloon`, `bomb`, `intro`, `land` 190-210 and 540-560, `ctry` 690-710 and `location` 2000-2090 and 4095-4110 have none.
  Layer 1 is the ocean, 2 terrain and 3 world props.
  - **Ocean over the shore** (`location` 6464 to 6550, 217 regions, up to 7,092 pixels): terrain (layer 2) becomes ocean (layer 1) along the shore at the 22 m eye height, wedges reaching into the frame's lower half (the largest region's box spans rows 101 to 364 of 480) ([still](images/location-6464-ocean-over-shore-unsnapped.png), [clip](images/location-6450-ocean-over-shore-unsnapped.mp4)).
    Variant `2` draws the same planes as `1` there, so once unsnapped ADR 0059's clamp alone does not keep the shore.
    `[Hypothesis]`: these patches lie below sea level (`location`'s world bounds reach y = −18.75), the ocean lies in front of them by geometry, and today the terrain's depth, clamped to the ground plane's along the snapped pixel's ray, ties with the ocean slid onto that plane, a tie the terrain wins; `PLAYONE` paints ground in walk order, not by depth.
  - **Hill fins lose to their hill** (`ctry` 306 to 349, shape 1028; `land` 605 to 630, shape 1027; `location` 3328 to 3350, shapes 516 and 517; 77 regions, up to 1,997 pixels): an `OP_TAP` fin (the vertical triangles inside the hills, [`sod-vm.md`](../../../research/playone-exe/sod-vm.md)) that today pokes out of its hill is covered by the hill's terrain.
    What disappears: a blue-grey seam along the hill's foot on `ctry` 330 ([still](images/ctry-330-hill-fin-unsnapped.png)), a pale triangle above `land` 617's horizon ([still](images/land-617-hill-fin-unsnapped.png)), and the tan strip under `location` 3334's ridge ([still](images/location-3334-hill-fin-unsnapped.png)), the wedge [`truncated-vertices.md` § 2](../../../research/parity/drawing/truncated-vertices.md#2-the-slide-plane) left unexplained.
    By geometry a fin lies inside its hill, so variant `1` draws what the geometry says; whether `PLAYONE` shows these fins was not checked.
  - **Order flip between two props** (`traintnl` 1143 to 1152, 10 regions of 38 to 131 pixels, shape 1515 becomes 1523; `ctry` 852, one region of 38 pixels, shape 990 becomes 611): a strip up to six page pixels wide along the decorated wall of [`truncated-vertices.md` § 3](../../../research/parity/drawing/truncated-vertices.md#3-decal-ties-on-world-props) changes which prop is in front ([still](images/traintnl-1145-wall-order-unsnapped.png)); which is right was not judged.
    On `ctry` 852 the crop shows the same edge moved by a pixel or two; not a break.
  - **No hole, decal loss, sky seam, disc or sphere change, or outline off its fill** in a region of `2s` x `2s` or more on the 17 spans; `land` 617's hangar band, `balloon` 540's grass against the ocean and `bomb`'s opening shot keep their planes.
  - **Flicker**: no span's interior tick-to-tick changes rise by more than 21% over variant `0`'s, the allowance taken as 25% of variant `0`'s own sum; the highest, `location` 4095 to 4110 (7,437 to 8,984 pixels over 15 tick pairs), lies at the same place as variant `0`'s and follows the same trend tick by tick.
    `ctry` 286 to 366, the hill of #1197, changes 5 interior pixels in variant `0` and 4 in `1`.
  - **Variant `2`** draws byte-identical planes to `1` on 15 spans ([`counts/plane-identity.txt`](counts/plane-identity.txt)) and differs from `1` in no region on the other two (`location` 3320-3350 and 4095-4110; [`counts/v2-against-v1.txt`](counts/v2-against-v1.txt), the same count with variant `1` as the base).
  - **Variant `3`** differs from `1` in no region on any span ([`counts/v3-against-v1.txt`](counts/v3-against-v1.txt)).
  - **By eye** (clips of `ctry` 286-366, `location` 2000-2090, 3320-3350 and 6450-6550, `traintnl` 1130-1160, `intro` 3300-3400, `land` 605-630, `balloon` 520-560 and `bomb` 2960-2980): edges move smoothly in variant `1` where variant `0` steps them by four page pixels ([`ctry` 286 clip](images/ctry-286-stepping-unsnapped.mp4)); nothing new shows beyond the three classes above.
- **Verdict**: control (a spike; nothing adopts).
- **Lives in**: [`truncated-vertices.md` § 5](../../../research/parity/drawing/truncated-vertices.md#5-the-viewer-looks-on-unsnapped-vertices).

## 2026-12-01: a Hor+ view loses nothing at its sides

- **Question**: with the modern look unsnapped, does a 16:9 view of the same vertical field (Hor+) lose props, discs or spheres at its sides to the 16:10 bounds of `stunt-core`'s cull or the sphere's 256-pixel drop?
- **Method**: the draft at `4fd9937`, variants `4` and `5` at 1280x720 into stores, `location` 2000-2090, `ctry` 286-366, `intro` 2800-3075 every 5th and `bomb` 12-420 every 4th; the same count, variant `4` as the base.
  The props each world keeps are the `world:` line `stuntreel` prints to stderr while building the scene, one per store.
  A 1280x720 variant `4` still of `location` 2050 beside a 960x720 variant `1` still of the same tick, compared over the 16:9 still's middle 960 columns by RGB.
  Both are in [`counts/hor-plus.txt`](counts/hor-plus.txt).
- **Result** ([`counts/v5-against-v4.txt`](counts/v5-against-v4.txt)): the wider bounds keep more props in the world (`location` 60,370 against 56,397, `intro` 27,627 against 26,386, `ctry` 343 against 316, `bomb` 1,196 against 1,158), but the index, layer and shape planes of `4` and `5` are byte-identical on all four spans ([`counts/plane-identity.txt`](counts/plane-identity.txt)): the props the 16:10 bounds drop cover no pixel at those ticks.
  The sphere's drop does not reach a 16:9 view: its half-width is 213 Mode 13h pixels, under 256 (a 21:9 view's would be 280).
  The 16:9 still shows the 4:3 view's content in its middle with more ground and houses at each side and a continuous sky ([still](images/location-2050-hor-plus.png)); its middle differs from the 4:3 still in 28,727 of 691,200 pixels, along outlines, which `edge_brush` stamps four page pixels wide on a 1280-wide view and three on a 960-wide one.
- **Verdict**: control.
- **Lives in**: [`truncated-vertices.md` § 5](../../../research/parity/drawing/truncated-vertices.md#5-the-viewer-looks-on-unsnapped-vertices); the plan in the [README](README.md).
