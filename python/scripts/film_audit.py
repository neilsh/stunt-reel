"""Audit a film's modern look with Ember and crop each finding for checking.

Usage::

    mise run film-audit -- --film bomb [--ticks 12,463] [--passes 2] [--software-only] [--no-build]

Ember (``opencode``, run through ``tools/opencode/headless``) sees only our modern stills and
names what looks broken, with a box per finding. It then sees each box in the original capture,
Mode 13h and modern, and says where the same thing shows. Each finding's crop lands in
``build/scratch/film-audit/<film>/crops/`` for a checker to judge (Haiku first, then the agent
running the audit), with ``claims.md`` listing them beside the open ``area:render`` issues and
``classic-diff/`` marking where Mode 13h differs from the capture. The crops hold pictures of the
original game: never publish them (NOTICE.md).
"""

from __future__ import annotations

import argparse
import contextlib
import json
import shutil
import subprocess
import sys
import tempfile
from collections.abc import Callable, Iterator, Sequence
from concurrent.futures import ThreadPoolExecutor
from dataclasses import asdict, dataclass
from pathlib import Path

import numpy as np
from gh_api import GhError, gh_json
from numpy.typing import NDArray
from PIL import Image, ImageDraw

from stunt_reel import all_archive, batch_films, dataroot, parity_pipeline, parity_probe
from stunt_reel.dataroot import REPO_ROOT
from stunt_reel.frame_pictures import (
    VIEWPORT_ROWS,
    capture_picture,
    png_picture,
    store_picture,
    tick_png,
)
from stunt_reel.images import label_band
from stunt_reel.parity_artifacts import RenderStore, read_capture
lazy from stunt_reel.batch_films import BatchFilm
lazy from stunt_reel.parity_pipeline import FilmJob

AUDIT_DIR = Path("build") / "scratch" / "film-audit"
HEADLESS = REPO_ROOT / "tools" / "opencode" / "headless"
MODEL = "opencode-go/muse-ember-1.1#high"
#: Frames or crops in one Ember call.
BATCH = 4
#: How much each scene pixel is enlarged in the pictures Ember sees.
SCALE = 3
#: Ember boxes are asked for on this scale, whatever the picture's size.
BOX_UNITS = 1000
#: A channel difference above this, past a one-pixel shift, marks a Mode 13h pixel.
DIFF_THRESHOLD = 12
#: Page size when reading open GitHub issues via REST.
PER_PAGE = 100

type Picture = NDArray[np.uint8]
type Box = tuple[int, int, int, int]
type Ask = Callable[[str, Sequence[Path]], str]

FIND_PROMPT = """You are checking still frames of a 1992 game film drawn by a modern renderer.
Do not use any tools; only look at the attached pictures. Each picture is one frame, and the
number stamped in its top-left corner is its tick.

Report only what looks broken: seams or lines across surfaces, z-fighting, black or missing
faces, holes, parts poking through other parts, things that wash out, bloom or darken so far that
they lose their shape or colour, markings that vanish or break up. Check that every vehicle,
building, explosion and cloud of smoke that belongs on the ground touches it, and report any
that floats above it or sinks into it.

These are intended, do NOT report them: distance haze that pales the sea, hills and towns; dark
ink outlines around objects and foliage; glossy highlights on vehicles and aircraft; textured
roofs, walls, road and grass; the soft style of smoke, dust and debris (not where they sit); a translucent disc
where a propeller or rotor spins; short black blade marks around a rotor; very low resolution.

Answer with one JSON object per line and nothing else:
{"tick": 123, "box": [x0, y0, x1, y1], "what": "one short sentence"}
The box is tight around the fault, on a scale of 0 to 1000 across and down the picture.
If no picture has a fault, answer NONE."""

CHECK_PROMPT = """Do not use any tools; only look at the attached pictures. Each picture shows one
region of one frame three times, left to right: ORIGINAL (the 1992 game's own picture), CLASSIC
(our exact re-render) and MODERN (our modern look). Its claim id is stamped above it.

For each claim below, say whether the thing described also shows in the ORIGINAL panel, and
whether it also shows in the CLASSIC panel. Differences of shading, smoothness or colour tone
alone do not count as the thing showing.

Answer with one JSON object per line and nothing else:
{"id": 1, "in_original": false, "in_classic": false}

Claims:
"""


