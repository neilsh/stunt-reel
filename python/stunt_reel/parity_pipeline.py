"""The film parity operation: render a film, check the render, score it, and the release build.

One film parity run renders a film with the release binary over the ticks a capture holds,
refuses a render that cannot be scored against that capture, may relabel it on the film
clock, and scores it with ``stuntreel parity``. :class:`FilmJob` names what is rendered and
which capture it is scored against: a film's pinned reference (:func:`reference_job`, the
parity loop) or its current capture (:func:`current_job`, the batch survey). :func:`render_film`,
:func:`check_film` and :func:`score_film` run one job and own the ``stuntreel`` command lines,
the SIDATA directory and the ``report.json`` location; nothing else builds them. :func:`run_films`
runs a list of reference films and returns a failure rather than raising it, :func:`preflight`
names what would stop a run, and :func:`build_release` builds through the same adapter.

Every external command goes through one adapter, :data:`Run`: ``(argv, env, timeout) -> (code,
tail)``. :func:`run_command` is the real one (it ends the whole process tree on a timeout) and
tests pass a fake. The parity loop and the batch survey (:mod:`batch_stages`) are callers: the
scripts keep their argument parsing, exit codes and stdout/stderr wording. ``parity_probe``
remains a diagnostic consumer: its ``retime`` subcommand writes a copy through
:func:`retime_render`, and its actor-window IoU measures a score this module returns. Paths come
from :mod:`stunt_reel.parity_layout` and the documents from :mod:`stunt_reel.parity_artifacts`;
nothing here prints or chooses an exit code (ADR 0010).
"""

from __future__ import annotations

import contextlib
import os
import shutil
import sys
from collections.abc import Callable, Iterable, Iterator, Mapping, Sequence
from concurrent import futures
from dataclasses import dataclass, replace
from pathlib import Path

from stunt_reel import (
    all_archive,
    batch_films,
    capture_store,
    dataroot,
    parity_layout,
    process_tree,
    references,
)
from stunt_reel.dataroot import REPO_ROOT
from stunt_reel.link import BUILD_ARGV, binary_locked, binary_path
from stunt_reel.parity_artifacts import (
    FilmCheck,
    RenderStore,
    RotorArm,
    open_render,
    read_capture,
    read_report,
    tick_range_for_captured_ticks,
    write_render_store,
)
lazy from stunt_reel.batch_films import BatchFilm

__all__ = [
    "LAVAPIPE_DRIVER_COMMAND",
    "RENDER_FLAGS",
    "RENDER_PROCESS_BYTES",
    "REPO_ROOT",
    "SIDATA",
    "Attempt",
    "CommandError",
    "FilmFailure",
    "FilmInputError",
    "FilmJob",
    "FilmScore",
    "RenderBudget",
    "Retime",
    "RetimeError",
    "RetimeResult",
    "Run",
    "Score",
    "arm_ticks",
    "build_release",
    "captured_ticks",
    "check_film",
    "check_render",
    "current_job",
    "format_summary",
    "physical_memory",
    "plan_retime",
    "preflight",
    "reference_job",
    "render_budget",
    "render_film",
    "retime_render",
    "run_command",
    "run_film",
    "run_films",
    "run_matrix",
    "score_film",
]

#: The command that prints the canonical lavapipe package's version.
LAVAPIPE_DRIVER_COMMAND = "dpkg-query -W -f ${Version} mesa-vulkan-drivers"
#: Render geometry for parity: captures are 320x200 with a 185-row viewport.
RENDER_FLAGS = ("--width", "320", "--height", "200", "--viewport-rows", "185")
#: The sprite data directory every render reads, relative to the corpus.
SIDATA = Path("siarchive/Developer/FreeFlight/SIDATA")
#: The credits font every render is given, relative to the corpus: the community film archives pack none.
CREDITS_FONT = Path("stisldem/PFONT.BIN")
#: How much of a command's combined output :func:`run_command` keeps, from the end.
_TAIL_CHARS = 4000


