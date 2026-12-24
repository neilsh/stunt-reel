"""Offline tests for `python/scripts/batch_parity.py`: the four stage functions are replaced by fakes.

Nothing here launches dosbox-automation, MAKEONE or the stuntreel binary, and nothing reads the corpus: the
corpus is built in `tmp_path`, and the process runner fails the test if anything calls it.
"""

from __future__ import annotations

import json
import sys
import threading
import time
from collections.abc import Callable, Iterator
from pathlib import Path
from typing import Any

import pytest

SCRIPTS_DIR = Path(__file__).resolve().parent.parent / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import batch_parity  # noqa: E402

from render_helpers import pin_reference  # noqa: E402
from stunt_reel import batch_ledger, batch_stages, dataroot, parity_layout  # noqa: E402
from stunt_reel.batch_films import BatchFilm  # noqa: E402
from stunt_reel.batch_ledger import STAGES, Record  # noqa: E402
from stunt_reel.parity_pipeline import Run  # noqa: E402

TIMEOUTS = {"archive": 900.0, "capture": 900.0, "render": 600.0, "score": 600.0}
StageFunction = Callable[[BatchFilm, Path, Run, float], Record]


class FakeStages:
    """Stands in for the four stage functions; a (slug, stage) pair in ``failing`` answers with an error."""

    def __init__(self) -> None:
        self.failing: set[tuple[str, str]] = set()
        self.calls: list[tuple[str, str]] = []
        self.during: Callable[[str, str], None] | None = None
        self.builds = 0

    def build(self) -> None:
        self.builds += 1

    def factory(self, stage: str) -> StageFunction:
        def run_stage(film: BatchFilm, _root: Path, _run: Run, _timeout: float) -> Record:
            self.calls.append((film.slug, stage))
            if self.during is not None:
                self.during(film.slug, stage)
            failed = (film.slug, stage) in self.failing
            return Record(
                slug=film.slug,
                stage=stage,
                status="error" if failed else "ok",
                message="boom" if failed else "",
                seconds=0.0,
                at="2026-10-30T00:00:00+00:00",
            )

        return run_stage


def _install(monkeypatch: pytest.MonkeyPatch) -> FakeStages:
    fake = FakeStages()
    # main() would otherwise wait for the host's real disk to have 8 GB free before a render.
    monkeypatch.setattr(batch_parity, "_DEFAULT_MIN_FREE_GB", 0.0)
    monkeypatch.setattr(batch_parity, "build_release", fake.build)
    for stage in STAGES:
        monkeypatch.setattr(batch_stages, f"run_{stage}", fake.factory(stage))
    return fake


def _no_process(
    command: list[str], _env: dict[str, str] | None, _timeout: float | None
) -> tuple[int, str]:
    raise AssertionError(f"a stage started a process: {command}")


def _film(slug: str) -> BatchFilm:
    return BatchFilm(
        slug=slug,
        name=None,
        flm=Path(slug.upper() + ".FLM"),
        sha256="0" * 64,
        has_sibling_all=False,
    )


def _process(
    films: list[BatchFilm],
    root: Path,
    *,
    stages: tuple[str, ...] = STAGES,
    retry_errors: bool = False,
    limit: int | None = None,
    skip: frozenset[str] = frozenset(),
    force: frozenset[str] = frozenset(),
    **concurrency: Any,
) -> int:
    return batch_parity.process(
        films,
        root,
        root / "ledger.jsonl",
        _no_process,
        stages=stages,
        retry_errors=retry_errors,
        limit=limit,
        timeouts=TIMEOUTS,
        skip=skip,
        force=force,
        **concurrency,
    )


