"""Diagnostic probes for parity work (see research/parity/measurement/probes.md).

Seven subcommands read a capture directory through the artifact adapter (its
``meta.json`` names each frame's planes and palettes) and a render directory
(its ``render.json`` and render store), and an eighth reads one ``report.json``
through the same adapter:

* ``index``  - where one palette index (or a range) lands in the capture and in our
  render at the same film ticks: pixel count, bounding box and centroid in each, and the
  centroid offset. ``--film`` renders the ticks once, as ``mise run frame`` does; ``--ours``
  reads an existing render store instead.
* ``crop``   - capture left of ours, one frame region, as a PNG.
* ``shift``  - best (dx, dy) that slides our actor silhouette onto the
  capture's object pixels, per scored frame.
* ``iou``    - mean IoU of our actor pixels against the capture's object
  pixels inside the actor's padded bounding box.
* ``register`` - per captured tick, the render-tick offset and the whole-page shift that best
  match the capture's backdrop edges (horizon, hills, road edges, sky bands; away from props
  and actors).
* ``edges`` - per captured tick and render layer class (uncovered, ocean, terrain, prop, actor),
  which way the mismatched pixels beside our index edges sit in the capture (by axis, side of the
  view centre, toward or away from it), and the 1 px shift that best matches the class and its
  worst region.
* ``retime`` - relabel an existing render by N ticks (negative allowed),
  rewriting its store and ``render.json``, so a timing hypothesis costs no
  rebuild.
* ``summary`` - the scored headline, the loss by class and the worst scored
  frames of one report: the scores a journal entry quotes, so the numbers are
  never retyped by hand.

Object pixels are capture pixels outside the film's ``background`` bands and not
index 0 or 255, within the render's viewport rows (``viewport_rows`` of 185 or less leaves out
the button bar). ``shift`` and ``iou`` take the backdrop index bands from the ``background``
field of the ``references.toml`` row of the film the capture's ``meta.json`` names, and refuse a
film whose row has none.
"""

from __future__ import annotations

import argparse
import contextlib
import shutil
import sys
from pathlib import Path

import numpy as np

from stunt_reel import dataroot, parity_layout, parity_pipeline, references
from stunt_reel.bench.mismatch import readout_mask
from stunt_reel.dataroot import REPO_ROOT
from stunt_reel.matched_frames import Reference
from stunt_reel.parity_artifacts import (
    LAYER_PROP,
    ArtifactError,
    RenderStore,
    read_capture,
    read_page,
    read_report,
)
from stunt_reel.parity_pipeline import RetimeError, retime_render
from stunt_reel.parity_probe import (
    BACKDROP_LAYERS,
    actor_iou,
    backdrop_mask,
    background_for,
    capture_actor_pixels,
    edge_band,
    edge_offsets,
    edges_rows,
    index_rows,
    is_object,
    make_crop,
    paired_ticks,
    parse_index_range,
    parse_ticks,
    register,
    registration_row,
    shift_summary,
    shifted_pixels,
    summary,
    world_shift,
)

#: Where ``index`` puts the render it makes, relative to the checkout (``mise run frame``'s tree).
INDEX_DIR = Path("build") / "scratch" / "index"


