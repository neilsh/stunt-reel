"""Count the corpus films' sound cues by the writer signature STUNT.EXE leaves (issue #2900).

Run from the repository root:
``mise exec -- uv run python work/2026-12/2900_sound-triggers/cue_census.py --corpus DIR --planes FILE``.
Prints counts only; see ``journal.md`` for what each block measures.
"""

from __future__ import annotations

import argparse
import hashlib
import struct
from collections import Counter, defaultdict
from dataclasses import dataclass
from pathlib import Path

from stunt_reel.flm_walk import (
    SIF_ANIMATES,
    SIF_DRAW,
    SIF_EXISTS,
    SIF_MOVES,
    SIF_ROTATES,
    SLICE_HEADER_SIZE,
    FlmWalkError,
    SliceView,
    walk_film,
)
from stunt_reel.res_archive import res_items

FIXED = {
    (0x8F, None): "engine (flags 0x8F)",
    (0x9F, 0xC31B): "gun start",
    (0x1F, 0xC31E): "gun stop (Silence)",
    (0x1F, 0xC31F): "missile launch",
    (0x1F, 0xC319): "player explosion",
}
ENGINE_IDS = range(0xC302, 0xC308)


@dataclass(frozen=True)
class Cue:
    slice_index: int
    tick: int
    flags: int
    chunk: int
    creates: bool  # the cue's slice holds a `create`
    slot0: int | None  # shape of slot 0 once the slice is applied


def has_create(data: bytes, view: SliceView) -> bool:
    """True when the slice holds a `create` (tag below `0x40`)."""
    pos = view.start + SLICE_HEADER_SIZE
    moves, rotates, animates = view.moves, view.rotates, view.animates
    while pos < view.end:
        tag = data[pos]
        pos += 1
        if tag == 0xFF:
            return False
        group, bit = tag >> 6, 1 << (tag & 0x3F)
        if group == 0:
            return True
        if group == 1:
            pos += 12 if moves & bit else 0
            pos += 6 if rotates & bit else 0
            pos += 2 if animates & bit else 0
        elif tag == 0x99:
            pos = data.index(b"\0", data.index(b"\0", pos) + 1) + 1
        elif tag == 0x9B:
            pos += 1
        elif tag == 0x9C:
            pos += 3
        elif tag < 0x90 or tag >= 0xA0:
            pos += 2
    return False


def row_of(cue: Cue) -> str | None:
    if cue.flags == 0x8F and cue.chunk in ENGINE_IDS:
        return FIXED[(0x8F, None)]
    return FIXED.get((cue.flags, cue.chunk))


def film_cues(data: bytes) -> list[Cue]:
    """Every `0x9C` event of a film; raises FlmWalkError on a film the walker rejects."""
    tick = 0
    slot0: int | None = None
    cues: list[Cue] = []
    for view in walk_film(data):
        tick += data[view.start + 2]
        pos = view.start + SLICE_HEADER_SIZE
        moves, rotates, animates = view.moves, view.rotates, view.animates
        found: list[tuple[int, int]] = []
        creates = False
        while pos < view.end:
            tag = data[pos]
            pos += 1
            if tag == 0xFF:
                break
            group, slot = tag >> 6, tag & 0x3F
            bit = 1 << slot
            if group == 0:
                creates = True
                flags = data[pos]
                pos += 1
                moves = moves | bit if flags & SIF_MOVES else moves & ~bit
                rotates = rotates | bit if flags & SIF_ROTATES else rotates & ~bit
                animates = animates | bit if flags & SIF_ANIMATES else animates & ~bit
                if flags & SIF_EXISTS:
                    if flags & SIF_DRAW:
                        if slot == 0:
                            slot0 = struct.unpack_from("<H", data, pos)[0]
                        pos += 2
                    pos += 0 if flags & SIF_MOVES else 12
                    pos += 0 if flags & SIF_ROTATES else 6
            elif group == 1:
                pos += 12 if moves & bit else 0
                pos += 6 if rotates & bit else 0
                pos += 2 if animates & bit else 0
            elif tag == 0x99:
                pos = data.index(b"\0", data.index(b"\0", pos) + 1) + 1
            elif tag == 0x9B:
                pos += 1
            elif tag == 0x9C:
                found.append((data[pos], struct.unpack_from("<H", data, pos + 1)[0]))
                pos += 3
            elif tag < 0x90 or tag >= 0xA0:
                pos += 2
        cues.extend(Cue(view.index, tick, flags, chunk, creates, slot0) for flags, chunk in found)
    return cues


