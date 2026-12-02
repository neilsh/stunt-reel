"""The four stages of one film in the batch survey: archive, capture, render and score.

Each stage hands its work to an injected runner and returns a ledger record. A stage never
raises: a non-zero exit, a timeout, a missing capture or an unusable archive becomes an ``error``
record with a one-line message. The archive and capture stages build their script commands here;
the render and score stages are the film parity operation of :mod:`parity_pipeline`, which owns the
``stuntreel`` command lines, so the survey and the parity loop render and check alike. The runner
is the only thing that starts a process, so tests pass a fake and nothing here launches
dosbox-automation, MAKEONE or the stuntreel binary.

The ``root`` argument is where a stage writes its outputs (this checkout, or ``batch_parity
--data-root``); its scripts are always this checkout's, and captures and archives are read from
``dataroot.data_root()`` (ADR 0036).
"""

from __future__ import annotations

import sys
import time
from datetime import UTC, datetime
from pathlib import Path
from typing import TYPE_CHECKING

from stunt_reel import capture_store, dataroot, parity_artifacts, parity_layout, references
from stunt_reel.batch_ledger import Record
from stunt_reel.parity_pipeline import (
    CommandError,
    Run,
    current_job,
    render_film,
    score_film,
)

if TYPE_CHECKING:
    from stunt_reel.batch_films import BatchFilm

__all__ = [
    "KNOWN_CAPTURE_STALLS",
    "KNOWN_STALL_MESSAGE",
    "MIN_CAPTURE_FRAMES",
    "RENDER_CAPTURE_FILE",
    "run_archive",
    "run_capture",
    "run_render",
    "run_score",
    "skip_stalled_capture",
]

_MAKE_ALL = Path("python/scripts/make_all.py")
#: MAKEONE runs on the fast "archive" CPU profile, captures on the repeatable one (ADR 0023).
_CAPTURE = Path("python/scripts/capture_playone_reference.py")
#: Sidecar in a render tree naming the capture digest its film ticks were taken from.
RENDER_CAPTURE_FILE = "capture.sha256"
#: Films the survey skips by default because their capture cannot succeed. Of the four DOSBox-X
#: stalls (research/parity/surveys/batch.md), collage4-exit, collage4-exit2 and flmonly-count capture
#: whole on dosbox-automation with either PLAYONE build; flmonly-bigman replays a tick apart
#: from boot to boot on both builds, so a dump pass disagrees with the trace
#: (research/playone-exe/patch3.md section 3).
KNOWN_CAPTURE_STALLS: tuple[str, ...] = ("flmonly-bigman",)
#: The message of the ``skipped`` capture record a known stall gets.
KNOWN_STALL_MESSAGE = "known capture stall"
#: A capture needs at least this many frames: a film short enough to yield 2 or 3 legitimately
#: still passes if its clock advanced, but a single frame shows no progress at all.
MIN_CAPTURE_FRAMES = 2
_TAIL_WIDTH = 400
#: Seconds make_all's own timeout precedes the runner's kill, so it can stop the emulator itself.
_TEARDOWN_MARGIN = 90


def run_archive(film: BatchFilm, _root: Path, run: Run, timeout: float) -> Record:
    """Generate the film's ``.ALL`` with ``make_all.py``, or skip it when a sibling archive exists.

    The script stores the archive in the data root, so the survey's output root is unused.
    """
    started = time.perf_counter()
    if film.has_sibling_all:
        return _record(film, "archive", "skipped", "a sibling .ALL exists", started)
    command = [
        sys.executable,
        str(dataroot.REPO_ROOT / _MAKE_ALL),
        "--film",
        str(film.flm),
        "--timeout",
        str(max(timeout - _TEARDOWN_MARGIN, 1)),
    ]
    if film.name is not None:
        command += ["--name", film.name]
    return _execute(film, "archive", command, timeout, run, started)


def skip_stalled_capture(film: BatchFilm) -> Record:
    """The ``skipped`` capture record of a film known to stall, without starting an emulator."""
    return _record(film, "capture", "skipped", KNOWN_STALL_MESSAGE, time.perf_counter())


def run_capture(film: BatchFilm, _root: Path, run: Run, timeout: float) -> Record:
    """Capture the reference frames of the film with ``capture_playone_reference.py``.

    The script writes the capture into the data root, so the survey's output root is unused. A
    film whose stored capture is the one ``references.toml`` pins keeps it: the stage records
    ``skipped`` and the later stages render and score that capture (#1302).
    """
    started = time.perf_counter()
    pinned = _stored_pin(film.slug)
    if pinned is not None:
        return _record(
            film,
            "capture",
            "skipped",
            f"stored capture is the {parity_layout.REFERENCES_FILE.as_posix()} pin ({pinned[:12]})",
            started,
        )
    command = [sys.executable, str(dataroot.REPO_ROOT / _CAPTURE), "--film", str(film.flm)]
    if film.name is not None:
        command += ["--name", film.name]
    outcome = _execute(film, "capture", command, timeout, run, started)
    if outcome.status != "ok":
        return outcome
    problem = _capture_problem(film.slug)
    if problem is not None:
        return _record(film, "capture", "error", f"capture invalid: {problem}", started)
    return outcome


def _stored_pin(slug: str) -> str | None:
    """The pin *slug*'s stored capture matches, or ``None`` when it is not the pinned reference.

    An unreadable ``references.toml`` is not the pin: the capture script reads it too and refuses
    the default run, so the stage records that refusal instead of raising.
    """
    try:
        return references.stored_capture_pin(dataroot.data_root(), slug)
    except references.ReferenceCaptureError, OSError:
        return None


