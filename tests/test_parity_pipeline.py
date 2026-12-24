"""Offline tests for the film parity operation (synthetic data only).

The pipeline owns render, check and score for one film and for a list, the preflight and the
release build, and it hands every command to one adapter, ``(argv, env, timeout) -> (code,
tail)``. These tests drive it with a fake adapter and pin the commands it builds, the per-film
failure a list run returns instead of raising, the retime copy, and the checks that refuse an
unscorable render.
"""

from __future__ import annotations

import contextlib
import hashlib
import json
import re
import sys
import threading
import time
import zlib
from pathlib import Path
from typing import TYPE_CHECKING

import pytest

from render_helpers import pin_reference, reference_tree, write_store
from stunt_reel import dataroot, link, parity_artifacts, parity_layout, parity_pipeline, references
from stunt_reel.batch_films import BatchFilm
from stunt_reel.parity_artifacts import (
    FilmId,
    Geometry,
    RenderAdapter,
    RenderStore,
    read_render,
)

pytestmark = pytest.mark.windows

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator


def _geometry() -> Geometry:
    return Geometry(width=320, height=200, viewport_rows=185)


class FakeRun:
    """The subprocess adapter: records each command and writes the artifacts a real run would."""

    def __init__(self) -> None:
        self.calls: list[list[str]] = []
        self.envs: list[dict[str, str] | None] = []
        self.timeouts: list[float | None] = []
        self.fail_on: str | None = None

    def __call__(
        self, cmd: list[str], env: dict[str, str] | None, timeout: float | None
    ) -> tuple[int, str]:
        self.calls.append(cmd)
        self.envs.append(env)
        self.timeouts.append(timeout)
        if self.fail_on is not None and any(str(part).endswith(self.fail_on) for part in cmd):
            return 1, f"{self.fail_on} exploded"
        out_dir = _after(cmd, "--out-dir")
        if out_dir is not None:
            _write_render(Path(out_dir), _ticks_for(cmd))
        output = _after(cmd, "--output")
        if output is not None:
            _write_report(Path(output))
        return 0, ""


def _after(cmd: list[str], flag: str) -> str | None:
    try:
        return cmd[cmd.index(flag) + 1]
    except ValueError:
        return None


def _ticks_for(cmd: list[str]) -> list[int]:
    """The film ticks a --tick-range renders: 0-based and inclusive."""
    value = _after(cmd, "--tick-range")
    if value is None:
        return []
    first, _, last = value.partition("..=")
    return list(range(int(first), int(last) + 1))


def _write_render(render: Path, ticks: list[int] | None = None) -> None:
    write_store(render, ticks or [], geometry=_geometry())


def _write_report(report: Path, *, ssim: float = 0.8, iou: float = 0.9) -> None:
    report.mkdir(parents=True, exist_ok=True)
    (report / "report.json").write_text(
        json.dumps({"per_frame": [], "mean_ssim_scored": ssim, "mean_iou_scored": iou}),
        encoding="utf-8",
    )


def test_build_release_runs_cargo_through_the_adapter() -> None:
    fake = FakeRun()
    parity_pipeline.build_release(run=fake)
    assert fake.calls == [["cargo", "build", "--release", "--locked", "-p", "stunt-cli"]]


def test_a_failing_command_raises_with_its_exit_and_the_tail() -> None:
    def failing(
        _cmd: list[str], _env: dict[str, str] | None, _timeout: float | None
    ) -> tuple[int, str]:
        return 3, "one\ntwo"

    with pytest.raises(parity_pipeline.CommandError, match=r"cargo exited 3: one\ntwo") as raised:
        parity_pipeline.build_release(run=failing)
    assert (raised.value.code, raised.value.tail) == (3, "one\ntwo")


def test_run_command_keeps_a_commands_own_exit_124() -> None:
    """124 is an exit code of its own; only a killed tree is a timeout."""
    code, tail = parity_pipeline.run_command(
        [sys.executable, "-c", "import sys; sys.exit(124)"], timeout=None
    )
    assert (code, tail) == (124, "")


def test_run_command_reports_a_real_timeout_with_its_limit() -> None:
    code, tail = parity_pipeline.run_command(
        [sys.executable, "-c", "import time; time.sleep(60)"], timeout=0.2
    )
    assert code == 124
    assert tail == "timeout after 0.2s"


def test_render_film_asks_for_the_captured_tick_range(tmp_path: Path) -> None:
    root = reference_tree(tmp_path, [7, 9])
    vault = root / "corpus" / "stisldem" / "VAULT"
    out = tmp_path / "work" / "ctry"
    fake = FakeRun()
    with parity_pipeline.reference_job(root, "ctry") as job:
        parity_pipeline.render_film(job, out, run=fake)
    assert fake.calls == [
        [
            str(link.binary_path()),
            "--headless",
            str(vault / "CTRY.FLM"),
            "--all",
            str(vault / "CTRY.ALL"),
            "--tick-range",
            "7..=9",
            "--sidata",
            str(root / "corpus" / parity_pipeline.SIDATA),
            "--out-dir",
            str(out),
            *parity_pipeline.RENDER_FLAGS,
        ]
    ]
    assert fake.envs == [None]