class FilmInputError(RuntimeError):
    """A film's input that is missing from the data root; the message says which."""


@dataclass(frozen=True)
class FilmJob:
    """One film to render and score: its ``.FLM`` and the capture it is measured against.

    ``name`` is what the caller calls the film (a ``references.toml`` row, or a survey slug),
    ``root`` the data root holding ``corpus/`` and the captures, and ``capture`` the directory
    that fixes the ticks to render and the frames to score. ``sha256`` and ``all_sha256`` are the
    row's reference pins: the capture content hash its snapshot was verified against, and the
    archive it plays when the row pins one (ADR 0037); the render plays that archive and no other.
    A job with no row, the batch survey's :func:`current_job`, leaves both ``None``, and its
    reports then record no pins.
    """

    name: str
    slug: str
    flm: Path
    capture: Path
    root: Path
    sha256: str | None = None
    all_sha256: str | None = None


@contextlib.contextmanager
def reference_job(root: Path, name: str) -> Iterator[FilmJob]:
    """The job for the ``references.toml`` row *name*, holding its verified reference capture.

    The job's ``capture`` is a snapshot that lasts as long as the block (ADR 0031). Raises
    :class:`references.ReferenceCaptureError` when the row, the capture or its hash is wrong,
    or when a row pinning its archive meets a capture whose ``meta.json`` records another
    (ADR 0037); :class:`FilmInputError` when the corpus holds no ``.FLM`` of the row's film.
    """
    pointer = references.read_reference(root, name)
    corpus = dataroot.corpus_of(root)
    film = batch_films.find(corpus, pointer.slug)
    if film is None:
        raise FilmInputError(f"no .FLM of {pointer.slug} under {corpus} (try --data-root)")
    with references.open_reference(root, name) as capture:
        if pointer.all_sha256 is not None:
            try:
                recorded = read_capture(capture).film.all_sha256
            except (OSError, ValueError) as err:
                raise references.ReferenceCaptureError(
                    f"the capture metadata of [{name}] is unreadable: {err}"
                ) from err
            if recorded != pointer.all_sha256:
                raise references.ReferenceCaptureError(
                    f"the row [{name}] pins the archive {pointer.all_sha256}, but its capture "
                    f"recorded {recorded}; recapture with the pinned archive, or change the row "
                    "in a reviewed commit"
                )
        yield FilmJob(
            pointer.film, pointer.slug, film.flm, capture, root, pointer.sha256, pointer.all_sha256
        )


@contextlib.contextmanager
def current_job(film: BatchFilm, root: Path) -> Iterator[FilmJob | None]:
    """The job for *film* against a snapshot of its current capture, or ``None`` when it has none.

    The snapshot lasts as long as the block, so a concurrent ``capture-ref`` swap cannot change
    the frames this job renders and scores (ADR 0031).
    """
    capture = capture_store.current(root / parity_layout.frames_path(film.slug))
    if capture is None:
        yield None
        return
    with capture_store.snapshot(capture) as held:
        yield FilmJob(film.slug, film.slug, film.flm, held, root)


@dataclass(frozen=True)
class Retime:
    """A relabel request: the tick shift and where the relabelled copy is written."""

    by: int
    out: Path


class RetimeError(RuntimeError):
    """A retime request that cannot be served: a busy output directory or missing ticks."""


@dataclass(frozen=True)
class RetimeResult:
    """What a retime wrote: frames copied and targets with no source."""

    copied: int
    missing: list[int]


def plan_retime(ticks: Iterable[int], by: int) -> list[tuple[int, int]]:
    """``(target, source)`` per distinct render tick: target ``t`` shows source ``t + by``."""
    return [(tick, tick + by) for tick in sorted(set(ticks))]


