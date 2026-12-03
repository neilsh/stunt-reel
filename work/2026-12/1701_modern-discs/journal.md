# Journal: modern-look OP_PERFDISK discs

## 2026-12-03: disc census and the ground rule

- **Question**: which shapes hold `OP_PERFDISK` discs, how big are they, which way do they face, and in which colour families, so a rule can tell a wheel from a ground disc?
- **Method**: `mise run shape-catalog` over `corpus/stuntisl` for the per-shape disc counts and colour families; a throwaway dump (not committed) over the same decoded shapes listing each disc's palette index, radius (the length of a rim corner's vector to its centre, `tessellate.rs`) and how level its plane is (`|n.y|`).
- **Result**: the catalog lists 232 shapes with discs, from planes' wheels and roundels to vehicles' wheels, signals and clouds.
  The dump finds 2314 distinct discs (by shape, index, radius and tilt); 94 lie within 15 degrees of level.
  Every upright disc of 8 m and more belongs to the clouds (`0x3F0F` to `0x3F12`, greys 33 to 47, up to 563 m) or to the `RES 0x3A` items, which the catalog does not list as stock shapes; no vault film shows a cloud.
  Level discs of 2.5 m and more: `0x064A` (50 m, index 11, scenery in seven vault films), `0x07C6` (LOCATION's ground circle, 18 m, index 74), the Horsetrack `0x403D` (15.6 m and 7.8 m), `0x0704` (4.5 m, grass), the Circus Tent `0x401D` (3.8 m and 2.8 m), the UFO `0x4160` (3.0 m, index 216) and `0x071E` (3.0 m, grass).
  INTRO's triplane wheels (`0x7F04`) are upright, 0.06 m and 0.09 m in the decoded shape, in indices 3 and 6 (tyre) and 21 and 23 (hub).
- **Adopted**: a disc is plain, lit as a flat facet with no rim band or highlight, when it is at least 8 m in radius, or drawn as scenery (below layer 16), level within 15 degrees and at least 2.5 m; any other is an actor disc.
  So the clouds and LOCATION's ground circle are plain, and the UFO's 3 m sky-water belly and the Circus Tent's discs are actor discs when drawn as actors; drawn as scenery they would be plain.
  A disc in a pre-shaded (`SHADE*`) colour keeps its flat colour and, having no facet, takes no cast shadow either, where other pre-shaded polygons do (review of #1732).
  A plain disc takes no water glint, even in the sky-water family (208 to 239): the only level sky-water disc of 2.5 m or more is the UFO's belly, an actor disc when drawn as an actor, so the census gave no ground water disc to glint.
  The radius is measured in the fragment, from how fast its position and its offset over the radius change across the screen, so it is in metres after the actor's own scale.

## 2026-12-03: pictures

- **Method**: `stuntreel --headless --look modern --width 1280 --height 960 --tick-range T..=T -o` on `corpus/stuntisl/VAULT` (`--game`, `--sidata` the FreeFlight `SIDATA`), once with `main` at `031d10c` and once with this change, canonical lavapipe in a cloud session; INTRO tick 1054 with and without `--sun-shadows`, LOCATION tick 5985 with `--sun-shadows`.
  Each picture is `main` on the left and this change on the right.
- **Result**: [`images/intro-1054-wheels.png`](images/intro-1054-wheels.png), the triplane's wheels scaled up 3x: the hubs and tyres take the fill and a darker rim band; the sun in INTRO stands high, so upright wheels take little direct light and read darker than their flat palette colour.
  [`images/intro-1054-wheels-sun-shadows.png`](images/intro-1054-wheels-sun-shadows.png): the same under `--sun-shadows`; the wheels now also take the wing's cast shadow, as the wings' undersides do.
  [`images/location-5985-ground-circle-sun-shadows.png`](images/location-5985-ground-circle-sun-shadows.png): Stonehenge's sand circle (`0x07C6`) takes the stones' cast shadows, which it did not before.
  Without `--sun-shadows` LOCATION tick 5985 renders byte-identical: under a high sun a level disc's light is capped at its palette colour, as before.