def test_render_film_names_the_ticks_its_capture_needs_at_bank_span_one(tmp_path: Path) -> None:
    """A capture with a span-1 page asks for its render tick at span 1; one without asks nothing."""
    root = reference_tree(tmp_path / "plain", [7, 9])
    fake = FakeRun()
    with parity_pipeline.reference_job(root, "ctry") as job:
        parity_pipeline.render_film(job, tmp_path / "plain_out", run=fake)
    assert "--bank-span-ticks" not in fake.calls[0]
    root = tmp_path / "spanned"
    reference_tree(root, [7, 9], films=())
    vault = root / "corpus" / "stisldem" / "VAULT"
    (vault / "CTRY.FLM").write_bytes(b"ctry")
    (vault / "CTRY.ALL").write_bytes(b"")
    # Two passes since the previous frame's: render tick 9, at bank span 1.
    extra = {
        "film_tick": 8,
        "slot_clock": 8,
        "slot_ticks": 0,
        "prev_slot_clock": 7,
        "prev_slot_ticks": 1,
    }
    pin_reference(root, "ctry", [{"film_tick": 7}, extra])
    with parity_pipeline.reference_job(root, "ctry") as job:
        parity_pipeline.render_film(job, tmp_path / "spanned_out", run=fake)
        parity_pipeline.render_film(job, tmp_path / "listed_out", ticks=[9], run=fake)
    assert _after(fake.calls[1], "--tick-range") == "7..=9"
    assert _after(fake.calls[1], "--bank-span-ticks") == "9"
    assert _after(fake.calls[2], "--bank-span-ticks") == "9"


def _label_arms(root: Path, film: str, body: str, *, sha256: str | None = None) -> None:
    """Write *film*'s ``arm-labels.toml`` row beside *root*'s ``references.toml``."""
    pin = sha256 if sha256 is not None else references.read_reference(root, film).sha256
    labels = root / parity_layout.ARM_LABELS_FILE
    with labels.open("a", encoding="utf-8") as handle:
        handle.write(f'[{film}]\nsha256 = "{pin}"\n{body}\n')


def test_render_film_draws_each_labelled_page_with_its_arm(tmp_path: Path) -> None:
    """A labelled page's render tick is drawn with its arm; an unlabelled one with none."""
    root = reference_tree(tmp_path / "root", [7, 9, 11])
    _label_arms(root, "ctry", "solid = [9]\nline = [7]")
    fake = FakeRun()
    with parity_pipeline.reference_job(root, "ctry") as job:
        assert parity_pipeline.arm_ticks(job) == {7: "line", 9: "solid"}
        parity_pipeline.render_film(job, tmp_path / "out", run=fake)
    with parity_pipeline.reference_job(root, "intro") as job:
        assert parity_pipeline.arm_ticks(job) == {}
        parity_pipeline.render_film(job, tmp_path / "intro_out", run=fake)
    assert _after(fake.calls[0], "--rotor-arm-ticks") == "7:line,9:solid"
    assert "--rotor-arm-ticks" not in fake.calls[1]


def test_labels_made_against_another_capture_are_refused(tmp_path: Path) -> None:
    """A row whose capture pin is not the reference's stops the render before it starts."""
    root = reference_tree(tmp_path / "root", [7, 9])
    _label_arms(root, "ctry", "line = [7]", sha256="0" * 64)
    fake = FakeRun()
    with (
        parity_pipeline.reference_job(root, "ctry") as job,
        pytest.raises(ValueError, match="label the pinned pages again"),
    ):
        parity_pipeline.render_film(job, tmp_path / "out", run=fake)
    assert fake.calls == []


@pytest.mark.parametrize(
    ("body", "message"),
    [
        ("line = [13]", r"1 film tick\(s\) of ctry that its capture does not hold, first 13"),
        ("solid = [7]\nline = [7]", "labels film tick 7 with both arms"),
        ("line = [7, -1]", "line is not a list of film ticks"),
        ("lines = [7]", "unknown key\\(s\\) lines"),
    ],
)
def test_a_label_row_that_does_not_fit_its_capture_is_refused(
    tmp_path: Path, body: str, message: str
) -> None:
    root = reference_tree(tmp_path / "root", [7, 9])
    _label_arms(root, "ctry", body)
    with (
        parity_pipeline.reference_job(root, "ctry") as job,
        pytest.raises((ValueError, references.ReferenceCaptureError), match=message),
    ):
        parity_pipeline.arm_ticks(job)


def test_two_labelled_pages_at_one_render_tick_must_agree(tmp_path: Path) -> None:
    """Pages tagged 8 and 9 both pair at render tick 9 (8's slot words name the pass before)."""
    root = tmp_path / "root"
    reference_tree(root, [], films=())
    vault = root / "corpus" / "stisldem" / "VAULT"
    (vault / "CTRY.FLM").write_bytes(b"ctry")
    (vault / "CTRY.ALL").write_bytes(b"")
    pin_reference(
        root, "ctry", [{"film_tick": 8, "slot_clock": 9, "slot_ticks": 1}, {"film_tick": 9}]
    )
    _label_arms(root, "ctry", "solid = [8]\nline = [9]")
    with (
        parity_pipeline.reference_job(root, "ctry") as job,
        pytest.raises(ValueError, match="render tick 9 name both arms"),
    ):
        parity_pipeline.arm_ticks(job)


def test_render_film_puts_software_only_on_the_command_line(tmp_path: Path) -> None:
    root = reference_tree(tmp_path, [7, 9])
    fake = FakeRun()
    with parity_pipeline.reference_job(root, "ctry") as job:
        parity_pipeline.render_film(job, tmp_path / "out", software_only=True, run=fake)
    assert fake.calls[0][-1] == "--software-only"
    assert fake.calls[0].count("--software-only") == 1


def test_render_film_asks_for_workers_only_above_one(tmp_path: Path) -> None:
    root = reference_tree(tmp_path, [7, 9])
    fake = FakeRun()
    with parity_pipeline.reference_job(root, "ctry") as job:
        parity_pipeline.render_film(job, tmp_path / "one", workers=1, run=fake)
        parity_pipeline.render_film(job, tmp_path / "three", workers=3, run=fake)
    assert "--workers" not in fake.calls[0]
    assert _after(fake.calls[1], "--workers") == "3"