def retime_render(
    ours: Path,
    reference: Path,
    out: Path,
    by: int,
    *,
    force: bool = False,
    allow_missing: bool = False,
) -> RetimeResult:
    """Writes ``out`` as the render in ``ours`` re-labelled by ``by`` ticks.

    Target ``t`` gets the planes, palette and tick record of source ``t + by``, written
    as a new render store re-cut by the target seconds, ``render.json`` last, which keeps the
    source's adapter; ticks are read one chunk at a time, never the whole render. Ticks whose
    source is absent are reported and, with ``allow_missing``, skipped; otherwise they are an
    error. A non-empty ``out`` is refused unless ``force``.
    """
    capture = read_capture(reference)
    pairs = plan_retime((frame.render_tick for frame in capture.frames), by)
    if out.exists() and any(out.iterdir()) and not force:
        raise RetimeError(f"{out} is not empty; pass --force to replace its frames")
    source = RenderStore(ours)
    missing = [target for target, tick in pairs if not source.holds(tick)]
    if missing and not allow_missing:
        raise RetimeError(
            f"missing render for {len(missing)} tick(s), first {missing[0]}; "
            "pass --allow-missing to skip them"
        )
    skipped = set(missing)
    kept = [(target, tick) for target, tick in pairs if target not in skipped]
    out.mkdir(parents=True, exist_ok=True)
    if kept:
        rows = {entry.tick: entry for entry in source.record.ticks}
        write_render_store(
            out,
            source.record.film,
            source.record.geometry,
            ((replace(rows[tick], tick=target), source.frame(tick)) for target, tick in kept),
            adapter=source.record.adapter,
        )
    return RetimeResult(copied=len(kept), missing=missing)


#: The adapter every external command goes through: ``(argv, env, timeout) -> (code, tail)``.
#: ``env`` is ``None`` to inherit, ``timeout`` is seconds or ``None`` for no limit, and ``tail``
#: is the end of the command's combined output.
Run = Callable[[list[str], dict[str, str] | None, float | None], tuple[int, str]]


def run_command(
    argv: list[str], env: dict[str, str] | None = None, timeout: float | None = None
) -> tuple[int, str]:
    """Runs *argv* in the checkout to completion or *timeout*; returns its exit code and output tail.

    On a timeout the whole process tree is ended (:mod:`stunt_reel.process_tree`), because a
    plain ``subprocess.run`` timeout kills only the direct child, which leaks the emulator it
    started; the code is :data:`~stunt_reel.process_tree.TIMEOUT_EXIT`.
    """
    code, output, timed_out = process_tree.run_status(argv, timeout, cwd=REPO_ROOT, env=env)
    if timed_out:
        return code, f"timeout after {timeout:g}s" if timeout is not None else "timeout"
    return code, output[-_TAIL_CHARS:]


class CommandError(RuntimeError):
    """A command that exited non-zero; ``code`` and ``tail`` are what the adapter reported."""

    def __init__(self, argv: list[str], code: int, tail: str) -> None:
        lines = "\n".join(tail.strip().splitlines()[-8:])
        super().__init__(f"{Path(argv[0]).name} exited {code}: {lines}")
        self.code = code
        self.tail = tail


def _execute(run: Run, argv: list[str], env: dict[str, str] | None, timeout: float | None) -> None:
    """Runs *argv* through the adapter and raises :class:`CommandError` on a non-zero exit."""
    code, tail = run(argv, env, timeout)
    if code != 0:
        raise CommandError(argv, code, tail)


@dataclass(frozen=True)
class Score:
    """One film's headline measurements."""

    ssim: float
    iou: float
    actor_iou: float | None = None


@dataclass(frozen=True)
class FilmScore:
    """One film's scored attempt: the tree scored, its report, and the measurements."""

    film: str
    render: Path
    report: Path
    score: Score
    retime: RetimeResult | None = None


@dataclass(frozen=True)
class FilmFailure:
    """A film the pipeline could not finish; the caller words the failure and the exit code."""

    film: str
    error: Exception


def build_release(*, run: Run = run_command) -> None:
    """Builds the release binary once, since every render and score runs it."""
    _execute(run, list(BUILD_ARGV), None, None)


