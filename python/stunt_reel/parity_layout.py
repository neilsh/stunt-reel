"""Where the parity artifacts live, and the rule for what the rotation may delete.

Every path here is relative; callers join it with the root they mean: renders and reports are
per checkout, while the captures and the stage are relative to the shared data root, which
``dataroot.data_root()`` names (ADR 0036; ADR 0028 governs the one capture of each kind). Nothing here
resolves a root, touches the filesystem, or decides how a capture runs; it answers "where", so no caller spells the
layout again.

The rotation's rule lives here too. :data:`RENDER_ROOTS` holds the roots whose child
directories are throwaway render trees, and :func:`is_protected_render` names the ones that
hold a baseline and must survive. The prior render is not a protected *suffix*: it is
:func:`previous_dir`, a root the rotation never scans.
"""

from __future__ import annotations

import re
from pathlib import Path

__all__ = [
    "ARM_LABELS_FILE",
    "BASE_SUFFIX",
    "CURRENT_SUFFIX",
    "LEGACY_CAPTURE_LINK",
    "PIN_FILE",
    "PROTECTED_SUFFIXES",
    "REFERENCES_FILE",
    "RENDER_ROOTS",
    "all_name",
    "archive_path",
    "batch_film_dir",
    "batch_root",
    "bench_path",
    "capture_root",
    "film_slug",
    "frames_path",
    "is_protected_render",
    "linked_path",
    "manifest_path",
    "manual_report_dir",
    "previous_dir",
    "render_dir",
    "render_scratch_dir",
    "report_dir",
    "require_slug",
    "retime_dir",
    "run_report_dir",
    "run_report_json",
    "run_retime_dir",
    "run_tree_dir",
    "scratch_root",
    "slug_for",
    "stage_conf",
    "stage_dir",
    "stage_mount",
    "stage_root",
    "sweep_root",
    "timeout_root",
    "video_path",
    "video_root",
]

#: The two checkout roots the build-output and scratch locations below derive from.
_PARITY = Path("build/parity")
_SCRATCH = Path("build/scratch")

#: Relative to the data root, like the stage (ADR 0036): a checkout no longer links it in.
_CAPTURE = Path("captures")
#: Video captures live apart from ``_CAPTURE``, whose cloud archive a fetch replaces whole (ADR 0028).
_VIDEO_CAPTURE = Path("captures-video")
#: Captures set aside by a swap or a recapture, not read by parity (#1389).
_BENCH = Path("bench")
#: Where a checkout linked the captures in before ADR 0036; ``reap`` still recognises the link.
LEGACY_CAPTURE_LINK = _PARITY / "captures"
_RENDER = _PARITY / "ours"
_REPORT = _PARITY / "report"
_PREVIOUS = _PARITY / "previous"
#: Relative to the data root, not the checkout: dosbox-automation refuses a mount under the checkout.
_STAGE = Path("stage")
_RENDER_SCRATCH = _SCRATCH / "parity"
_RETIME = _SCRATCH / "retime"
_SWEEP = _SCRATCH / "sweep"
_TIMEOUTS = _SCRATCH / "make-all-timeouts"
_BATCH = _PARITY / "batch"

#: The committed file pinning each film's reference capture by digest (ADR 0029), relative to the checkout.
REFERENCES_FILE = Path("research/parity/references.toml")
#: The file fetch writes into each fetched folder naming the archive key it came from.
PIN_FILE = ".cloud-assets-pin"
#: The committed per-page rotor and propeller arm labels, keyed like :data:`REFERENCES_FILE`.
ARM_LABELS_FILE = Path("research/parity/arm-labels.toml")
#: The suffix of the latest render and report pair, ``<film>_current``.
CURRENT_SUFFIX = "_current"
#: The suffix of a pinned baseline a reader copies by hand, ``<film>_base``.
BASE_SUFFIX = "_base"
#: Directory-name suffixes under :data:`RENDER_ROOTS` that hold a baseline, not a scratch tree.
#:
#: A ``_previous`` suffix would match nothing the run writes: the prior render is renamed to
#: :func:`previous_dir`, a root the rotation does not scan.
PROTECTED_SUFFIXES: tuple[str, ...] = (CURRENT_SUFFIX, BASE_SUFFIX)

_SLUG = re.compile(r"[a-z0-9][a-z0-9_-]*")
_SLUG_JUNK = re.compile(r"[^a-z0-9_]+")

#: Roots whose child directories are throwaway render trees a rotation may remove.
RENDER_ROOTS: tuple[Path, ...] = (_RENDER, _SWEEP)


def _film_name(film: str) -> str:
    """The lower-case name a film contributes to a directory."""
    return film.lower()


def batch_root() -> Path:
    """The directory holding the batch survey's ledger and per-film outputs."""
    return _BATCH


def batch_film_dir(slug: str) -> Path:
    """The batch survey's output for the film *slug*: its render, report and example frames."""
    return _BATCH / require_slug(slug)


def capture_root() -> Path:
    """The directory holding every capture, relative to the data root (ADR 0036)."""
    return _CAPTURE


def film_slug(film: Path) -> str:
    """The capture directory name of the film at *film*: its parent folder and stem.

    The slug names a film by where it comes from, never by which corpus copy was read, so
    ``VAULT/CTRY.FLM`` is ``vault-ctry`` in every copy.  Runs of characters outside
    ``[a-z0-9_]`` collapse to ``-``.  *film* should be resolved so a relative path has a parent.
    """
    parent = film.parent.name
    slug = _SLUG_JUNK.sub("-", f"{parent}-{film.stem}".lower()).strip("-")
    if not parent or not film.stem or not slug:
        raise ValueError(f"cannot name {film} from its path; pass --name")
    return slug