def test_a_second_run_repeats_nothing(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    fake = _install(monkeypatch)
    films = [_film("a-film")]
    assert _process(films, tmp_path) == 0
    assert len(fake.calls) == 4
    assert _process(films, tmp_path) == 0
    assert len(fake.calls) == 4
    assert len(batch_ledger.read(tmp_path / "ledger.jsonl")) == 4


def test_an_error_stops_that_film_but_not_the_next(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    fake = _install(monkeypatch)
    fake.failing.add(("a-film", "render"))
    errors = _process([_film("a-film"), _film("b-film")], tmp_path)
    assert errors == 1
    assert fake.calls == [
        ("a-film", "archive"),
        ("a-film", "capture"),
        ("a-film", "render"),
        ("b-film", "archive"),
        ("b-film", "capture"),
        ("b-film", "render"),
        ("b-film", "score"),
    ]
    latest = batch_ledger.latest(batch_ledger.read(tmp_path / "ledger.jsonl"), "a-film", "render")
    assert latest is not None
    assert latest.status == "error"
    assert latest.message == "boom"


def test_retry_errors_reruns_only_failed_stages(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    fake = _install(monkeypatch)
    films = [_film("a-film")]
    fake.failing.add(("a-film", "render"))
    assert _process(films, tmp_path) == 1
    first_run = len(fake.calls)

    fake.failing.clear()
    assert _process(films, tmp_path) == 0
    assert len(fake.calls) == first_run, "an error is not retried without --retry-errors"

    assert _process(films, tmp_path, retry_errors=True) == 0
    assert fake.calls[first_run:] == [("a-film", "render"), ("a-film", "score")]


def test_limit_takes_the_first_films(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    fake = _install(monkeypatch)
    _process([_film("a-film"), _film("b-film")], tmp_path, limit=1)
    assert {slug for slug, _ in fake.calls} == {"a-film"}
    assert len(fake.calls) == 4


def test_stages_flag_runs_just_those_stages(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    fake = _install(monkeypatch)
    _process([_film("a-film")], tmp_path, stages=("capture", "render"))
    assert fake.calls == [("a-film", "capture"), ("a-film", "render")]


def test_only_selects_slugs_and_unknown_slug_is_refused(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    fake = _install(monkeypatch)
    (tmp_path / "corpus" / "VAULT").mkdir(parents=True)
    (tmp_path / "corpus" / "VAULT" / "CTRY.FLM").write_bytes(b"ctry")
    (tmp_path / "corpus" / "MORGAN").mkdir(parents=True)
    (tmp_path / "corpus" / "MORGAN" / "INTRO.FLM").write_bytes(b"intro")
    monkeypatch.setattr(batch_parity, "run_command", _no_process)

    assert batch_parity.main(["--only", "vault-ctry", "--data-root", str(tmp_path)]) == 0
    assert {slug for slug, _ in fake.calls} == {"vault-ctry"}

    assert batch_parity.main(["--only", "nope", "--data-root", str(tmp_path)]) == 2
    assert "nope" in capsys.readouterr().err


def test_render_timeout_flag_reaches_render_and_score(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    _install(monkeypatch)
    (tmp_path / "corpus" / "VAULT").mkdir(parents=True)
    (tmp_path / "corpus" / "VAULT" / "CTRY.FLM").write_bytes(b"ctry")
    monkeypatch.setattr(batch_parity, "run_command", _no_process)
    seen: list[dict[str, float]] = []

    def record(*_args: Any, timeouts: dict[str, float], **_kwargs: Any) -> int:
        seen.append(timeouts)
        return 0

    monkeypatch.setattr(batch_parity, "process", record)
    args = ["--data-root", str(tmp_path), "--films", "vault-ctry"]
    assert batch_parity.main(args) == 0
    assert batch_parity.main([*args, "--render-timeout", "2400"]) == 0
    assert [(t["render"], t["score"]) for t in seen] == [(600.0, 600.0), (2400.0, 2400.0)]


def test_summary_prints_and_runs_no_stage(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    fake = _install(monkeypatch)
    ledger = tmp_path / parity_layout.batch_root() / "ledger.jsonl"
    batch_ledger.append(
        ledger,
        Record(
            slug="vault-ctry",
            stage="render",
            status="error",
            message="exit 1: no archive",
            seconds=1.0,
            at="2026-10-30T00:00:00+00:00",
        ),
    )
    assert batch_parity.main(["--summary", "--data-root", str(tmp_path)]) == 0
    out = capsys.readouterr().out
    assert "vault-ctry" in out
    assert "render" in out
    assert fake.calls == []


def test_contact_sheets_are_copied_after_a_successful_score(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    _install(monkeypatch)

    def score_writes_sheets(film: BatchFilm, root: Path, _run: Run, _timeout: float) -> Record:
        report = root / parity_layout.batch_film_dir(film.slug) / "report"
        report.mkdir(parents=True, exist_ok=True)
        (report / "contact_0001.png").write_bytes(b"png")
        (report / "report.json").write_text("{}", encoding="utf-8")
        return Record(slug=film.slug, stage="score", status="ok", message="", seconds=0.0, at="now")

    monkeypatch.setattr(batch_stages, "run_score", score_writes_sheets)
    _process([_film("a-film")], tmp_path)
    frames = tmp_path / parity_layout.batch_film_dir("a-film") / "frames"
    assert sorted(path.name for path in frames.iterdir()) == ["contact_0001.png"]


def test_the_render_is_kept_after_a_successful_score(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    _install(monkeypatch)
    render = tmp_path / parity_layout.batch_film_dir("a-film") / "render"
    render.mkdir(parents=True)
    (render / "frames.zst").write_bytes(b"x")
    _process([_film("a-film")], tmp_path)
    assert (render / "frames.zst").is_file()


def test_a_known_stall_is_recorded_skipped_and_stops_that_film(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    fake = _install(monkeypatch)
    films = [_film("amcrisis-ac"), _film("a-film")]
    assert _process(films, tmp_path, skip=frozenset({"amcrisis-ac"})) == 0
    assert fake.calls == [
        ("amcrisis-ac", "archive"),
        ("a-film", "archive"),
        ("a-film", "capture"),
        ("a-film", "render"),
        ("a-film", "score"),
    ]
    ledger = tmp_path / "ledger.jsonl"
    stalled = batch_ledger.latest(batch_ledger.read(ledger), "amcrisis-ac", "capture")
    assert stalled is not None
    assert (stalled.status, stalled.message) == ("skipped", "known capture stall")

    # A second run neither repeats the record nor runs the later stages.
    _process(films, tmp_path, skip=frozenset({"amcrisis-ac"}))
    assert len(fake.calls) == 5
    assert [r.stage for r in batch_ledger.read(ledger) if r.slug == "amcrisis-ac"] == [
        "archive",
        "capture",
    ]


@pytest.fixture
def tmp_data_root(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Iterator[Path]:
    """*tmp_path* as this process's data root for one test."""
    monkeypatch.setenv(dataroot.DATA_ENV, str(tmp_path))
    dataroot.data_root.cache_clear()
    yield tmp_path
    dataroot.data_root.cache_clear()


def test_a_pinned_capture_is_skipped_and_the_later_stages_use_it(
    tmp_data_root: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A reference film keeps its stored pin and renders and scores it instead of stopping (#1302)."""
    real_capture = batch_stages.run_capture
    fake = _install(monkeypatch)
    monkeypatch.setattr(batch_stages, "run_capture", real_capture)
    pin_reference(tmp_data_root, "ctry", [{"film_tick": 0}, {"film_tick": 10}])

    assert _process([_film("vault-ctry")], tmp_data_root) == 0

    assert fake.calls == [
        ("vault-ctry", "archive"),
        ("vault-ctry", "render"),
        ("vault-ctry", "score"),
    ]
    ledger = batch_ledger.read(tmp_data_root / "ledger.jsonl")
    capture = batch_ledger.latest(ledger, "vault-ctry", "capture")
    assert capture is not None
    assert (capture.stage, capture.status) == ("capture", "skipped")
    assert parity_layout.REFERENCES_FILE.as_posix() in capture.message
    for stage in ("render", "score"):
        stage_record = batch_ledger.latest(ledger, "vault-ctry", stage)
        assert stage_record is not None
        assert stage_record.status == "ok"

    # A resume takes the skipped record as done: the pinned capture is never recaptured.
    calls = list(fake.calls)
    assert _process([_film("vault-ctry")], tmp_data_root) == 0
    assert fake.calls == calls


def test_a_film_that_leaves_the_skip_list_captures_despite_its_skipped_record(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    fake = _install(monkeypatch)
    films = [_film("amcrisis-ac")]
    _process(films, tmp_path, stages=("capture",), skip=frozenset({"amcrisis-ac"}))
    assert fake.calls == []
    _process(films, tmp_path, stages=("capture", "render"))
    assert fake.calls == [("amcrisis-ac", "capture"), ("amcrisis-ac", "render")]


def _corpus(root: Path) -> None:
    for folder, stem in (("FLMONLY", "BIGMAN"), ("VAULT", "CTRY")):
        (root / "corpus" / folder).mkdir(parents=True)
        (root / "corpus" / folder / f"{stem}.FLM").write_bytes(stem.encode())


def test_main_skips_known_stalls_unless_only_or_retry_errors_name_them(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    fake = _install(monkeypatch)
    _corpus(tmp_path)
    monkeypatch.setattr(batch_parity, "run_command", _no_process)
    root = ["--data-root", str(tmp_path), "--stages", "capture"]

    assert batch_parity.main(root) == 0
    assert fake.calls == [("vault-ctry", "capture")]

    assert batch_parity.main([*root, "--only", "flmonly-bigman"]) == 0
    assert fake.calls[-1] == ("flmonly-bigman", "capture")

    (tmp_path / parity_layout.batch_root() / "ledger.jsonl").unlink()
    fake.calls.clear()
    assert batch_parity.main([*root, "--retry-errors"]) == 0
    assert {slug for slug, _ in fake.calls} == {"flmonly-bigman", "vault-ctry"}


def test_skip_flag_adds_slugs_to_the_default_list(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    fake = _install(monkeypatch)
    _corpus(tmp_path)
    monkeypatch.setattr(batch_parity, "run_command", _no_process)
    args = ["--data-root", str(tmp_path), "--stages", "capture", "--skip", "vault-ctry"]
    assert batch_parity.main(args) == 0
    assert fake.calls == []


def _slugs(count: int) -> list[str]:
    return [f"film-{index}" for index in range(count)]


def test_jobs_keep_each_films_stage_order_and_one_ledger_record_per_stage_run(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    fake = _install(monkeypatch)
    fake.during = lambda _slug, _stage: time.sleep(0.005)
    films = [_film(slug) for slug in _slugs(6)]
    assert _process(films, tmp_path, jobs=3) == 0
    for slug in _slugs(6):
        assert [stage for name, stage in fake.calls if name == slug] == list(STAGES)
    lines = (tmp_path / "ledger.jsonl").read_text(encoding="utf-8").splitlines()
    assert len(lines) == 6 * len(STAGES)
    assert all(json.loads(line)["status"] == "ok" for line in lines)

    assert _process(films, tmp_path, jobs=3) == 0
    assert len(fake.calls) == 6 * len(STAGES), "a second run repeats nothing"


def test_jobs_an_error_stops_only_its_own_film_and_errors_are_summed(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    fake = _install(monkeypatch)
    fake.failing.update({("film-1", "capture"), ("film-2", "archive")})
    films = [_film(slug) for slug in _slugs(4)]
    assert _process(films, tmp_path, jobs=4) == 2
    done = {slug: [stage for name, stage in fake.calls if name == slug] for slug in _slugs(4)}
    assert done["film-0"] == list(STAGES)
    assert done["film-1"] == ["archive", "capture"]
    assert done["film-2"] == ["archive"]
    assert done["film-3"] == list(STAGES)


def test_jobs_limit_and_stages_keep_their_meaning(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    fake = _install(monkeypatch)
    films = [_film(slug) for slug in _slugs(5)]
    _process(films, tmp_path, jobs=3, limit=2, stages=("capture", "render"))
    assert sorted(fake.calls) == sorted(
        [(slug, stage) for slug in ("film-0", "film-1") for stage in ("capture", "render")]
    )


def test_max_renders_caps_simultaneous_render_stages(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    fake = _install(monkeypatch)
    lock = threading.Lock()
    active = 0
    peak = 0

    def during(_slug: str, stage: str) -> None:
        nonlocal active, peak
        if stage != "render":
            return
        with lock:
            active += 1
            peak = max(peak, active)
        time.sleep(0.03)
        with lock:
            active -= 1

    fake.during = during
    films = [_film(slug) for slug in _slugs(6)]
    assert _process(films, tmp_path, jobs=6, max_renders=2) == 0
    assert 1 <= peak <= 2
    assert len(fake.calls) == 6 * len(STAGES)


def test_a_render_waits_for_free_disk_instead_of_recording_an_error(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    fake = _install(monkeypatch)
    gib = 1024**3
    free = iter([1 * gib, 2 * gib, 9 * gib])
    sleeps: list[float] = []
    errors = _process(
        [_film("a-film")],
        tmp_path,
        min_free_gb=8.0,
        free_bytes=lambda _path: next(free),
        sleep=sleeps.append,
    )
    assert errors == 0
    assert sleeps == [30.0, 30.0]
    assert ("a-film", "render") in fake.calls
    assert all(r.status == "ok" for r in batch_ledger.read(tmp_path / "ledger.jsonl"))


def test_force_reruns_the_stage_and_every_later_one_and_clears_its_output(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    fake = _install(monkeypatch)
    _process([_film("a-film")], tmp_path)
    render = tmp_path / parity_layout.batch_film_dir("a-film") / "render"
    render.mkdir(parents=True)
    (render / "render.json").write_text("{}", encoding="utf-8")
    fake.calls.clear()

    _process([_film("a-film")], tmp_path, force=frozenset({"render"}))

    assert fake.calls == [("a-film", "render"), ("a-film", "score")]
    assert not render.exists()


def test_force_names_only_known_stages(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    fake = _install(monkeypatch)
    _corpus(tmp_path)
    args = ["--data-root", str(tmp_path), "--force", "rendr"]
    assert batch_parity.main(args) == 2
    assert fake.calls == []


@pytest.mark.parametrize(
    ("flags", "builds"),
    [([], 1), (["--no-build"], 0), (["--stages", "capture"], 0)],
)
def test_a_run_that_renders_builds_the_binary_first(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, flags: list[str], builds: int
) -> None:
    fake = _install(monkeypatch)
    _corpus(tmp_path)
    monkeypatch.setattr(batch_parity, "run_command", _no_process)
    assert batch_parity.main(["--data-root", str(tmp_path), "--only", "vault-ctry", *flags]) == 0
    assert fake.builds == builds


def test_a_failed_build_runs_no_stage(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    fake = _install(monkeypatch)
    _corpus(tmp_path)

    def broken() -> None:
        raise RuntimeError("cargo exited 101: error")

    monkeypatch.setattr(batch_parity, "build_release", broken)
    assert batch_parity.main(["--data-root", str(tmp_path), "--only", "vault-ctry"]) == 1
    assert fake.calls == []


def test_progress_lines_are_also_written_to_a_utf8_log(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    fake = _install(monkeypatch)
    fake.failing.add(("a-film", "render"))
    _process([_film("a-film")], tmp_path)
    log = (tmp_path / "batch.log").read_text(encoding="utf-8").splitlines()
    assert log[-2:] == ["a-film capture ok", "a-film render error boom"]


def test_summary_with_only_prints_one_report_row_per_film(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    fake = _install(monkeypatch)
    report = tmp_path / parity_layout.batch_film_dir("a-film") / "report" / "report.json"
    report.parent.mkdir(parents=True)
    report.write_text(
        json.dumps(
            {
                "frames": 3,
                "scored_frames": 2,
                "mean_ssim_scored": 0.71234,
                "mean_iou_scored": 0.8,
                "mean_index_agreement_scored": 0.5,
                "per_frame": [{"film_tick": 4}, {"film_tick": 15}, {"film_tick": 26}],
            }
        ),
        encoding="utf-8",
    )
    args = ["--summary", "--only", "a-film,b-film", "--data-root", str(tmp_path)]
    assert batch_parity.main(args) == 0
    rows = capsys.readouterr().out.splitlines()
    assert rows[1:] == ["a-film  3  2  4-26  0.712  0.800  0.500", "b-film  no report"]
    assert fake.calls == []


def test_a_failed_forced_stage_marks_later_outcomes_stale(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    fake = _install(monkeypatch)
    _process([_film("a-film")], tmp_path)
    report = tmp_path / parity_layout.batch_film_dir("a-film") / "report"
    report.mkdir(parents=True)
    (report / "report.json").write_text("{}", encoding="utf-8")
    fake.failing.add(("a-film", "render"))
    _process([_film("a-film")], tmp_path, force=frozenset({"render"}))
    records = batch_ledger.read(tmp_path / "ledger.jsonl")
    score = batch_ledger.latest(records, "a-film", "score")
    assert score is not None
    assert (score.status, score.message) == ("error", "stale: forced render failed")
    assert not report.exists()  # the summary then shows "no report", not the old render's

    fake.failing.clear()
    fake.calls.clear()
    _process([_film("a-film")], tmp_path, retry_errors=True)
    assert fake.calls == [("a-film", "render"), ("a-film", "score")]


def test_summary_rows_show_a_dash_for_an_absent_mean(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    _install(monkeypatch)
    report = tmp_path / parity_layout.batch_film_dir("a-film") / "report" / "report.json"
    report.parent.mkdir(parents=True)
    report.write_text(
        json.dumps(
            {"frames": 2, "scored_frames": 0, "mean_ssim_scored": None, "mean_iou_scored": None}
        ),
        encoding="utf-8",
    )
    args = ["--summary", "--only", "a-film", "--data-root", str(tmp_path)]
    assert batch_parity.main(args) == 0
    assert capsys.readouterr().out.splitlines()[1] == "a-film  2  0  -  -  -  -"


def test_a_forced_stage_marks_later_stages_left_out_of_stages_stale(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    fake = _install(monkeypatch)
    _process([_film("a-film")], tmp_path)
    sheet = tmp_path / parity_layout.batch_film_dir("a-film") / "frames" / "contact_0001.png"
    sheet.parent.mkdir(parents=True, exist_ok=True)
    sheet.write_bytes(b"png")
    fake.calls.clear()

    _process([_film("a-film")], tmp_path, stages=("render",), force=frozenset({"render"}))

    assert fake.calls == [("a-film", "render")]
    score = batch_ledger.latest(batch_ledger.read(tmp_path / "ledger.jsonl"), "a-film", "score")
    assert score is not None
    assert (score.status, score.message) == ("error", "stale: render was forced")
    assert not sheet.exists()


def test_a_missing_corpus_is_refused_before_any_build(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    """No films because no corpus is not an empty survey: say so, and build nothing."""
    fake = _install(monkeypatch)
    assert batch_parity.main(["--data-root", str(tmp_path / "nothing")]) == 2
    assert "no game files" in capsys.readouterr().err
    assert fake.calls == []
