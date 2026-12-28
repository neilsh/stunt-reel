# Films as text: journal

## 2026-12-28: the interp word order

`flm.md` §§ 3.3 and 3.4 and `flm_slice.ksy` gave `interp`'s angle words as `rx, ry, rz`, while `FlmPlayer` and `FlmDocument` read them as `rz, rx, ry`.
The test, on the ten films of `builds/patch3/VAULT`: for each drawn slot with `SIF_MOVES` and `SIF_ROTATES` that moved 2 to 200 m horizontally since its last `interp` at an earlier tick (pairs at one tick are skipped, which leaves `BALLOON` and `PLANES` with none), compare the direction of travel with the heading `180° − word` of each reading.

| Film | Samples | `rz, rx, ry`: median heading error | `rx, ry, rz`: median heading error |
| --- | --- | --- | --- |
| BOMB | 236 | 0.1° | 0.7° |
| CTRY | 76 | 0.2° | 123.0° |
| HIGHWAY | 62 | 0.1° | 6.6° |
| INTRO | 370 | 0.0° | 15.7° |
| LAND | 106 | 0.0° | 90.0° |
| LOCATION | 304 | 0.0° | 44.8° |
| TOD | 171 | 0.0° | 90.0° |
| TRAINTNL | 102 | 0.1° | 95.3° |

The player is right and the two pages were wrong.

## 2026-12-28: what the corpus showed about exporting

The spec ends an actor's life at every `create` on its slot.
Films make a running object again with a `create` in slice after slice: `001.FLM` does so for every explosion.
Read that way, one explosion became dozens, and dozens of films did not build again, nearly all for want of slots.
The exporter now ends a life only when a `create` moves the object over 0.5 m, or an explosion's animate word falls, and 2 films still did not build.
Those 2 (`ACCIDENT.FLM`, `REECE.FLM`) make more explosions within 32 ticks than a build can hold, so the later ones are dropped and counted.

With both rules, the 434 films `FlmDocument` reads export, pass `check` and build again; `SR71FLM.FLM` is cut short and refused.
The measure is `mise run test-corpus`'s `export_corpus_test`: the distance on a 320 by 200 screen between each actor and its rebuilt self, each seen by its own film's camera, at every tick the original has a slice.
Only actors the original draws on screen are measured.
One with no rebuilt self is counted as missing and left out of the median; 0 of 1,909,623 were.

| Films | Median of each film's median | Worst film's median |
| --- | --: | --: |
| The 12 vault files of the game and its demo (10 films) | 1.2 px | 2.23 px (`LAND.FLM`) |
| All 434 | 0.49 px | 36.2 px (`egalloc9.FLM`) |

20 of the 434 are past 2.5 px.
`script export` of `TRIP.FLM`, the slowest, takes about 3 s in a release build.

Editing by text: in `INTRO.FLM`'s export, the second scene was lengthened by 2 s and every time from 3.3 s on moved by 2 s.
In stills with open models the truck's crash came 2 s later and looked as it had.
Path and angle rows hold seconds, not marks, so moving one crash meant moving those rows too, not one mark.

## The schema (#3815)

The schema is draft 7.
`taplo lint` and `tombi lint` (from `uvx`, 2026-12-28) each passed the example and refused it with an unknown field added.
Draft 2020-12, which `schemars` writes by default, was not tried.
The loader also takes a table written as an array in field order, such as `guns = [["camel", 3.5, "hit", 8]]`; the schema refuses that, and the format page does not allow it.
