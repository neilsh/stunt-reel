"""The register each program plays in, as CSV.

Usage: registers.py --game GAMEDIR --films DIR

`xma` reads the `.XMA` songs.
`film_other_programs` reads the film copies that play an `.XMA` song's notes under other program
numbers.
A row gives the number of (song, channel) parts a program has, their notes, and the lowest and
highest of the parts' median keys.
Drums are left out, and so are copies with one channel.
"""

from __future__ import annotations

import argparse
import statistics
import sys
from pathlib import Path

import cut_bank as cb


def note_list(song: bytes) -> list[tuple[int, int]]:
    """`(channel, key)` of each note, in order."""
    return [(s & 0x0F, d[0]) for s, d in cb.song_events(song) if s & 0xF0 == 0x90]


def programs(song: bytes) -> list[tuple[int, bytes]]:
    return [(s & 0x0F, bytes(d)) for s, d in cb.song_events(song) if s & 0xF0 == 0xC0]


def parts(songs: list[bytes]) -> dict[int, list[list[int]]]:
    """The keys of each (song, channel) part, by program."""
    found: dict[int, list[list[int]]] = {}
    for song in songs:
        current: dict[int, int] = {}
        keys: dict[tuple[int, int], list[int]] = {}
        for status, data in cb.song_events(song):
            channel = status & 0x0F
            if status & 0xF0 == 0xC0:
                current[channel] = data[0]
            elif status & 0xF0 == 0x90 and 1 <= channel < cb.DRUM_CHANNEL and data[1]:
                program = current.get(channel, cb.DEFAULT_PROGRAMS[channel - 1])
                keys.setdefault((channel, program), []).append(data[0])
        for (_, program), played in keys.items():
            found.setdefault(program, []).append(played)
    return found


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--game", type=Path, required=True)
    parser.add_argument("--films", type=Path, required=True)
    args = parser.parse_args()
    xma = cb.game_songs(args.game, None)
    other = [
        song
        for song in cb.game_songs(args.game, args.films)
        if len({channel for channel, _ in note_list(song)}) > 1
        and any(note_list(song) == note_list(x) and programs(song) != programs(x) for x in xma)
    ]
    print("source,program,parts,notes,lowest_median_key,highest_median_key")
    for source, songs in (("xma", xma), ("film_other_programs", other)):
        for program, played in sorted(parts(songs).items()):
            medians = [statistics.median(keys) for keys in played]
            print(
                f"{source},{program},{len(played)},{sum(map(len, played))},"
                f"{min(medians):g},{max(medians):g}"
            )
    print(f"# {len(other)} film copies under other programs", file=sys.stderr)


if __name__ == "__main__":
    main()
