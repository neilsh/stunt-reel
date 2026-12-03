---
summary: "A raised world prop vertex near the eye's height far off slides along a grazing ray far nearer or farther; it keeps its own depth outside 90% to 102% (LOCATION's chevron #1684, tower marks #1692)."
sidebar_label: "Raised prop slides"
---
# Parity: Raised World Props and the Grazing Slide

* **Scope**: why a world prop drawn behind a nearer face shows through it in the Mode 13h look, and the bounds that stop it; the slide itself is [`truncated-vertices.md` § 2](truncated-vertices.md#2-the-slide-plane).
* **Sources**: cloud lavapipe renders and sweeps at `main` `a9b2311` (§ 1, § 2) and `db9feda` (§ 3), the store's shape plane, `stuntreel sod-trace` and temporary prints of the placed meshes.
* **Evidence tier**: `[Bounded Observation]` throughout.

## 1. The chevron on LOCATION's mountain

`playone_vertex` slides every world-mesh vertex along its snapped pixel's ray to the horizontal plane through it.
A vertex just below the eye's height far off lies where that ray grazes the plane, and truncation toward the centre, under a view pitched down past it, moves it down and pulls it far nearer.
On `location` 1222 to 1299 the tunnel portal's roof on the far side of mountain shape 0x644 (faces 7 to 9, indices 165 and 150; corners 31.6 to 32.5 m up and 450 to 480 m off, the eye at 34.4 m) slides to about 260 m and draws a white chevron over the mountain's near face, about 365 m off, where the capture shows the mountain's grey.
The diagnostic look, unsnapped, draws none.
The shape plane names the shape `0x0645`, the id plus one.

_Source: [the chevron is shape 0x644's tunnel roof](../../../work/2026-12/1684_location-mountain-chevron/journal.md#2026-12-03-the-chevron-is-shape-0x644s-tunnel-roof-pulled-in-front-by-the-slide)._

## 2. The bound

A world prop vertex more than 1 m above the ground plane, in no decal tie, that the slide would pull nearer than 90% of its own depth keeps its snapped pixel at its own depth (`held_prop_slide` in `mode13h.wgsl`); vertices nearer the ground keep the whole slide and their tie with the ground and terrain.
It removes the chevron; `location` rises by 0.0003, `ctry` by 0.0001, every other film moves by under 0.0001 (`intro` −0.00003) and no frame falls by more than 0.005.
That misses the heuristic adoption bars, which the owner waived ([ADR 0065](../../../docs/adr/0065-a-raised-world-prop-is-not-slid-far-toward-the-eye.md)); `draw_order.rs` pins it with ramps behind a wall.

_Source: [the bound narrowed](../../../work/2026-12/1684_location-mountain-chevron/journal.md#2026-12-03-the-bound-narrowed-to-steep-facets-or-to-raised-vertices), [implemented](../../../work/2026-12/1684_location-mountain-chevron/journal.md#2026-12-03-the-raised-prop-bound-implemented-on-the-owners-waiver)._

## 3. The tower behind the mountain

On `location` 1222 to 1299 a dotted column of red marks (indices 18 and 20) shows above the chevron where the capture shows the mountain's grey.
They are the legs of shape 0x295, a suspension-bridge tower at (-3328, 0, -1092), 268 m beyond mountain 0x644's centre and about 700 m from the eye, drawn through the mountain's near face.
The face, not the tower, moves: where truncation toward the centre moves a vertex just above the eye's height down, under a view pitched down past it, the snapped ray meets the horizontal plane far beyond the vertex, and the face's depth interpolated from it passes behind the tower.
Which vertex of the mountain is pushed was not printed (`[Hypothesis]`: an upper corner of its near face); at 1233, holding every world prop vertex the slide pushes farther removes the marks, and holding only those it pulls nearer leaves them.
`held_prop_slide` therefore also keeps a raised vertex in no decal tie at its own depth where the slide would push it beyond 102% of it; the marks go at 1233 and 1266, six films rise by 0.0002 to 0.0014, `balloon` is level and no frame falls by more than 0.005.
That misses the heuristic bars too, and adopts on the owner's waiver ([ADR 0065](../../../docs/adr/0065-a-raised-world-prop-is-not-slid-far-toward-the-eye.md)); `draw_order.rs` pins it with ramps rising just above the eye in front of a tower.
Zeroing every world prop's `list_rank` leaves the marks: 0x295, 2 spheres in 141 places, is not list-ranked.

_Source: [the marks are a bridge tower](../../../work/2026-12/1692_location-tower-marks/journal.md#2026-12-03-the-marks-are-a-bridge-tower-behind-the-mountain-which-the-slide-pushes-back-past-it), [the push bound](../../../work/2026-12/1692_location-tower-marks/journal.md#2026-12-03-a-raised-world-props-slide-that-pushes-a-vertex-farther-is-bounded), [tightened](../../../work/2026-12/1692_location-tower-marks/journal.md#2026-12-03-the-push-bound-tightened-to-100-and-102)._

## Ruled out

* **Bounding every world prop's slide toward the eye** (§ 2): at 50%, 70% or 90%; at 90% it removes the chevron but lowers `ctry` by 0.0009, far flat props losing their tie with the ground along the horizon of `ctry` 661 ([journal](../../../work/2026-12/1684_location-mountain-chevron/journal.md#2026-12-03-a-world-props-slide-that-pulls-a-vertex-nearer-is-bounded)).
* **Bounding only steep facets' vertices** (§ 2): at 90% it lowers `ctry` by 0.0001 and `traintnl` by 0.00005, `location` 276 falling 0.0141, and leaves the chevron's flat middle face ([journal](../../../work/2026-12/1684_location-mountain-chevron/journal.md#2026-12-03-the-bound-narrowed-to-steep-facets-or-to-raised-vertices)).

* **The tower's marks as a list-order depth** ([#1692](https://github.com/neilsh/stunt-reel/issues/1692), § 3): 0x295 is not list-ranked, and zeroing every world prop's rank leaves the marks ([journal](../../../work/2026-12/1692_location-tower-marks/journal.md#2026-12-03-the-marks-are-a-bridge-tower-behind-the-mountain-which-the-slide-pushes-back-past-it)).
* **A push bound at 105% to 150%, or at 100%** (§ 3): 105% clears the marks at 1233 and 1266 but scores 0.0002 under 102% on `land`, 111% leaves a pixel of them and 150% all of them; 100% lowers 24 `location` frames by 0.0050 to 0.0101 ([journal](../../../work/2026-12/1692_location-tower-marks/journal.md#2026-12-03-the-push-bound-tightened-to-100-and-102)).

## Open questions

* **`location` 3598 to 3752**: the bound raises 13 of these frames by 0.0055 to 0.0335, not examined; `[Hypothesis]` another far raised prop the slide had pulled in front.
