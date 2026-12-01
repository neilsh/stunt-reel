# Journal

## 2026-12-01: the first catalog of the ten vault films

`[Bounded Observation]`, 2026-12-01, this branch on `main` at `ad98288` (the catalog records commit `ad98288e`, the branch's base, since the change was not yet committed), lavapipe, cloud session (4 cores).

**Method.**
`mise run cloud-assets -- fetch corpus-stuntisl corpus-freeflight`, then `mise run shape-catalog` with its defaults: the 2,516 stock shapes of `corpus/stuntisl/RES`, the ten `VAULT/*.FLM` films with FreeFlight's `SIDATA`, every tick at 320x200 with 185 viewport rows, written to `<data root>/catalog/shapes/`.
The run took 4 min 37 s including a cold release build; the ten films rendered in 122 s together (LOCATION 43.0 s, 8,266 pages, the longest).
Every figure below was read from that run's `shapes.json` with a short Python script over its `shapes` rows (`pixel_ticks`, `rank`, `films[].role`, `films[].pixel_ticks`, `films[].shadow_pixel_ticks`, `films[].placed`, `kinds`, `geometry.families`).

**Results.**
- Every one of the 2,516 shapes walked without a stop and decoded.
- `PLANES.RES`: 55 shapes, 2,873 `POLYZ` and 5,094 `GVPOLY`/`GVPOLY16` (63.9 % Gouraud), 54 with some Gouraud, the issue's census exactly.
  `GAME.RES` 112 flat and 99 Gouraud (46.9 %, 3 of 16 shapes), vehicles 7,304 flat and 429 Gouraud (5.5 %), military 4,870 and 203 (4.0 %), structures 7,410 and 16, miscellaneous 2,836 and 13, actors 4,133 and 0; no scenery file reaches 1 %.
- 1,193 shapes draw at least one body pixel in some film; 292 more are placed by a film and never seen; the rest no vault film places.
- Body pixel-ticks over every film: 587,978,125.
  Scenery holds 86.7 % of them and actors 13.3 %; actor shadows add 11,571,972 pixel-ticks, counted apart.
- The ranking reaches 50 % of the body pixels at row 18, 80 % at row 90, 90 % at row 203 and 99 % at row 656.
- Of the top 40 rows, 31 are scenery items, which have no name string, and 9 draw as actors: Police Car, Hot Air Balloon #1, Fokker DR.1, Sopwith Camel, Black Hawk Heli.#2, Paraglider, Catering Truck #1, F16C Falcon and Amtrak Car.
- The top row, `0x0398` (`SCENERY2 #151`), alone holds 18.3 %, in five films.
- Among actors the Police Car (BOMB) holds 18.3 % of actor pixels and the hot-air balloon (BALLOON) 14.2 %.
- No film has a prop-layer pixel without a shape word.