def cmd_index(args: argparse.Namespace) -> int:
    """Print where an index range lies in the capture and in our render, per film tick."""
    try:
        ticks = parse_ticks(args.ticks)
        lo, hi = parse_index_range(args.index)
    except ValueError as err:
        print(f"parity_probe: {err}", file=sys.stderr)
        return 2
    root = dataroot.data_root()
    if args.ours is not None:
        try:
            with references.open_reference(root, args.film) as reference:
                lines = index_rows(reference, args.ours, ticks, lo, hi)
        except ArtifactError as err:
            print(f"parity_probe: {err}", file=sys.stderr)
            return 2
    else:
        problems = parity_pipeline.preflight(root, [args.film], build_required=not args.no_build)
        if problems:
            print("parity_probe: " + "\n  ".join(problems), file=sys.stderr)
            return 2
        if not args.no_build:
            parity_pipeline.build_release()
        out = REPO_ROOT / INDEX_DIR / args.film
        with parity_pipeline.reference_job(root, args.film) as job:
            shutil.rmtree(out, ignore_errors=True)
            wanted = sorted({*paired_ticks(read_capture(job.capture), ticks).values(), *ticks})
            parity_pipeline.render_film(job, out, ticks=wanted, software_only=args.software_only)
            if not (out / "render.json").exists():
                print("parity_probe: every tick is past the film's end, nothing rendered")
                return 1
            lines = index_rows(job.capture, out, ticks, lo, hi)
    print(f"[index] {args.film} index {lo if lo == hi else f'{lo}-{hi}'}")
    for line in lines:
        print(line)
    return 0


def cmd_retime(args: argparse.Namespace) -> int:
    try:
        result = retime_render(
            args.ours,
            args.reference,
            args.out,
            args.by,
            force=args.force,
            allow_missing=args.allow_missing,
        )
    except RetimeError as err:
        print(f"retime: {err}", file=sys.stderr)
        return 2
    print(f"copied {result.copied} frames; missing {len(result.missing)} ticks")
    return 0


#: The report `mise run parity` writes for ctry, so a probe reads the render it just scored.
DEFAULT_REPORT = REPO_ROOT / parity_layout.report_dir("ctry") / "report.json"


def cmd_crop(args: argparse.Namespace) -> int:
    box = (args.x0, args.y0, args.x1, args.y1)
    try:
        make_crop(args.reference, args.ours, args.ordinal, args.tick, box, args.scale, args.out)
    except ValueError as err:
        print(f"parity_probe: {err}", file=sys.stderr)
        return 2
    return 0


def cmd_register(args: argparse.Namespace) -> None:
    """Per captured tick: does a render-tick offset or a whole-page shift best match the backdrop?

    Compares our backdrop pixels next to an index edge (:func:`edge_band`) with the capture's.
    """
    store = RenderStore(args.ours)
    geometry = store.record.geometry
    width, rows = geometry.width, geometry.plane_rows()
    reference = Reference(args.reference, store)
    by_tick = {frame.film_tick: frame for frame in reference.capture.frames}
    print(
        "tick pixels base | time: k dx dy agree gain | page: k dx dy agree gain | joint: k dx dy agree gain"
    )
    for tick in parse_ticks(args.ticks):
        frame = by_tick.get(tick)
        if frame is None:
            print(f"{tick} not captured")
            continue
        pages: dict[int, tuple[bytes, np.ndarray]] = {}
        for k in range(-args.time_reach, args.time_reach + 1):
            try:
                page = read_page(store, frame.render_tick + k)
            except ArtifactError:
                continue
            kept = BACKDROP_LAYERS + ((LAYER_PROP,) if args.with_props else ())
            keep = backdrop_mask(page.layers, width, rows, args.pad, kept)
            pages[k] = (page.indices, keep & edge_band(page.indices, width, rows))
        if 0 not in pages or not pages[0][1].any():
            print(f"{tick} not rendered" if 0 not in pages else f"{tick} 0 no backdrop edges")
            continue
        capture = reference.matched_frame(frame, frame.render_tick).capture_indices()
        print(registration_row(register(pages, capture, tick, width, rows, args.shift_reach)))