@dataclass
class Claim:
    """One thing Ember saw in a modern still."""

    tick: int
    box: Box
    what: str
    id: int = 0
    passes: int = 1
    in_original: bool | None = None
    in_classic: bool | None = None

    def verdict(self) -> str:
        """What the second look says, for the checker to confirm."""
        if self.in_original is None:
            return "not re-checked"
        if self.in_original:
            return "also in the original"
        return "also in classic" if self.in_classic else "modern only"


def sample_ticks(captured: Sequence[int], count: int) -> list[int]:
    """``count`` ticks spread evenly over ``captured``, first and last included."""
    held = sorted(set(captured))
    if count >= len(held):
        return held
    if count < 2:
        return held[:count]
    return [held[round(i * (len(held) - 1) / (count - 1))] for i in range(count)]


def json_lines(text: str) -> list[dict[str, object]]:
    """Each line of ``text`` that is a JSON object; other lines are ignored."""
    found = []
    for line in text.splitlines():
        try:
            value = json.loads(line.strip().strip("`").rstrip(","))
        except json.JSONDecodeError:
            continue
        if isinstance(value, dict):
            found.append(value)
    return found


def scene_box(raw: object, width: int, height: int) -> Box | None:
    """``raw``, a box on the 0 to :data:`BOX_UNITS` scale, in scene pixels, or ``None``."""
    if not isinstance(raw, list) or len(raw) != 4:
        return None
    if not all(isinstance(v, int | float) for v in raw):
        return None
    x0, x1 = sorted(min(max(float(v), 0), BOX_UNITS) * width / BOX_UNITS for v in raw[0::2])
    y0, y1 = sorted(min(max(float(v), 0), BOX_UNITS) * height / BOX_UNITS for v in raw[1::2])
    left, top = min(int(x0), width - 1), min(int(y0), height - 1)
    return left, top, max(round(x1), left + 1), max(round(y1), top + 1)


def parse_claims(text: str, ticks: Sequence[int], width: int, height: int) -> list[Claim]:
    """The claims in one answer that name a tick of this call and a usable box."""
    claims = []
    for row in json_lines(text):
        tick, what = row.get("tick"), row.get("what")
        box = scene_box(row.get("box"), width, height)
        if isinstance(tick, int) and tick in ticks and isinstance(what, str) and box:
            claims.append(Claim(tick, box, what))
    return claims


def area(box: Box) -> int:
    """A box's pixel count."""
    return (box[2] - box[0]) * (box[3] - box[1])


def overlap(a: Box, b: Box) -> float:
    """The boxes' shared area over the smaller box's area."""
    across = max(0, min(a[2], b[2]) - max(a[0], b[0]))
    down = max(0, min(a[3], b[3]) - max(a[1], b[1]))
    return across * down / min(area(a), area(b))


def same_place(a: Box, b: Box) -> bool:
    """Whether two boxes are of a like size and mostly shared, so one fault seen twice."""
    return overlap(a, b) > 0.5 and max(area(a), area(b)) <= 4 * min(area(a), area(b))


def merge(claims: Sequence[Claim]) -> list[Claim]:
    """One claim per place and tick, counting how many reports it had, numbered from 1."""
    kept: list[Claim] = []
    for claim in sorted(claims, key=lambda c: (c.tick, c.box)):
        same = next(
            (k for k in kept if k.tick == claim.tick and same_place(k.box, claim.box)), None
        )
        if same is None:
            kept.append(claim)
        else:
            same.passes += claim.passes
    for number, claim in enumerate(kept, 1):
        claim.id = number
    return kept


def apply_checks(claims: Sequence[Claim], text: str) -> None:
    """Records the second look's answers on the claims they name."""
    by_id = {claim.id: claim for claim in claims}
    for row in json_lines(text):
        number = row.get("id")
        claim = by_id.get(number) if isinstance(number, int) else None
        original, classic = row.get("in_original"), row.get("in_classic")
        if claim and isinstance(original, bool) and isinstance(classic, bool):
            claim.in_original, claim.in_classic = original, classic


