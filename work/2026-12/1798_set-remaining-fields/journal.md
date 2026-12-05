# Journal: the remaining `.SET` editor fields

## 2026-12-05: time of day, initial view, tuning bytes and the shadow and explode bits

**Question**: how the header stores the time of day, which header bytes hold flight tuning, and which prop-flag bits are the editor's SHD and EXP switches ([#1798](https://github.com/neilsh/stunt-reel/issues/1798)).

**Method**: on commit `902713c`, `corpus/stuntisl/NEV_001/STUNT.EXE` unpacked with `python python/scripts/unlzexe.py` to `build/re/stunt.img` (248,460 bytes; DGROUP at image `0x14860`, the header loaded to DS `0xC79C`, so header byte `h` is DS `0xC79C + h`).
`mise run re-tool -- xref <DS offset> --image build/re/stunt.img --code-end 0x14860` for every DS offset `0xC7C9`–`0xC7EE` (header `0x2D`–`0x52`), then `disasm` of `0x3840`–`0x38C0`, `0xDF90`–`0xE000`, `0xE190`–`0xE1E0`, `0xD2F4`–`0xD330` and `0xE09D`–`0xE140`; DS strings and dialog-control words read with a short Python reader.
Then `mise run typeset-flip` (with its new `--header` option) on `corpus/stuntisl/SETS/BALLOON.SET` with the install's `TYPESET.EXE` (MD5 `40a0c481…`) under DOSBox-X 2026.10.01 built by `mise run dosbox-x-build`: `--header 0x1E-0x26,0x2D-0x30,0x36-0x51` (372 variants), and `--slots 0,1 --offsets "" --bits 0x02:5,0x03:2,0x02:3` (6 variants).
Corpus counts over the 36 sets in `corpus/stuntisl/SETS/`.

**Result**:

*Time of day.*
The time dialog (`0xE09D`) decodes the header word at DS `0xC7CA` (header `0x2E`) with `0xD2F4`: `mul` of `word + 0x8000` by 1440, the high word divided by 60, hours in `AL`, minutes in `AH`; the hour and minute arrows wrap at 24 and 60 (`0xE0B7`–`0xE0F3`).
On OK, `0xD303` encodes `h × 60 + m` as `(minutes × 65536 + 0xFFFF) / 1440 − 0x8000` and `0xE1B6` stores it; the flight start (`0x38AC`) copies the word to DS `0xB730`.
This is the event `set time` operand's encoding ([`set-events.md`](../../../research/formats/auxiliary/set-events.md)), with the editor's rounding: 12:00 is `0x002D`, 15:00 `0x202D`, 9:00 `0xE02D`.
The 36 retail sets store 9 values, which decode to 12:00 (`0x002D`, 25 sets), 15:00 (`0x202D`, 4), and once each 9:00, 6:00, 10:30 (the `0x?02D` the editor writes), 1:00 (`0x8AD8`), 5:00 (`0xB582`), 13:00 (`0x0AD8`) and 14:57 (`0x1FA4`); the last four are not words `0xD303` produces.
TYPESET agrees: `BALLOON.SET` stores `0xF02D` and prints `Time of Day :10:30`; each of the 15 flips of `0x2E`–`0x2F` that print a change prints the decoded time (`0x2F` = `0x00` prints 12:00, `0x70` 22:30, `0xE0` 09:00; `0x2E` = `0xFF` prints 10:35).

