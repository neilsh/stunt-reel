r"""Write STUNT.EXE flight-test `.SET` variants of one set that change a subject and an object prop.

Usage::

    mise exec -- env CARGO_HOME=<primary checkout>/.cache/cargo \
        uv run python python/scripts/flight_sets.py [--set S] [--subject N] [--object N] [--out DIR]

It builds the release binary, and without that ``CARGO_HOME`` cargo builds a second copy of each
dependency (ADR 0030). Set it inside ``mise exec``, not for mise itself (ADR 0013).
On Windows, ``env`` needs Git Bash.
The fields follow `research/stunt-exe/sets.md` § 7.1.
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path

from stunt_reel import link
from stunt_reel.dataroot import corpus_root

REPO = Path(__file__).resolve().parents[2]
SEEK_SPEEDS = (0x0100, 0x0800, 0x2000, 0x7FFF)


def variants(subject: int, obj: int) -> dict[str, list[str]]:
    """The variant name → ordered ``--prop`` specs that fly *subject* against *obj*."""
    subject_base = [
        f"{subject}.method_object={obj}",
        f"{subject}.byte[0x22]=0",
        f"{subject}.byte[0x23]=0",
        f"{subject}.byte[0x2C]=0",
        f"{subject}.byte[0x2D]=0",
        f"{subject}.byte[0x2E]=0",
        f"{subject}.byte[0x2F]=0",
        f"{subject}.acceleration=0",
    ]
    object_base = [
        f"{obj}.method=0",
        f"{obj}.speed=0",
        f"{obj}.byte[0x22]=0",
        f"{obj}.byte[0x23]=0",
        f"{obj}.byte[0x2C]=0",
        f"{obj}.byte[0x2D]=0",
        f"{obj}.byte[0x2E]=0",
        f"{obj}.byte[0x2F]=0",
        f"{obj}.acceleration=0",
    ]
    base = [*subject_base, *object_base]

    def follow(pitch_hi: int) -> list[str]:
        """Follow at distance 0x2000 with offset pitch ``pitch_hi << 8`` and offset yaw 0."""
        return [
            f"{subject}.method=4",
            f"{subject}.speed=0x2000",
            f"{subject}.byte[0x28]=0x00",
            f"{subject}.byte[0x29]=0x{pitch_hi:02X}",
            f"{subject}.byte[0x2A]=0",
            f"{subject}.byte[0x2B]=0",
        ]

    def offset_on(method: int, pitch: int, roll: int) -> list[str]:
        """*method* at distance 0x2000, offset yaw 0x4000, against an object at *pitch*, *roll*."""
        return [
            f"{subject}.method={method}",
            f"{subject}.speed=0x2000",
            f"{subject}.byte[0x28]=0",
            f"{subject}.byte[0x29]=0",
            f"{subject}.byte[0x2A]=0x00",
            f"{subject}.byte[0x2B]=0x40",
            f"{obj}.pitch={pitch:#x}" if pitch else f"{obj}.pitch=0",
            f"{obj}.roll={roll:#x}" if roll else f"{obj}.roll=0",
        ]

    out: dict[str, list[str]] = {}
    for number, speed in enumerate(SEEK_SPEEDS, start=1):
        out[f"SEEK{number}"] = [*base, f"{subject}.method=2", f"{subject}.speed=0x{speed:04X}"]
    out["CLAMPU"] = [*base, *follow(0x40)]
    out["CLAMPD"] = [*base, *follow(0xC0)]
    out["ATTFLAT"] = [*base, *offset_on(5, 0, 0)]
    out["ATTPIT"] = [*base, *offset_on(5, 0x2000, 0)]
    out["ATTROL"] = [*base, *offset_on(5, 0, 0x2000)]
    out["FOLPIT"] = [*base, *offset_on(4, 0x2000, 0)]
    return out


def _stored_slots(set_path: Path) -> list[int]:
    """The stored prop slots of *set_path*, as ``stuntreel set dump`` lists them."""
    dumped = subprocess.run(  # noqa: S603 - argv built here: the release binary
        [str(link.ensure_binary()), "set", "dump", str(set_path)],
        capture_output=True,
        text=True,
        check=True,
    )
    return [prop["slot"] for prop in json.loads(dumped.stdout)["props"]]


def write_variants(set_path: Path, subject: int, obj: int, out: Path) -> dict[str, list[str]]:
    """Write each variant to ``out/<NAME>.SET`` and the specs to ``variants.json``; return them."""
    specs = variants(subject, obj)
    out.mkdir(parents=True, exist_ok=True)
    binary = link.ensure_binary()
    for name, edits in specs.items():
        props = [token for spec in edits for token in ("--prop", spec)]
        done = subprocess.run(  # noqa: S603 - argv built here: the release binary
            [str(binary), "set", "edit", str(set_path), str(out / f"{name}.SET"), *props],
            capture_output=True,
            text=True,
            check=False,
        )
        if done.returncode:
            raise ValueError(f"stuntreel set edit {name}: {done.stderr.strip()}")
    (out / "variants.json").write_text(json.dumps(specs, indent=2) + "\n", encoding="utf-8")
    return specs


def main(argv: list[str] | None = None) -> int:
    """Write the flight-test variants named by *argv*; print each written path."""
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--set", type=Path, default=corpus_root() / "siarchive/Misc/Sets/BOMBING.SET")
    ap.add_argument("--subject", type=int, help="subject prop slot, default the first stored")
    ap.add_argument("--object", type=int, help="object prop slot, default the second stored")
    ap.add_argument("--out", type=Path, default=REPO / "build/flight-sets")
    args = ap.parse_args(argv)

    slots = _stored_slots(args.set)
    if (args.subject is None or args.object is None) and len(slots) < 2:
        print(
            f"{args.set} stores {len(slots)} prop slot(s); two are needed for the defaults",
            file=sys.stderr,
        )
        return 2
    subject = slots[0] if args.subject is None else args.subject
    obj = slots[1] if args.object is None else args.object
    specs = write_variants(args.set, subject, obj, args.out)
    for name in specs:
        print(args.out / f"{name}.SET")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
