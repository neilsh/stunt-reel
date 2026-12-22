"""Which reading of each program number `VDATA.BIN`'s timbres follow, by whether a held note
keeps sounding, as CSV.

Usage: envelopes.py VDATA.BIN

A timbre `holds` when an operator that is heard (the carrier, and the modulator of an additive
timbre) has its sustain bit set at a sustain level under 15, and `dies` away otherwise.
The two instrument readings, Roland MT-32 and General MIDI, are our classification by the
instrument's name; `unclear` names neither.
`follows` names the reading the timbre agrees with where the two disagree, and is empty elsewhere.
"""

from __future__ import annotations

import struct
import sys
from pathlib import Path


def numbers(*spans: tuple[int, int]) -> set[int]:
    return {n for first, last in spans for n in range(first, last + 1)}


#: MT-32 pianos; harpsichords, clavinets, celestas; pizzicato; harps, guitars, sitar, basses;
#: mallets and bells; timpani, toms and other percussion, orchestra hit.
MT32_DIES = numbers((0, 7), (16, 23), (51, 51), (57, 71), (97, 105), (112, 122))
#: MT-32 synth basses, synth effects, telephone, bird tweet, one note jam, water bell, jungle tune.
MT32_UNCLEAR = numbers((28, 47), (123, 127))
#: General MIDI pianos and chromatic percussion; guitars; basses; pizzicato, harp, timpani;
#: orchestra hit; sitar to kalimba; percussion.
GM_DIES = numbers((0, 15), (24, 28), (31, 37), (45, 47), (55, 55), (104, 108), (112, 118))
#: General MIDI overdriven and distortion guitars, synth basses, synth effects, reverse cymbal and
#: sound effects.
GM_UNCLEAR = numbers((29, 30), (38, 39), (96, 103), (119, 127))


def reading(program: int, dies: set[int], unclear: set[int]) -> str:
    if program in unclear:
        return "unclear"
    return "dies" if program in dies else "holds"


def held(flags: int, sustain_release: int) -> bool:
    return bool(flags & 0x20) and sustain_release >> 4 < 15


def main() -> None:
    data = Path(sys.argv[1]).read_bytes()
    timbres, at = {}, 0
    while data[at : at + 2] != b"\xff\xff":
        patch, bank, offset = struct.unpack_from("<BBI", data, at)
        timbres[bank, patch] = data[offset + 2 : offset + 14]
        at += 6
    print("program,sustain_bit,sustain_level,timbre,mt32,general_midi,follows")
    for program in range(128):
        body = timbres[0, program]
        holds = held(body[7], body[10]) or bool(body[6] & 1) and held(body[1], body[4])
        timbre = "holds" if holds else "dies"
        mt32 = reading(program, MT32_DIES, MT32_UNCLEAR)
        gm = reading(program, GM_DIES, GM_UNCLEAR)
        follows = ""
        if "unclear" not in (mt32, gm) and mt32 != gm:
            follows = "mt32" if timbre == mt32 else "general_midi"
        print(
            f"{program},{'yes' if body[7] & 0x20 else 'no'},{body[10] >> 4},"
            f"{timbre},{mt32},{gm},{follows}"
        )


if __name__ == "__main__":
    main()
