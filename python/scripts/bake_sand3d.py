#!/usr/bin/env python3
"""Bake the sand3d pack's stale rows, then rewrite its hashes, table and credits.

Usage: ``mise run bake-sand3d -- [--ids 0x3F53,..] [--family NAME] [--rerun] [--verify]
[--credits]``. Each row of ``assets/packs/sand3d/rows.toml`` and ``rows/*.toml`` whose program hash
(``stunt_reel.sand3d_pack.program_hash``) differs from ``HASHES.tsv`` runs
``tools/bake-sand3d/bake.py`` under ``$BAKE_PYTHON``, handing the program its triangle budget
(``stunt_reel.sand3d_pack.budget`` of the shape's ``data/open/shapes.csv`` row), (Python 3.13 with the bpy 5.3.1 wheel and
sand3d 1.7.0; ``docs/howto/bake-the-sand3d-pack.md``); the GLB is checked against the prop's box
and normalised. ``--family`` picks rows whose program is ``templates/NAME.py``; ``--rerun``
rebakes unchanged rows; ``--verify`` bakes the picked rows into ``build/scratch`` and names each
whose bytes differ from the committed GLB, writing nothing; ``--credits`` only rewrites the
credits in ``assets/packs/CREDITS.md``.

Exit status: 0; 1 when a row fails or ``--verify`` finds a difference; 2 when ``$BAKE_PYTHON``
is unset.
"""

import argparse
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

from stunt_reel import cli_args, sand3d_pack
lazy from stunt_reel.sand3d_pack import Row

REPO_ROOT = Path(__file__).resolve().parents[2]
PACK = REPO_ROOT / "assets/packs/sand3d"
OPEN = REPO_ROOT / "data/open"
TABLE = OPEN / "packs/sand3d.toml"
SCRIPT = REPO_ROOT / "tools/bake-sand3d/bake.py"
SCRATCH = REPO_ROOT / "build/scratch"
#: How far a normalised GLB's extent may be from the box, as a fraction of it.
EXTENT_TOLERANCE = 0.001
#: How far above or below 0 a normalised GLB's lowest vertex may be, in metres.
GROUND_TOLERANCE = 0.0005


class BakeError(Exception):
    """A row the bake cannot write."""


def run_bake(
    python: str, row: Row, box: tuple[float, float, float], budget: int, out: Path
) -> None:
    """Runs ``bake.py`` under `python` for `row` at `box` ``(W, L, H)`` mm with its triangle
    `budget`, writing raw `out`.

    Raises:
        BakeError: when the bake fails.
    """
    tools = sand3d_pack.read_pack(PACK)["tools"]
    home = SCRATCH / "sand3d-home"
    shutil.rmtree(home, ignore_errors=True)
    home.mkdir(parents=True)
    cmd = [
        python, "-P", "-s", str(SCRIPT), str(PACK), row.program, row.entry, str(out),
        *(str(v) for v in box), str(budget), json.dumps(row.params), tools["sand3d"], tools["bpy"],
    ]  # fmt: skip
    env = {"PYTHONHASHSEED": "0", "PATH": os.environ["PATH"], "HOME": str(home)}
    done = subprocess.run(cmd, env=env, capture_output=True, text=True, check=False)  # noqa: S603
    if done.returncode or not out.is_file():
        raise BakeError(f"{row.id:#06x}: bake.py failed\n{done.stdout}{done.stderr}")


def checked_glb(row: Row, box: tuple[float, float, float], raw: bytes) -> bytes:
    """`raw` normalised (``sand3d_pack.normalise_glb``) after checking its extent and floor.

    Raises:
        BakeError: when the model does not fill `box` or leaves the ground.
    """
    tools = sand3d_pack.read_pack(PACK)["tools"]
    generator = sand3d_pack.GENERATOR.format(sand3d=tools["sand3d"], bpy=tools["bpy"])
    want = (box[0] / 1000, box[2] / 1000, box[1] / 1000)  # glTF x, y up, z: W, H, L

    def size(data: bytes) -> tuple[list[float], float]:
        lo, hi = sand3d_pack.glb_extent(data)
        return [b - a for a, b in zip(lo, hi, strict=True)], lo[1]

    raw_size, _ = size(raw)
    millimetres = all(
        abs(s - w * 1000) <= EXTENT_TOLERANCE * w * 1000
        for s, w in zip(raw_size, want, strict=True)
    )
    data = sand3d_pack.normalise_glb(raw, 0.001 if millimetres else 1, generator)
    got, floor = size(data)
    if any(abs(g - w) > EXTENT_TOLERANCE * w for g, w in zip(got, want, strict=True)):
        raise BakeError(f"{row.id:#06x}: extent {got} m is not the box {list(want)} m")
    if abs(floor) > GROUND_TOLERANCE:
        raise BakeError(f"{row.id:#06x}: lowest vertex at {floor} m, not 0")
    return data