@pytest.mark.parametrize(
    ("jobs", "workers", "films", "cpus", "memory_gib", "expected"),
    [
        # The default jobs make room for the workers on the cores.
        (None, 4, 7, 16, 64, (4, 4)),
        (None, 4, 7, 4, 64, (1, 4)),
        # Memory binds before cores: 7 GiB holds 7 processes of 0.93 GiB.
        (None, 4, 7, 16, 7, (1, 4)),
        (None, 2, 7, 16, 7, (3, 2)),
        # An explicit --jobs is kept and the workers are cut to fit beside it.
        (4, 4, 7, 8, 64, (4, 2)),
        (8, 4, 7, 8, 64, (7, 1)),
        # Unknown memory leaves the cores to bound the run; jobs never exceed the films.
        (None, 3, 1, 8, None, (1, 3)),
        # Too little of either still renders, one process at a time.
        (None, 4, 7, 1, 0, (1, 1)),
    ],
)
def test_render_budget_fits_jobs_times_workers_in_cores_and_memory(
    jobs: int | None,
    workers: int,
    films: int,
    cpus: int,
    memory_gib: int | None,
    expected: tuple[int, int],
) -> None:
    memory = None if memory_gib is None else memory_gib * 1024**3
    budget = parity_pipeline.render_budget(
        jobs, workers, films, default_jobs=8, cpus=cpus, memory=memory
    )
    assert (budget.jobs, budget.workers) == expected


def test_physical_memory_is_positive_or_unknown() -> None:
    memory = parity_pipeline.physical_memory()
    assert memory is None or memory > 0


def test_render_film_passes_the_environment_and_timeout_to_the_adapter(tmp_path: Path) -> None:
    root = reference_tree(tmp_path, [7, 9])
    fake = FakeRun()
    with parity_pipeline.reference_job(root, "ctry") as job:
        parity_pipeline.render_film(job, tmp_path / "out", {"DBG_X": "1"}, timeout=60.0, run=fake)
    assert (fake.envs, fake.timeouts) == ([{"DBG_X": "1"}], [60.0])


def test_a_film_scored_against_its_current_capture_uses_a_snapshot(tmp_path: Path) -> None:
    film = BatchFilm(
        slug="vault-ctry",
        name=None,
        flm=tmp_path / "VAULT" / "CTRY.FLM",
        sha256="0" * 64,
        has_sibling_all=True,
    )
    with parity_pipeline.current_job(film, tmp_path) as missing:
        assert missing is None
    capture = pin_reference(tmp_path, "ctry", [{"film_tick": 3}])
    with parity_pipeline.current_job(film, tmp_path) as job:
        assert job is not None
        assert (job.name, job.flm, job.root) == ("vault-ctry", film.flm, tmp_path)
        assert job.capture.parent == capture.parent
        assert job.capture.name.startswith("frames.read-")
        assert (job.capture / "meta.json").is_file()
        held = job.capture
    assert not held.exists()


def test_score_film_runs_parity_and_reads_the_report(tmp_path: Path) -> None:
    root = reference_tree(tmp_path, [])
    render, report = tmp_path / "ours", tmp_path / "report"
    _write_render(render)
    fake = FakeRun()
    with parity_pipeline.reference_job(root, "ctry") as job:
        result = parity_pipeline.score_film(job, render, report, run=fake)
    # The score reads the job's snapshot of the capture, never the store's path (ADR 0031).
    assert job.capture.parent == (root / parity_layout.frames_path("vault-ctry")).parent
    assert job.capture.name.startswith("frames.read-")
    assert not job.capture.exists()
    assert fake.calls == [
        [
            str(link.binary_path()),
            "parity",
            "--reference",
            str(job.capture),
            "--test",
            str(render),
            "--output",
            str(report),
            "--sha256",
            job.sha256,
        ]
    ]
    assert result.score == parity_pipeline.Score(0.8, 0.9)
    assert (result.render, result.report) == (render, report)


def test_score_film_refuses_a_missing_render_directory(tmp_path: Path) -> None:
    root = reference_tree(tmp_path, [])
    with (
        parity_pipeline.reference_job(root, "ctry") as job,
        pytest.raises(ValueError, match="not a render directory"),
    ):
        parity_pipeline.score_film(job, tmp_path / "missing", tmp_path / "report")


def test_score_film_refuses_a_render_that_misses_a_captured_tick(tmp_path: Path) -> None:
    root = reference_tree(tmp_path, [7, 9])
    render = tmp_path / "ours"
    _write_render(render, [7])
    fake = FakeRun()
    with (
        parity_pipeline.reference_job(root, "ctry") as job,
        pytest.raises(ValueError, match="no render planes"),
    ):
        parity_pipeline.score_film(job, render, tmp_path / "report", run=fake)
    assert fake.calls == []


def test_run_films_returns_a_failure_instead_of_raising(tmp_path: Path) -> None:
    root = reference_tree(tmp_path, [7, 9])
    fake = FakeRun()
    fake.fail_on = "INTRO.ALL"
    attempts = parity_pipeline.run_films(["ctry", "intro"], root, tmp_path / "work", run=fake)
    assert isinstance(attempts[0], parity_pipeline.FilmScore)
    failure = attempts[1]
    assert isinstance(failure, parity_pipeline.FilmFailure)
    assert failure.film == "intro"
    assert "exploded" in str(failure.error)


