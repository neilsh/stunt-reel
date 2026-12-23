"""Load every stock-only community film on open models, draw one still each, record the result.

Usage::

    mise run open-model:film-sweep [--jobs N] [--timeout S] [--films ID[,ID]] [--no-build] [--out DIR]

The films are the rows of ``data/films/catalogue.csv`` whose source is ``community``, that read,
have actors and bind no custom shape. Each plays headless on the kit island with
``--force-open-models`` and draws its middle tick. ``data/films/loads.csv`` gets one row per
film: ``ok`` or ``fails``, the seconds, the peak memory and the last error line, stamped
with the checkout's commit (``--films`` keeps the rows of the films it skips); the stills and their contact sheets go to
``build/scratch/film-sweep/``. Rerun ``mise run film-catalogue`` afterwards to fold the
results into the catalogue's ``hosting`` column.
"""

from __future__ import annotations

import argparse
import csv
import re
import shutil
import subprocess
import sys
import time
from concurrent import futures
from dataclasses import dataclass
from pathlib import Path

from PIL import Image, ImageDraw

from stunt_reel import cli_args, dataroot, parity_pipeline, public_assets
from stunt_reel.dataroot import REPO_ROOT
from stunt_reel.link import binary_locked, binary_path

#: The catalogue the films come from.
CATALOGUE = REPO_ROOT / "data" / "films" / "catalogue.csv"
#: Where the results go.
LOADS = REPO_ROOT / "data" / "films" / "loads.csv"
#: The stills' and sheets' folder, relative to the checkout.
OUT_DIR = Path("build") / "scratch" / "film-sweep"
#: The corpus folder the catalogue's names are relative to, under the data root.
FILMS = Path("siarchive") / "Films"
#: The header of ``loads.csv``.
LOADS_HEADER = ("id", "commit", "status", "seconds", "peak_mib", "detail")
#: A still's size, as ``stuntreel`` draws it by default.
TILE = (320, 240)
#: Tiles across and down on one contact sheet.
SHEET_GRID = (6, 5)
#: The height of a tile's caption strip.
CAPTION = 14
#: What a missing corpus needs fetched.
FETCH = "mise run cloud-assets -- fetch corpus-community-films-all"

_PEAK = re.compile(r"memory peak ([0-9.]+) MiB")


@dataclass(frozen=True)
class Film:
    """One film to sweep: its catalogue id, first name and middle tick."""

    id: str
    name: str
    tick: int


@dataclass(frozen=True)
class Load:
    """What one film's load did."""

    film: Film
    ok: bool
    seconds: float
    peak_mib: str
    detail: str