def distinct(paths: list[Path]) -> list[tuple[Path, bytes]]:
    seen: dict[str, tuple[Path, bytes]] = {}
    for path in sorted(paths):
        data = path.read_bytes()
        seen.setdefault(hashlib.sha256(data).hexdigest(), (path, data))
    return list(seen.values())


def files(corpus: Path, suffix: str) -> list[Path]:
    return [p for p in corpus.rglob("*") if p.suffix.upper() == suffix and p.is_file()]


def engine_words(planes: Path) -> dict[int, int]:
    """Plane shape id -> the last of the 23 words its cockpit script copies to DS `0x33F4`."""
    parsed = res_items(planes.read_bytes())
    if parsed is None:
        raise SystemExit(f"not a RES file: {planes}")
    index, items = parsed
    models = 55
    words = {}
    for model in range(2, 2 + models):  # items 0x02..0x38 are the models
        script = items[model + models - 1]  # item model + 0x37
        if struct.unpack_from("<H", script, 0)[0] != 0x22:
            raise SystemExit(f"item {model + models:#x} does not start with opcode 0x22")
        words[(index << 8) | model] = struct.unpack_from("<H", script, 2 + 2 * 22)[0]
    return words


def share(part: int, whole: int) -> str:
    return f"{part:,} of {whole:,}" + (f" ({100 * part / whole:.1f}%)" if whole else "")


def census(films: list[tuple[Path, bytes]], words: dict[int, int], label: str) -> None:
    cues_by_film: list[tuple[Path, list[Cue]]] = []
    failed = []
    for path, data in films:
        try:
            cues_by_film.append((path, film_cues(data)))
        except FlmWalkError:
            failed.append(path.name)
    every = [cue for _, cues in cues_by_film for cue in cues]
    with_cues = sum(1 for _, cues in cues_by_film if cues)
    print(f"== {label}: {len(films)} distinct, {len(cues_by_film)} parsed, not parsed {failed}")
    print(f"{len(every):,} cues in {with_cues} films")
    low = [c for c in every if c.flags & 3]
    low_films = sum(1 for _, cues in cues_by_film if any(c.flags & 3 for c in cues))
    print(f"low two flag bits set: {len(low):,} cues in {low_films} films")
    print(f"  of them outside the five rows: {sum(1 for c in low if row_of(c) is None)}")
    print(f"  low-bit values: {sorted(Counter(c.flags & 3 for c in low).items())}")

    print("row | id | flags | cues | films | share a slice with a create")
    groups: dict[tuple[str, int, int], list[tuple[int, Cue]]] = defaultdict(list)
    for number, (_, cues) in enumerate(cues_by_film):
        for cue in cues:
            name = row_of(cue)
            if name:
                groups[(name, cue.chunk, cue.flags)].append((number, cue))
    for (name, chunk, flags), members in sorted(groups.items()):
        print(
            f"{name} | {chunk:#06x} | {flags:#04x} | {len(members):,} |"
            f" {len({n for n, _ in members})} | {sum(c.creates for _, c in members):,}"
        )
    for name in FIXED.values():
        members = [(n, c) for (row, _, _), ms in groups.items() if row == name for n, c in ms]
        print(f"all {name}: {len(members):,} cues, {len({n for n, _ in members})} films")

    engines = [c for c in every if row_of(c) == FIXED[(0x8F, None)]]
    known = [c for c in engines if c.slot0 in words]
    agree = sum(words[c.slot0] == c.chunk for c in known)  # type: ignore[index]
    print(f"engine id equals the engine word of slot 0's plane: {share(agree, len(known))}")
    undrawn = sum(c.slot0 is None for c in engines)
    print(f"  engine cues whose slot 0 was never drawn: {undrawn}")
    print(f"  engine cues whose slot 0 holds another shape: {len(engines) - len(known) - undrawn}")
    most = max(cues_by_film, key=lambda f: sum(row_of(c) == FIXED[(0x8F, None)] for c in f[1]))
    top = sum(row_of(c) == FIXED[(0x8F, None)] for c in most[1])
    print(f"  most engine cues in one film: {most[0].name} {top}")
    pairs = Counter((c.slot0, c.chunk) for c in known if words[c.slot0] != c.chunk)  # type: ignore[index]
    print(
        f"  disagreements (slot-0 shape, id, cues): {[(hex(s or 0), hex(i), n) for (s, i), n in pairs.most_common(8)]}"
    )
    print(f"  slot 0 = 0x7f08: {Counter(hex(c.chunk) for c in engines if c.slot0 == 0x7F08)}")

    nexts: Counter[str] = Counter()
    for _, cues in cues_by_film:
        for i, cue in enumerate(cues):
            if row_of(cue) != "gun start":
                continue
            later = next((c for c in cues[i + 1 :] if c.flags & 0x10), None)
            nexts[(row_of(later) or "another cue") if later else "no later cue"] += 1
    print(f"next channel-1 cue after a gun start: {dict(nexts)}")

    def create_share(name: str, chosen: list[Cue]) -> None:
        print(f"create in slice, {name}: {share(sum(c.creates for c in chosen), len(chosen))}")

    clear = [c for c in every if not c.flags & 3]
    slices = creating = 0
    for _, data in films:
        try:
            views = walk_film(data)
        except FlmWalkError:
            continue
        slices += len(views)
        creating += sum(has_create(data, view) for view in views)
    print(f"create in slice, every slice: {share(creating, slices)}")
    create_share("low-bits-set cues", low)
    create_share("flag-clear stock effects", [c for c in clear if 0xC300 <= c.chunk < 0xC600])
    create_share("user-bank cues", [c for c in clear if 0xC800 <= c.chunk < 0xCD00])