def test_run_films_scores_existing_trees_without_rendering(tmp_path: Path) -> None:
    root = reference_tree(tmp_path, [])
    work = tmp_path / "reuse"
    for film in ("ctry", "intro"):
        _write_render(work / film)
    fake = FakeRun()
    attempts = parity_pipeline.run_films(["ctry", "intro"], root, work, render=False, run=fake)
    scores: list[parity_pipeline.FilmScore] = []
    for attempt in attempts:
        assert isinstance(attempt, parity_pipeline.FilmScore)
        scores.append(attempt)
    assert all("--headless" not in call for call in fake.calls)
    assert [score.report for score in scores] == [
        work / "ctry_report",
        work / "intro_report",
    ]


# The retime half: the probe's retime subcommand consumes these helpers, so they are
# tested here at their owner.
def _capture(reference: Path, ticks: list[int]) -> Path:
    """A capture directory whose meta.json tags ticks as the film clock."""
    reference.mkdir(parents=True)
    frames = [{"ordinal": index + 1, "film_tick": tick} for index, tick in enumerate(ticks)]
    (reference / "meta.json").write_text(json.dumps({"frames": frames}), encoding="utf-8")
    return reference


def _render(directory: Path, ticks: list[int]) -> Path:
    """A render store of CTRY.FLM (100 bytes) holding *ticks*."""
    write_store(directory, ticks, geometry=_geometry(), film=FilmId(name="CTRY.FLM", flm_bytes=100))
    return directory


def test_plan_retime_maps_each_distinct_tick_in_both_directions() -> None:
    assert parity_pipeline.plan_retime([12, 10, 12], 1) == [(10, 11), (12, 13)]
    assert parity_pipeline.plan_retime([10, 12], -1) == [(10, 9), (12, 11)]
    assert parity_pipeline.plan_retime([7], 0) == [(7, 7)]


def test_retime_copies_planes_and_records_under_target_ticks(tmp_path: Path) -> None:
    reference = _capture(tmp_path / "ref", [10, 11, 12])
    render = _render(tmp_path / "ours", [10, 11, 12])
    out = tmp_path / "retimed"
    result = parity_pipeline.retime_render(render, reference, out, 0)
    assert result.copied == 3
    assert result.missing == []
    source, retimed = RenderStore(render), RenderStore(out)
    for tick in (10, 11, 12):
        assert retimed.frame(tick) == source.frame(tick)
    record = read_render(out / parity_artifacts.RENDER_DOCUMENT)
    assert [tick.tick for tick in record.ticks] == [10, 11, 12]
    assert record.film == FilmId(name="CTRY.FLM", flm_bytes=100)
    assert record.ticks[0].palette == source.record.ticks[0].palette
    assert record.ticks[0].camera == source.record.ticks[0].camera


def test_retime_keeps_the_adapter_the_source_was_drawn_on(tmp_path: Path) -> None:
    reference = _capture(tmp_path / "ref", [10, 11])
    adapter = RenderAdapter("NVIDIA GeForce RTX 4070", "hardware")
    write_store(tmp_path / "ours", [10, 11], geometry=_geometry(), adapter=adapter)
    parity_pipeline.retime_render(tmp_path / "ours", reference, tmp_path / "retimed", 0)
    assert read_render(tmp_path / "retimed" / parity_artifacts.RENDER_DOCUMENT).adapter == adapter


def test_retime_positive_offset_takes_the_next_ticks_frames(tmp_path: Path) -> None:
    reference = _capture(tmp_path / "ref", [10, 11])
    render = _render(tmp_path / "ours", [11, 12])
    out = tmp_path / "retimed"
    result = parity_pipeline.retime_render(render, reference, out, 1)
    assert result.copied == 2
    assert result.missing == []
    source, retimed = RenderStore(render), RenderStore(out)
    assert retimed.frame(10) == source.frame(11)
    assert retimed.frame(11) == source.frame(12)
    assert retimed.ticks() == [10, 11]
    assert retimed.record.ticks[0].camera == source.record.ticks[0].camera


def test_retime_recuts_the_chunks_by_target_second(tmp_path: Path) -> None:
    reference = _capture(tmp_path / "ref", [49, 50])
    render = _render(tmp_path / "ours", [50, 51])
    out = tmp_path / "retimed"
    parity_pipeline.retime_render(render, reference, out, 1)
    seconds = [(chunk.second, chunk.ticks) for chunk in RenderStore(out).record.chunks]
    assert seconds == [(0, 1), (1, 1)]


def test_retime_negative_offset_names_the_first_missing_tick(tmp_path: Path) -> None:
    reference = _capture(tmp_path / "ref", [10, 11])
    render = _render(tmp_path / "ours", [10])
    with pytest.raises(parity_pipeline.RetimeError, match="first 10"):
        parity_pipeline.retime_render(render, reference, tmp_path / "out", -1)
    result = parity_pipeline.retime_render(
        render, reference, tmp_path / "out", -1, allow_missing=True
    )
    assert result.copied == 1
    assert result.missing == [10]
    assert RenderStore(tmp_path / "out").ticks() == [11]


def test_retime_refuses_a_non_empty_output_unless_forced(tmp_path: Path) -> None:
    reference = _capture(tmp_path / "ref", [10])
    render = _render(tmp_path / "ours", [10])
    out = tmp_path / "out"
    out.mkdir()
    (out / "stale.txt").write_text("x", encoding="utf-8")
    with pytest.raises(parity_pipeline.RetimeError, match="not empty"):
        parity_pipeline.retime_render(render, reference, out, 0)
    result = parity_pipeline.retime_render(render, reference, out, 0, force=True)
    assert result.copied == 1


