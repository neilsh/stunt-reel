"""Sample data each tighter cut of the bank would keep, as CSV. Estimates: no bank is written.

Usage: sizes.py --sf2 FluidR3_GM.sf2 --game GAMEDIR --films DIR

`presets` keeps the presets the songs use and the drum keys they play (what `cut_bank.py` writes,
without its headers); `notes` keeps only the zones some note's key and velocity select;
`notes-one-side` also drops the right half of each stereo pair.
A rate below a sample's own shrinks that sample in proportion.
"""

from __future__ import annotations

import argparse
from pathlib import Path

import cut_bank as cb

VELOCITY_RANGE, PAN = 44, 17


def notes_by_program(songs: list[bytes]) -> dict[int | None, set[tuple[int, int]]]:
    """`(key, velocity)` of every note by program, drums under `None`."""
    notes: dict[int | None, set[tuple[int, int]]] = {}
    for song in songs:
        current: dict[int, int] = {}
        for status, data in cb.song_events(song):
            channel = status & 0x0F
            if status & 0xF0 == 0xC0:
                current[channel] = data[0]
            elif status & 0xF0 == 0x90 and 1 <= channel <= cb.DRUM_CHANNEL and data[1]:
                program = None
                if channel != cb.DRUM_CHANNEL:
                    program = current.get(channel, cb.DEFAULT_PROGRAMS[channel - 1])
                notes.setdefault(program, set()).add((data[0], data[1]))
    return notes


def ranges(zone: list, global_zone: list) -> tuple[int, int, int, int]:
    for gens in (zone, global_zone):
        for oper, amount in gens:
            if oper == VELOCITY_RANGE:
                return (*cb.key_range(zone, global_zone), amount[0], amount[1])
    return (*cb.key_range(zone, global_zone), 0, 127)


def inside(note: tuple[int, int], limits: tuple[int, int, int, int]) -> bool:
    low, high, soft, loud = limits
    return low <= note[0] <= high and soft <= note[1] <= loud


def pan(zone: list) -> int:
    return next(
        (int.from_bytes(a, "little", signed=True) for oper, a in zone if oper == PAN), 0
    )


def kept_samples(font: cb.SoundFont, notes: dict, variant: str) -> set[int]:
    kept: set[int] = set()
    for program, played in notes.items():
        bank, patch = (128, 0) if program is None else (0, cb.MT32_TO_GM[program])
        _, first, end = next(x for x in font.presets if (x[0][2], x[0][1]) == (bank, patch))
        preset_global, preset_zones = font.zones_of(font.preset_zones, first, end, cb.INSTRUMENT)
        for preset_zone in preset_zones:
            reach = [n for n in played if inside(n, ranges(preset_zone, preset_global))]
            if not reach and (variant != "presets" or program is None):
                continue
            _, a, b = font.instruments[int.from_bytes(preset_zone[-1][1], "little")]
            zone_global, zones = font.zones_of(font.instrument_zones, a, b, cb.SAMPLE_ID)
            hits = []
            for zone in zones:
                limits = ranges(zone, zone_global)
                if variant == "presets":
                    hit = program is not None or any(limits[0] <= k <= limits[1] for k, _ in reach)
                else:
                    hit = any(inside(n, limits) for n in reach)
                if hit:
                    hits.append((limits, pan(zone), int.from_bytes(zone[-1][1], "little")))
            left = {limits for limits, side, _ in hits if side < 0}
            kept.update(
                sample
                for limits, side, sample in hits
                if not (variant == "notes-one-side" and side > 0 and limits in left)
            )
    return kept


def data_bytes(font: cb.SoundFont, samples: set[int], rate: int | None) -> int:
    total = 0
    for index in samples:
        _, start, end, _, _, own_rate, *_ = font.samples[index]
        length = end - start
        if rate is not None and own_rate > rate:
            length = length * rate // own_rate
        total += length * 2 + 92
    return total


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sf2", type=Path, required=True)
    parser.add_argument("--game", type=Path, required=True)
    parser.add_argument("--films", type=Path, required=True)
    args = parser.parse_args()
    font = cb.SoundFont(args.sf2.read_bytes())
    print("songs,variant,rate_hz,samples,bytes")
    for label, films in (("xma", None), ("xma+films", args.films)):
        notes = notes_by_program(cb.game_songs(args.game, films))
        for variant in ("presets", "notes", "notes-one-side"):
            kept = kept_samples(font, notes, variant)
            for rate in (None, 22_050, 16_000):
                size = data_bytes(font, kept, rate)
                print(f"{label},{variant},{rate or 'own'},{len(kept)},{size}")


if __name__ == "__main__":
    main()
