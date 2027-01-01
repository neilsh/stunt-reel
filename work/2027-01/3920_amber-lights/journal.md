# Journal

## 2027-01-01: actor lights in palette entries 216 and 217

- **Question**: can all actor faces in 216 and 217 draw unlit, or do some shapes paint matte surfaces with them ([#3920](https://github.com/neilsh/stunt-reel/issues/3920))?
- **Method**: on `57560d4` at 320x200 on lavapipe.
  Every `SUPERSET.ALL` shape was drawn with `shape-views` (front, back, iso), once from `main` and once from this branch.
  The drawings that differ were compared for the shapes that the 2026-12-19 community shape catalogue's per-film files place as actors (74 shapes at 180-pixel tiles); the stock vehicles and aircraft were first drawn with a temporary shader edit that painted the two entries magenta.
- **Result**: on cars and aircraft, the faces and discs in view are tail, roof and front lamps, a taxi's roof sign, jet nozzles and UFO lights.
  One is paint: the Range Rover's front number plate lettering, drawn with lines in 217.
  Elsewhere they are missile exhausts, muzzles, military vehicles' lamps, bar, theatre, neon and gas station signs, traffic lights, the Statue of Liberty's torch, and small marks on a smoke stack and a radio tower.
  Three may be paint and not lamps: billboard lettering, the Mechanical Bull's eyes and a panel on the back of the SCUD Launcher.
  They now draw at their palette colour, which the original's night term leaves undarkened too.
  The plan falls back to discs only if stock cars or aircraft use the entries as plain paint.
  The whole range 216 to 218 stays exempt on actors (option A) despite the plate: the original's night term leaves its lettering undarkened, and discs only would leave tail lamps, roof lamps and jet nozzles sun-lit.
  Neil chose to keep the plate lit ([PR 3938](https://github.com/neilsh/stunt-reel/pull/3938), 2027-01-01).

![Range Rover front, modern look before and after](images/range-rover-plate.png)
  Community films' own shapes were not checked.

![Six of the stock shapes, modern look before and after](images/stock-shapes-before-after.png)

The other actor shapes that differ, each before and after: [signs and missiles](images/actor-shapes-signs-missiles.png), [military and props](images/actor-shapes-military-props.png), [buildings](images/actor-shapes-buildings.png).

## 2027-01-01: renders before and after

- **Question**: do the saucer's underside strips read as amber, and what else moves?
- **Method**: `stuntreel --headless` at 320x200, `main` at `57560d4` against this branch, on lavapipe.
- **Result**: at `id5-id5-2` 14643 152 pixels change in the modern look, and the Mode 13h page is identical.
  At ticks 100, 400, 800, 1500 and 2500 of the eight `VAULT` films (the ticks each film reaches), one modern frame changes: `INTRO` 2500, 54 pixels.

![id5-id5-2 14643: Mode 13h, modern before, modern after](images/id5-id5-2-14643-saucer.png)
