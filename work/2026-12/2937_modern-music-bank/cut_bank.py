"""Cut FluidR3_GM to the instruments and drum keys the game's songs use.

Usage: cut_bank.py --sf2 FluidR3_GM.sf2 --game GAMEDIR [--films DIR] --out BANK.sf2

GAMEDIR holds `RES/MUSIC1.XMA` and `MUSIC2.XMA`; `--films` adds the song copies in every `.ALL`
under DIR (`.XMM` and `.XMP` among them). The output's presets are numbered by the songs' program
numbers, read as Roland MT-32 preset numbers, not General MIDI; `MT32_TO_GM` chooses the
instrument.
Prints the presets, drum keys, size and SHA-256. The bank is never committed.
"""

from __future__ import annotations

import argparse
import hashlib
import struct
import sys
from pathlib import Path

from stunt_reel.all_archive import archive_chunks
from stunt_reel.res_archive import res_items

#: The programs the game's driver gives channels 1-8 before a song sends one.
DEFAULT_PROGRAMS = (68, 48, 95, 78, 41, 3, 110, 122)

#: The General MIDI program (0-based) standing in for each MT-32 preset timbre (0-based).
#: Our choice by the timbre's name; change a row to revoice the bank.
MT32_TO_GM = (
    # 0: pianos (acoustic 1-3, electric 1-4, honky-tonk)
    0, 1, 0, 4, 4, 5, 5, 3,
    # 8: electric organs 1-4, pipe organs 1-3, accordion
    16, 17, 18, 16, 19, 19, 20, 21,
    # 16: harpsichords 1-3, clavinets 1-3, celestas 1-2
    6, 6, 6, 7, 7, 7, 8, 8,
    # 24: synth brass 1-4, synth bass 1-4
    62, 63, 62, 63, 38, 39, 38, 39,
    # 32: fantasy, harmo pan, chorale, glasses, soundtrack, atmosphere, warm bell, funny vox
    88, 89, 52, 92, 97, 99, 98, 85,
    # 40: echo bell, ice rain, oboe 2001, echo pan, doctor solo, school daze, bell singer, square
    98, 96, 68, 102, 81, 80, 98, 80,
    # 48: strings 1-3, pizzicato, violins 1-2, cellos 1-2
    48, 49, 49, 45, 40, 40, 42, 42,
    # 56: contrabass, harps 1-2, guitars 1-2, electric guitars 1-2, sitar
    43, 46, 46, 24, 25, 27, 28, 104,
    # 64: acoustic basses 1-2, electric basses 1-2, slap basses 1-2, fretless 1-2
    32, 32, 33, 34, 36, 37, 35, 35,
    # 72: flutes 1-2, piccolos 1-2, recorder, pan pipes, saxes 1-2
    73, 73, 72, 72, 74, 75, 64, 65,
    # 80: saxes 3-4, clarinets 1-2, oboe, english horn, bassoon, harmonica.
    # Sax 4 takes the soprano: FluidR3's baritone stops at key 72 and the songs reach 86.
    66, 64, 71, 71, 68, 69, 70, 22,
    # 88: trumpets 1-2, trombones 1-2, french horns 1-2, tuba, brass section 1
    56, 59, 57, 57, 60, 60, 58, 61,
    # 96: brass section 2, vibraphones 1-2, synth mallet, wind bell, glockenspiel, tube bell,
    # xylophone
    61, 11, 11, 98, 112, 9, 14, 13,
    # 104: marimba, koto, sho, shakuhachi, whistles 1-2, bottle blow, breath pipe
    12, 107, 111, 77, 78, 78, 76, 75,
    # 112: timpani, melodic tom, deep snare, electric percussion 1-2, taiko, taiko rim, cymbal
    47, 117, 118, 118, 118, 116, 115, 119,
    # 120: castanets, triangle, orchestra hit, telephone, bird tweet, one note jam, water bell,
    # jungle tune
    115, 112, 55, 124, 123, 55, 98, 108,
)  # fmt: skip

#: MIDI channel index of the drums.
DRUM_CHANNEL = 9

# SoundFont generator numbers.
KEY_RANGE, INSTRUMENT, SAMPLE_ID = 43, 41, 53


