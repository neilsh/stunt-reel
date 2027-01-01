# Journal

## 2027-01-01: actor lights in palette entries 216 and 217

- **Question**: can all actor faces in 216 and 217 draw unlit, or do some shapes paint matte surfaces with them ([#3920](https://github.com/neilsh/stunt-reel/issues/3920))?
- **Method**: on `57560d4` at 320x200 on lavapipe.
  Every `SUPERSET.ALL` shape was decoded leniently and its corners in 216 and 217 listed.
  Those placed as actors in the 2026-12-19 community shape catalogue, and the stock vehicles and aircraft, were drawn with `shape-views` through a temporary shader edit that painted the two entries magenta.
- **Result**: in the views drawn, the flat faces and discs are tail, roof and front lamps, a taxi's roof sign, jet nozzles, UFO lights and the C&W Bar's sign, with no matte paint.
  Lines in the two entries were not told apart in the views.
  Community films' own shapes, and scenery shapes placed as actors other than the C&W Bar, were not checked.
  So the whole range 216 to 218 is exempt on actors (option A of the plan).

![Stock shapes, modern look before and after](images/stock-shapes-before-after.png)

## 2027-01-01: renders before and after

- **Question**: do the saucer's underside strips read as amber, and what else moves?
- **Method**: `stuntreel --headless` at 320x200, `main` at `57560d4` against this branch, on lavapipe.
- **Result**: at `id5-id5-2` 14643 152 pixels change in the modern look, and the Mode 13h page is identical.
  At ticks 100, 400, 800, 1500 and 2500 of the eight `VAULT` films (the ticks each film reaches), one modern frame changes: `INTRO` 2500, 54 pixels.

![id5-id5-2 14643: Mode 13h, modern before, modern after](images/id5-id5-2-14643-saucer.png)
