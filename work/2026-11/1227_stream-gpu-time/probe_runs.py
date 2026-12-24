"""Run the #1227 probe binary under variants in interleaved rounds; one CSV row a run.

Usage: probe_runs.py OUT.csv --adapter gpu|lavapipe --rounds N --variant 'NAME [binary=PATH] [VAR=V]' ...

Each run is ``ab``'s headless ``LOCATION`` render (``--span``, default the whole loop
``12..=8262``); the row holds ``--report-timing``'s loop line and the probe's ``[probe1227]``
totals. Rounds alternate the variant order.
"""

from __future__ import annotations

import argparse
import csv
import re
import shutil
import subprocess
import sys
from pathlib import Path

from stunt_reel import ab_timing, dataroot
from stunt_reel.ab_timing import Cell

PROBE = re.compile(
    r"\[probe1227\] frames (\d+) bytes (\d+) prepare ([\d.]+) restage ([\d.]+) pack ([\d.]+) "
    r"write ([\d.]+) submit ([\d.]+) wait ([\d.]+) ms"
)
FIELDS = ("frames", "bytes", "prepare", "restage", "pack", "write", "submit", "wait")


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("out", type=Path)
    parser.add_argument("--adapter", default="gpu")
    parser.add_argument("--span", default="12..=8262")
    parser.add_argument("--rounds", type=int, default=4)
    parser.add_argument("--variant", action="append", type=ab_timing.parse_variant, default=[])
    args = parser.parse_args()
    root = dataroot.data_root()
    film = root / "builds" / "patch3" / "VAULT" / "LOCATION.FLM"
    archive = root / "captures" / "vault-location" / "archives" / "LOCATION.ALL"
    icd = root / "tools/mesa-25.2.8/x64/lvp_icd.x86_64.json"
    cell = Cell(args.span, args.adapter)
    scratch = dataroot.REPO_ROOT / "build" / "scratch" / "probe1227"
    new = not args.out.exists()
    with args.out.open("a", newline="", encoding="utf-8") as handle:
        writer = csv.writer(handle)
        if new:
            writer.writerow(("adapter", "round", "variant", "loop_ms", *FIELDS, "frames_sha256"))
        for rnd in range(args.rounds):
            order = args.variant if rnd % 2 == 0 else list(reversed(args.variant))
            for variant in order:
                out_dir = scratch / variant.name
                shutil.rmtree(out_dir, ignore_errors=True)
                argv = ab_timing.render_argv(
                    variant.binary, film, archive, root, cell, out_dir
                )
                env = ab_timing.environment_for(variant, args.adapter, icd)
                done = subprocess.run(
                    argv, env=env, capture_output=True, text=True, check=False,
                    cwd=dataroot.REPO_ROOT,
                )
                output = done.stdout + done.stderr
                if done.returncode != 0:
                    print(output[-2000:], file=sys.stderr)
                    return 1
                loop = ab_timing.parse_loop_ms(output)
                probe = PROBE.search(output)
                values = probe.groups() if probe else ("",) * len(FIELDS)
                color = ab_timing.file_sha256(out_dir / "frames.zst")
                row = (args.adapter, rnd, variant.name, loop, *values, color)
                writer.writerow(row)
                handle.flush()
                print(*row, flush=True)
                shutil.rmtree(out_dir, ignore_errors=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