def song_events(item: bytes):
    """`(status, data)` of each event of a type-3 sound item (`xmidi.md` § 3.1)."""
    at = item.index(b"EVNT")
    body = item[at + 8 : at + 8 + int.from_bytes(item[at + 4 : at + 8], "big")]
    p = 0

    def variable_length() -> int:
        nonlocal p
        value = 0
        while True:
            byte = body[p]
            p += 1
            value = (value << 7) | (byte & 0x7F)
            if byte < 0x80:
                return value

    while p < len(body):
        status = body[p]
        p += 1
        if status < 0x80:  # an interval
            continue
        if status == 0xFF:
            kind = body[p]
            p += 1
            length = variable_length()
            p += length
            if kind == 0x2F:
                return
        elif status in (0xF0, 0xF7):
            length = variable_length()
            p += length
        elif status & 0xF0 in (0xC0, 0xD0):
            yield status, body[p : p + 1]
            p += 1
        else:
            yield status, body[p : p + 2]
            p += 2
            if status & 0xF0 == 0x90:
                variable_length()


def used_sounds(songs: list[bytes]) -> tuple[set[int], set[int]]:
    """The melodic programs and drum keys the songs' notes use, the driver's defaults included."""
    programs, keys = set(DEFAULT_PROGRAMS), set()
    for song in songs:
        current: dict[int, int] = {}
        for status, data in song_events(song):
            channel = status & 0x0F
            if status & 0xF0 == 0xC0:
                current[channel] = data[0]
            elif status & 0xF0 == 0x90:
                if channel == DRUM_CHANNEL:
                    keys.add(data[0])
                elif channel in current:
                    programs.add(current[channel])
    return programs, keys


def game_songs(game: Path, films: Path | None) -> list[bytes]:
    songs: list[bytes] = []
    for number in (1, 2):
        parsed = res_items((game / "RES" / f"MUSIC{number}.XMA").read_bytes())
        if parsed is None:
            raise SystemExit(f"MUSIC{number}.XMA: not a RES file")
        songs.extend(parsed[1][1:])  # item 1 is the name list
    if films is not None:
        for path in sorted(films.rglob("*")):
            if path.suffix.lower() != ".all" or not path.is_file():
                continue
            try:
                chunks = archive_chunks(path.read_bytes())
            except RuntimeError as error:
                print(f"skipped {path}: {error}", file=sys.stderr)
                continue
            songs.extend(
                data for cid, data in chunks if cid >> 8 in (0xC0, 0xC1) and data[:1] == b"\x03"
            )
    return list(dict.fromkeys(songs))


def chunks_of(data: bytes) -> dict[bytes, bytes]:
    """The sub-chunks of a RIFF list body."""
    found, at = {}, 0
    while at + 8 <= len(data):
        size = int.from_bytes(data[at + 4 : at + 8], "little")
        found[data[at : at + 4]] = data[at + 8 : at + 8 + size]
        at += 8 + size + size % 2
    return found


def records(data: bytes, form: str) -> list[tuple]:
    return list(struct.iter_unpack(form, data))


class SoundFont:
    """The parts of a `.sf2` the cut keeps; modulators are dropped, since `rustysynth` reads none."""

    def __init__(self, data: bytes) -> None:
        if data[:4] != b"RIFF" or data[8:12] != b"sfbk":
            raise SystemExit("not a SoundFont")
        lists, at = {}, 12
        while at + 8 <= len(data):
            size = int.from_bytes(data[at + 4 : at + 8], "little")
            lists[data[at + 8 : at + 12]] = data[at + 12 : at + 8 + size]
            at += 8 + size + size % 2
        self.info = lists[b"INFO"]
        self.wave = chunks_of(lists[b"sdta"])[b"smpl"]
        pdta = chunks_of(lists[b"pdta"])
        self.samples = records(pdta[b"shdr"], "<20sIIIIIBbHH")[:-1]
        self.presets = self._headers(records(pdta[b"phdr"], "<20sHHHIII"), bag_at=3)
        self.instruments = self._headers(records(pdta[b"inst"], "<20sH"), bag_at=1)
        self.preset_zones = self._zones(pdta[b"pbag"], pdta[b"pgen"])
        self.instrument_zones = self._zones(pdta[b"ibag"], pdta[b"igen"])

    @staticmethod
    def _headers(rows: list[tuple], bag_at: int) -> list[tuple[tuple, int, int]]:
        """`(header, first zone, end zone)` of each record but the terminal one."""
        return [(row, row[bag_at], after[bag_at]) for row, after in zip(rows, rows[1:])]

    @staticmethod
    def _zones(bags: bytes, gens: bytes) -> list[list[tuple[int, bytes]]]:
        starts = [first for first, _mod in struct.iter_unpack("<HH", bags)]
        generators = records(gens, "<H2s")
        return [generators[a:b] for a, b in zip(starts, starts[1:])]

    def zones_of(self, zones: list, first: int, end: int, link: int):
        """`(global zone, local zones)`: a first zone not ending in `link` is global."""
        span = zones[first:end]
        if span and (not span[0] or span[0][-1][0] != link):
            return span[0], span[1:]
        return [], span