def differs(a: Picture, b: Picture) -> NDArray[np.bool_]:
    """The pixels of ``a`` or ``b`` with no near match within one pixel in the other."""

    def unmatched(x: Picture, y: Picture) -> NDArray[np.bool_]:
        height, width = x.shape[:2]
        padded = np.pad(y.astype(np.int16), ((1, 1), (1, 1), (0, 0)), mode="edge")
        nearest = np.full((height, width), 255, dtype=np.int16)
        for down in range(3):
            for across in range(3):
                shifted = padded[down : down + height, across : across + width]
                nearest = np.minimum(nearest, np.abs(x.astype(np.int16) - shifted).max(axis=2))
        return nearest > DIFF_THRESHOLD

    return unmatched(a, b) | unmatched(b, a)


def enlarge(picture: Picture, scale: int) -> Image.Image:
    """``picture`` with each pixel ``scale`` wide and tall."""
    return Image.fromarray(np.repeat(np.repeat(picture, scale, axis=0), scale, axis=1))


def stamp(picture: Image.Image, text: str) -> None:
    """Writes ``text`` in the picture's top-left corner on a black patch."""
    draw = ImageDraw.Draw(picture)
    draw.rectangle((0, 0, 8 * len(text) + 8, 18), fill=(0, 0, 0))
    draw.text((4, 3), text, fill=(255, 255, 0))


