"""Run makeone.refusal on every corpus film and print one CSV row each, plus a check against stuntreel.

usage: refusal_survey.py CORPUS GAME_RES > refusals.csv

The check: created_shape_ids equals `stuntreel film-shapes` for every film that walks.
"""

import csv
import subprocess
import sys
from pathlib import Path

from stunt_reel import dataroot
from stunt_reel.flm_walk import FlmWalkError, created_shape_ids
from stunt_reel.tac import makeone

root, res = Path(sys.argv[1]), Path(sys.argv[2])
films = sorted(f for f in root.rglob("*") if f.suffix.upper() == ".FLM")
binary = dataroot.REPO_ROOT / "target" / "release" / "stuntreel"
rows = subprocess.run(
    [binary, "film-shapes", "--flm", *map(str, films)], capture_output=True, text=True, check=False
).stdout.splitlines()[1:]
rust: dict[str, set[int]] = {}
for line in rows:
    film, shape, _ = line.rsplit(",", 2)
    rust.setdefault(film, set()).add(int(shape, 16))
out = csv.writer(sys.stdout, lineterminator="\n")
out.writerow(["film", "refusal", "custom_ids", "sibling_all", "ids_match_stuntreel"])
for film in films:
    data = film.read_bytes()
    try:
        match = created_shape_ids(data) == rust.get(str(film), set())
    except FlmWalkError:
        match = None
    why = makeone.refusal(data, res)
    kind = "" if why is None else "custom-shapes" if "shape id" in why else "never-ends"
    custom = why.split("creates ")[1].split(" ")[0] if kind == "custom-shapes" else ""
    sibling = any(
        p.suffix.upper() == ".ALL" and p.stem.upper() == film.stem.upper()
        for p in film.parent.iterdir()
    )
    out.writerow([film.relative_to(root).as_posix(), kind, custom, sibling, match])
