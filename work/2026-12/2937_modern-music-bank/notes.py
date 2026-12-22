"""Every distinct (program, key, velocity) note of the songs, one line each, for `render_check.rs`.

Usage: notes.py --game GAMEDIR [--films DIR]

A line is `channel program general_midi key velocity`; drums are channel 9, with program and
General MIDI 0, and every melodic note is put on channel 0.
"""

from __future__ import annotations

import argparse
from pathlib import Path

import cut_bank as cb
import sizes


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--game", type=Path, required=True)
    parser.add_argument("--films", type=Path)
    args = parser.parse_args()
    notes = sizes.notes_by_program(cb.game_songs(args.game, args.films))
    lines = []
    for program, played in notes.items():
        for key, velocity in played:
            if program is None:
                lines.append((cb.DRUM_CHANNEL, 0, 0, key, velocity))
            else:
                lines.append((0, program, cb.MT32_TO_GM[program], key, velocity))
    for line in sorted(lines):
        print(*line)


if __name__ == "__main__":
    main()
