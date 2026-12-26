---
title: "Marks: the last check"
---

# Marks: the last check (#3579)

`print_raised_faces` was run on every row on `main` at de7f12d: 2,086 lines.
It was run again at 1a3c021, which had redrawn some rows, and the lines that changed were read the same way.
Every raised face was drawn highlighted on one to three rows of each recipe and kind that the tool lists, and compared with the batch records.
The batches had missed four marks.
Faces on rows not drawn were matched by recipe, kind and colour.
Marks that a batch record leaves raised on purpose, such as the carrier deck lines, stay so.
The overlap list, `data/open/rules/coplanar-overlaps.toml`, is empty.

## Missed marks, now flat

| Kind | Piece | Verdict |
|---|---|---|
| building `farm_complex` | centre dashes of the road, 15 mm over it | painted |
| building `portable_toilet` | door, handle and two louvres, about 6 mm and more off the cabin | painted |
| building `roadhouse` | star on the blade sign, 34 mm | painted |
| pole `smokestack`, octagonal | cleanout panels on the pedestal, 80 mm | painted |

## Candidates and recipes with no line in a batch record

| Kind | Piece | Verdict |
|---|---|---|
| `plane`, every row | gear, wheels, hubs, struts, canopies, turrets | raised: solid parts; its insignia and panel lines were already decals |
| `hill`, every kind | no candidate | none |
| egg `hen` | no candidate | none |
| building `house`, `town_hall`, `castle`, `firehouse` | wall pieces and gable ends 1 mm in front of another colour | cut: one of two solids stands back so that the two share no plane (#3588) |
| building `bull_bar` | bull's head and nostrils | raised: parts of the sculpture |
| building `bull_bar` | the entrance wall, 23 to 46 mm in front of the buried ends of the step and lanterns | no mark: already colours of the wall's own faces |
| building `long_lodge` | veranda posts and rails | raised: timbers |
| building `park_gate` | lamp on the barrier | raised: a lamp |
| building `phone_booth`, `portable_toilet` | roof caps and vent collar | raised: structure |
| building `plain_block` | hoop round the barrel | raised: a hoop |
| building `spired_hall` | ledge under the spires | raised: a ledge |
| building `roadhouse` | parapet ledges | raised: ledges |
| gravestone `cross`, `slant` | carved pieces on the stone | raised: carving |
| pole `race_pylon` | collar under the globe | raised: a collar |
| bridge `pier_wall` | the deck's end, 1 mm over the pier cap | raised: the deck slab rests on the pier |
| pole `utility_pole` | box on the pole | raised: a fitting |
| vehicle `tow_truck`, `pickup` | flat deck | raised: the deck itself |