def sweep_films(rows: list[dict[str, str]]) -> list[Film]:
    """The catalogue *rows* the sweep loads: community films that read, have actors, no custom."""
    return [
        Film(row["id"], row["names"].split(";")[0], int(row["ticks"]) // 2)
        for row in rows
        if row["source"] == "community"
        and row["ticks"] != ""
        and row["shapes"] != ""
        and row["custom"] == "0"
    ]


def render_argv(binary: Path, flm: Path, film: Film, kit: Path, png: Path) -> list[str]:
    """The headless command that loads *flm* on open models and draws its middle tick to *png*."""
    return [
        str(binary),
        str(flm),
        "--force-open-models",
        "--headless",
        "--report-memory",
        "--player",
        str(kit / "PLAYONE.EXE"),
        "--font",
        str(kit / "PFONT.BIN"),
        "--tick-range",
        f"{film.tick}..={film.tick}",
        "-o",
        str(png),
    ]


def last_error(output: str) -> str:
    """The line of *output* that says why a load failed, commas and quotes made safe for CSV."""
    lines = [line.strip() for line in output.splitlines() if line.strip()]
    errors = [line for line in lines if "error" in line.lower() or "panicked" in line]
    line = (errors or lines or ["no output"])[-1]
    return line.replace(",", ";").replace('"', "'")[:200]


def load(binary: Path, corpus: Path, kit: Path, stills: Path, film: Film, timeout: float) -> Load:
    """Loads *film* once and reports what happened."""
    png = stills / f"{film.id}.png"
    png.unlink(missing_ok=True)
    argv = render_argv(binary, corpus / film.name, film, kit, png)
    started = time.monotonic()
    code, tail = parity_pipeline.run_command(argv, timeout=timeout)
    seconds = time.monotonic() - started
    peak = _PEAK.search(tail)
    ok = code == 0 and png.is_file()
    detail = "" if ok else f"exit {code}: {last_error(tail)}"
    return Load(film, ok, seconds, peak.group(1) if peak else "", detail)


def write_loads(path: Path, loads: list[Load], commit: str, *, keep: bool) -> None:
    """Writes *loads* to *path*, sorted by id; with *keep*, rows for films not swept stay."""
    rows: dict[str, list[str]] = {}
    if keep and path.is_file():
        with path.open(newline="", encoding="utf-8") as f:
            rows = {row[0]: row for row in list(csv.reader(f))[1:]}
    for done in loads:
        rows[done.film.id] = [
            done.film.id,
            commit,
            "ok" if done.ok else "fails",
            f"{done.seconds:.1f}",
            done.peak_mib,
            done.detail,
        ]
    with path.open("w", newline="", encoding="utf-8") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(LOADS_HEADER)
        writer.writerows(rows[key] for key in sorted(rows))


def draw_sheets(loads: list[Load], stills: Path, out_dir: Path) -> list[Path]:
    """Lays the stills of *loads* out on numbered contact sheets, each captioned with its name."""
    across, down = SHEET_GRID
    per_sheet = across * down
    sheets: list[Path] = []
    ordered = sorted(loads, key=lambda done: done.film.name.lower())
    for first in range(0, len(ordered), per_sheet):
        page = ordered[first : first + per_sheet]
        sheet = Image.new("RGB", (across * TILE[0], down * (TILE[1] + CAPTION)), "black")
        draw = ImageDraw.Draw(sheet)
        for index, done in enumerate(page):
            x = (index % across) * TILE[0]
            y = (index // across) * (TILE[1] + CAPTION)
            png = stills / f"{done.film.id}.png"
            if done.ok and png.is_file():
                with Image.open(png) as still:
                    sheet.paste(still.convert("RGB").resize(TILE), (x, y + CAPTION))
            else:
                draw.text((x + 8, y + CAPTION + 8), done.detail[:48], fill="red")
            caption = f"{done.film.name} @{done.film.tick}"
            draw.text((x + 2, y + 1), caption, fill="white" if done.ok else "red")
        path = out_dir / f"sheet-{first // per_sheet + 1:02d}.png"
        sheet.save(path)
        sheets.append(path)
    return sheets


def head_commit() -> str:
    """The checkout's commit, short, with ``+dirty`` when the tree has changes."""
    git = shutil.which("git")
    if git is None:
        raise SystemExit("film_sweep: git is not on PATH")
    commit = subprocess.run(  # noqa: S603
        [git, "rev-parse", "--short", "HEAD"],
        cwd=REPO_ROOT,
        capture_output=True,
        text=True,
        check=True,
    ).stdout.strip()
    dirty = subprocess.run(  # noqa: S603
        [git, "status", "--porcelain", "--untracked-files=no"],
        cwd=REPO_ROOT,
        capture_output=True,
        text=True,
        check=True,
    ).stdout.strip()
    return f"{commit}+dirty" if dirty else commit


def parse_args(argv: list[str]) -> argparse.Namespace:
    """The ``open-model:film-sweep`` arguments."""
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--jobs", type=int, default=4, help="films loaded at once (4)")
    parser.add_argument("--timeout", type=float, default=180.0, help="seconds per film (180)")
    cli_args.add_renamed(
        parser, "--films", old="--only", dest="only", help="ID[,ID]: the films to sweep"
    )
    parser.add_argument("--no-build", action="store_true", help="reuse the release binary")
    cli_args.add_renamed(
        parser, "--out", old="--out-dir", dest="out_dir", type=Path, help="the stills' directory"
    )
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    """Sweeps the films, writes ``loads.csv`` and the sheets; returns the process exit code."""
    args = parse_args(sys.argv[1:] if argv is None else argv)
    root = dataroot.data_root()
    kit = root / public_assets.INTO
    corpus = dataroot.corpus_root() / FILMS
    if not kit.is_dir():
        print(f"film_sweep: no kit at {kit}; mise run public-assets -- fetch", file=sys.stderr)
        return 1
    if not corpus.is_dir():
        print(f"film_sweep: no {corpus}; {FETCH}", file=sys.stderr)
        return 1
    with CATALOGUE.open(newline="", encoding="utf-8") as f:
        films = sweep_films(list(csv.DictReader(f)))
    if args.only is not None:
        wanted = {name.strip() for name in args.only.split(",")}
        films = [film for film in films if film.id in wanted]
    if not args.no_build:
        if binary_locked(binary_path()):
            print("film_sweep: release binary is in use; rerun with --no-build", file=sys.stderr)
            return 2
        parity_pipeline.build_release()
    out_dir = args.out_dir if args.out_dir is not None else REPO_ROOT / OUT_DIR
    stills = out_dir / "stills"
    stills.mkdir(parents=True, exist_ok=True)
    binary = binary_path()
    commit = head_commit()
    loads: list[Load] = []
    with futures.ThreadPoolExecutor(max_workers=args.jobs) as pool:
        pending = [
            pool.submit(load, binary, corpus, kit, stills, film, args.timeout) for film in films
        ]
        for job in futures.as_completed(pending):
            done = job.result()
            loads.append(done)
            state = "ok" if done.ok else f"FAILS {done.detail}"
            print(f"[{len(loads)}/{len(films)}] {done.film.name} {done.seconds:.1f}s {state}")
    write_loads(LOADS, loads, commit, keep=args.only is not None)
    for sheet in draw_sheets(loads, stills, out_dir):
        print(sheet)
    failed = sum(not done.ok for done in loads)
    print(f"film_sweep: {len(loads) - failed} of {len(loads)} films load; results in {LOADS}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