def test_run_films_writes_the_retimed_copy_beside_the_render(tmp_path: Path) -> None:
    root = reference_tree(tmp_path / "root", [10, 11], films=("ctry",))
    work = tmp_path / "reuse"
    _render(work / "ctry", [10, 11])
    fake = FakeRun()
    attempts = parity_pipeline.run_films(["ctry"], root, work, render=False, retime=1, run=fake)
    attempt = attempts[0]
    assert isinstance(attempt, parity_pipeline.FilmScore)
    assert attempt.render == work / "ctry_retime"
    assert attempt.retime is not None
    assert attempt.retime.copied == 1
    assert attempt.retime.missing == [11]


def _render_tree(tmp_path: Path, film: str, flm_bytes: int, ticks: list[int]) -> tuple[Path, Path]:
    """A capture of CTRY.FLM (100 bytes) at ticks 7 and 9, and a render store holding ticks."""
    reference, render = tmp_path / "ref", tmp_path / "ours"
    reference.mkdir()
    frames = [{"film_tick": 7}, {"film_tick": 9}]
    meta = {"film": "CTRY.FLM", "flm_bytes": 100, "frames": frames}
    (reference / "meta.json").write_text(json.dumps(meta), encoding="utf-8")
    write_store(render, ticks, geometry=_geometry(), film=FilmId(name=film, flm_bytes=flm_bytes))
    return reference, render


def test_check_render_accepts_a_matching_render_with_planes(tmp_path: Path) -> None:
    reference, render = _render_tree(tmp_path, "ctry.flm", 100, [7, 9])
    parity_pipeline.check_render(reference, render, [7, 9])


def test_check_render_refuses_a_render_from_before_the_store(tmp_path: Path) -> None:
    reference, render = _render_tree(tmp_path, "CTRY.FLM", 100, [7, 9])
    document = json.loads((render / "render.json").read_text(encoding="utf-8"))
    document["schema_version"] = 1
    (render / "render.json").write_text(json.dumps(document), encoding="utf-8")
    with pytest.raises(ValueError, match="re-render"):
        parity_pipeline.check_render(reference, render, [7, 9])


@pytest.mark.parametrize(
    ("film", "flm_bytes", "message"),
    [
        ("INTRO.FLM", 100, "capture's name is CTRY.FLM but the render's is INTRO.FLM$"),
        ("CTRY.FLM", 101, "capture's flm_bytes is 100 but the render's is 101$"),
    ],
)
def test_check_render_refuses_another_film(
    tmp_path: Path, film: str, flm_bytes: int, message: str
) -> None:
    reference, render = _render_tree(tmp_path, film, flm_bytes, [7, 9])
    with pytest.raises(ValueError, match=message):
        parity_pipeline.check_render(reference, render, [7, 9])


def test_check_render_refuses_another_archive_unless_waived(tmp_path: Path) -> None:
    reference, render = _render_tree(tmp_path, "CTRY.FLM", 100, [7, 9])
    meta = json.loads((reference / "meta.json").read_text(encoding="utf-8"))
    meta["all_sha256"] = "a1a1"
    (reference / "meta.json").write_text(json.dumps(meta), encoding="utf-8")
    write_store(
        render,
        [7, 9],
        geometry=_geometry(),
        film=FilmId(name="CTRY.FLM", flm_bytes=100, all_sha256="b2b2"),
    )
    with pytest.raises(ValueError, match="all_sha256 is a1a1 but the render's is b2b2"):
        parity_pipeline.check_render(reference, render, [7, 9])
    waived = parity_pipeline.check_render(reference, render, [7, 9], waive_archive=True)
    assert waived.outcome == "archive_waived"


def test_check_render_refuses_a_tick_drawn_at_another_bank_span(tmp_path: Path) -> None:
    reference, render = _render_tree(tmp_path, "CTRY.FLM", 100, [7, 9])
    parity_pipeline.check_render(reference, render, [7, 9], spans={})
    with pytest.raises(ValueError, match=r"1 captured tick.*bank span.*first 9"):
        parity_pipeline.check_render(reference, render, [7, 9], spans={9: 1})
    document = json.loads((render / "render.json").read_text(encoding="utf-8"))
    document["ticks"][1]["bank_span"] = 1
    (render / "render.json").write_text(json.dumps(document), encoding="utf-8")
    parity_pipeline.check_render(reference, render, [7, 9], spans={9: 1})
    with pytest.raises(ValueError, match=r"1 captured tick.*bank span.*first 9"):
        parity_pipeline.check_render(reference, render, [7, 9])


def test_check_render_refuses_a_tick_drawn_with_another_arm(tmp_path: Path) -> None:
    reference, render = _render_tree(tmp_path, "CTRY.FLM", 100, [7, 9])
    parity_pipeline.check_render(reference, render, [7, 9], arms={})
    with pytest.raises(ValueError, match=r"1 captured tick.*arm.*first 9 \(none, labelled line\)"):
        parity_pipeline.check_render(reference, render, [7, 9], arms={9: "line"})
    document = json.loads((render / "render.json").read_text(encoding="utf-8"))
    document["ticks"][1]["rotor_arm"] = "solid"
    (render / "render.json").write_text(json.dumps(document), encoding="utf-8")
    with pytest.raises(ValueError, match=r"first 9 \(solid, labelled line\)"):
        parity_pipeline.check_render(reference, render, [7, 9], arms={9: "line"})
    parity_pipeline.check_render(reference, render, [7, 9], arms={9: "solid"})
    with pytest.raises(ValueError, match=r"first 9 \(solid, labelled none\)"):
        parity_pipeline.check_render(reference, render, [7, 9])


