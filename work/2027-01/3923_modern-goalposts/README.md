---
title: "fix(render): LOCATION's goalposts vanish in the modern look"
started: 2027-01-01
issue: 3923
outcome: "fixed on lavapipe: the outline of a side of a game bar is no longer culled by its normal; RTX 4070 and patch3 untested"
---

# fix(render): LOCATION's goalposts vanish in the modern look

#3866's back-face outline cull dropped `LOCATION`'s goalposts, bars of game faces 12.5 cm wide whose drawn faces have normals pointing away.
See [`journal.md`](journal.md).
Open: the uprights are still darker than the original ([#3762](https://github.com/neilsh/stunt-reel/issues/3762)).