def play_actions(data: bytes) -> list[tuple[int, int, int]]:
    """``(sound id, flags byte +5, switch byte +6)`` of every `play` THEN slot of a set."""
    slots = data[0x52] or 4
    events = data[0x53] or 16
    size = 11 + 7 * slots
    out = []
    for event in range(events):
        record = data[0x54 + size * event : 0x54 + size * (event + 1)]
        for slot in range(slots):
            then = record[11 + 7 * slot : 18 + 7 * slot]
            if len(then) == 7 and then[0] == 2:
                out.append((struct.unpack_from("<H", then, 3)[0], then[5], then[6]))
    return out


def sets_report(sets: list[tuple[Path, bytes]], films: list[tuple[Path, bytes]]) -> None:
    plays = {path: play_actions(data) for path, data in sets}
    flat = [p for found in plays.values() for p in found]
    print(f"== sets: {len(sets)} distinct, {sum(1 for f in plays.values() if f)} with `play`")
    print(f"{len(flat)} play actions over {len({p[0] for p in flat})} ids")
    print(f"flags byte low two bits: {sorted(Counter(p[1] & 3 for p in flat).items())}")
    print(f"switch byte: {sorted((hex(k), v) for k, v in Counter(p[2] for p in flat).items())}")
    print(f"actions on a fixed-writer signature: {sum(1 for p in flat if p[1] & 3)}")
    by_stem: dict[str, list[Path]] = defaultdict(list)
    for path, _ in sets:
        by_stem[path.stem.upper()].append(path)
    print("film | flag-clear cues | equal to an (id, flags) of the same-named set's live actions")
    total = matched = pairs = 0
    for path, data in films:
        names = by_stem.get(path.stem.upper())
        if not names:
            continue
        try:
            cues = [c for c in film_cues(data) if not c.flags & 3]
        except FlmWalkError:
            continue
        # bit 1 of the switch byte is "pilot only": played, never recorded
        rules = {(i, f) for s in names for i, f, switch in plays[s] if not switch & 2}
        if not cues or not rules:
            continue
        hit = sum((c.chunk, c.flags) in rules for c in cues)
        pairs += 1
        total += len(cues)
        matched += hit
        print(f"{path.stem.upper()} | {len(cues)} | {hit}")
    print(f"{pairs} film/set name pairs: {share(matched, total)} flag-clear cues match")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--corpus", type=Path, required=True)
    parser.add_argument("--planes", type=Path, required=True)
    args = parser.parse_args()
    words = engine_words(args.planes)
    print(f"engine words over {len(words)} planes:")
    print(sorted((hex(k), v) for k, v in Counter(words.values()).items()))
    films = distinct(files(args.corpus, ".FLM"))
    census(films, words, "films (.FLM)")
    census(distinct(files(args.corpus, ".TKE")), words, "raw takes (.TKE)")
    sets_report(distinct(files(args.corpus, ".SET")), films)


if __name__ == "__main__":
    main()