def cmd_edges(args: argparse.Namespace) -> None:
    """Per captured tick and layer class: which way, and how far, do mismatched edges sit?

    For each mismatched pixel next to one of our index edges, counts the four-neighbours where
    the capture shows our index, by axis, side of the view centre and toward or away from it,
    and finds each class's and its worst region's best 1 px shift (:func:`edge_offsets`).
    ``--offset k`` compares our page ``k`` ticks after the one the scorer pairs.
    """
    store = RenderStore(args.ours)
    geometry = store.record.geometry
    width, rows = geometry.width, geometry.plane_rows()
    reference = Reference(args.reference, store)
    by_tick = {frame.film_tick: frame for frame in reference.capture.frames}
    print(
        "tick class mismatched edge near | x: lo toward away hi toward away"
        " | y: lo toward away hi toward away | shift dx dy agree gain"
    )
    for tick in parse_ticks(args.ticks):
        frame = by_tick.get(tick)
        if frame is None:
            print(f"{tick} not captured")
            continue
        try:
            page = read_page(store, frame.render_tick + args.offset)
        except ArtifactError:
            print(f"{tick} not rendered")
            continue
        capture = reference.matched_frame(frame, frame.render_tick).capture_indices()
        plane = np.frombuffer(capture, dtype=np.uint8)[: width * geometry.height]
        ignore = readout_mask(plane.reshape(geometry.height, width))
        found = edge_offsets(page.indices, page.layers, capture, ignore, width, rows, args.reach)
        for line in edges_rows(tick, found):
            print(line)


def cmd_shift(args: argparse.Namespace) -> None:
    background = background_for(args.reference)
    store = RenderStore(args.ours)
    geometry = store.record.geometry
    width, rows = geometry.width, geometry.plane_rows()
    reference = Reference(args.reference, store)
    print("film_tick actor_px dx dy hit world_dx world_dy world_agree")
    shifts: list[tuple[int, int, int, int]] = []
    for matched in reference.from_report(read_report(args.report)):
        page = matched.page
        pixels = page.actor_pixels()
        if len(pixels) < args.min_pixels:
            continue
        capture_index = matched.capture_indices()
        sample = pixels[::3]
        best = (-1, 0, 0)
        for dy in range(-args.reach, args.reach + 1, 2):
            for dx in range(-args.reach, args.reach + 1, 2):
                hit = 0
                for p in sample:
                    x, y = p % width + dx, p // width + dy
                    if (
                        0 <= x < width
                        and 0 <= y < rows
                        and is_object(capture_index[y * width + x], background)
                    ):
                        hit += 1
                if hit > best[0]:
                    best = (hit, dx, dy)
        capture_actor = capture_actor_pixels(
            capture_index,
            shifted_pixels(pixels, best[1], best[2], width, rows),
            width,
            rows,
            background,
        )
        world = world_shift(
            page.indices, capture_index, pixels, width, rows, args.world_reach, capture_actor
        )
        shifts.append((best[1], best[2], world[0], world[1]))
        print(
            matched.frame.film_tick,
            len(pixels),
            best[1],
            best[2],
            round(best[0] / len(sample), 2),
            world[0],
            world[1],
            round(world[2], 2),
        )
    print(shift_summary(shifts))


def cmd_iou(args: argparse.Namespace) -> None:
    value, count = actor_iou(
        args.report, args.reference, args.ours, args.every, args.pad, args.min_pixels
    )
    print(f"{value:.4f} {count}")