def crop_sheet(claim: Claim, pictures: Sequence[Picture]) -> Image.Image:
    """The claim's box, padded, in each of original, classic and modern, under its id."""
    height, width = pictures[0].shape[:2]
    x0, y0, x1, y1 = claim.box
    wide, tall = max(x1 - x0 + 24, 80), max(y1 - y0 + 24, 60)
    left = min(max((x0 + x1 - wide) // 2, 0), max(width - wide, 0))
    top = min(max((y0 + y1 - tall) // 2, 0), max(height - tall, 0))
    scale = max(1, round(480 / min(wide, width)))
    parts = [enlarge(p[top : top + tall, left : left + wide], scale) for p in pictures]
    cell = parts[0].width
    names = [f"claim {claim.id} tick {claim.tick}: ORIGINAL", "CLASSIC", "MODERN"]
    band = label_band([cell] * 3, names, 4)
    sheet = Image.new("RGB", (band.width, band.height + parts[0].height), (255, 0, 255))
    sheet.paste(band, (0, 0))
    for index, part in enumerate(parts):
        sheet.paste(part, (index * (cell + 4), band.height))
    return sheet


def headless_text(events: str) -> str:
    """The assistant text in ``opencode run --format json`` output."""
    texts = []
    for event in json_lines(events):
        part = event.get("part")
        if event.get("type") == "text" and isinstance(part, dict):
            texts.append(str(part.get("text", "")))
    return "\n".join(texts)


def ask_ember(prompt: str, images: Sequence[Path], *, tries: int = 3) -> str:
    """Ember's answer about ``images``, run from an empty directory outside the checkout."""
    failure = ""
    for _ in range(tries):
        with tempfile.TemporaryDirectory() as empty:
            argv = ["bash", str(HEADLESS), "-m", MODEL, prompt]
            for image in images:
                copy = Path(empty) / image.name
                shutil.copy(image, copy)
                argv += ["-f", copy.name]
            try:
                run = subprocess.run(  # noqa: S603 -- our own wrapper and prompt
                    argv, cwd=empty, capture_output=True, text=True, timeout=900, check=False
                )
            except subprocess.TimeoutExpired as err:
                failure = str(err)[-500:]
                continue
        answer = headless_text(run.stdout)
        if run.returncode == 0 and answer:
            return answer
        failure = (run.stdout + run.stderr)[-500:]
    raise RuntimeError(f"Ember gave no answer after {tries} tries: {failure}")


def batches[T](items: Sequence[T], size: int = BATCH) -> list[Sequence[T]]:
    """``items`` in runs of at most ``size``."""
    return [items[at : at + size] for at in range(0, len(items), size)]


def find(stills: dict[int, Path], passes: int, width: int, height: int, ask: Ask) -> list[Claim]:
    """What Ember reports in the modern stills over ``passes`` looks, merged."""
    calls = [batch for batch in batches(sorted(stills)) for _ in range(passes)]

    def look(ticks: Sequence[int]) -> list[Claim]:
        answer = ask(FIND_PROMPT, [stills[tick] for tick in ticks])
        claims = parse_claims(answer, ticks, width, height)
        if not claims and "NONE" not in answer:
            print(f"film_audit: unread answer for ticks {list(ticks)}:\n{answer}", file=sys.stderr)
        return claims

    with ThreadPoolExecutor(max_workers=BATCH) as pool:
        return merge([claim for found in pool.map(look, calls) for claim in found])


def recheck(claims: Sequence[Claim], crops: dict[int, Path], ask: Ask) -> None:
    """Has Ember say for each claim whether the original and classic panels show it too."""

    def look(batch: Sequence[Claim]) -> None:
        listed = "\n".join(f"{claim.id}: {claim.what}" for claim in batch)
        apply_checks(batch, ask(CHECK_PROMPT + listed, [crops[claim.id] for claim in batch]))

    with ThreadPoolExecutor(max_workers=BATCH) as pool:
        list(pool.map(look, batches(claims)))


def open_render_issues(
    fetch: Callable[[str], object] | None = None,
) -> tuple[list[tuple[int, str]], str | None]:
    """Open ``area:render`` issues as ``(number, title)`` pairs, or an error note."""
    get = fetch or (lambda path: gh_json("api", path, cwd=REPO_ROOT))
    issues: dict[int, str] = {}
    page = 1
    try:
        while True:
            # Numbered REST pages: cloud proxies block GraphQL and `gh api --paginate` next links.
            batch = get(
                f"repos/{{owner}}/{{repo}}/issues?state=open&labels=area:render"
                f"&per_page={PER_PAGE}&page={page}"
            )
            if not isinstance(batch, list):
                return [], "gh api returned an unexpected shape"
            for row in batch:
                if not isinstance(row, dict) or "pull_request" in row:
                    continue
                number, title = row.get("number"), row.get("title")
                if (
                    isinstance(number, int)
                    and not isinstance(number, bool)
                    and isinstance(title, str)
                ):
                    issues[number] = title
            if len(batch) < PER_PAGE:
                return sorted(issues.items()), None
            page += 1
    except GhError as err:
        return [], str(err)


def report(
    film: str,
    claims: Sequence[Claim],
    open_issues: Sequence[tuple[int, str]] = (),
    issues_error: str | None = None,
) -> str:
    """``claims.md``: one row per claim, with its crop, second look and open render issues."""
    lines = [
        f"# Film audit of {film}: {len(claims)} claims",
        "",
        "Unchecked: a checker judges each crop before anything is filed.",
        "",
        "| id | tick | box | reports | second look | what |",
        "|---|---|---|---|---|---|",
    ]
    lines += [
        f"| [{c.id}](crops/{c.id:03d}.png) | {c.tick} | {','.join(map(str, c.box))} "
        f"| {c.passes} | {c.verdict()} | {c.what.replace('|', '/')} |"
        for c in claims
    ]
    lines += ["", "## Open `area:render` issues", ""]
    if issues_error is not None:
        detail = " ".join(issues_error.split())
        suffix = f": {detail}" if detail else ""
        lines.append(f"Could not list open `area:render` issues from GitHub{suffix}")
    elif not open_issues:
        lines.append("None open.")
    else:
        lines += [f"- #{number}: {title}" for number, title in open_issues]
    return "\n".join(lines) + "\n"


def write_claims(
    out: Path,
    film: str,
    claims: Sequence[Claim],
    open_issues: Sequence[tuple[int, str]] = (),
    issues_error: str | None = None,
) -> None:
    """Writes ``claims.json`` and ``claims.md``."""
    rows = [asdict(claim) for claim in claims]
    (out / "claims.json").write_text(json.dumps(rows, indent=1) + "\n", encoding="utf-8")
    (out / "claims.md").write_text(
        report(film, claims, open_issues, issues_error), encoding="utf-8"
    )


@contextlib.contextmanager
def film_job(root: Path, name: str, film: BatchFilm | None) -> Iterator[FilmJob]:
    """The job for community film ``film``, or with none for the reference film ``name``."""
    if film is None:
        with parity_pipeline.reference_job(root, name) as job:
            yield job
        return
    with parity_pipeline.current_job(film, root) as job:
        if job is None:
            raise ValueError(
                f"no capture of {name}: mise run cloud-assets -- fetch captures-{name}"
            )
        yield job


def render(
    name: str,
    film: BatchFilm | None,
    out: Path,
    ticks: list[int] | None,
    count: int,
    software_only: bool,
) -> dict[int, list[Picture]]:
    """Each audited tick's original, classic and modern scene pixels."""
    with film_job(dataroot.data_root(), name, film) as job:
        capture = read_capture(job.capture)
        held = [frame.film_tick for frame in capture.frames]
        wanted = ticks or sample_ticks(held, count)
        found, missing = parity_probe.locate(capture, wanted)
        if missing:
            raise ValueError(f"ticks not in the capture: {sorted(missing)}")
        paired = parity_probe.paired_ticks(capture, wanted)
        shown = sorted(set(paired.values()))
        parity_pipeline.render_film(job, out / "store", ticks=shown, software_only=software_only)
        parity_pipeline.render_film(
            job, out / "modern", ticks=shown, software_only=software_only, look="modern"
        )
        store = RenderStore(out / "store")
        pictures = {}
        for tick, ordinal in found.items():
            three = [
                capture_picture(job.capture, ordinal, capture.geometry.width),
                store_picture(store, paired[tick]),
                png_picture(tick_png(out / "modern", paired[tick])),
            ]
            pictures[tick] = [picture[:VIEWPORT_ROWS] for picture in three]
    return pictures


def parse_args(argv: list[str] | None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument(
        "--film", required=True, help="a reference film's name or a community film's slug"
    )
    parser.add_argument("--ticks", help="comma list of captured film ticks (default: --count)")
    parser.add_argument("--count", type=int, default=22, help="ticks to sample (default 22)")
    parser.add_argument("--passes", type=int, default=2, help="looks at each frame (default 2)")
    parser.add_argument("--software-only", action="store_true", help="render on lavapipe")
    parser.add_argument("--no-build", action="store_true", help="reuse the release binary")
    args = parser.parse_args(argv)
    if args.count < 1 or args.passes < 1:
        parser.error("--count and --passes are at least 1")
    return args


def main(argv: list[str] | None = None) -> int:
    args = parse_args(argv)
    try:
        ticks = parity_probe.parse_ticks(args.ticks) if args.ticks else None
        film = batch_films.find(dataroot.corpus_of(dataroot.data_root()), args.film)
        problems = parity_pipeline.preflight(
            dataroot.data_root(),
            [] if film else [args.film],
            build_required=not args.no_build,
        )
        if problems:
            print("film_audit: " + "\n  ".join(problems), file=sys.stderr)
            return 2
        if not args.no_build:
            parity_pipeline.build_release()
        out = REPO_ROOT / AUDIT_DIR / args.film
        shutil.rmtree(out, ignore_errors=True)
        for sub in ("stills", "crops", "classic-diff"):
            (out / sub).mkdir(parents=True)
        pictures = render(args.film, film, out, ticks, args.count, args.software_only)
    except (ValueError, all_archive.ArchiveError) as err:
        print(f"film_audit: {err}", file=sys.stderr)
        return 2
    stills = {}
    for tick, (original, classic, modern) in pictures.items():
        still = enlarge(modern, SCALE)
        stamp(still, f"tick {tick}")
        stills[tick] = out / "stills" / f"tick_{tick:05d}.png"
        still.save(stills[tick])
        marked = classic.copy()
        marked[differs(original, classic)] = (255, 0, 255)
        enlarge(marked, SCALE).save(out / "classic-diff" / stills[tick].name)
    height, width = next(iter(pictures.values()))[0].shape[:2]
    claims = find(stills, args.passes, width, height, ask_ember)
    crops = {}
    for claim in claims:
        crops[claim.id] = out / "crops" / f"{claim.id:03d}.png"
        crop_sheet(claim, pictures[claim.tick]).save(crops[claim.id])
    open_issues, issues_error = open_render_issues()
    # Written before the second look too, so a failed call there leaves the list.
    write_claims(out, args.film, claims, open_issues, issues_error)
    recheck(claims, crops, ask_ember)
    write_claims(out, args.film, claims, open_issues, issues_error)
    print(out / "claims.md")
    return 0


if __name__ == "__main__":
    sys.exit(main())
