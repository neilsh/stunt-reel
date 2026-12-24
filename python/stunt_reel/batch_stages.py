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

from stunt_reel import (
    capture_store,
    community_evidence,
    dataroot,
    expected_scores,
    parity_artifacts,
    parity_layout,
    references,
)
from stunt_reel.batch_ledger import Record
from stunt_reel.dataroot import REPO_ROOT
from stunt_reel.parity_pipeline import (
    CommandError,
    FilmJob,
    Run,
    current_job,
    render_film,
    score_film,
)

if TYPE_CHECKING:
    from stunt_reel.batch_films import BatchFilm
    from stunt_reel.community_evidence import EvidenceKeys

__all__ = [
    "COMMUNITY_EVIDENCE_FILE",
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
#: The sidecar an evidence-mode score writes beside its ``report.json``.
COMMUNITY_EVIDENCE_FILE = community_evidence.COMMUNITY_EVIDENCE_FILE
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


def run_render(
    film: BatchFilm, root: Path, run: Run, timeout: float, *, software_only: bool = False
) -> Record:
    """Render the film over the captured ticks, using its capture and its archive.

    *software_only* renders on the software adapter even beside a GPU.
    """
    started = time.perf_counter()
    try:
        with current_job(film, dataroot.data_root()) as job:
            if job is None:
                return _record(
                    film, "render", "error", "no capture yet; run the capture stage", started
                )
            render = root / parity_layout.batch_film_dir(film.slug) / "render"
            if software_only:
                render_film(job, render, run=run, timeout=timeout, software_only=True)
            else:
                render_film(job, render, run=run, timeout=timeout)
            _write_render_capture(render, job.capture)
    except CommandError as exc:
        return _record(film, "render", "error", _exit_message(exc), started)
    except Exception as exc:  # noqa: BLE001 - a stage never raises; the failure is the record
        return _record(film, "render", "error", _describe(exc), started)
    return _record(film, "render", "ok", "", started)


def run_score(
    film: BatchFilm, root: Path, run: Run, timeout: float, *, evidence: EvidenceKeys | None = None
) -> Record:
    """Score the render against the capture it recorded; the record carries SSIM and IoU.

    With *evidence*, the score is community evidence (#2624): every provenance check in
    :func:`_evidence_problem` must pass before scoring, the score passes the clean
    ``crates/`` tree, and a validated score writes ``report/community-evidence.json``.
    Without it, scoring behaves as it always has.
    """
    started = time.perf_counter()
    film_dir = root / parity_layout.batch_film_dir(film.slug)
    sidecar = film_dir / "report" / COMMUNITY_EVIDENCE_FILE
    if evidence is not None:
        sidecar.unlink(missing_ok=True)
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
            detail: dict[str, object] = {}
            crates: str | None = None
            if evidence is not None:
                problem, detail, crates = _evidence_problem(film, job, render, evidence, recorded)
                if problem is not None:
                    return _record(film, "score", "error", problem, started)
            if evidence is not None:
                scored = score_film(
                    job, render, film_dir / "report", run=run, timeout=timeout, crates=crates
                )
            else:
                scored = score_film(job, render, film_dir / "report", run=run, timeout=timeout)
            if evidence is not None:
                detail["report_sha256"] = community_evidence.report_sha256(
                    film_dir / "report" / "report.json"
                )
                try:
                    community_evidence.write_evidence_sidecar(sidecar, detail)
                except Exception as exc:  # noqa: BLE001 - recorded below, never raised
                    sidecar.unlink(missing_ok=True)
                    return _record(
                        film,
                        "score",
                        "error",
                        f"could not write the evidence sidecar: {_describe(exc)}",
                        started,
                    )
    except CommandError as exc:
        return _record(film, "score", "error", _exit_message(exc), started)
    except Exception as exc:  # noqa: BLE001 - a stage never raises; the failure is the record
        return _record(film, "score", "error", _describe(exc), started)
    return _record(film, "score", "ok", "", started, ssim=scored.score.ssim, iou=scored.score.iou)


def _evidence_problem(
    film: BatchFilm, job: FilmJob, render: Path, evidence: EvidenceKeys, recorded: str | None
) -> tuple[str | None, dict[str, object], str | None]:
    """Why *film*'s score cannot be community evidence, or ``(None, sidecar, crates)``.

    The sidecar holds the full measured commit and crates tree, the installed package version
    and adapter name, the pinned corpus and freeflight archive keys, the capture key and
    content digest, the full ``.FLM`` and ``.ALL`` SHA-256, and (filled in by the caller) the
    SHA-256 of the resulting ``report/report.json``.
    """
    prefix = "community evidence refused: "
    if recorded is None:
        return f"{prefix}the render records no capture digest ({RENDER_CAPTURE_FILE})", {}, None
    capture_key = evidence.capture_keys.get(film.slug)
    if not capture_key:
        return f"{prefix}the manifest pins no captures-{film.slug} archive", {}, None
    pin = job.root / parity_layout.capture_root() / film.slug / community_evidence.CAPTURE_PIN_FILE
    try:
        held = pin.read_text(encoding="utf-8").strip()
    except OSError:
        held = ""
    if held != capture_key:
        return (
            f"{prefix}{pin} names {held or 'nothing'}, not the pinned key {capture_key}",
            {},
            None,
        )
    if not community_evidence.clean_pin_files(REPO_ROOT):
        names = ", ".join(community_evidence.PIN_FILES)
        return (
            f"{prefix}{names} differ from HEAD; the pins must be read from the measured commit",
            {},
            None,
        )
    try:
        pinned_package = community_evidence.pinned_mesa_package_version(
            REPO_ROOT / ".claude" / "cloud-setup.sh"
        )
        adapter = community_evidence.pinned_lavapipe_adapter(REPO_ROOT)
    except community_evidence.CommunityEvidenceError as err:
        return f"{prefix}{err}", {}, None
    installed = community_evidence.installed_mesa_package_version()
    if installed is None:
        return (
            f"{prefix}the installed mesa-vulkan-drivers version cannot be read (unpinned)",
            {},
            None,
        )
    if installed != pinned_package:
        return (
            f"{prefix}mesa-vulkan-drivers {installed} is installed, not the pinned {pinned_package}",
            {},
            None,
        )
    crates = expected_scores.clean_crates_tree(REPO_ROOT)
    if crates is None:
        return (
            f"{prefix}the crates/ tree is dirty or unknown; evidence needs a clean tree",
            {},
            None,
        )
    commit = community_evidence.measured_commit(REPO_ROOT)
    if commit is None:
        return f"{prefix}git cannot name HEAD", {}, None
    try:
        record = parity_artifacts.render.read_render(render / "render.json")
        capture_film = parity_artifacts.read_capture(job.capture).film
    except Exception as exc:  # noqa: BLE001 - refused below with the reason named
        return f"{prefix}the render or capture record cannot be read: {_describe(exc)}", {}, None
    if record.adapter is None:
        return f"{prefix}the render records no adapter", {}, None
    if record.adapter.adapter_class != "cpu" or record.adapter.name != adapter:
        return (
            (
                f"{prefix}the render was drawn on {record.adapter.name} "
                f"({record.adapter.adapter_class}), not the pinned lavapipe adapter {adapter}"
            ),
            {},
            None,
        )
    siblings = community_evidence.sibling_all_paths(film.flm)
    if len(siblings) != 1:
        return (
            f"{prefix}the film has {len(siblings)} sibling .ALL archive(s), not its one sibling .ALL",
            {},
            None,
        )
    all_sha256 = community_evidence.sibling_all_sha256(film.flm)
    flm_values = {film.sha256, capture_film.flm_sha256, record.film.flm_sha256}
    all_values = {all_sha256, capture_film.all_sha256, record.film.all_sha256}
    if len(flm_values) != 1 or None in flm_values or "" in flm_values:
        return (
            (
                f"{prefix}the .FLM identity disagrees across the corpus ({film.sha256}), the "
                f"capture ({capture_film.flm_sha256}) and the render ({record.film.flm_sha256})"
            ),
            {},
            None,
        )
    if len(all_values) != 1 or None in all_values or "" in all_values:
        return (
            (
                f"{prefix}the .ALL identity disagrees across the sibling archive ({all_sha256}), "
                f"the capture ({capture_film.all_sha256}) and the render ({record.film.all_sha256})"
            ),
            {},
            None,
        )
    detail: dict[str, object] = {
        "schema": 1,
        "commit": commit,
        "crates": crates,
        "adapter": record.adapter.name,
        "mesa_package_version": installed,
        "corpus_key": evidence.corpus_key,
        "freeflight_key": evidence.freeflight_key,
        "capture_key": capture_key,
        "capture_sha256": recorded,
        "flm_sha256": flm_values.pop(),
        "all_sha256": all_values.pop(),
    }
    return None, detail, crates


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