def cmd_summary(args: argparse.Namespace) -> None:
    for line in summary(args.report, worst=args.worst):
        print(line)


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    sub = parser.add_subparsers(required=True)
    commands = (
        ("crop", cmd_crop),
        ("shift", cmd_shift),
        ("iou", cmd_iou),
        ("retime", cmd_retime),
        ("summary", cmd_summary),
    )
    index = sub.add_parser("index", help=cmd_index.__doc__)
    index.set_defaults(func=cmd_index)
    index.add_argument(
        "--film",
        required=True,
        choices=references.reference_films(dataroot.data_root()),
    )
    index.add_argument("--ticks", required=True, help="comma list of 0-based film ticks")
    index.add_argument("--index", required=True, help="a palette index, or a range such as 236-239")
    index.add_argument(
        "--ours",
        type=Path,
        default=None,
        help="an existing render directory to read, instead of rendering --ticks now",
    )
    index.add_argument("--no-build", action="store_true", help="reuse the release binary")
    index.add_argument(
        "--software-only",
        action="store_true",
        help="render on the software adapter (lavapipe), even when a GPU is available",
    )
    reg = sub.add_parser("register", help=cmd_register.__doc__)
    reg.set_defaults(func=cmd_register)
    reg.add_argument(
        "--reference",
        type=dataroot.data_path_arg,
        default=None,
        help="a capture directory (default: ctry's reference from references.toml)",
    )
    reg.add_argument("--ours", type=Path, required=True, help="render directory")
    reg.add_argument("--ticks", required=True, help="comma list of captured film ticks")
    reg.add_argument("--time-reach", type=int, default=4, help="render ticks tried either side")
    reg.add_argument("--shift-reach", type=int, default=6, help="page shift tried either way, px")
    reg.add_argument("--pad", type=int, default=8, help="px left out around props and actors")
    reg.add_argument("--with-props", action="store_true", help="compare prop pixels too")
    edges = sub.add_parser("edges", help=cmd_edges.__doc__)
    edges.set_defaults(func=cmd_edges)
    edges.add_argument(
        "--reference",
        type=dataroot.data_path_arg,
        default=None,
        help="a capture directory (default: ctry's reference from references.toml)",
    )
    edges.add_argument("--ours", type=Path, required=True, help="render directory")
    edges.add_argument("--ticks", required=True, help="comma list of captured film ticks")
    edges.add_argument("--reach", type=int, default=2, help="shift tried either way, px")
    edges.add_argument(
        "--offset", type=int, default=0, help="read our page this many ticks after the scored one"
    )
    for name, fn in commands:
        p = sub.add_parser(name)
        p.set_defaults(func=fn)
        p.add_argument(
            "--reference",
            type=dataroot.data_path_arg,
            default=None,
            help="a capture directory (default: ctry's reference from references.toml)",
        )
        if name == "summary":
            p.add_argument(
                "--report",
                type=Path,
                default=DEFAULT_REPORT,
                help="report.json (default: the one mise run parity last wrote for ctry)",
            )
            p.add_argument("--worst", type=int, default=5, help="low-scoring frames to list")
            continue
        p.add_argument("--ours", type=Path, required=True, help="render directory")
        if name == "crop":
            p.add_argument("ordinal", type=int)
            p.add_argument("tick", type=int)
            for edge in ("x0", "y0", "x1", "y1"):
                p.add_argument(edge, type=int)
            p.add_argument("--scale", type=int, default=3)
            p.add_argument("--out", type=Path, required=True)
        elif name == "retime":
            p.add_argument("--out", type=Path, required=True, help="output render directory")
            p.add_argument("--by", type=int, required=True, help="ticks to shift; may be negative")
            p.add_argument("--force", action="store_true", help="replace a non-empty --out")
            p.add_argument("--allow-missing", action="store_true", help="skip absent sources")
        else:
            p.add_argument(
                "--report",
                type=Path,
                default=DEFAULT_REPORT,
                help="report.json (default: the one mise run parity last wrote for ctry)",
            )
            p.add_argument("--min-pixels", type=int, default=100)
        if name == "shift":
            p.add_argument("--reach", type=int, default=40)
            p.add_argument(
                "--world-reach", type=int, default=12, help="largest whole-frame shift tried"
            )
        if name == "iou":
            p.add_argument("--every", type=int, default=2, help="use every Nth scored frame")
            p.add_argument("--pad", type=int, default=25)
    return parser


def main() -> int:
    args = build_parser().parse_args()
    with contextlib.ExitStack() as stack:
        if args.func is not cmd_summary and args.func is not cmd_index and args.reference is None:
            try:
                args.reference = stack.enter_context(
                    references.open_reference(dataroot.data_root(), "ctry")
                )
            except references.ReferenceCaptureError as err:
                print(f"parity_probe: {err}", file=sys.stderr)
                return 1
        try:
            result = args.func(args)
        except references.ReferenceCaptureError as err:
            print(f"parity_probe: {err}", file=sys.stderr)
            return 1
    return 0 if result is None else int(result)


if __name__ == "__main__":
    sys.exit(main())