def test_check_render_refuses_a_render_without_planes(tmp_path: Path) -> None:
    reference, render = _render_tree(tmp_path, "CTRY.FLM", 100, [7])
    with pytest.raises(ValueError, match=r"no render planes for 1 captured tick.*first 9"):
        parity_pipeline.check_render(reference, render, [7, 9])


def _report(tmp_path: Path, **fields: float | None) -> Path:
    report = tmp_path / "report"
    report.mkdir()
    document: dict[str, object] = {"per_frame": []}
    document.update(fields)
    (report / "report.json").write_text(json.dumps(document), encoding="utf-8")
    return report


def test_format_summary_names_the_scored_means(tmp_path: Path) -> None:
    report = _report(
        tmp_path,
        mean_ssim_scored=0.77322346,
        mean_iou_scored=0.97829825,
        mean_index_agreement_scored=0.5046078,
        scored_frames=114,
        frames=140,
    )
    assert (
        parity_pipeline.format_summary("ctry", report)
        == "ctry  ssim 0.7732  iou 0.9783  idx 0.505  scored 114/140"
    )


def test_format_summary_marks_a_missing_index_agreement(tmp_path: Path) -> None:
    report = _report(tmp_path, mean_ssim=0.7, mean_iou=0.9, mean_index_agreement_scored=None)
    assert parity_pipeline.format_summary("intro", report).startswith("intro ssim 0.7000")
    assert " idx - " in parity_pipeline.format_summary("intro", report)


def test_preflight_names_a_missing_capture(tmp_path: Path) -> None:
    root = reference_tree(tmp_path, [])
    (root / parity_layout.frames_path("vault-intro") / "meta.json").unlink()
    problems = parity_pipeline.preflight(
        root, ["ctry", "intro"], build_required=False, locked=lambda _path: False
    )
    assert len(problems) == 1
    assert "intro is absent" in problems[0]
    assert "capture-ref" in problems[0]


def test_preflight_names_a_locked_release_binary(tmp_path: Path) -> None:
    root = reference_tree(tmp_path, [])
    problems = parity_pipeline.preflight(
        root, ["ctry"], build_required=True, locked=lambda _path: True
    )
    assert problems == ["release binary is in use; rerun with --no-build or wait"]
    assert (
        parity_pipeline.preflight(root, ["ctry"], build_required=False, locked=lambda _path: True)
        == []
    )


def test_preflight_names_a_missing_flm_archive_and_sidata(tmp_path: Path) -> None:
    root = reference_tree(tmp_path, [])
    vault = root / "corpus" / "stisldem" / "VAULT"
    (vault / "CTRY.FLM").unlink()
    (vault / "INTRO.ALL").unlink()
    (root / "corpus" / parity_pipeline.SIDATA).rmdir()
    problems = parity_pipeline.preflight(
        root, ["ctry", "intro"], build_required=False, locked=lambda _path: False
    )
    assert len(problems) == 3
    assert f"missing input {root / 'corpus' / parity_pipeline.SIDATA}" in problems[0]
    assert "no .FLM of vault-ctry" in problems[1]
    assert "no .ALL for" in problems[2]


def _intro_from_a_manifest(root: Path, monkeypatch: pytest.MonkeyPatch) -> list[str]:
    """Replaces INTRO's sibling .ALL with a matching manifest; returns the link calls made.

    The manifests are the checkout's, so *root* stands in for this checkout too.
    """
    monkeypatch.setattr(parity_pipeline, "REPO_ROOT", root)
    vault = root / "corpus" / "stisldem" / "VAULT"
    (vault / "INTRO.ALL").unlink()
    flm_sha256 = hashlib.sha256((vault / "INTRO.FLM").read_bytes()).hexdigest()
    manifest = root / parity_layout.manifest_path("vault-intro")
    manifest.parent.mkdir(parents=True)
    manifest.write_text(
        f'flm_sha256 = "{flm_sha256}"\ngame_root = "game"\nall_sha256 = "{"a" * 64}"\n',
        encoding="utf-8",
    )
    (root / "game").mkdir()
    calls: list[str] = []

    def ensure_binary() -> Path:
        calls.append("cargo")
        return link.binary_path()

    def build_archive(_manifest: Path, _game: Path, out: Path, *, cwd: Path) -> None:  # noqa: ARG001 - link.build_archive passes cwd by keyword
        calls.append("link")
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_bytes(b"LINKED")

    monkeypatch.setattr(link, "ensure_binary", ensure_binary)
    monkeypatch.setattr(link, "build_archive", build_archive)
    return calls


