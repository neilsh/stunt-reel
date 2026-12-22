"""The carrier envelope of some of `VDATA.BIN`'s melodic timbres, as CSV.

Usage: envelopes.py VDATA.BIN
"""

from __future__ import annotations

import struct
import sys
from pathlib import Path

#: Program, its Roland MT-32 preset, its General MIDI instrument.
PROGRAMS = (
    (8, "Elec Org 1", "Celesta"),
    (16, "Harpsi 1", "Drawbar Organ"),
    (24, "Syn Brass 1", "Nylon Guitar"),
    (59, "Guitar 1", "Muted Trumpet"),
    (60, "Guitar 2", "French Horn"),
    (61, "Elec Gtr 1", "Brass Section"),
    (65, "Acou Bass 2", "Alto Sax"),
)


def main() -> None:
    data = Path(sys.argv[1]).read_bytes()
    timbres, at = {}, 0
    while data[at : at + 2] != b"\xff\xff":
        patch, bank, offset = struct.unpack_from("<BBI", data, at)
        timbres[bank, patch] = data[offset + 2 : offset + 14]
        at += 6
    print("program,mt32,general_midi,sustaining,decay_rate,sustain_level,release_rate")
    for program, mt32, gm in PROGRAMS:
        body = timbres[0, program]
        flags, attack_decay, sustain_release = body[7], body[9], body[10]
        print(
            f"{program},{mt32},{gm},{'yes' if flags & 0x20 else 'no'},"
            f"{attack_decay & 15},{sustain_release >> 4},{sustain_release & 15}"
        )


if __name__ == "__main__":
    main()