def preflight(
    root: Path,
    films: Iterable[str],
    *,
    build_required: bool,
    locked: Callable[[Path], bool] = binary_locked,
) -> list[str]:
    """Problems that stop a run before any build or render starts."""
    films = list(films)
    if films:
        try:
            dataroot.require_corpus(root)
        except dataroot.SharedDataError as err:
            return [str(err)]
    problems: list[str] = []
    sidata = dataroot.corpus_of(root) / SIDATA
    if films and not sidata.exists():
        problems.append(f"missing input {sidata} (try --data-root)")
    for name in films:
        try:
            with reference_job(root, name) as job:
                all_archive.resolve_all(
                    job.flm,
                    REPO_ROOT,
                    job.slug,
                    link_build=all_archive.no_link,
                    pinned=job.all_sha256,
                    data=job.root,
                )
        except (references.ReferenceCaptureError, FilmInputError, all_archive.ArchiveError) as err:
            problems.append(str(err))
    if build_required and locked(binary_path()):
        problems.append("release binary is in use; rerun with --no-build or wait")
    return problems


def check_render(
    reference: Path,
    render: Path,
    ticks: Iterable[int],
    *,
    spans: Mapping[int, int] | None = None,
    arms: Mapping[int, RotorArm] | None = None,
    waive_archive: bool = False,
) -> FilmCheck:
    """Refuses a render that cannot be scored against ``reference``, else says how it may be.

    *spans* maps a captured tick to the bank span its page pairs at; a tick it leaves out pairs
    at span 0. *arms* maps a captured tick to the arm its labelled page shows (:func:`arm_ticks`);
    a tick it leaves out is drawn with no arm. Raises ``ValueError`` when the render's film
    identity conflicts with the capture's (:meth:`FilmId.check`, the rule ``stuntreel parity``
    applies: an archive conflict passes only with ``waive_archive``), when the render holds no
    planes for a captured tick, or when it drew one at another bank span or with another arm.
    """
    capture = read_capture(reference)
    controls = open_render(render)
    film = controls.film.check(capture.film, waive_archive=waive_archive)
    if film.outcome == "refused":
        differences = "; ".join(
            f"the capture's {name} is {getattr(capture.film, name)} but the render's is "
            f"{getattr(controls.film, name)}"
            for name in film.fields
        )
        raise ValueError(f"the render is not of the captured film: {differences}")
    held = {entry.tick: entry.bank_span for entry in controls.record.ticks}
    ticks = list(ticks)
    missing = [tick for tick in ticks if tick not in held]
    if missing:
        raise ValueError(
            f"{render} has no render planes for {len(missing)} captured tick(s), first {missing[0]}"
        )
    spans = spans or {}
    respan = [tick for tick in ticks if held[tick] != spans.get(tick, 0)]
    if respan:
        raise ValueError(
            f"{render} drew {len(respan)} captured tick(s) at another bank span than their pages "
            f"pair at, first {respan[0]}; re-render"
        )
    arms = arms or {}
    held_arms = {entry.tick: entry.rotor_arm for entry in controls.record.ticks}
    rearmed = [tick for tick in ticks if held_arms[tick] != arms.get(tick)]
    if rearmed:
        tick = rearmed[0]
        raise ValueError(
            f"{render} drew {len(rearmed)} captured tick(s) with another arm than their pages are "
            f"labelled with, first {tick} ({held_arms[tick] or 'none'}, labelled "
            f"{arms.get(tick) or 'none'}); re-render"
        )
    return film


def bank_span_ticks(capture: Path) -> dict[int, int]:
    """The render ticks of *capture*'s pages that pair at a bank span other than 0, with it."""
    return {
        frame.render_tick: frame.bank_span
        for frame in read_capture(capture).frames
        if frame.bank_span
    }


