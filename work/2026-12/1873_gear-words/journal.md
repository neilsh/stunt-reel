# Journal: what bank words 0x18 and 0x1A turn

## 2026-12-06 Words 0x18 and 0x1A swing landing-gear legs

The issue read the `ROTX`/`ROTZ` uses of words `0x18` and `0x1A` as control surfaces.
Decoding the shapes in pose says they are the landing gear.

Method: [`pose_dump.rs.txt`](pose_dump.rs.txt), run as a scratch `stunt-core` example, decodes a loose `.BIN` from `corpus/siarchive/SITools/OBJECTS/Planes/` with `decode_sod_posed` (`DecodeMode::Lenient`, `ShadeLight::WORLD_0X2D`) at rest and with word `0x18` or `0x1A` set to `0x2000` (+45°) and `0xE000` (−45°), every other word 0.
[`draw.py.txt`](draw.py.txt) plots top, side and front views, the triangles a pose removes in blue and the ones it adds in red.
Ten planes were decoded (`A6WGEAR`, `BONANZ2`, `CRSRGX`, `F16X`, `F4_WGEAR`, `FLYDUCK`, `HAWKG`, `SR71GX`, `U2X`, `ZEROG`); five sheets were read: `F16X`, `ZEROG`, `CRSRGX`, `SR71GX`, `FLYDUCK`.
The sheets are in the project files under `1873-gear-words/`, not committed, as they draw stock shapes.

| Plane (census group) | Word `0x18` | Word `0x1A` |
| :--- | :--- | :--- |
| `F16X` (E, `ROTX` both) | both main legs, swung fore-aft about a hinge at the leg top; at −45° the main and nose legs are gone | the nose leg, fore-aft |
| `ZEROG` (G, `ROTZ` both) | the left main leg, swung sideways inward; at −45° both main legs are gone (the tail wheel stays) | the right main leg, sideways |
| `CRSRGX` (F, `ROTX 0x1A`) | nothing moves at +45°; at −45° both main legs are gone (the tail wheel stays) | both main legs, fore-aft |
| `SR71GX` (B) | `ROTZ` the left main leg sideways and `ROTX` the nose leg; at −45° all three legs are gone | the right main leg, sideways |
| `FLYDUCK` (K, `ROTX 0x1A`) | nothing moves | both legs, fore-aft |

No wing, tailplane or fin polygon moved in any of the five.
With [`angle-bank.md` § 1](../../../research/playone-exe/angle-bank.md#1-the-rule)'s `0x18 = v12` and `0x1A = −v12`, film variable 12 is the gear's angle: where one word turns a left leg (`ZEROG`, `SR71GX`), its negation turns the mirrored right leg, and a `BVGT` on `0x18` drops the gear when the word is negative as a signed word (read from the sheets, the branch itself not disassembled).
