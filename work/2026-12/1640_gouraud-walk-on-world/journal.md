# Journal: PLAYONE's Gouraud edge walk on the world

## 2026-12-02: the census: the world walk moves no pixel

- **Question**: how many world placements and screen pixels are drawn from Gouraud polygons on the seven reference films, and how many pixels `PLAYONE`'s edge walk ([`terrain-shade.md` § 6](../../../research/playone-exe/terrain-shade.md#6-the-filler-writes-an-index-ramp), `0xCA5D`, `0x75DB`) would move there ([plan](plan.md), step 1).
- **Method**: the prototype [`switches/DBG_WORLD_WALK.diff`](switches/DBG_WORLD_WALK.diff), built on this branch's `70a6292`, whose `crates/` are `main` `fc49d38`'s, on the canonical lavapipe.
  `DBG_WORLD_WALK=1` un-welds, in the bake, each world Gouraud polygon whose fan is kept whole (`world/mesh.rs` `push_prop_mesh` and `shared_mesh`), streams one corner record per streamed vertex in a buffer bound at `@group(3)` for world draws, and walks those polygons in the fragment stage as ADR 0062 walks an actor's, floored about the corner's own eye-relative position as `floored` floors a world vertex.
  `DBG_WORLD_WALK=2` instead paints each world Gouraud fragment palette index 255.
  `DBG_WORLD_WALK_LOG` records the shapes with Gouraud polygons and the polygons the bake walked, and `DBG_WORLD_WALK_FRAMES` the stream's sizes per frame.
  One render per film at `DBG_WORLD_WALK=1` counted the polygons; [`census.py`](census.py) rendered all of `LOCATION`'s captured ticks at 0, 1 and 2 and counted the pixels 1 and 2 change against 0.
  Raw figures: [`raw/census.txt`](raw/census.txt).
- **Result**:
  - Six films (`balloon`, `bomb`, `ctry`, `intro`, `land`, `traintnl`) have no Gouraud polygon in the static world: no shape with one has a scenery placement, so any of them that draws is drawn per frame, where ADR 0062 already walks it.
  - `LOCATION`'s static world holds three: shape `0x03F7` (one polygon, three placements) and `0x057A` (two polygons, one placement), all drawn from shared meshes (`shared 3`), which the bake makes only for gated placements that are not ground-snapped; the baked remainder holds none, and no polygon is left welded.
    The ground has none, since `PLAYONE` draws it flat ([`terrain-shade.md`](../../../research/playone-exe/terrain-shade.md)).
  - On `LOCATION`'s 8,252 rendered capture ticks, `DBG_WORLD_WALK=2` and `DBG_WORLD_WALK=1` change no pixel against 0.
    A walked polygon of three corners enters the stream on nine frames (rows 5,353 to 5,362 of the per-frame log, one row skipped) and draws nothing visible there.
  - Positive control: with `DBG_WORLD_WALK_CONTROL=1`, which makes every streamed vertex a corner, `DBG_WORLD_WALK=2` paints 12,533, 12,760 and 1,292 pixels index 255 on `LOCATION` ticks 1991, 1992 and 5352, so the census would have seen a world Gouraud fragment.
    Negative control: `CTRY` ticks 300, 700 and 1100 are byte-identical in index and layer planes at 0 and 1.
- **Verdict**: control.
  The walk on the world can buy no score on the reference films: there is nothing for it to move.
  The plan's step 2 sweep is not run, since the variant's index planes equal the baseline's on every tick the sweep would score (`LOCATION`) or the variant has no polygon to act on (the other six), so every film's change would be exactly 0 and the evidence-track rule rejects it as `no film rises`.
  Dropped from the plan, since no pixel moves: the forced-fallback control, the outline-triangle count at 0 and 1, and the unit test of the bake's corner records; the positive and negative controls above stand in for them.
- **Lives in**: [`render-model.md`](../../../research/parity/drawing/render-model.md), Ruled out.

## 2026-12-02: the cost of the prototype

- **Question**: what the walk on the world would add to the streamed world and to lavapipe's render time ([plan](plan.md), step 3).
- **Method**: the same prototype; `LOCATION`'s whole render at `DBG_WORLD_WALK=0` and `1`, alternated, two runs each ([`timing.py`](timing.py)); stream sizes from `DBG_WORLD_WALK_FRAMES` ([`raw/census.txt`](raw/census.txt)) and world sizes from `DBG_WORLD_WALK_LOG` ([`raw/timing.txt`](raw/timing.txt)).
- **Result**:
  - **Static world**: un-welding adds no vertex on `LOCATION`: the baked remainder holds 318,835 vertices and the shared meshes 89,506 at both 0 and 1, since no corner of the three walked polygons was shared with another triangle.
    The six other films have nothing to un-weld.
  - **Stream**: the prototype's corner buffer, one 32 B record per streamed vertex, adds a mean 96,402 B and at most 407,584 B a frame to a stream of 168,703 B mean and 713,272 B at most (vertices and apexes); a design that streamed only walked corners would add at most 3 records, 96 B, and only on nine frames.
  - **Time**: `LOCATION`'s whole render took 46.1 and 45.9 s at 0 and 47.8 and 46.3 s at 1 (mean +2.3%, one container, two runs each), a gap no larger than the spread between runs, so it is not attributed.
  - Measured on `LOCATION` alone, the only film with anything to walk; the other six stream no corner record that is not zero, and the plan's per-film comparison against ADR 0060's 4.61 MiB a frame was not made.
- **Verdict**: control; no change to adopt.
- **Lives in**: this journal; the finding is the census's.