def arm_ticks(job: FilmJob) -> dict[int, RotorArm]:
    """The render ticks of the job's labelled pages, with the arm each shows.

    A page's arm comes from its film's ``arm-labels.toml`` row (:func:`references.read_arm_labels`)
    by its ``film_tick``. A job without pins, the batch survey's, or whose film has no row takes
    none. Raises ``ValueError`` when the row's pins are not the job's, when a labelled film tick
    is not in the capture, or when two labelled pages pairing at one render tick name different
    arms.
    """
    if job.sha256 is None:
        return {}
    labels = references.read_arm_labels(job.root, job.name)
    if labels is None:
        return {}
    if (labels.sha256, labels.all_sha256) != (job.sha256, job.all_sha256):
        raise ValueError(
            f"{parity_layout.ARM_LABELS_FILE} labels {job.name}'s pages against capture "
            f"{labels.sha256[:12]} and archive {(labels.all_sha256 or 'none')[:12]}, but its "
            f"reference pins {job.sha256[:12]} and {(job.all_sha256 or 'none')[:12]}; label the "
            f"pinned pages again"
        )
    frames = read_capture(job.capture).frames
    missing = sorted(set(labels.arms) - {frame.film_tick for frame in frames})
    if missing:
        raise ValueError(
            f"{parity_layout.ARM_LABELS_FILE} labels {len(missing)} film tick(s) of {job.name} "
            f"that its capture does not hold, first {missing[0]}"
        )
    ticks: dict[int, RotorArm] = {}
    for frame in frames:
        arm = labels.arms.get(frame.film_tick)
        if arm is not None and ticks.setdefault(frame.render_tick, arm) != arm:
            raise ValueError(
                f"{job.name}'s labelled pages pairing at render tick {frame.render_tick} name "
                f"both arms"
            )
    return ticks


def check_film(job: FilmJob, render: Path) -> None:
    """Refuses a render of the job's film that cannot be scored against its capture."""
    check_render(
        job.capture,
        render,
        [frame.render_tick for frame in read_capture(job.capture).frames],
        spans=bank_span_ticks(job.capture),
        arms=arm_ticks(job),
    )


def render_film(
    job: FilmJob,
    out: Path,
    env: dict[str, str] | None = None,
    *,
    ticks: Sequence[int] | None = None,
    software_only: bool = False,
    workers: int = 1,
    run: Run = run_command,
    timeout: float | None = None,
    look: str = "mode13h",
    extra: Sequence[str] = (),
) -> None:
    """Renders the job's film into ``out`` with ``env`` in the environment.

    By default the ticks the job's capture holds; with ``ticks`` exactly those film ticks. The
    film plays its archive from :func:`all_archive.resolve_all`, linked with the release binary
    as it is: the caller builds it, or was told not to. ``software_only`` renders on the
    software adapter even beside a GPU. ``workers`` above 1 splits the render across that many
    ``stuntreel --workers`` child processes, whose store is the one a single process writes. The
    render ticks of the capture's pages that pair at bank span 1 are drawn at it
    (``--bank-span-ticks``), and those of its labelled pages with their arm
    (``--rotor-arm-ticks``, :func:`arm_ticks`), whichever ticks the run renders.
    A viewer-only ``look`` with ``ticks`` writes ``out/tick_NNNNN.png`` stills instead of a store,
    with neither of those flags, and adds ``extra`` (its own flags, such as ``--clouds``).
    """
    link_build = all_archive.link_build_in(REPO_ROOT, build=False)
    archive = all_archive.resolve_all(
        job.flm, REPO_ROOT, job.slug, link_build=link_build, pinned=job.all_sha256, data=job.root
    )
    selection = (
        ("--at-ticks", ",".join(str(tick) for tick in ticks))
        if ticks is not None
        else (
            "--tick-range",
            tick_range_for_captured_ticks(
                frame.render_tick for frame in read_capture(job.capture).frames
            ),
        )
    )
    argv = [
        str(binary_path()),
        "--headless",
        str(job.flm),
        "--all",
        str(archive),
        *selection,
        "--sidata",
        str(dataroot.corpus_of(job.root) / SIDATA),
        "--out-dir",
        str(out),
        *RENDER_FLAGS,
    ]
    font = dataroot.corpus_of(job.root) / CREDITS_FONT
    if font.is_file():
        argv += ["--font", str(font)]
    if look != "mode13h":
        if ticks is None or workers > 1:
            raise ValueError(f"a --look {look} render takes --at-ticks and one worker")
        argv += ["--look", look, *extra]
        if software_only:
            argv.append("--software-only")
        _execute(run, argv, env, timeout)
        return
    spanned = sorted(bank_span_ticks(job.capture))
    if spanned:
        argv += ["--bank-span-ticks", ",".join(str(tick) for tick in spanned)]
    arms = arm_ticks(job)
    if arms:
        argv += [
            "--rotor-arm-ticks",
            ",".join(f"{tick}:{arm}" for tick, arm in sorted(arms.items())),
        ]
    if software_only:
        argv.append("--software-only")
    if workers > 1:
        argv += ["--workers", str(workers)]
    _execute(run, argv, env, timeout)


