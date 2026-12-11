"""Redraw the site status page's parity stills: one comparison sheet per reference film.

Usage::

    mise run status-stills -- [--films ctry,intro] [--no-build]

For each film, renders the tick its ``research/parity/status/stills.toml`` row names (a film
without a row takes its capture's middle page) on lavapipe, as the expected scores are measured,
and writes ``research/parity/status/<film>.png``: the captured frame beside our render, with
their composite and index map beneath (`parity_probe.make_strip`). Each redrawn film's row is
rewritten with today's UTC date, ``HEAD``'s commit and the adapter; other rows are kept.

Needs a data root with the corpus and captures, so it runs locally or in a cloud session after
``mise run cloud-assets -- fetch``, never in CI. Refuses a ``crates/`` that differs from ``HEAD``,
so the commit recorded is the one drawn, and a render on any adapter but lavapipe (set
``VK_DRIVER_FILES`` to its ICD: docs/howto/render-on-lavapipe.md).
Exit status: ``0`` when every film is drawn, ``1`` when a film or the run is refused, ``2`` for
bad arguments.
"""

from __future__ import annotations

import argparse
import subprocess
import sys
import tempfile
import tomllib
from datetime import UTC, datetime
from pathlib import Path
from typing import Any
lazy from collections.abc import Sequence

from stunt_reel import dataroot, parity_pipeline, parity_probe, references, site_status
from stunt_reel.dataroot import REPO_ROOT
from stunt_reel.expected_scores import clean_crates_tree, dirty_crates_paths
from stunt_reel.parity_artifacts import RenderStore, read_capture

#: Each sheet's enlargement, so the page shows the 320x200 screen at a readable size.
SCALE = 2
#: The rows of the page the scene fills, as the parity strip crops it.
VIEWPORT_ROWS = int(parity_pipeline.RENDER_FLAGS[-1])


class StillRefusedError(Exception):
    """A film whose still cannot be drawn, and why."""


def read_rows(path: Path) -> dict[str, dict[str, Any]]:
    """The rows of the stills record at *path*; empty when it does not exist."""
    try:
        text = path.read_text(encoding="utf-8")
    except FileNotFoundError:
        return {}
    return {film: dict(row) for film, row in tomllib.loads(text).items()}


def middle_tick(capture: Path) -> int:
    """The film tick of the capture's middle page."""
    frames = read_capture(capture).frames
    return frames[len(frames) // 2].film_tick


def head_commit(repo: Path) -> str:
    """``HEAD``'s full commit id."""
    return subprocess.run(  # noqa: S603 - fixed git arguments
        ["git", "-C", str(repo), "rev-parse", "HEAD"],  # noqa: S607 - git from PATH
        check=True,
        capture_output=True,
        text=True,
    ).stdout.strip()


def draw(job: parity_pipeline.FilmJob, tick: int, scratch: Path, out: Path) -> str:
    """Render *job*'s *tick* on lavapipe into *scratch* and write its sheet to *out*; the adapter.

    Raises `StillRefusedError` when the capture lacks *tick* or the render was not on lavapipe.
    """
    capture = read_capture(job.capture)
    found, missing = parity_probe.locate(capture, [tick])
    if tick not in found:
        before, after = missing[tick]
        raise StillRefusedError(f"tick {tick} is not captured (nearest: {before}, {after})")
    shown = parity_probe.paired_ticks(capture, [tick])[tick]
    parity_pipeline.render_film(job, scratch, ticks=[shown], software_only=True)
    adapter = RenderStore(scratch).record.adapter
    if adapter is None or adapter.adapter_class != "cpu" or "llvmpipe" not in adapter.name:
        name = "no adapter" if adapter is None else adapter.name
        raise StillRefusedError(f"drawn on {name}, not lavapipe; see render-on-lavapipe.md")
    box = (0, 0, capture.geometry.width, min(VIEWPORT_ROWS, capture.geometry.height))
    out.parent.mkdir(parents=True, exist_ok=True)
    parity_probe.make_strip(job.capture, [scratch], found[tick], shown, box, SCALE, out)
    return adapter.name


def main(argv: Sequence[str] | None = None) -> int:
    root = dataroot.data_root()
    films = references.reference_films(root)
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--films", default=",".join(films), help="comma list (default: all)")
    parser.add_argument("--no-build", action="store_true", help="reuse the release binary")
    args = parser.parse_args(argv)
    wanted = [film for film in args.films.split(",") if film]
    unknown = sorted(set(wanted) - set(films))
    if unknown:
        parser.error(f"not reference films: {', '.join(unknown)}")

    if clean_crates_tree(REPO_ROOT) is None:
        dirty = dirty_crates_paths(REPO_ROOT)
        detail = ", ".join(dirty) if dirty else "git cannot read crates/"
        print(f"status_stills: crates/ differs from HEAD ({detail}); commit first", file=sys.stderr)
        return 1
    problems = parity_pipeline.preflight(root, wanted, build_required=not args.no_build)
    if problems:
        print("status_stills: " + "\n  ".join(problems), file=sys.stderr)
        return 1
    if not args.no_build:
        parity_pipeline.build_release()

    record = REPO_ROOT / site_status.STILLS_RECORD
    rows = read_rows(record)
    commit = head_commit(REPO_ROOT)
    today = datetime.now(UTC).date().isoformat()
    status = 0
    for film in wanted:
        with (
            parity_pipeline.reference_job(root, film) as job,
            tempfile.TemporaryDirectory() as scratch,
        ):
            row = rows.get(film, {})
            tick = int(row["tick"]) if "tick" in row else middle_tick(job.capture)
            out = REPO_ROOT / site_status.STILLS / f"{film}.png"
            try:
                adapter = draw(job, tick, Path(scratch) / "store", out)
            except StillRefusedError as err:
                print(f"status_stills: {film}: {err}", file=sys.stderr)
                status = 1
                continue
        rows[film] = {"tick": tick, "date": today, "commit": commit, "adapter": adapter}
        print(out.relative_to(REPO_ROOT))
    ordered = {film: rows[film] for film in films if film in rows}
    ordered |= {film: row for film, row in rows.items() if film not in ordered}
    record.write_text(site_status.stills_toml(ordered), encoding="utf-8")
    return status


if __name__ == "__main__":
    sys.exit(main())