def test_preflight_checks_a_manifest_without_building_or_linking(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    root = reference_tree(tmp_path, [])
    calls = _intro_from_a_manifest(root, monkeypatch)
    problems = parity_pipeline.preflight(
        root, ["intro"], build_required=False, locked=lambda _path: False
    )
    assert problems == []
    assert calls == []


def test_render_film_links_a_manifest_without_running_cargo(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    root = reference_tree(tmp_path, [7, 9])
    calls = _intro_from_a_manifest(root, monkeypatch)
    fake = FakeRun()
    with parity_pipeline.reference_job(root, "intro") as job:
        parity_pipeline.render_film(job, tmp_path / "work" / "intro", run=fake)
    assert calls == ["link"]
    linked = root / parity_layout.linked_path("vault-intro", "INTRO.FLM")
    assert _after(fake.calls[0], "--all") == str(linked)


def test_preflight_names_the_missing_game_files(tmp_path: Path) -> None:
    problems = parity_pipeline.preflight(
        tmp_path / "nothing", ["ctry"], build_required=False, locked=lambda _path: False
    )
    assert len(problems) == 1
    assert problems[0].startswith("no game files")


def _matrix_work(
    sleep: bool = False,
) -> Callable[[parity_pipeline.FilmJob, str], parity_pipeline.FilmScore]:
    """A ``run_matrix`` work fake: a score whose render path names the variant and the film."""

    def work(job: parity_pipeline.FilmJob, variant: str) -> parity_pipeline.FilmScore:
        if sleep:
            # Uneven but repeatable delays, so pairs finish out of submission order.
            time.sleep(zlib.crc32(f"{variant}{job.name}".encode()) % 20 / 1000)
        where = Path(variant) / job.name
        return parity_pipeline.FilmScore(job.name, where, where, parity_pipeline.Score(0.5, 0.5))

    return work


def test_run_matrix_returns_results_in_input_order(tmp_path: Path) -> None:
    root = reference_tree(tmp_path, [7])
    out = parity_pipeline.run_matrix(
        ["ctry", "intro"], root, ["v0", "v1", "v2"], _matrix_work(sleep=True), jobs=4
    )
    assert [[cell.film for cell in row] for row in out] == [["ctry", "intro"]] * 3
    for index, row in enumerate(out):
        for cell in row:
            assert isinstance(cell, parity_pipeline.FilmScore)
            assert cell.render == Path(f"v{index}") / cell.film


def test_run_matrix_starts_the_heaviest_film_first(tmp_path: Path) -> None:
    root = reference_tree(tmp_path, [7])
    started: list[str] = []
    fine = _matrix_work()

    def work(job: parity_pipeline.FilmJob, variant: str) -> parity_pipeline.FilmScore:
        started.append(job.name)
        result: parity_pipeline.FilmScore = fine(job, variant)
        return result

    weights = {"ctry": 1, "intro": 5}
    out = parity_pipeline.run_matrix(
        ["ctry", "intro"], root, ["v0"], work, weight=lambda job: weights[job.name]
    )
    assert started == ["intro", "ctry"]
    assert [cell.film for cell in out[0]] == ["ctry", "intro"]


def test_run_matrix_jobs_one_and_four_agree(tmp_path: Path) -> None:
    root = reference_tree(tmp_path, [7])
    args = (["ctry", "intro"], root, ["v0", "v1", "v2"], _matrix_work())
    assert parity_pipeline.run_matrix(*args, jobs=1) == parity_pipeline.run_matrix(*args, jobs=4)


def test_run_matrix_isolates_a_failing_pair(tmp_path: Path) -> None:
    root = reference_tree(tmp_path, [7])
    fine = _matrix_work()

    def work(job: parity_pipeline.FilmJob, variant: str) -> parity_pipeline.FilmScore:
        if (job.name, variant) == ("intro", "v1"):
            raise RuntimeError("intro v1 exploded")
        result: parity_pipeline.FilmScore = fine(job, variant)
        return result

    out = parity_pipeline.run_matrix(["ctry", "intro"], root, ["v0", "v1", "v2"], work, jobs=4)
    failures = [
        (i, j)
        for i, row in enumerate(out)
        for j, cell in enumerate(row)
        if isinstance(cell, parity_pipeline.FilmFailure)
    ]
    assert failures == [(1, 1)]
    failure = out[1][1]
    assert isinstance(failure, parity_pipeline.FilmFailure)
    assert "exploded" in str(failure.error)


def test_run_matrix_propagates_key_error(tmp_path: Path) -> None:
    root = reference_tree(tmp_path, [7])

    def work(_job: parity_pipeline.FilmJob, _variant: str) -> parity_pipeline.FilmScore:
        raise KeyError("missing_key")

    with pytest.raises(KeyError, match="missing_key"):
        parity_pipeline.run_matrix(["ctry"], root, ["v0"], work, jobs=1)


def test_run_matrix_fails_a_film_without_a_reference_in_every_variant(tmp_path: Path) -> None:
    root = reference_tree(tmp_path, [7])
    called: list[str] = []
    fine = _matrix_work()

    def work(job: parity_pipeline.FilmJob, variant: str) -> parity_pipeline.FilmScore:
        called.append(job.name)
        result: parity_pipeline.FilmScore = fine(job, variant)
        return result

    out = parity_pipeline.run_matrix(["ctry", "nope"], root, ["v0", "v1"], work, jobs=2)
    assert all(isinstance(row[0], parity_pipeline.FilmScore) for row in out)
    assert all(isinstance(row[1], parity_pipeline.FilmFailure) for row in out)
    assert all(row[1].film == "nope" for row in out)
    assert "nope" not in called


def test_run_matrix_opens_each_reference_once(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    root = reference_tree(tmp_path, [7])
    opened: list[str] = []
    real = parity_pipeline.reference_job

    @contextlib.contextmanager
    def counting(root_: Path, name: str) -> Iterator[parity_pipeline.FilmJob]:
        opened.append(name)
        with real(root_, name) as job:
            yield job

    monkeypatch.setattr(parity_pipeline, "reference_job", counting)
    parity_pipeline.run_matrix(
        ["ctry", "intro"], root, ["v0", "v1", "v2", "v3"], _matrix_work(), jobs=3
    )
    assert sorted(opened) == ["ctry", "intro"]


def test_run_matrix_calls_on_variant_on_the_calling_thread(tmp_path: Path) -> None:
    root = reference_tree(tmp_path, [7])
    seen: list[tuple[int, int, int]] = []

    def on_variant(
        index: int, row: list[parity_pipeline.FilmScore | parity_pipeline.FilmFailure]
    ) -> None:
        seen.append((index, len(row), threading.get_ident()))

    parity_pipeline.run_matrix(
        ["ctry", "intro"],
        root,
        ["v0", "v1", "v2"],
        _matrix_work(sleep=True),
        jobs=4,
        on_variant=on_variant,
    )
    assert sorted(index for index, _, _ in seen) == [0, 1, 2]
    assert all(size == 2 for _, size, _ in seen)
    assert {ident for _, _, ident in seen} == {threading.get_ident()}


def test_run_matrix_cancels_pending_pairs_on_interrupt(tmp_path: Path) -> None:
    root = reference_tree(tmp_path, [7])
    ran: list[str] = []
    slow = _matrix_work()

    def work(job: parity_pipeline.FilmJob, variant: str) -> parity_pipeline.FilmScore:
        ran.append(variant)
        time.sleep(0.05)
        result: parity_pipeline.FilmScore = slow(job, variant)
        return result

    def interrupt(_index: int, _row: object) -> None:
        raise KeyboardInterrupt

    with pytest.raises(KeyboardInterrupt):
        parity_pipeline.run_matrix(
            ["ctry", "intro"],
            root,
            [f"v{i}" for i in range(6)],
            work,
            jobs=2,
            on_variant=interrupt,
        )
    assert len(ran) < 12


def _pin_archive(root: Path, film: str, pin: str, recorded: str) -> None:
    """Re-pin *film*'s capture so its meta.json records *recorded* and its row pins *pin*."""
    capture = root / parity_layout.frames_path(f"vault-{film}")
    meta = json.loads((capture / "meta.json").read_text(encoding="utf-8"))
    meta["all_sha256"] = recorded
    (capture / "meta.json").write_text(json.dumps(meta), encoding="utf-8")
    digest = references.capture_digest(capture)
    pointers = root / parity_layout.REFERENCES_FILE
    pointers.write_text(
        f'[{film}]\nfilm = "vault-{film}"\nsha256 = "{digest}"\nall_sha256 = "{pin}"\n'
        'makeone = "patch3"\nplayone = "patch3"\n',
        encoding="utf-8",
    )


def test_reference_job_refuses_a_capture_recorded_with_another_archive(tmp_path: Path) -> None:
    root = reference_tree(tmp_path, [7], films=("ctry",))
    _pin_archive(root, "ctry", "1" * 64, "2" * 64)
    with (
        pytest.raises(
            references.ReferenceCaptureError, match=r"1{64}, but its capture recorded 2{64}"
        ),
        parity_pipeline.reference_job(root, "ctry"),
    ):
        pass


def test_render_film_plays_the_pinned_archive(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    root = reference_tree(tmp_path, [7], films=("ctry",))
    monkeypatch.setenv(dataroot.DATA_ENV, str(root))
    dataroot.data_root.cache_clear()
    copy = root / "corpus" / "zz" / "VAULT"
    copy.mkdir(parents=True)
    (copy / "CTRY.FLM").write_bytes(b"ctry")
    (copy / "CTRY.ALL").write_bytes(b"pinned")
    pin = hashlib.sha256(b"pinned").hexdigest()
    _pin_archive(root, "ctry", pin, pin)
    fake = FakeRun()
    with parity_pipeline.reference_job(root, "ctry") as job:
        assert job.all_sha256 == pin
        parity_pipeline.render_film(job, tmp_path / "out", run=fake)
    assert Path(_after(fake.calls[0], "--all") or "") == copy / "CTRY.ALL"


@pytest.mark.parametrize("meta", ["{not json", "[]"])
def test_reference_job_reports_unreadable_capture_metadata(tmp_path: Path, meta: str) -> None:
    root = reference_tree(tmp_path, [7], films=("ctry",))
    _pin_archive(root, "ctry", "1" * 64, "1" * 64)
    capture = root / parity_layout.frames_path("vault-ctry")
    (capture / "meta.json").write_text(meta, encoding="utf-8")
    digest = references.capture_digest(capture)
    pointers = root / parity_layout.REFERENCES_FILE
    text = pointers.read_text(encoding="utf-8")
    pointers.write_text(re.sub(r'\nsha256 = "[0-9a-f]+"', f'\nsha256 = "{digest}"', text))
    with (
        pytest.raises(references.ReferenceCaptureError, match="metadata"),
        parity_pipeline.reference_job(root, "ctry"),
    ):
        pass


def test_score_film_passes_the_crates_tree_it_is_given(tmp_path: Path) -> None:
    root = reference_tree(tmp_path, [])
    render, report = tmp_path / "ours", tmp_path / "report"
    _write_render(render)
    fake = FakeRun()
    with parity_pipeline.reference_job(root, "ctry") as job:
        parity_pipeline.score_film(job, render, report, crates="f" * 40, run=fake)
    assert _after(fake.calls[0], "--crates") == "f" * 40


def test_score_film_passes_the_jobs_reference_pins(tmp_path: Path) -> None:
    root = reference_tree(tmp_path, [], films=("ctry",))
    render, report = tmp_path / "ours", tmp_path / "report"
    _write_render(render)
    plain = FakeRun()
    with parity_pipeline.reference_job(root, "ctry") as job:
        parity_pipeline.score_film(job, render, report, run=plain)
    assert _after(plain.calls[0], "--sha256") == references.read_reference(root, "ctry").sha256
    assert _after(plain.calls[0], "--all-sha256") is None, "a row without an archive pin adds none"
    archive = "c" * 64
    _pin_archive(root, "ctry", archive, archive)
    pinned = FakeRun()
    with parity_pipeline.reference_job(root, "ctry") as job:
        parity_pipeline.score_film(job, render, report, run=pinned)
    pin = references.read_reference(root, "ctry").sha256
    assert _after(pinned.calls[0], "--sha256") == pin
    assert _after(pinned.calls[0], "--all-sha256") == archive