#: Peak resident memory of one ``LOCATION`` render process on lavapipe, the largest world: 953
#: MiB of Linux VmHWM, measured before #1093 removed the world's device buffers
#: (research/render-perf/lavapipe-render-workers.md sections 2 and 3). Kept as the budget until a
#: Linux lavapipe render is remeasured after #1093.
RENDER_PROCESS_BYTES = 953 * 1024 * 1024


@dataclass(frozen=True)
class RenderBudget:
    """How many films render at once and how many worker processes each film's render takes."""

    jobs: int
    workers: int


def render_budget(
    jobs: int | None,
    workers: int,
    films: int,
    *,
    default_jobs: int,
    cpus: int,
    memory: int | None,
) -> RenderBudget:
    """The jobs and workers a run uses so its render processes fit *cpus* cores and *memory*.

    Every job may render with *workers* processes, so a run starts up to ``jobs * workers`` of
    them, each budgeted :data:`RENDER_PROCESS_BYTES`; *memory* is ``None`` when it is unknown and
    then only cores bound the run. *jobs* (``None`` for the default, *default_jobs*) is never
    above *films*. An explicit *jobs* is kept and the workers are cut to fit beside it; the
    default jobs are cut first, to the slots *workers* leaves. Both stay at least 1.
    """
    slots = cpus if memory is None else min(cpus, memory // RENDER_PROCESS_BYTES)
    slots = max(1, slots)
    wanted = workers if workers > 0 else 1
    if jobs is None:
        jobs = min(default_jobs, max(1, slots // wanted))
    jobs = max(1, min(jobs, films))
    return RenderBudget(jobs, max(1, min(wanted, slots // jobs)))


if sys.platform == "win32":
    import ctypes

    def physical_memory() -> int | None:
        """This machine's physical memory in bytes, or ``None`` when it cannot be read.

        It is the host's memory, not a container's cgroup limit, which can be smaller.
        """
        kibibytes = ctypes.c_ulonglong(0)
        if not ctypes.windll.kernel32.GetPhysicallyInstalledSystemMemory(ctypes.byref(kibibytes)):
            return None
        return int(kibibytes.value) * 1024

else:

    def physical_memory() -> int | None:
        """This machine's physical memory in bytes, or ``None`` when it cannot be read.

        It is the host's memory, not a container's cgroup limit, which can be smaller.
        """
        try:
            return os.sysconf("SC_PAGE_SIZE") * os.sysconf("SC_PHYS_PAGES")
        except ValueError, OSError:
            return None


def captured_ticks(job: FilmJob) -> int:
    """How many frames the job's capture holds; its render draws the whole tick range covering them."""
    return len(read_capture(job.capture).frames)


def score_film(
    job: FilmJob,
    render: Path,
    report: Path,
    *,
    retime: Retime | None = None,
    crates: str | None = None,
    run: Run = run_command,
    timeout: float | None = None,
) -> FilmScore:
    """Checks, optionally relabels, and scores one film's render tree.

    The binary writes ``report.json`` inside ``report``. A relabelled copy is written
    where ``retime`` asks and is the tree scored, so the caller keeps the unshifted
    original. *crates*, the ``crates/`` tree the render was built from, goes into the report;
    leave it ``None`` when that tree is unknown or was dirty. The job's ``sha256`` and
    ``all_sha256`` pins go into the report too, so a run that scores a reference film names the
    capture and archive it was measured against.
    """
    if not render.is_dir():
        raise ValueError(f"{render} is not a render directory")
    check_film(job, render)
    result: RetimeResult | None = None
    scored = render
    if retime is not None:
        result = _relabel(job, render, retime)
        scored = retime.out
    argv = [
        str(binary_path()),
        "parity",
        "--reference",
        str(job.capture),
        "--test",
        str(scored),
        "--output",
        str(report),
    ]
    if crates is not None:
        argv += ["--crates", crates]
    if job.sha256 is not None:
        argv += ["--sha256", job.sha256]
    if job.all_sha256 is not None:
        argv += ["--all-sha256", job.all_sha256]
    _execute(run, argv, None, timeout)
    ssim, iou = read_report(report / "report.json").headline()
    return FilmScore(
        film=job.name,
        render=scored,
        report=report,
        score=Score(ssim, iou),
        retime=result,
    )


def _relabel(job: FilmJob, render: Path, request: Retime) -> RetimeResult:
    """Writes ``request.out`` as a fresh copy of ``render``, relabelled by ``request.by``.

    The copy is throwaway, so an existing one is replaced (``force``), and a shift of ±1
    always drops an end tick, so absent sources are skipped (``allow_missing``).
    """
    shutil.rmtree(request.out, ignore_errors=True)
    return retime_render(
        render,
        job.capture,
        request.out,
        request.by,
        force=True,
        allow_missing=True,
    )


def run_film(
    job: FilmJob,
    workdir: Path,
    *,
    env: dict[str, str] | None = None,
    retime: int | None = None,
    run: Run = run_command,
) -> FilmScore:
    """Renders and scores the job's film into :func:`run_films`' tree layout."""
    out = parity_layout.run_tree_dir(workdir, job.name)
    render_film(job, out, env, run=run)
    request = (
        None if retime is None else Retime(retime, parity_layout.run_retime_dir(workdir, job.name))
    )
    return score_film(
        job, out, parity_layout.run_report_dir(workdir, job.name), retime=request, run=run
    )


def run_films(
    films: Iterable[str],
    root: Path,
    workdir: Path,
    *,
    env: dict[str, str] | None = None,
    retime: int | None = None,
    render: bool = True,
    run: Run = run_command,
) -> list[FilmScore | FilmFailure]:
    """Runs each reference film, returning a failure instead of raising it.

    With ``render=False`` the trees already in ``workdir`` are scored, which is what a
    ``--reuse`` run wants. Every film is attempted even after one fails; the callers word
    the failure and decide the exit code.
    """

    def work(job: FilmJob, _variant: None) -> FilmScore:
        """Renders *job*'s film into *workdir* unless reusing it, then scores it."""
        if render:
            return run_film(job, workdir, env=env, retime=retime, run=run)
        request = (
            None
            if retime is None
            else Retime(retime, parity_layout.run_retime_dir(workdir, job.name))
        )
        return score_film(
            job,
            parity_layout.run_tree_dir(workdir, job.name),
            parity_layout.run_report_dir(workdir, job.name),
            retime=request,
            run=run,
        )

    return run_matrix(list(films), root, [None], work)[0]


#: One cell of :func:`run_matrix`: a film's score, or why it has none.
type Attempt = FilmScore | FilmFailure

#: The errors a pair may raise that become a :class:`FilmFailure` rather than end the run.
_PAIR_ERRORS = (RuntimeError, ValueError, OSError)

#: Seconds the calling thread waits between checks, so Ctrl+C reaches it on Windows too.
_WAIT_SECONDS = 0.5


def run_matrix[V](
    films: Sequence[str],
    root: Path,
    variants: Sequence[V],
    work: Callable[[FilmJob, V], FilmScore],
    *,
    jobs: int = 1,
    on_variant: Callable[[int, list[Attempt]], None] | None = None,
    weight: Callable[[FilmJob], int] | None = None,
) -> list[list[Attempt]]:
    """Runs *work* on every (variant, film) pair, *jobs* at a time, returning a failure per pair.

    Each film's reference is opened once, on the calling thread, and every variant shares that
    verified snapshot (ADR 0031); a film whose reference cannot be opened fails in every variant.
    The result is ``[variant][film]`` in input order. *on_variant* is called on the calling
    thread with the variant's index and row once all its films finish. ``jobs <= 1`` runs the
    pairs in order on the calling thread, else in a thread pool. With *weight*, pairs start
    heaviest film first, so the longest render is not left running alone at the end; a film
    whose reference failed weighs nothing. An interrupt, or an error from *on_variant*, drops
    pairs not yet started, lets running ones finish, and propagates.
    """
    rows: list[list[Attempt | None]] = [[None] * len(films) for _ in variants]
    with contextlib.ExitStack() as stack:
        opened: list[FilmJob | FilmFailure] = []
        for film in films:
            try:
                opened.append(stack.enter_context(reference_job(root, film)))
            except _PAIR_ERRORS as error:
                opened.append(FilmFailure(film, error))

        def attempt(index: int, column: int) -> Attempt:
            """Runs one pair, turning a pair error into its film's failure."""
            job = opened[column]
            if isinstance(job, FilmFailure):
                return job
            try:
                return work(job, variants[index])
            except _PAIR_ERRORS as error:
                return FilmFailure(job.name, error)

        def finish(index: int, column: int, result: Attempt) -> None:
            """Records one pair's result, and reports its variant once its row is complete."""
            row = rows[index]
            row[column] = result
            if on_variant is not None and all(cell is not None for cell in row):
                on_variant(index, [cell for cell in row if cell is not None])

        pairs = [(index, column) for index in range(len(variants)) for column in range(len(films))]
        if weight is not None:
            weights = [0 if isinstance(job, FilmFailure) else weight(job) for job in opened]
            pairs.sort(key=lambda pair: -weights[pair[1]])
        if jobs <= 1 or len(pairs) <= 1:
            for index, column in pairs:
                finish(index, column, attempt(index, column))
        else:
            _run_pool(pairs, attempt, finish, min(jobs, len(pairs)))
    return [[cell for cell in row if cell is not None] for row in rows]


def _run_pool(
    pairs: list[tuple[int, int]],
    attempt: Callable[[int, int], Attempt],
    finish: Callable[[int, int, Attempt], None],
    jobs: int,
) -> None:
    """Runs *attempt* on *pairs* in *jobs* threads, calling *finish* on this thread as each ends."""
    pool = futures.ThreadPoolExecutor(max_workers=jobs)
    try:
        pending = {pool.submit(attempt, *pair): pair for pair in pairs}
        while pending:
            done, _ = futures.wait(
                pending, timeout=_WAIT_SECONDS, return_when=futures.FIRST_COMPLETED
            )
            for future in done:
                finish(*pending.pop(future), future.result())
    except BaseException:
        # Stop submitting: pairs not yet started are dropped; running ones finish, since their
        # child processes sit in their own process groups and never see the interrupt.
        pool.shutdown(wait=True, cancel_futures=True)
        raise
    finally:
        pool.shutdown(wait=True)


def format_summary(name: str, report: Path) -> str:
    """One line naming a scored film: ``ctry  ssim ... iou ... idx ... scored n/m``."""
    document = read_report(report / "report.json")
    ssim, iou = document.headline()
    index = document.mean_index_agreement_scored
    scored = document.scored_frames
    frames = document.frames
    index_text = "-" if index is None else f"{index:.3f}"
    return f"{name:<5} ssim {ssim:.4f}  iou {iou:.4f}  idx {index_text}  scored {scored}/{frames}"