def key_range(zone: list, global_zone: list) -> tuple[int, int]:
    for gens in (zone, global_zone):
        for oper, amount in gens:
            if oper == KEY_RANGE:
                return amount[0], amount[1]
    return 0, 127


def name20(name: str) -> bytes:
    return name.encode("ascii")[:19].ljust(20, b"\0")


def chunk(cid: bytes, body: bytes) -> bytes:
    return cid + len(body).to_bytes(4, "little") + body + b"\0" * (len(body) % 2)


class Cut:
    """The new bank being written."""

    def __init__(self, font: SoundFont) -> None:
        self.font = font
        self.samples: dict[int, int] = {}  # old index -> new
        self.instruments: list[tuple[bytes, list]] = []
        self.instrument_ids: dict[tuple[int, frozenset[int] | None], int | None] = {}
        self.presets: list[tuple[str, int, int, list]] = []

    def instrument(self, index: int, keys: frozenset[int] | None) -> int | None:
        """The new index of instrument `index`, cut to the zones that sound one of `keys`;
        `None` when no zone does, since `rustysynth` refuses an instrument with none."""
        if (index, keys) in self.instrument_ids:
            return self.instrument_ids[(index, keys)]
        header, first, end = self.font.instruments[index]
        global_zone, local = self.font.zones_of(self.font.instrument_zones, first, end, SAMPLE_ID)
        zones = [global_zone] if global_zone else []
        for zone in local:
            low, high = key_range(zone, global_zone)
            if keys is not None and not any(low <= key <= high for key in keys):
                continue
            *gens, (oper, amount) = zone
            if oper != SAMPLE_ID:
                raise SystemExit("an instrument zone without a sample")
            sample = self.samples.setdefault(int.from_bytes(amount, "little"), len(self.samples))
            zones.append([*gens, (oper, sample.to_bytes(2, "little"))])
        new = None
        if len(zones) > bool(global_zone):
            new = len(self.instruments)
            self.instruments.append((header[0], zones))
        self.instrument_ids[(index, keys)] = new
        return new

    def preset(
        self, bank: int, patch: int, from_bank: int, from_patch: int, keys: frozenset[int] | None
    ) -> str:
        """Copies preset (`from_bank`, `from_patch`) as (`bank`, `patch`); returns its name."""
        for header, first, end in self.font.presets:
            if (header[2], header[1]) == (from_bank, from_patch):
                break
        else:
            raise SystemExit(f"the bank has no preset {from_bank}:{from_patch}")
        global_zone, local = self.font.zones_of(self.font.preset_zones, first, end, INSTRUMENT)
        zones = [global_zone] if global_zone else []
        for zone in local:
            low, high = key_range(zone, global_zone)
            if keys is not None and not any(low <= key <= high for key in keys):
                continue
            *gens, (oper, amount) = zone
            if oper != INSTRUMENT:
                raise SystemExit("a preset zone without an instrument")
            inner = None if keys is None else frozenset(k for k in keys if low <= k <= high)
            new = self.instrument(int.from_bytes(amount, "little"), inner)
            if new is not None:
                zones.append([*gens, (oper, new.to_bytes(2, "little"))])
        name = header[0].split(b"\0")[0].decode("ascii", "replace")
        self.presets.append((name, bank, patch, zones))
        return name

    def bytes(self) -> bytes:
        font = self.font
        wave, shdr = bytearray(), bytearray()
        for old, new in self.samples.items():
            name, start, end, loop_start, loop_end, rate, pitch, correction, link, kind = (
                font.samples[old]
            )
            if new != len(shdr) // 46:
                raise SystemExit("samples out of order")
            at = len(wave) // 2
            # The specification asks for 46 zero samples after each.
            wave += font.wave[start * 2 : end * 2] + bytes(92)
            if link in self.samples:
                link = self.samples[link]
            elif kind & 6:  # a stereo half whose other half was not kept
                link, kind = 0, 1
            shdr += struct.pack(
                "<20sIIIIIBbHH", name, at, at + end - start, at + loop_start - start,
                at + loop_end - start, rate, pitch, correction, link, kind,
            )  # fmt: skip
        shdr += struct.pack("<20sIIIIIBbHH", name20("EOS"), 0, 0, 0, 0, 0, 0, 0, 0, 0)

        def table(entries: list[list]) -> tuple[bytes, bytes, list[int]]:
            """The bag and generator chunks of each entry's zones, and each entry's first bag."""
            bags, gens, firsts, count, zone_count = bytearray(), bytearray(), [], 0, 0
            for zones in entries:
                firsts.append(zone_count)
                for zone in zones:
                    bags += struct.pack("<HH", count, 0)
                    for oper, amount in zone:
                        gens += struct.pack("<H2s", oper, amount)
                    count += len(zone)
                    zone_count += 1
            firsts.append(zone_count)
            if count > 0xFFFF:
                raise SystemExit("too many generators for a SoundFont")
            bags += struct.pack("<HH", count, 0)
            gens += bytes(4)
            return bytes(bags), bytes(gens), firsts

        pbag, pgen, pfirst = table([zones for *_, zones in self.presets])
        ibag, igen, ifirst = table([zones for _, zones in self.instruments])
        phdr = b"".join(
            struct.pack("<20sHHHIII", name20(name), patch, bank, first, 0, 0, 0)
            for (name, bank, patch, _), first in zip(self.presets, pfirst)
        ) + struct.pack("<20sHHHIII", name20("EOP"), 0, 0, pfirst[-1], 0, 0, 0)
        inst = b"".join(
            struct.pack("<20sH", name, first)
            for (name, _), first in zip(self.instruments, ifirst)
        ) + struct.pack("<20sH", name20("EOI"), ifirst[-1])
        pdta = b"pdta" + b"".join(
            chunk(cid, body)
            for cid, body in (
                (b"phdr", phdr), (b"pbag", pbag), (b"pmod", bytes(10)), (b"pgen", pgen),
                (b"inst", inst), (b"ibag", ibag), (b"imod", bytes(10)), (b"igen", igen),
                (b"shdr", bytes(shdr)),
            )
        )  # fmt: skip
        body = (
            b"sfbk"
            + chunk(b"LIST", b"INFO" + font.info)
            + chunk(b"LIST", b"sdta" + chunk(b"smpl", bytes(wave)))
            + chunk(b"LIST", pdta)
        )
        return chunk(b"RIFF", body)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sf2", type=Path, required=True)
    parser.add_argument("--game", type=Path, required=True)
    parser.add_argument("--films", type=Path)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()

    songs = game_songs(args.game, args.films)
    programs, keys = used_sounds(songs)
    cut = Cut(SoundFont(args.sf2.read_bytes()))
    for program in sorted(programs):
        gm = MT32_TO_GM[program]
        name = cut.preset(0, program, 0, gm, None)
        print(f"program {program:3d} <- GM {gm:3d} {name}")
    cut.preset(128, 0, 128, 0, frozenset(keys))
    bank = cut.bytes()
    args.out.write_bytes(bank)
    print(f"{len(songs)} distinct songs, {len(programs)} programs, drum keys {sorted(keys)}")
    print(f"{len(cut.instruments)} instruments, {len(cut.samples)} samples")
    print(f"{len(bank)} bytes ({len(bank) / 1e6:.1f} MB), sha256 {hashlib.sha256(bank).hexdigest()}")


if __name__ == "__main__":
    main()