def pick(rows: list[Row], only: str | None, family: str | None) -> list[Row]:
    """The rows `only` (comma-separated ids) and `family` (``templates/<family>.py``) name."""
    if only:
        ids = {int(i, 16) for i in only.split(",")}
        unknown = ids - {r.id for r in rows}
        if unknown:
            raise BakeError(
                f"no rows.toml row for {', '.join(f'{i:#06x}' for i in sorted(unknown))}"
            )
        rows = [r for r in rows if r.id in ids]
    if family:
        rows = [r for r in rows if r.program == f"templates/{family}.py"]
    return rows


def bake(args: argparse.Namespace, python: str) -> int:
    """Bakes the picked stale rows (or, with ``--verify``, compares them); the exit status."""
    rows = sand3d_pack.read_rows(PACK)
    tools = sand3d_pack.read_pack(PACK)["tools"]
    hashes = sand3d_pack.read_hashes(PACK / "HASHES.tsv")
    inputs = sand3d_pack.budget_inputs(OPEN / "shapes.csv")
    failed = 0
    for row in pick(rows, args.only, args.family):
        box = sand3d_pack.box_mm(row.id, OPEN)
        if row.id not in inputs:
            raise BakeError(f"{row.id:#06x}: no tris in shapes.csv, so no budget")
        budget = sand3d_pack.budget(*inputs[row.id])
        program = sand3d_pack.program_hash(row, PACK, box, budget, tools)
        if not (args.force or args.verify) and hashes.get(row.glb, ("", ""))[1] == program:
            continue
        with tempfile.TemporaryDirectory(dir=SCRATCH) as tmp:
            raw = Path(tmp) / "raw.glb"
            try:
                run_bake(python, row, box, budget, raw)
                data = checked_glb(row, box, raw.read_bytes())
            except BakeError as e:
                print(f"bake-sand3d: {e}", file=sys.stderr)
                failed += 1
                continue
        if args.verify:
            committed = PACK / row.glb
            same = committed.is_file() and committed.read_bytes() == data
            print(f"{row.id:#06x}: {'same' if same else 'DIFFERS from'} {row.glb}")
            failed += not same
            continue
        (PACK / row.glb).parent.mkdir(exist_ok=True)
        (PACK / row.glb).write_bytes(data)
        hashes[row.glb] = (hashlib.sha256(data).hexdigest(), program)
        print(f"{row.id:#06x}: baked {row.glb}")
    if not args.verify:
        live = {r.glb for r in rows}
        sand3d_pack.write_hashes(
            PACK / "HASHES.tsv", {k: v for k, v in hashes.items() if k in live}
        )
        TABLE.write_text(sand3d_pack.table_text(rows), encoding="utf-8", newline="\n")
        sand3d_pack.write_credits(REPO_ROOT)
    return 1 if failed else 0


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    cli_args.add_renamed(
        parser, "--ids", old="--only", dest="only", help="comma-separated ids, such as 0x3F53"
    )
    parser.add_argument("--family", help="rows whose program is templates/FAMILY.py")
    cli_args.add_renamed(
        parser,
        "--rerun",
        old="--force",
        dest="force",
        action="store_true",
        help="rebake unchanged rows",
    )
    parser.add_argument("--verify", action="store_true", help="compare fresh bakes, write nothing")
    parser.add_argument("--credits", action="store_true", help="only rewrite the credits")
    args = parser.parse_args(argv)
    if args.credits:
        sand3d_pack.write_credits(REPO_ROOT)
        return 0
    python = os.environ.get("BAKE_PYTHON")
    if not python:
        print(
            "bake-sand3d: set BAKE_PYTHON to a Python 3.13 with bpy 5.3.1 and sand3d 1.7.0;"
            " see docs/howto/bake-the-sand3d-pack.md"
        )
        return 2
    SCRATCH.mkdir(parents=True, exist_ok=True)
    try:
        return bake(args, python)
    except BakeError as e:
        print(f"bake-sand3d: {e}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
