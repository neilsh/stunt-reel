# Journal

## 2027-01-01: actor lights in palette entries 216 and 217

- **Question**: can all actor faces in 216 and 217 draw unlit, or do some shapes paint matte surfaces with them ([#3920](https://github.com/neilsh/stunt-reel/issues/3920))?
- **Method**: on `57560d4` at 320x200 on lavapipe.
  Every `SUPERSET.ALL` shape was drawn with `shape-views` (front, back, iso), once from `main` and once from this branch.
  The drawings that differ were compared for the shapes that the 2026-12-19 community shape catalogue's per-film files place as actors (74 shapes); the stock vehicles and aircraft were first drawn with a temporary shader edit that painted the two entries magenta.
- **Result**: on cars and aircraft, the faces and discs in view are tail, roof and front lamps, a taxi's roof sign, jet nozzles and UFO lights, with no matte paint seen.
  Elsewhere they are missile exhausts, muzzles, military vehicles' lamps, bar, theatre, neon and gas station signs, traffic lights, the Statue of Liberty's torch, and small marks on a smoke stack and a radio tower.
  Three may be paint and not lamps: billboard lettering, the Mechanical Bull's eyes and a panel on the back of the SCUD Launcher.
  They now draw at their palette colour, which the original's night term leaves undarkened too.
  The plan's fallback to discs only is for stock cars or aircraft using the entries as paint, which was not seen, so the whole range 216 to 218 is exempt on actors (option A).
  Community films' own shapes were not checked.

![Six of the stock shapes, modern look before and after](images/stock-shapes-before-after.png)

The other actor shapes that differ, each before and after: [signs and missiles](images/actor-shapes-signs-missiles.png), [military and props](images/actor-shapes-military-props.png), [buildings](images/actor-shapes-buildings.png).

## 2027-01-01: renders before and after

- **Question**: do the saucer's underside strips read as amber, and what else moves?
- **Method**: `stuntreel --headless` at 320x200, `main` at `57560d4` against this branch, on lavapipe.
- **Result**: at `id5-id5-2` 14643 152 pixels change in the modern look, and the Mode 13h page is identical.
  At ticks 100, 400, 800, 1500 and 2500 of the eight `VAULT` films (the ticks each film reaches), one modern frame changes: `INTRO` 2500, 54 pixels.

![id5-id5-2 14643: Mode 13h, modern before, modern after](images/id5-id5-2-14643-saucer.png)
