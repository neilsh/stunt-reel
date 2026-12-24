"""Where each `Films/FLMOnly` film the corpus FilmParser rejects ends, by flm_walk and by FilmParser.

Run from the repository root: `mise exec -- uv run python work/2026-11/1276_adversarial-unparseable/census.py`.
Prints sizes, offsets and counts only, never corpus bytes beyond the epilogue's three.
"""

from __future__ import annotations

import sys
from collections import Counter

from stunt_reel import flm_walk
from stunt_reel.dataroot import corpus_root

FILMS = ("JASON", "MOVIE", "PITTS", "ROD", "SR71FLM", "TUTORIAL", "CORSAIR", "UFO")


def _filmparser_end(film_parser: type, data: bytes) -> str:
    """Drive FilmParser as the adversarial suite did before #1276: slices until None."""
    parser = film_parser(data[4:], strict=False)
    count = 0
    try:
        while parser.parse_slice(count) is not None:
            count += 1
        end = f"parses {count} slices"
    except Exception as exc:  # noqa: BLE001 - the corpus parser's failure is the measurement
        end = f"raises after {count} slices: {exc} (file offset 0x{parser.pos + 4:X})"
    # Anomaly offsets are into the body after the magic; report them as file offsets.
    anomalies = [
        f"{a['kind']} 0x{a['opcode']:02X} at 0x{a['offset'] + 4:X}" for a in parser.anomalies
    ]
    return f"{end}; strict=False anomalies: {anomalies or 'none'}"


def _truncation(data: bytes, cut: int) -> None:
    """Print the slice an `interp` cut at *cut* sits in and how much of its payload is present.

    The slice is closed in place of the cut opcode and followed by an empty slice, so
    `walk_film` reports the masks in force at the cut as that empty slice's.
    """
    complete = flm_walk.walk_film(data[:cut])
    start = complete[-1].end
    closed = (
        data[:cut]
        + b"\xff"
        + (cut + 1 - start).to_bytes(2, "little")
        + b"\x00\xff"
        + (4).to_bytes(2, "little")
        + b"\xff"
    )
    view = flm_walk.walk_film(closed)[-1]
    slot = data[cut] & 0x3F
    width = sum(
        size * ((mask >> slot) & 1)
        for size, mask in ((12, view.moves), (6, view.rotates), (2, view.animates))
    )
    present = len(data) - cut - 1
    print(
        f"  {len(complete)} complete slices, the last ending at 0x{start:X}; the cut slice starts "
        f"there, duration {data[start + 2]}, back-pointer "
        f"{int.from_bytes(data[start : start + 2], 'little')} (last slice "
        f"{complete[-1].end - complete[-1].start} bytes); interp 0x{data[cut]:02X} at 0x{cut:X} "
        f"needs {width} payload bytes, {present} present; at least "
        f"{width - present + 1 + 3} bytes (payload, terminator, epilogue) missing"
    )


def main() -> int:
    root = corpus_root()
    sys.path.insert(0, str(root / "siarchive/Developer/SI_FLM_Format/Source"))
    from flm_extract import FilmParser  # type: ignore[import-not-found]  # noqa: PLC0415

    films = root / "siarchive/Films/FLMOnly"
    for name in FILMS:
        data = (films / f"{name}.FLM").read_bytes()
        size = len(data)
        print(f"{name}.FLM: {size} bytes (0x{size:X}), {size / 128:g} x 128")
        try:
            views = flm_walk.walk_film(data)
        except flm_walk.FlmWalkError as exc:
            print(f"  flm_walk: {exc}")
            _truncation(data, int(str(exc).rsplit(" ", 1)[1]))
        else:
            last = views[-1]
            epilogue = data[last.end : last.end + 3]
            back = int.from_bytes(epilogue[:2], "little")
            filler = Counter(data[last.end + 3 :])
            print(
                f"  flm_walk: {len(views)} slices, last 0x{last.start:X}..0x{last.end:X}; "
                f"epilogue at 0x{last.end:X} back-pointer {back} "
                f"({'matches' if back == last.end - last.start else 'differs'}), "
                f"marker 0x{epilogue[2]:02X}; {sum(filler.values())} filler bytes, "
                f"{filler[0x1A]} of them 0x1A"
            )
        print(f"  FilmParser: {_filmparser_end(FilmParser, data)}")

    sizes = sorted(path.name for path in films.glob("*.FLM") if path.stat().st_size % 128 == 0)
    print(f"FLMOnly films: {len(list(films.glob('*.FLM')))}; sizes a multiple of 128: {sizes}")
    padded = []
    for path in sorted(films.glob("*.FLM")):
        data = path.read_bytes()
        try:
            views = flm_walk.walk_film(data)
        except flm_walk.FlmWalkError:
            continue
        last = views[-1]
        if last.end + 3 < len(data):
            back = int.from_bytes(data[last.end : last.end + 2], "little")
            padded.append(
                f"{path.name} (marker 0x{data[last.end + 2]:02X}, back-pointer "
                f"{'matches' if back == last.end - last.start else 'differs'}, "
                f"{len(data) - last.end - 3} bytes after)"
            )
    print(f"walk with bytes after the last slice's header: {padded}")

    cut = (films / "SR71FLM.FLM").read_bytes()
    other = (films / "SR71.FLM").read_bytes()
    shared = next(i for i, (a, b) in enumerate(zip(cut, other, strict=False)) if a != b)
    print(
        f"SR71.FLM: {len(other)} bytes, {len(flm_walk.walk_film(other))} slices; "
        f"shares its first {shared} bytes with SR71FLM.FLM"
    )

    every = sorted(root.glob("**/*.FLM"))
    failures = []
    for path in every:
        try:
            flm_walk.walk_film(path.read_bytes())
        except flm_walk.FlmWalkError as exc:
            failures.append(f"{path.relative_to(root).as_posix()}: {exc}")
    print(f"every .FLM under the corpus: {len(every)}; flm_walk rejects {failures}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