def _capture_problem(slug: str) -> str | None:
    """Why the capture of *slug* cannot be parity evidence, or ``None`` when it can.

    A capture is unusable when its film clock never advanced (the first and last ``film_tick``
    match, which covers every frame at one tick) or it holds fewer than
    :data:`MIN_CAPTURE_FRAMES` frames.
    """
    try:
        capture = capture_store.current(dataroot.data_root() / parity_layout.frames_path(slug))
        if capture is None:
            return "no complete capture was written"
        ticks = [frame.film_tick for frame in parity_artifacts.read_capture(capture).frames]
    except Exception as exc:  # noqa: BLE001 - a stage never raises; the failure is the record
        return f"unreadable meta.json: {_describe(exc)}"
    if len(ticks) < MIN_CAPTURE_FRAMES:
        return f"only {len(ticks)} frame(s) captured, need {MIN_CAPTURE_FRAMES}"
    if ticks[0] == ticks[-1]:
        return f"film clock never advanced (film_tick {ticks[0]} in all {len(ticks)} frames)"
    return None


def _write_render_capture(render: Path, capture: Path) -> None:
    """Record *capture*'s digest beside *render*, so scoring can tell the capture changed."""
    render.mkdir(parents=True, exist_ok=True)
    (render / RENDER_CAPTURE_FILE).write_text(
        references.capture_digest(capture) + "\n", encoding="utf-8"
    )


def _recorded_capture(render: Path) -> str | None:
    """The capture digest *render* recorded, or ``None`` for a render that records none."""
    try:
        text = (render / RENDER_CAPTURE_FILE).read_text(encoding="utf-8").strip()
    except OSError:
        return None
    return text or None


def run_render(film: BatchFilm, root: Path, run: Run, timeout: float) -> Record:
    """Render the film over the captured ticks, using its capture and its archive."""
    started = time.perf_counter()
    try:
        with current_job(film, dataroot.data_root()) as job:
            if job is None:
                return _record(
                    film, "render", "error", "no capture yet; run the capture stage", started
                )
            render = root / parity_layout.batch_film_dir(film.slug) / "render"
            render_film(job, render, run=run, timeout=timeout)
            _write_render_capture(render, job.capture)
    except CommandError as exc:
        return _record(film, "render", "error", _exit_message(exc), started)
    except Exception as exc:  # noqa: BLE001 - a stage never raises; the failure is the record
        return _record(film, "render", "error", _describe(exc), started)
    return _record(film, "render", "ok", "", started)


def run_score(film: BatchFilm, root: Path, run: Run, timeout: float) -> Record:
    """Score the render against the capture it recorded; the record carries SSIM and IoU."""
    started = time.perf_counter()
    film_dir = root / parity_layout.batch_film_dir(film.slug)
    try:
        with current_job(film, dataroot.data_root()) as job:
            if job is None:
                return _record(
                    film, "score", "error", "no capture yet; run the capture stage", started
                )
            render = film_dir / "render"
            recorded = _recorded_capture(render)
            if recorded is not None:
                current = references.capture_digest(job.capture)
                if recorded != current:
                    return _record(
                        film,
                        "score",
                        "error",
                        f"the capture changed since the render ({recorded[:12]} then, "
                        f"{current[:12]} now); re-render before scoring",
                        started,
                    )
            scored = score_film(job, render, film_dir / "report", run=run, timeout=timeout)
    except CommandError as exc:
        return _record(film, "score", "error", _exit_message(exc), started)
    except Exception as exc:  # noqa: BLE001 - a stage never raises; the failure is the record
        return _record(film, "score", "error", _describe(exc), started)
    return _record(film, "score", "ok", "", started, ssim=scored.score.ssim, iou=scored.score.iou)


def _execute(
    film: BatchFilm,
    stage: str,
    command: list[str],
    timeout: float,
    run: Run,
    started: float,
) -> Record:
    """Run *command* and record ``ok``, or ``error`` with the exit code and the output tail."""
    try:
        code, tail = run(command, None, timeout)
    except Exception as exc:  # noqa: BLE001 - a stage never raises; the failure is the record
        return _record(film, stage, "error", _describe(exc), started)
    if code != 0:
        return _record(
            film, stage, "error", _exit_message(CommandError(command, code, tail)), started
        )
    return _record(film, stage, "ok", "", started)


def _exit_message(failure: CommandError) -> str:
    """``exit N`` and the last of the failed command's output, on one line."""
    detail = _one_line(failure.tail[-_TAIL_WIDTH:])
    return f"exit {failure.code}: {detail}" if detail else f"exit {failure.code}"


def _describe(exc: Exception) -> str:
    """A one-line description of *exc* for a ledger message."""
    return _one_line(f"{type(exc).__name__}: {exc}")


def _one_line(text: str) -> str:
    """*text* with every run of whitespace, including line breaks, collapsed to one space."""
    return " ".join(text.split())


def _record(
    film: BatchFilm,
    stage: str,
    status: str,
    message: str,
    started: float,
    *,
    ssim: float | None = None,
    iou: float | None = None,
) -> Record:
    """A ledger record for *stage* of *film*, timed from *started*."""
    return Record(
        slug=film.slug,
        stage=stage,
        status=status,
        message=message,
        seconds=round(time.perf_counter() - started, 3),
        at=datetime.now(UTC).isoformat(),
        ssim=ssim,
        iou=iou,
    )