def slug_for(film: Path, name: str | None = None) -> str:
    """The validated slug of the film at *film*: the ``--name`` override, else :func:`film_slug`."""
    return require_slug(name or film_slug(film.resolve()))


def require_slug(slug: str) -> str:
    """*slug* unchanged, or a ``ValueError`` when it is not a usable directory name."""
    if not _SLUG.fullmatch(slug):
        raise ValueError(f"film slug {slug!r} must match {_SLUG.pattern}")
    return slug


def frames_path(slug: str) -> Path:
    """The film *slug*'s one frame capture (ADR 0028)."""
    return _CAPTURE / slug / "frames"


def video_root() -> Path:
    """The directory holding every film's video capture, relative to the data root (ADR 0028)."""
    return _VIDEO_CAPTURE


def bench_path(slug: str) -> Path:
    """The directory of the film *slug*'s captures set aside by a swap, ``bench/<slug>`` (#1389)."""
    return _BENCH / slug


def video_path(slug: str) -> Path:
    """The film *slug*'s one video capture, ``captures-video/<slug>`` (ADR 0028)."""
    return _VIDEO_CAPTURE / slug


def archive_path(slug: str) -> Path:
    """The film *slug*'s one generated ``.ALL`` archive, filed beside its captures (ADR 0028)."""
    return _CAPTURE / slug / "archives"


def manifest_path(slug: str) -> Path:
    """The film *slug*'s committed ``.ALL`` manifest, relative to the checkout (ADR 0032)."""
    return Path("manifests/all") / f"{slug}.toml"


def linked_path(slug: str, film: str) -> Path:
    """Where the film *slug*'s ``.ALL`` is rebuilt from its manifest, relative to the checkout."""
    return Path("target/linked") / slug / all_name(film)


def all_name(film: str) -> str:
    """The ``.ALL`` file name that goes with the film named *film*: its stem in upper case."""
    return f"{Path(film).stem.upper()}.ALL"


def render_dir(film: str) -> Path:
    """The latest render of *film*, relative to the checkout."""
    return _RENDER / f"{_film_name(film)}{CURRENT_SUFFIX}"


def previous_dir(film: str) -> Path:
    """The prior render of *film*, kept by a rename in a root the rotation does not scan."""
    return _PREVIOUS / _film_name(film)


def report_dir(film: str, suffix: str = "") -> Path:
    """The latest report of *film*: ``<report root>/<film>_current<suffix>``.

    *suffix* distinguishes a retimed copy from the baseline. A hand-run report that omits the
    baseline suffix is :func:`manual_report_dir`.
    """
    return _REPORT / f"{_film_name(film)}{CURRENT_SUFFIX}{suffix}"


def manual_report_dir(film: str) -> Path:
    """A hand-run report of *film*, named for the film rather than the managed baseline.

    ``docs/howto/score-a-render-change.md`` writes this directory with a direct ``stuntreel parity --output``;
    ``mise run parity`` writes the ``_current`` baseline that :func:`report_dir` names.
    """
    return _REPORT / _film_name(film)


def render_scratch_dir(film: str) -> Path:
    """The throwaway render of *film* before it replaces :func:`render_dir`."""
    return _RENDER_SCRATCH / _film_name(film)


def retime_dir(film: str, suffix: str = "") -> Path:
    """The throwaway retimed copy of *film*; *suffix* is the caller's retime marker."""
    return _RETIME / f"{_film_name(film)}{CURRENT_SUFFIX}{suffix}"


def run_tree_dir(workdir: Path, name: str) -> Path:
    """The render of film *name* inside a sweep or batch *workdir*: ``<workdir>/<name>``."""
    return workdir / name


def run_report_dir(workdir: Path, name: str) -> Path:
    """The report of film *name* inside *workdir*: ``<workdir>/<name>_report``."""
    return workdir / f"{name}_report"


def run_retime_dir(workdir: Path, name: str) -> Path:
    """The retimed copy of film *name* inside *workdir*: ``<workdir>/<name>_retime``."""
    return workdir / f"{name}_retime"


def run_report_json(workdir: Path, name: str) -> Path:
    """The ``report.json`` the binary writes inside :func:`run_report_dir`."""
    return run_report_dir(workdir, name) / "report.json"


def stage_dir(film: str, label: str) -> Path:
    """One session's stage (relative to the data root): its mount and its conf."""
    return _STAGE / f"{_film_name(film)}-{label}"


def stage_conf(film: str, label: str) -> Path:
    """The generated conf inside :func:`stage_dir`, next to the mount."""
    return stage_dir(film, label) / "dosbox.conf"


def stage_mount(film: str, label: str) -> Path:
    """The DOS C: drive that stages *film* alone, inside :func:`stage_dir`."""
    return stage_dir(film, label) / "mount"


def stage_root() -> Path:
    """The directory (relative to the data root) holding every session's stage."""
    return _STAGE


def timeout_root() -> Path:
    """The directory holding the guest screens a timed-out ``film:archive make`` saved."""
    return _TIMEOUTS


def scratch_root() -> Path:
    """The gitignored folder for issue bodies, logs and one-off scripts; ``ensure`` makes it."""
    return _SCRATCH


def sweep_root() -> Path:
    """The directory holding a candidate sweep's variant render trees."""
    return _SWEEP


def is_protected_render(name: str) -> bool:
    """True when a name under :data:`RENDER_ROOTS` holds a baseline the rotation must keep."""
    return name.endswith(PROTECTED_SUFFIXES)
