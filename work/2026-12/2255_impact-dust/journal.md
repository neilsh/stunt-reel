# Journal: dust and debris at ground impacts in the modern look

## 2026-12-10: prototype options B ring, C ring-debris, D spray

- **Question**: which dust look reads best at ground impacts guessed from actor motion and at explosions on the ground, beside today's modern look (no dust)?
- **Method**: hidden switch `stuntreel --look modern --dust none|ring|ring-debris|spray` on this branch; `DBG_IMPACTS=1` prints the guessed impacts as CSV.
  An impact is a non-view slot whose shape's lowest extent corner is within 1.5 m of the terrain, falling at 3 m/s or more over the tick before, its fall at least halved over the tick after, its velocity changing by 4 m/s or more, and moving under 120 m/s either side (faster is a cut or a reused slot); one a slot per 50 ticks.
  An explosion raises dust when its anchor is within its cel's side of the ground.
  The dust takes the palette colour of what is drawn on the ground there: a prop lying on the terrain (sand, field, road) first, else the terrain patch the walk paints last.
  Census: the 7 reference films, INTRUD2, and every film under `corpus/siarchive/Films` (421, `SUPERSET.ALL` where a film has no archive).
  Clips: 640x400, `--fps 50`, lavapipe in a cloud session, joined 2x2 with ffmpeg `xstack`, at real speed and a third.
- **Result**:
  - *Census*: 2 reference films and INTRUD2 have impacts (INTRO 11, all `0x0101` gunfire hitting the sand; BOMB 3, eggs on the road, one the fried egg `0x010F`; INTRUD2 10, soldiers and a tank thrown by explosions); CTRY, LAND, BALLOON, TRAINTNL and LOCATION have none.
    The community films give 1,458 over 206 films.
    Ruled out on the way: the origin alone (bullets 90 m/s after "landing" and slot jumps of thousands of m/s), the shape's radius as the height margin (a helicopter flying low over water and a field, ACCIDENT 559 and BHCHASE).
    Left in, for Neil to judge: BHCHASE's helicopter skimming the field (its skids dip below the ground) and INTRO's bullets.
    Ground colour: INTRO's sand is a prop lying on a green terrain patch, so the terrain patch alone gave green dust on sand.
  - *Clips* (`/mnt/project-files/2255-impact-dust/`): `intro-2x2-*` (gunfire then the low explosion, 2675..=2800), `ctry-2x2-*` (840..=960), `intrud2-2x2-*` (8455..=8610), `bomb-2x2-*` (3330..=3440), with stills and the census CSVs.
- **Verdict**: C `ring-debris`, picked by Neil on the card on 2026-12-10, a visual choice from the clips; B and D set aside on looks.
  Production makes it always on in the modern look with no switch (Neil's decision on #2255), drops B and D, and keeps the impact rule and the ground colour as above.
- **Lives in**: `crates/stunt-core/src/scene/impact.rs`, `crates/stunt-render/src/particles/dust.rs`, [`docs/modern-look-particles.md`](../../../docs/modern-look-particles.md#dust-and-debris).
