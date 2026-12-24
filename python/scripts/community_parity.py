"""Community pixel parity: the offline inventory, candidate collector and advisory comparator (#2624).

Usage:
    mise run community-parity -- --data-root <root> inventory [--mode pixel|open-model] [--films SLUG,...]
    mise run community-parity -- --data-root <root> collect --out <candidate.toml> [--films SLUG,...]
    mise run community-parity -- --data-root <root> compare --baseline <scores.toml> --candidate <candidate.toml>
    mise run community-parity -- --data-root <root> merge --out <candidate.toml> <part.toml>...

``--data-root`` names both the corpus and captures root and the existing batch-output root.
The command is read-only apart from an explicit candidate output path: it never fetches
assets and never runs the emulator.

A film that passes every check but has no scored frame is written as ``[[unscored]]``, with no
SSIM or IoU. ``merge`` joins partial candidates measured alike.

``compare`` flags a film for manual review when its mean SSIM moved by at least the advisory
0.002 trigger in either direction. The trigger is an advisory review trigger for the first
survey: it is not a CI gate and does not say anything about statistical noise.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import math
import os
import sys
import tempfile
import tomllib
from collections.abc import Sequence
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING

from stunt_reel import (
    batch_ledger,
    cli_args,
    cloud_assets,
    community_evidence,
    parity_layout,
)
from stunt_reel.batch_films import BatchFilm, discover
from stunt_reel.dataroot import REPO_ROOT, corpus_of
from stunt_reel.parity_artifacts import parse_report

if TYPE_CHECKING:
    from collections.abc import Mapping

__all__ = [
    "BlockedRow",
    "InventoryRow",
    "ScoresError",
    "collect",
    "compare_text",
    "format_scores",
    "inventory",
    "main",
    "merge",
    "read_scores",
]

#: The advisory SSIM review trigger of the first survey (issue #2624): not a CI gate, and
#: not a claim about statistical noise.
SSIM_REVIEW_TRIGGER = 0.002

#: The checked-in baseline path ``collect`` and ``merge`` refuse to write; #2625 creates it.
BASELINE_PATH = REPO_ROOT / "research" / "parity" / "community" / "scores.toml"

_MEASURED_FIELDS = (
    "commit",
    "crates",
    "adapter",
    "mesa_package_version",
    "corpus_key",
    "freeflight_key",
)
_FILM_STRINGS = (
    "slug",
    "flm_sha256",
    "all_sha256",
    "capture_key",
    "capture_sha256",
    "scored_frame_sha256",
)
_FILM_INTS = ("reference_frames", "scored_frames")
_FILM_NUMBERS = ("min_fade_level", "mean_ssim_scored", "mean_iou_scored")
_UNSCORED_STRINGS = (
    "slug",
    "flm_sha256",
    "all_sha256",
    "capture_key",
    "capture_sha256",
    "reason",
)
_UNSCORED_INTS = ("reference_frames",)

#: The one reason a row is ``[[unscored]]``.
NO_SCORED_FRAME = "no scored frame"

#: A read scores file: ``[measured]``, then the scored and the unscored films by slug.
type Scores = tuple[dict[str, str], dict[str, dict[str, object]], dict[str, dict[str, object]]]


class ScoresError(ValueError):
    """A scores file is not schema 1 in the format of step 4; the message says why."""


@dataclass(frozen=True)
class InventoryRow:
    """One matched film: its slug, full ``.FLM`` SHA-256, lane and capture archive key."""

    slug: str
    flm_sha256: str
    mode: str
    capture_key: str


@dataclass(frozen=True)
class BlockedRow:
    """One population film that cannot be matched, with the reason it is blocked."""

    slug: str
    reason: str
    capture_key: str


def inventory(
    manifest: cloud_assets.Manifest, corpus: Path
) -> tuple[list[InventoryRow], list[BlockedRow], dict[str, BatchFilm]]:
    """The population of *manifest* matched against the films of *corpus*.

    The population is every ``captures-<slug>`` entry with ``into == "captures/<slug>"`` and a
    key and SHA-256; the aggregate ``captures`` entry and every ``captures-video-*`` entry are
    out. A film is in the pixel lane exactly when it has a sibling ``.ALL``
    (``BatchFilm.has_sibling_all``); every other matched film is open-model. A missing match
    is a blocked row, never inferred from a base filename, a collection name, the existence
    of a frame archive, the old ledger or the blank ``alls`` column. ``discover`` gives a
    colliding slug a hash suffix, so a slug here matches at most one film.
    """
    population = []
    for name in sorted(manifest.archives):
        archive = manifest.archives[name]
        if not name.startswith("captures-") or name.startswith("captures-video-"):
            continue
        slug = name.removeprefix("captures-")
        if archive.into != f"captures/{slug}" or not archive.key or not archive.sha256:
            continue
        population.append((slug, archive))
    key_counts: dict[str, int] = {}
    for _slug, archive in population:
        key_counts[archive.key or ""] = key_counts.get(archive.key or "", 0) + 1
    films = discover(corpus) if corpus.is_dir() else []
    by_slug = {film.slug: film for film in films}
    rows: list[InventoryRow] = []
    blocked: list[BlockedRow] = []
    films_by_slug: dict[str, BatchFilm] = {}
    for slug, archive in population:
        key = archive.key or ""
        if key_counts[key] > 1:
            blocked.append(BlockedRow(slug, f"duplicate capture identity (key {key})", key))
            continue
        film = by_slug.get(slug)
        if film is None:
            blocked.append(BlockedRow(slug, "no corpus film", key))
            continue
        mode = "pixel" if film.has_sibling_all else "open-model"
        rows.append(InventoryRow(slug, film.sha256, mode, key))
        films_by_slug[slug] = film
    rows.sort(key=lambda row: row.slug)
    blocked.sort(key=lambda row: row.slug)
    return rows, blocked, films_by_slug


def _names(value: str | None) -> list[str]:
    """The non-empty, stripped items of a comma list."""
    return [] if value is None else [name.strip() for name in value.split(",") if name.strip()]


def _inventory_lines(rows: Sequence[InventoryRow], blocked: Sequence[BlockedRow]) -> list[str]:
    """One ``slug,flm_sha256,mode,capture_key`` line per film, sorted by slug."""
    lines = {row.slug: f"{row.slug},{row.flm_sha256},{row.mode},{row.capture_key}" for row in rows}
    for row in blocked:
        lines[row.slug] = f"{row.slug},blocked,blocked,{row.capture_key}"
    return [lines[slug] for slug in sorted(lines)]


def _toml_string(value: str) -> str:
    """*value* as a TOML basic string."""
    return json.dumps(value)


def format_scores(
    measured: Mapping[str, object],
    films: Sequence[Mapping[str, object]],
    unscored: Sequence[Mapping[str, object]] = (),
) -> str:
    """The deterministic schema-1 scores text: UTF-8, LF endings, slugs sorted, scores at
    round-trip precision."""
    lines = ["schema = 1", "", "[measured]"]
    lines += [f"{field} = {_toml_string(str(measured[field]))}" for field in _MEASURED_FIELDS]
    for film in films:
        lines += ["", "[[film]]"]
        lines.append(f"slug = {_toml_string(str(film['slug']))}")
        for field in ("flm_sha256", "all_sha256", "capture_key", "capture_sha256"):
            lines.append(f"{field} = {_toml_string(str(film[field]))}")
        lines.append(f"reference_frames = {int(str(film['reference_frames']))}")
        lines.append(f"scored_frames = {int(str(film['scored_frames']))}")
        lines.append(f"min_fade_level = {float(str(film['min_fade_level']))!r}")
        sky = film["sky_indices"]
        if not isinstance(sky, Sequence) or isinstance(sky, str):
            raise ScoresError("a [[film]] sky_indices is not a pair of integers")
        lines.append(f"sky_indices = [{int(str(sky[0]))}, {int(str(sky[1]))}]")
        lines.append(f"scored_frame_sha256 = {_toml_string(str(film['scored_frame_sha256']))}")
        lines.append(f"mean_ssim_scored = {float(str(film['mean_ssim_scored']))!r}")
        lines.append(f"mean_iou_scored = {float(str(film['mean_iou_scored']))!r}")
    for film in unscored:
        lines += ["", "[[unscored]]"]
        for field in ("slug", "flm_sha256", "all_sha256", "capture_key", "capture_sha256"):
            lines.append(f"{field} = {_toml_string(str(film[field]))}")
        lines.append(f"reference_frames = {int(str(film['reference_frames']))}")
        lines.append(f"reason = {_toml_string(str(film['reason']))}")
    return "\n".join(lines) + "\n"


def read_scores(path: Path) -> Scores:
    """A schema-1 scores file: its ``[measured]`` table and its films by slug.

    Raises ScoresError on any schema violation.
    """
    try:
        document = tomllib.loads(path.read_text(encoding="utf-8"))
    except OSError as err:
        raise ScoresError(f"cannot read {path}: {err}") from err
    except tomllib.TOMLDecodeError as err:
        raise ScoresError(f"{path} is not valid TOML: {err}") from err
    tables = set(document) - {"schema", "measured"}
    if (
        document.get("schema") != 1
        or "measured" not in document
        or not tables
        or not tables <= {"film", "unscored"}
    ):
        raise ScoresError(
            f"{path} does not hold schema 1 with [measured] and [[film]] or [[unscored]] tables"
        )
    measured_raw = document["measured"]
    if not isinstance(measured_raw, dict) or set(measured_raw) != set(_MEASURED_FIELDS):
        raise ScoresError(f"{path}: [measured] must hold exactly {', '.join(_MEASURED_FIELDS)}")
    measured: dict[str, str] = {}
    for field in _MEASURED_FIELDS:
        value = measured_raw[field]
        if not isinstance(value, str) or not value:
            raise ScoresError(f"{path}: measured.{field} is not a non-empty string")
        measured[field] = value
    films = _read_table(path, document, "film", _FILM_STRINGS, _FILM_INTS, _FILM_NUMBERS)
    unscored = _read_table(path, document, "unscored", _UNSCORED_STRINGS, _UNSCORED_INTS, ())
    both = sorted(set(films) & set(unscored))
    if both:
        raise ScoresError(f"{path}: film {both[0]} appears twice")
    return measured, films, unscored


def _read_table(
    path: Path,
    document: Mapping[str, object],
    table: str,
    strings: Sequence[str],
    ints: Sequence[str],
    numbers: Sequence[str],
) -> dict[str, dict[str, object]]:
    """The rows of *document*'s array *table* by slug, each holding exactly the named fields.

    A ``[[film]]`` row also holds ``sky_indices``.
    """
    raw_rows = document.get(table, [])
    if not isinstance(raw_rows, list):
        raise ScoresError(f"{path}: {table} is not an array of tables")
    rows: dict[str, dict[str, object]] = {}
    wanted = set(strings) | set(ints) | set(numbers)
    if table == "film":
        wanted.add("sky_indices")
    for entry in raw_rows:
        if not isinstance(entry, dict) or set(entry) != wanted:
            raise ScoresError(
                f"{path}: a [[{table}]] table does not hold exactly its schema-1 fields"
            )
        for field in strings:
            if not isinstance(entry[field], str) or not entry[field]:
                raise ScoresError(f"{path}: {table}.{field} is not a non-empty string")
        for field in ints:
            if not isinstance(entry[field], int) or isinstance(entry[field], bool):
                raise ScoresError(f"{path}: {table}.{field} is not an integer")
        for field in numbers:
            value = entry[field]
            if isinstance(value, bool) or not isinstance(value, int | float):
                raise ScoresError(f"{path}: {table}.{field} is not a number")
            entry[field] = float(value)
        if "sky_indices" in wanted:
            sky = entry["sky_indices"]
            if (
                not isinstance(sky, list)
                or len(sky) != 2
                or not all(isinstance(v, int) and not isinstance(v, bool) for v in sky)
            ):
                raise ScoresError(f"{path}: {table}.sky_indices is not a pair of integers")
        slug = str(entry["slug"])
        if slug in rows:
            raise ScoresError(f"{path}: film {slug} appears twice")
        rows[slug] = entry
    return rows


def _comparable_fields() -> list[tuple[str, bool]]:
    """The fields two rows must share to compare, as ``(name, in_measured)``."""
    return [
        ("flm_sha256", False),
        ("all_sha256", False),
        ("capture_key", False),
        ("capture_sha256", False),
        ("corpus_key", True),
        ("freeflight_key", True),
        ("adapter", True),
        ("mesa_package_version", True),
        ("min_fade_level", False),
        ("sky_indices", False),
        ("reference_frames", False),
        ("scored_frames", False),
        ("scored_frame_sha256", False),
    ]


def _differing(
    base_measured: Mapping[str, str],
    before: Mapping[str, object],
    cand_measured: Mapping[str, str],
    after: Mapping[str, object],
) -> list[str]:
    """The comparable fields that differ; a film field only one row holds is not compared."""
    return [
        name
        for name, in_measured in _comparable_fields()
        if (in_measured or (name in before and name in after))
        and (base_measured if in_measured else before)[name]
        != (cand_measured if in_measured else after)[name]
    ]


def compare_text(baseline: Scores, candidate: Scores) -> list[str]:
    """The advisory comparison of two schema-1 scores files, one line per film.

    A film whose SSIM moved by at least :data:`SSIM_REVIEW_TRIGGER` in either direction is
    flagged for manual review. The trigger is advisory: it is not a CI gate and does not say
    anything about statistical noise. Unscored films follow under their own heading; a film
    scored in one file and unscored in the other is not comparable.
    """
    base_measured, base_films, base_unscored = baseline
    cand_measured, cand_films, cand_unscored = candidate
    lines = [
        f"baseline measured commit {base_measured['commit']} crates {base_measured['crates']}",
        f"candidate measured commit {cand_measured['commit']} crates {cand_measured['crates']}",
        (
            "advisory trigger: |delta SSIM| >= 0.002 flags a film for manual review; "
            "it is not a CI gate and does not say anything about statistical noise"
        ),
    ]
    for slug in sorted(set(base_films) | set(cand_films)):
        if slug in cand_unscored:
            lines.append(f"{slug} not comparable (scored -> unscored)")
            continue
        if slug in base_unscored:
            lines.append(f"{slug} not comparable (unscored -> scored)")
            continue
        if slug not in cand_films:
            lines.append(f"{slug} removed")
            continue
        if slug not in base_films:
            lines.append(f"{slug} added")
            continue
        before, after = base_films[slug], cand_films[slug]
        differing = _differing(base_measured, before, cand_measured, after)
        ssim_before, ssim_after = (
            float(str(before["mean_ssim_scored"])),
            float(str(after["mean_ssim_scored"])),
        )
        iou_before, iou_after = (
            float(str(before["mean_iou_scored"])),
            float(str(after["mean_iou_scored"])),
        )
        line = (
            f"{slug} ssim {ssim_before:.7f} -> {ssim_after:.7f} "
            f"delta {ssim_after - ssim_before:+.7f} "
            f"iou {iou_before:.7f} -> {iou_after:.7f} delta {iou_after - iou_before:+.7f}"
        )
        if differing:
            line += f" not comparable ({', '.join(differing)})"
        elif abs(ssim_after - ssim_before) >= SSIM_REVIEW_TRIGGER:
            line += " flagged for manual review"
        lines.append(line)
    moved = set(base_films) | set(cand_films)
    unscored = sorted((set(base_unscored) | set(cand_unscored)) - moved)
    if unscored:
        lines.append("unscored films (no SSIM or IoU):")
    for slug in unscored:
        line = f"{slug} unscored"
        if slug not in cand_unscored:
            line += " removed"
        elif slug not in base_unscored:
            line += " added"
        else:
            differing = _differing(
                base_measured, base_unscored[slug], cand_measured, cand_unscored[slug]
            )
            if differing:
                line += f" not comparable ({', '.join(differing)})"
        lines.append(line)
    return lines


class _CollectError(RuntimeError):
    """One row collect cannot take; the message is its reason."""


def _collect_row(
    row: InventoryRow,
    film: BatchFilm,
    data_root: Path,
    records: Sequence[batch_ledger.Record],
    keys: community_evidence.EvidenceKeys,
    adapter: str,
    package: str,
) -> tuple[dict[str, object], tuple[str, ...]]:
    """One pixel film's scores-file row and measured tuple, or raise _CollectError.

    A row with ``reason`` is an unscored one.
    """
    slug = row.slug
    latest_render = batch_ledger.latest(list(records), slug, "render")
    if latest_render is None:
        raise _CollectError("no render ledger record")
    if latest_render.status != "ok":
        raise _CollectError(
            f"latest render record is {latest_render.status} ({latest_render.message})"
        )
    latest = batch_ledger.latest(list(records), slug, "score")
    if latest is None:
        raise _CollectError("no score ledger record")
    if latest.status != "ok":
        raise _CollectError(f"latest score record is {latest.status} ({latest.message})")
    film_dir = data_root / parity_layout.batch_film_dir(slug)
    try:
        sidecar = community_evidence.read_evidence_sidecar(
            film_dir / "report" / community_evidence.COMMUNITY_EVIDENCE_FILE
        )
    except community_evidence.CommunityEvidenceError as err:
        raise _CollectError(str(err)) from err
    report_path = film_dir / "report" / "report.json"
    try:
        report_bytes = report_path.read_bytes()
    except OSError as err:
        raise _CollectError(f"no report at {report_path}: {err}") from err
    if hashlib.sha256(report_bytes).hexdigest() != sidecar["report_sha256"]:
        raise _CollectError("the sidecar report digest does not match report.json")
    try:
        report = parse_report(report_bytes, report_path)
        report.validate(report_path)
    except Exception as err:
        raise _CollectError(f"the report cannot be read: {err}") from err
    if any(frame.scored is None for frame in report.per_frame):
        raise _CollectError("the report holds a frame with no scored flag")
    scored = [frame for frame in report.per_frame if frame.scored]
    if len(scored) != report.scored_frames:
        raise _CollectError(
            f"the report scores {len(scored)} frame(s) but records {report.scored_frames}"
        )
    ticks = [frame.film_tick for frame in report.per_frame]
    if report.reference_frames < 2 or len(ticks) < 2 or max(ticks) <= min(ticks):
        raise _CollectError("the report holds fewer than two capture frames across advancing ticks")
    if report.unmatched != 0:
        raise _CollectError(f"the report has {report.unmatched} unmatched page(s)")
    # ``report.validate`` has refused means on a report that scores no frame.
    unscored = report.scored_frames == 0
    if not unscored and any(
        mean is None or not math.isfinite(mean)
        for mean in (report.mean_ssim_scored, report.mean_iou_scored)
    ):
        raise _CollectError("the report holds no finite scored SSIM and IoU")
    if str(sidecar["adapter"]) != adapter:
        raise _CollectError(f"the sidecar adapter {sidecar['adapter']} is not the pinned {adapter}")
    if str(sidecar["mesa_package_version"]) != package:
        raise _CollectError(
            f"the sidecar mesa-vulkan-drivers {sidecar['mesa_package_version']} "
            f"is not the pinned {package}"
        )
    if (
        str(sidecar["corpus_key"]) != keys.corpus_key
        or str(sidecar["freeflight_key"]) != keys.freeflight_key
    ):
        raise _CollectError(
            "the sidecar archive keys are not the pinned corpus and freeflight keys"
        )
    if str(sidecar["capture_key"]) != row.capture_key:
        raise _CollectError("the sidecar capture key is not the inventory capture key")
    if str(sidecar["flm_sha256"]) != row.flm_sha256:
        raise _CollectError("the sidecar .FLM SHA-256 is not the inventory SHA-256")
    sibling = community_evidence.sibling_all_sha256(film.flm)
    if sibling is None or str(sidecar["all_sha256"]) != sibling:
        raise _CollectError("the sidecar .ALL SHA-256 is not the film's sibling archive")
    digest = hashlib.sha256(
        "".join(f"{frame.ordinal},{frame.film_tick}\n" for frame in scored).encode("ascii")
    ).hexdigest()
    measured = (
        str(sidecar["commit"]),
        str(sidecar["crates"]),
        str(sidecar["adapter"]),
        str(sidecar["mesa_package_version"]),
        str(sidecar["corpus_key"]),
        str(sidecar["freeflight_key"]),
    )
    identity: dict[str, object] = {
        "slug": slug,
        "flm_sha256": sidecar["flm_sha256"],
        "all_sha256": sidecar["all_sha256"],
        "capture_key": sidecar["capture_key"],
        "capture_sha256": sidecar["capture_sha256"],
        "reference_frames": report.reference_frames,
    }
    if unscored:
        return identity | {"reason": NO_SCORED_FRAME}, measured
    entry = identity | {
        "scored_frames": report.scored_frames,
        "min_fade_level": report.min_fade_level,
        "sky_indices": list(report.sky_indices),
        "scored_frame_sha256": digest,
        "mean_ssim_scored": report.mean_ssim_scored,
        "mean_iou_scored": report.mean_iou_scored,
    }
    return entry, measured


def _is_baseline(out: Path) -> bool:
    """Whether *out* is the checked-in baseline, after saying so."""
    if out.resolve() != BASELINE_PATH.resolve():
        return False
    print(
        f"community-parity: refusing to write the checked-in baseline {BASELINE_PATH}",
        file=sys.stderr,
    )
    return True


def _write_candidate(
    out: Path,
    measured: Mapping[str, object],
    rows: Sequence[Mapping[str, object]],
    verb: str,
) -> int:
    """Replace *out* atomically with *rows*; 0 on success, else 1."""
    rows = sorted(rows, key=lambda row: str(row["slug"]))
    films = [row for row in rows if "reason" not in row]
    unscored = [row for row in rows if "reason" in row]
    text = format_scores(measured, films, unscored)
    out.parent.mkdir(parents=True, exist_ok=True)
    handle, tmp = tempfile.mkstemp(prefix=out.name + ".", dir=out.parent)
    try:
        with os.fdopen(handle, "w", encoding="utf-8", newline="\n") as handle_out:
            handle_out.write(text)
        Path(tmp).replace(out)
    except OSError as err:
        Path(tmp).unlink(missing_ok=True)
        print(f"community-parity: cannot write {out}: {err}", file=sys.stderr)
        return 1
    note = f" ({len(unscored)} unscored)" if unscored else ""
    print(f"community-parity: {verb} {len(rows)} film(s){note} to {out}")
    return 0


def merge(out: Path, parts: Sequence[Path]) -> int:
    """Join the partial candidates *parts* into *out*.

    Returns 0 on success, 2 on an unreadable part, and 1 when the parts differ in
    ``[measured]``, share a film, or *out* is the checked-in baseline.
    """
    if _is_baseline(out):
        return 1
    measured: dict[str, str] = {}
    rows: dict[str, dict[str, object]] = {}
    for part in parts:
        try:
            part_measured, films, unscored = read_scores(part)
        except ScoresError as err:
            print(f"community-parity: {err}", file=sys.stderr)
            return 2
        if measured and part_measured != measured:
            print(
                f"community-parity: the [measured] table of {part} differs from {parts[0]}",
                file=sys.stderr,
            )
            return 1
        measured = part_measured
        part_rows = films | unscored
        twice = sorted(set(rows) & set(part_rows))
        if twice:
            print(f"community-parity: {twice[0]} is in two parts", file=sys.stderr)
            return 1
        rows |= part_rows
    return _write_candidate(out, measured, list(rows.values()), "merged")


def collect(
    data_root: Path,
    out: Path,
    *,
    only: Sequence[str] = (),
    manifest: cloud_assets.Manifest | None = None,
    repo: Path = REPO_ROOT,
) -> int:
    """Write the candidate at *out* from the selected pixel rows under *data_root*.

    Returns 0 on success. On any input, provenance or coverage error it reports each row by
    slug and reason and returns 1 without replacing *out*.
    """
    errors: list[str] = []
    if _is_baseline(out):
        return 1
    manifest = manifest if manifest is not None else cloud_assets.read_manifest()
    try:
        keys = community_evidence.evidence_keys(
            {name: archive.key for name, archive in manifest.archives.items()}
        )
        adapter = community_evidence.pinned_lavapipe_adapter(repo)
        package = community_evidence.pinned_mesa_package_version(
            repo / ".claude" / "cloud-setup.sh"
        )
    except community_evidence.CommunityEvidenceError as err:
        print(f"community-parity: {err}", file=sys.stderr)
        return 1
    if not community_evidence.clean_pin_files(repo):
        print(
            "community-parity: "
            + ", ".join(community_evidence.PIN_FILES)
            + " differ from HEAD; collect reads its pins from the measured commit",
            file=sys.stderr,
        )
        return 1
    rows, blocked, films = inventory(manifest, corpus_of(data_root))
    known = {row.slug for row in rows} | {row.slug for row in blocked}
    unknown = sorted(set(only) - known)
    if unknown:
        print(f"community-parity: unknown slug(s): {', '.join(unknown)}", file=sys.stderr)
        return 1
    blocked_by_slug = {row.slug: row for row in blocked}
    selected = [row for row in rows if row.mode == "pixel" and (not only or row.slug in only)]
    for slug in only:
        if slug in blocked_by_slug:
            errors.append(f"{slug}: blocked ({blocked_by_slug[slug].reason})")
        elif slug in known and all(row.slug != slug for row in selected):
            errors.append(f"{slug}: not in the pixel lane")
    records = batch_ledger.read(data_root / parity_layout.batch_root() / "ledger.jsonl")
    entries: list[dict[str, object]] = []
    measured_set: set[tuple[str, ...]] = set()
    for row in selected:
        try:
            entry, row_measured = _collect_row(
                row, films[row.slug], data_root, records, keys, adapter, package
            )
        except _CollectError as err:
            errors.append(f"{row.slug}: {err}")
            continue
        entries.append(entry)
        measured_set.add(row_measured)
    if len(measured_set) > 1:
        errors.append(
            "collect: the rows do not share one measured commit, crates tree, "
            "adapter, package version and input-key set"
        )
    if errors:
        for error in errors:
            print(error, file=sys.stderr)
        return 1
    if not entries:
        print("community-parity: no pixel row could be collected", file=sys.stderr)
        return 1
    measured_values = measured_set.pop()
    measured: dict[str, str] = dict(zip(_MEASURED_FIELDS, measured_values, strict=True))
    return _write_candidate(out, measured, entries, "collected")


def parse_args(argv: Sequence[str] | None = None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        prog="mise run community-parity --",
        description=__doc__,
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog="compare flags a film at |delta SSIM| >= 0.002 for manual review; the trigger "
        "is advisory, not a CI gate, and says nothing about statistical noise.",
    )
    parser.add_argument(
        "--data-root",
        type=Path,
        required=True,
        help="the corpus and captures root and the batch-output root",
    )
    commands = parser.add_subparsers(dest="command", required=True)
    inv = commands.add_parser("inventory", help="list the matched population by lane")
    inv.add_argument("--mode", choices=("pixel", "open-model"), default=None)
    cli_args.add_renamed(
        inv, "--films", old="--only", dest="only", help="comma list of slugs; default: all"
    )
    col = commands.add_parser("collect", help="write a candidate scores file from pixel rows")
    col.add_argument("--out", type=Path, required=True, help="the candidate TOML to write")
    cli_args.add_renamed(
        col,
        "--films",
        old="--only",
        dest="only",
        help="comma list of slugs; default: all pixel rows",
    )
    comp = commands.add_parser("compare", help="advisory comparison of a baseline and a candidate")
    comp.add_argument("--baseline", type=Path, required=True)
    comp.add_argument("--candidate", type=Path, required=True)
    join = commands.add_parser("merge", help="join partial candidates measured alike")
    join.add_argument("--out", type=Path, required=True, help="the candidate TOML to write")
    join.add_argument("parts", type=Path, nargs="+", help="partial candidate TOML files")
    return parser.parse_args(argv)


def main(argv: Sequence[str] | None = None) -> int:
    args = parse_args(argv)
    if args.command == "merge":
        return merge(args.out, args.parts)
    if args.command == "compare":
        try:
            baseline = read_scores(args.baseline)
            candidate = read_scores(args.candidate)
        except ScoresError as err:
            print(f"community-parity: {err}", file=sys.stderr)
            return 2
        print("\n".join(compare_text(baseline, candidate)))
        return 0
    manifest = cloud_assets.read_manifest()
    if args.command == "inventory":
        rows, blocked, _films = inventory(manifest, corpus_of(args.data_root))
        only = _names(args.only)
        known = {row.slug for row in rows} | {row.slug for row in blocked}
        unknown = sorted(set(only) - known)
        if unknown:
            print(f"community-parity: unknown slug(s): {', '.join(unknown)}", file=sys.stderr)
            return 2
        shown_rows = [
            row
            for row in rows
            if (not only or row.slug in only) and (args.mode is None or row.mode == args.mode)
        ]
        shown_blocked = [row for row in blocked if not only or row.slug in only]
        for row in blocked:
            if row in shown_blocked:
                print(f"{row.slug}: blocked: {row.reason}", file=sys.stderr)
        print("\n".join(_inventory_lines(shown_rows, shown_blocked)))
        return 0
    return collect(args.data_root, args.out, only=_names(args.only), manifest=manifest)


if __name__ == "__main__":
    sys.exit(main())