*Initial view is header `0x30`, not `0x3E`.*
DS `0xC7CC` (header `0x30`) is the `Camera` list control at DS `0x4620`, whose rows are the strings at DS `0x385E`: `Pilot CP`, `Pilot no CP`, `Left side`, `Right side`, `Rear`, `Bomb`, `Spotter` (`0xDFDE` loads it, `0xE1BF` stores it).
The flight start `0x3859` reads it: 0 leaves the cockpit on, 1 clears DS `0x8E66` (the cockpit), 6 sets DS `0x8EA0` (the spotter view), and 2 to 5 store `value − 1` (5 as 6) in DS `0x91D4`.
The retail sets store 0 in 24, 6 in 10 and 1 in 2; TYPESET prints it as `Init Play View` (`Spotter` for `BALLOON.SET`'s 6, `Pilot w/Cockpit` for 0, `Left Side` for 2, `Back` for 4).
Header `0x3E`, where `set.ksy` placed `initial_view_mode`, has no reference and no flip of it prints a change; it is 0 in all 36 sets.

*The tuning bytes.*
No instruction found reads DS `0xC7D2`–`0xC7ED` (header `0x36`–`0x51`) by offset: the one hit, at `0x13042`, decodes from the middle of another instruction.
All 28 bytes are 0 in the 36 retail sets, and none of the 8 single-bit flips and two fills of each prints a change in TYPESET.
So `reserved_settings` holds nothing `STUNT.EXE` or TYPESET reads by offset; the handbook's flight tuning is not shown to live there.
The same holds for `0x1E`–`0x26` and `0x2D`: no flip prints a change, and no reference to `0x2D` (DS `0xC7C9`) was found.

*Shadow and explode.*
On `BALLOON.SET` props 1 and 2, flipping `+0x02` bit 5 prints `Explosion: Off->On`, `+0x03` bit 2 prints `Shadow` toggled, and `+0x02` bit 3 prints `Collision` toggled, with no other change in all 6 variants.

## 2026-12-05: collision-window size is the shape

**Question**: where a collision window's size is stored (handbook p.96: vertical 10×2 to 36,000×36,000, horizontal to 6,000×6,000, spheres radius 1 to 15,000).

**Method**: [`prodtool_collision.py`](prodtool_collision.py) printed each of `corpus/stuntisl/RES/PRODTOOL.RES`'s 163 items with its name (string `k − 1` for item `k`, [`res.md`](../../../research/formats/res.md)), its `.SOD` header and collision list ([`sod.md` § 2.3](../../../research/formats/sod.md#23-collision-list)); a check compared each named size with the box's two larger extents, and a sphere's radius with `bounding_size`, both converted as `units / 2^scale_index × 10` (editor units, 10 to the metre).
A count of shape ids `0x3Axx` in the props of the 36 retail sets.

**Result**:
The archive holds one shape per size: items 2–37 and 123–127 are named `00010X00002` to `36000X36000`, 40–75 `hz 0010X0002` to `hz 6000X6000`, 76–122 `Sphere 00001r` to `Sphere 15000r` (47 radii, 114–122 out of order), and 129–164 `vt 0010X0002` to `vt 6000X6000`; 38 and 39 are `Camera#1` and `Camera#2`, 128 `Smoke`.
So a prop's size is its shape id at prop `+0x04`; no other field holds it.
Each rectangle's collision list is one box (type 2) a few units thick on one axis: the unprefixed ones are thin in `z`, the `hz` ones in `y` (horizontal) and the `vt` ones in `x`, so the unprefixed and `vt` families are the two vertical orientations.
Every sphere has no collision list, and its `bounding_size` converts to its named radius in all 47.
The named sizes match the box extents in 108 of the 113 rectangles, and the converted radius in all 47 spheres, to 3%; the five rectangles that do not:
`36000X36000` (item 127) carries `6000X6000`'s box at scale 2, so it collides as 47,990 units square; and `vt 0250X0062`, `vt 0250X0083`, `vt 0250X0125` and `vt 0250X0250` (145–148) carry the boxes of 250×125, 250×250, 250×62 and 250×83, the names permuted.
The named sizes are in editor units, which the handbook calls feet.
The retail sets use 67 distinct `0x3Axx` ids; the most used are `0x3A26` (`Camera#1`, 141 props) and `0x3A25` (`06000X06000`, 48).
