"""The capture run lifecycle, driven the way a person drives it: through the scripts' ``run``.

Every test starts a whole run (identity, build choice, staging, plan, swap, exit code) with a
:class:`~stunt_reel.tac.automation.MockAutomation` behind the ``launch`` seam and a temporary data
root (``staged_repo``), so no emulator starts and the corpus is never read.
"""

from __future__ import annotations

import dataclasses
import functools
import hashlib
import json
import re
import sys
import tomllib
from contextlib import contextmanager
from pathlib import Path
from typing import TYPE_CHECKING, Any

import pytest

from archive_helpers import archive_of, build_all
from pytest_helpers import build_avi
from stunt_reel import capture_run, capture_store, dataroot, parity_layout, references
from stunt_reel.all_archive import ArchiveMeta, publish_archive, stub_sound_samples
from stunt_reel.parity_artifacts import FilmId
from stunt_reel.tac import automation, makeone, plan, playone, staging
from stunt_reel.tac.emulator import EmulatorUnavailable, GuestTimeout, LaunchFailed
from tac_mock import FAKE_ALL, FakeFilm, StagedRepo, load_script, makeone_launcher

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator

FRAMES = "capture_playone_reference"
VIDEO = "capture_video"
VIDEO_LOG = {
    "cs": "x100",
    "log": "x101:7:0:5:0:0:3,102:7:1:5:1:256:4,103:8:2:6:2:0:4",
    "pal0": "x" + "00" * 768,
    "pal": "x",
    "end": "xhold",
    "done": True,
}


def _video_log(lua: str) -> dict[str, Any]:
    """:data:`VIDEO_LOG` with the work segment the script *lua* reads the bank word in."""
    segment = re.search(r"local WS = 0x([0-9A-F]{4})", lua)
    return {**VIDEO_LOG, "ws": f"x{int(segment.group(1), 16)}" if segment else "x0"}


pytestmark = [pytest.mark.windows, pytest.mark.usefixtures("rows")]


def _row(
    pointers: Path,
    *,
    playone_build: str = "patch3",
    makeone_build: str = "patch3",
    sha256: str | None = None,
) -> None:
    reason = 'reason = "x"\n' if "unpatched" in (playone_build, makeone_build) else ""
    pin = f'sha256 = "{sha256}"\n' if sha256 is not None else ""
    pointers.parent.mkdir(parents=True, exist_ok=True)
    pointers.write_text(
        f'[ctry]\nfilm = "vault-ctry"\nmakeone = "{makeone_build}"\n'
        f'playone = "{playone_build}"\n{reason}{pin}',
        encoding="utf-8",
    )


class Emulator:
    """A fake emulator behind the ``launch`` seam: what each launch staged, and what it answers."""

    def __init__(self, script: str, handler: Callable[[str], dict[str, Any]] | None = None) -> None:
        self.script = script
        self.handler = handler or (FakeFilm().handler if script == FRAMES else self._video)
        self.engines: list[bytes] = []
        #: The ``.ALL`` each launch staged.
        self.archives: list[bytes] = []
        self.confs: list[str] = []
        self.fail_first: list[BaseException] = []
        self.launches = 0

    def builds(self) -> list[bytes]:
        """The engines staged, in order, once each (a capture launches once per pass)."""
        return list(dict.fromkeys(self.engines))

    def _video(self, lua: str) -> dict[str, Any]:
        recording = Path(re.search(r"capture_dir = (.+)", self.confs[-1]).group(1))  # type: ignore[union-attr]
        recording.mkdir(exist_ok=True)
        frames = [bytes([n]) * 3 for n in range(3)]
        (recording / "capture-0001.avi").write_bytes(build_avi(frames, [b"s" * 5] * 3))
        return _video_log(lua)

    @contextmanager
    def launch(self, write_conf: Callable[[int], Path]) -> Iterator[automation.MockAutomation]:
        """The ``Launch`` a script's ``run`` takes: writes the stage's conf like a real launch."""
        self.launches += 1
        conf = write_conf(41234)
        self.confs.append(conf.read_text(encoding="utf-8"))
        self.engines.append((conf.parent / "mount" / "PLAYONE.EXE").read_bytes())
        self.archives.append((conf.parent / "mount" / "VAULT" / "CTRY.ALL").read_bytes())
        if self.fail_first:
            raise self.fail_first.pop(0)
        yield automation.MockAutomation(self.handler)


def _run(
    script: str,
    staged_repo: StagedRepo,
    monkeypatch: pytest.MonkeyPatch,
    emulator: Emulator,
    *extra: str,
    out: Path | None = None,
) -> int:
    module = load_script(script)
    argv = [f"{script}.py", "--film", str(staged_repo.film)]
    if out is not None:
        argv += ["--out", str(out)]
    monkeypatch.setattr(sys, "argv", [*argv, *extra])
    return int(module.run(module.parse_args(), launch=emulator.launch))


def _store(kind: str, slug: str = "vault-ctry") -> Path:
    paths = {"frames": parity_layout.frames_path, "video": parity_layout.video_path}
    return dataroot.data_root() / paths[kind](slug)


def _stage_is_empty() -> bool:
    stage_root = dataroot.data_root() / parity_layout.stage_root()
    return not stage_root.exists() or not any(stage_root.iterdir())


def _kind(script: str) -> str:
    return "frames" if script == FRAMES else "video"


BOTH = pytest.mark.parametrize("script", [FRAMES, VIDEO])


# ==============================================================================
# One run, both capture kinds
# ==============================================================================


@BOTH
def test_a_default_run_stages_patch3_and_replaces_the_films_capture(
    script: str, staged_repo: StagedRepo, monkeypatch: pytest.MonkeyPatch
) -> None:
    emulator = Emulator(script)
    store = _store(_kind(script))

    assert _run(script, staged_repo, monkeypatch, emulator) == 0
    assert _run(script, staged_repo, monkeypatch, emulator) == 0

    assert emulator.builds() == [b"patch3 PLAYONE.EXE"]
    assert capture_store.current(store) == store
    assert [p.name for p in store.parent.iterdir() if p.suffix != ".lock"] == [store.name]
    assert _stage_is_empty()


@BOTH
def test_a_run_records_when_and_by_whom_and_the_engine_it_ran(
    script: str, staged_repo: StagedRepo, monkeypatch: pytest.MonkeyPatch
) -> None:
    assert _run(script, staged_repo, monkeypatch, Emulator(script)) == 0

    meta = json.loads((_store(_kind(script)) / "meta.json").read_text(encoding="utf-8"))
    assert re.fullmatch(r"\d{4}-\d\d-\d\d", meta["captured_on"])
    assert meta["checkout"] == "stunt-reel"
    # The synthetic executable matches no build's hash; the fixture reads it as the unpatched one.
    assert (meta["playone_build"], meta["playone_sha256"]) == (
        playone.UNPATCHED.name,
        playone.UNPATCHED.sha256,
    )


@BOTH
@pytest.mark.parametrize(
    ("error", "code", "line"),
    [
        (EmulatorUnavailable("not installed"), 1, "not installed; run via mise run"),
        (automation.ScriptError("instruction limit exceeded"), 1, "instruction limit exceeded"),
        (plan.PlanDivergence("drifted"), 1, "drifted"),
        (TimeoutError("took too long"), 1, "took too long"),
        (RuntimeError("boom"), 1, "boom"),
        (OSError("disk"), 1, "disk"),
    ],
)
def test_the_stage_is_removed_on_every_failure_path(
    script: str,
    error: BaseException,
    code: int,
    line: str,
    staged_repo: StagedRepo,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    emulator = Emulator(script)
    emulator.fail_first = [error]
    # --game-root, so the single failure is not retried on the unpatched build.
    tree = dataroot.data_root() / "builds" / "patch3"

    assert _run(script, staged_repo, monkeypatch, emulator, "--game-root", str(tree)) == code

    assert line in capsys.readouterr().err
    assert emulator.launches == 1
    assert _stage_is_empty()
    assert not _store(_kind(script)).exists()


@BOTH
def test_a_refused_mount_fails_at_once_without_a_retry_or_a_launch(
    script: str,
    staged_repo: StagedRepo,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """A stage under a path the mount policy refuses is a one-line failure, not a hang (#753)."""
    monkeypatch.setattr(staging, "_REFUSED_MOUNT_BASES", (dataroot.data_root(),))
    emulator = Emulator(script)

    assert _run(script, staged_repo, monkeypatch, emulator) == 1

    err = capsys.readouterr().err
    assert "mount policy" in err
    assert "STUNT_DATA_ROOT" in err
    assert "retrying" not in err
    assert emulator.launches == 0
    assert _stage_is_empty()


@BOTH
def test_a_failed_run_keeps_the_old_capture_and_leaves_nothing_beside_it(
    script: str, staged_repo: StagedRepo, monkeypatch: pytest.MonkeyPatch
) -> None:
    assert _run(script, staged_repo, monkeypatch, Emulator(script)) == 0
    store = _store(_kind(script))
    before = (store / "meta.json").stat().st_mtime_ns
    failing = Emulator(script)
    failing.fail_first = [RuntimeError("boom")]
    tree = dataroot.data_root() / "builds" / "patch3"

    assert _run(script, staged_repo, monkeypatch, failing, "--game-root", str(tree)) == 1

    assert (store / "meta.json").stat().st_mtime_ns == before
    assert [p.name for p in store.parent.iterdir() if p.suffix != ".lock"] == [store.name]


def test_a_replaced_capture_fails_the_pin_of_the_one_it_replaced(
    staged_repo: StagedRepo, monkeypatch: pytest.MonkeyPatch, rows: Path
) -> None:
    """A pin of the old digest must refuse the new capture, naming the restore route (#1250)."""
    store = _store("frames")
    assert _run(FRAMES, staged_repo, monkeypatch, Emulator(FRAMES)) == 0
    pinned = references.capture_digest(store)
    root = dataroot.data_root()
    # Build checks read the checkout's rows; the pin guard and parity read the data root's copy.
    _row(rows, playone_build="unpatched", makeone_build="unpatched")
    with rows.open("a", encoding="utf-8") as handle:
        handle.write(f'sha256 = "{pinned}"\n')
    pointers = root / parity_layout.REFERENCES_FILE
    pointers.parent.mkdir(parents=True, exist_ok=True)
    pointers.write_text(rows.read_text(encoding="utf-8"), encoding="utf-8")
    with references.open_reference(root, "ctry") as held:
        assert references.capture_digest(held) == pinned

    replacement = Emulator(FRAMES, FakeFilm(moving_frames=300).handler)
    assert _run(FRAMES, staged_repo, monkeypatch, replacement, "--replace") == 0

    with (
        pytest.raises(references.ReferenceCaptureError, match="was replaced") as raised,
        references.open_reference(root, "ctry"),
    ):
        pass
    assert "--out" in str(raised.value)
    assert "captured_on" in str(raised.value)
    assert "checkout" in str(raised.value)
    assert "mise run capture:pin -- digest --dir" in str(raised.value)


def test_a_default_run_refuses_to_replace_the_pinned_capture(
    staged_repo: StagedRepo,
    monkeypatch: pytest.MonkeyPatch,
    rows: Path,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """The pinned reference is refused without --replace, which replaces it (#1250)."""
    assert _run(FRAMES, staged_repo, monkeypatch, Emulator(FRAMES)) == 0
    store = _store("frames")
    pinned = references.capture_digest(store)
    _row(rows, playone_build="unpatched", makeone_build="unpatched")
    with rows.open("a", encoding="utf-8") as handle:
        handle.write(f'sha256 = "{pinned}"\n')

    refused = Emulator(FRAMES)
    assert _run(FRAMES, staged_repo, monkeypatch, refused) == 2

    err = capsys.readouterr().err
    assert "--out <data root>/bench/vault-ctry/recapture" in err
    assert "--replace" in err
    assert refused.launches == 0
    assert references.capture_digest(store) == pinned
    assert _stage_is_empty()

    replaced = Emulator(FRAMES, FakeFilm(moving_frames=300).handler)
    assert _run(FRAMES, staged_repo, monkeypatch, replaced, "--replace") == 0
    assert references.capture_digest(store) != pinned


def test_a_store_digest_that_differs_from_the_pin_is_replaced_without_replace(
    staged_repo: StagedRepo,
    monkeypatch: pytest.MonkeyPatch,
    rows: Path,
) -> None:
    """A row pinning something else does not guard the capture that is stored (#1250)."""
    assert _run(FRAMES, staged_repo, monkeypatch, Emulator(FRAMES)) == 0
    store = _store("frames")
    held = references.capture_digest(store)
    _row(rows, playone_build="unpatched", makeone_build="unpatched", sha256="b" * 64)
    replacement = Emulator(FRAMES, FakeFilm(moving_frames=300).handler)

    assert _run(FRAMES, staged_repo, monkeypatch, replacement) == 0

    assert replacement.launches > 0
    assert references.capture_digest(store) != held


def test_out_writes_beside_the_pinned_capture_and_leaves_the_store_alone(
    staged_repo: StagedRepo,
    monkeypatch: pytest.MonkeyPatch,
    rows: Path,
    tmp_path: Path,
) -> None:
    """The refusal protects the store, so --out may capture while the store is pinned (#1250)."""
    assert _run(FRAMES, staged_repo, monkeypatch, Emulator(FRAMES)) == 0
    store = _store("frames")
    pinned = references.capture_digest(store)
    _row(rows, playone_build="unpatched", makeone_build="unpatched", sha256=pinned)
    out = tmp_path / "out"
    emulator = Emulator(FRAMES, FakeFilm(moving_frames=300).handler)

    assert _run(FRAMES, staged_repo, monkeypatch, emulator, out=out) == 0

    assert emulator.launches > 0
    assert (out / "meta.json").is_file()
    assert references.capture_digest(store) == pinned


def test_a_row_without_a_sha256_lets_a_default_run_replace_the_store(
    staged_repo: StagedRepo,
    monkeypatch: pytest.MonkeyPatch,
    rows: Path,
) -> None:
    """A row that names builds only pins no capture, so there is nothing to refuse (#1250)."""
    assert _run(FRAMES, staged_repo, monkeypatch, Emulator(FRAMES)) == 0
    store = _store("frames")
    held = references.capture_digest(store)
    _row(rows, playone_build="unpatched", makeone_build="unpatched")
    replacement = Emulator(FRAMES, FakeFilm(moving_frames=300).handler)

    assert _run(FRAMES, staged_repo, monkeypatch, replacement) == 0

    assert replacement.launches > 0
    assert references.capture_digest(store) != held


def test_replace_with_out_is_refused(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str], tmp_path: Path
) -> None:
    """--out replaces nothing, so asking it to replace too is a contradiction."""
    module = load_script(FRAMES)
    monkeypatch.setattr(sys, "argv", [f"{FRAMES}.py", "--replace", "--out", str(tmp_path / "out")])
    with pytest.raises(SystemExit) as stopped:
        module.parse_args()
    assert stopped.value.code == 2
    assert "--replace cannot be combined with --out" in capsys.readouterr().err


@pytest.mark.parametrize("pins_the_stored", [True, False])
def test_the_pin_guard_and_open_reference_read_the_data_roots_rows(
    pins_the_stored: bool,
    staged_repo: StagedRepo,
    monkeypatch: pytest.MonkeyPatch,
    rows: Path,
) -> None:
    """The data root's references.toml wins, so both agree on whether a run may replace (#1261)."""
    assert _run(FRAMES, staged_repo, monkeypatch, Emulator(FRAMES)) == 0
    data = dataroot.data_root()
    target = _store("frames")
    pinned = references.capture_digest(target)
    other = "b" * 64
    _row(
        rows,
        playone_build="unpatched",
        makeone_build="unpatched",
        sha256=other if pins_the_stored else pinned,
    )
    _row(
        data / parity_layout.REFERENCES_FILE,
        playone_build="unpatched",
        makeone_build="unpatched",
        sha256=pinned if pins_the_stored else other,
    )
    assert references.read_capture_pin(data, "vault-ctry") == (pinned if pins_the_stored else other)

    if pins_the_stored:
        with references.open_reference(data, "ctry") as held:
            assert references.capture_digest(held) == pinned
        refused = Emulator(FRAMES)
        assert _run(FRAMES, staged_repo, monkeypatch, refused) == 2
        assert refused.launches == 0
        assert references.capture_digest(target) == pinned
    else:
        with (
            pytest.raises(references.ReferenceCaptureError, match="has hash"),
            references.open_reference(data, "ctry"),
        ):
            pass
        replacement = Emulator(FRAMES, FakeFilm(moving_frames=300).handler)
        assert _run(FRAMES, staged_repo, monkeypatch, replacement) == 0
        assert replacement.launches > 0
        assert references.capture_digest(target) != pinned


@BOTH
def test_a_non_empty_out_is_never_written_over_and_the_store_is_untouched(
    script: str, staged_repo: StagedRepo, monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    out = tmp_path / "out"
    out.mkdir()
    (out / "meta.json").write_text("{}", encoding="utf-8")
    emulator = Emulator(script)

    assert _run(script, staged_repo, monkeypatch, emulator, out=out) == 2

    assert emulator.launches == 0
    assert (out / "meta.json").read_text(encoding="utf-8") == "{}"
    assert _stage_is_empty()


@BOTH
def test_out_writes_there_and_replaces_nothing(
    script: str, staged_repo: StagedRepo, monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    out = tmp_path / "out"

    assert _run(script, staged_repo, monkeypatch, Emulator(script), out=out) == 0

    assert (out / "meta.json").is_file()
    assert not _store(_kind(script)).exists()


@pytest.mark.parametrize("preexisting", [False, True])
def test_a_failed_explicit_out_is_discarded_and_can_be_retried(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, preexisting: bool
) -> None:
    """A failed run leaves no captured file and keeps a directory the user made before it."""
    out = tmp_path / "out"
    if preexisting:
        out.mkdir()
    job = capture_run.Job(
        tag="capture-video",
        task="capture-video",
        kind="video",
        film=tmp_path / "CTRY.FLM",
        out=out,
    )
    base = capture_run.Attempt(
        job=job,
        slug="vault-ctry",
        film_id=FilmId(),
        target=tmp_path / "store",
        out=out,
        provenance={},
    )
    monkeypatch.setattr(capture_run, "_run_play", lambda attempt, _film, _build, run: run(attempt))

    def fail(attempt: capture_run.Attempt) -> str:
        attempt.out.mkdir(parents=True, exist_ok=True)
        (attempt.out / "capture.avi").write_bytes(b"partial")
        raise RuntimeError("boom")

    with pytest.raises(RuntimeError, match="boom"):
        capture_run._attempt(base, base.job.film, "patch3", fail, base.target)
    assert out.exists() is preexisting
    if preexisting:
        assert not any(out.iterdir())
    assert not list(tmp_path.glob("out.partial-*"))

    def succeed(attempt: capture_run.Attempt) -> str:
        attempt.out.mkdir(parents=True, exist_ok=True)
        (attempt.out / "capture.avi").write_bytes(b"kept")
        (attempt.out / "meta.json").write_text("{}", encoding="utf-8")
        return f"wrote {attempt.out}"

    assert "wrote" in capture_run._attempt(base, base.job.film, "patch3", succeed, base.target)
    assert (out / "capture.avi").read_bytes() == b"kept"


@BOTH
def test_a_run_stubs_the_sound_samples_and_pins_the_archive_as_given(
    script: str, staged_repo: StagedRepo, monkeypatch: pytest.MonkeyPatch
) -> None:
    emulator = Emulator(script)

    assert _run(script, staged_repo, monkeypatch, emulator) == 0

    meta = json.loads((_store(_kind(script)) / "meta.json").read_text(encoding="utf-8"))
    assert meta["sound_samples"] == "stubbed"
    # A frame capture keeps the archive's hash at the top; a video's in its film record.
    pinned = meta["all_sha256"] if script == FRAMES else meta["film"]["all_sha256"]
    assert pinned == hashlib.sha256(FAKE_ALL).hexdigest()
    assert set(emulator.archives) == {stub_sound_samples(FAKE_ALL)}


@BOTH
def test_sound_samples_kept_stages_the_archive_as_is_and_says_so(
    script: str, staged_repo: StagedRepo, monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    emulator = Emulator(script)
    out = tmp_path / "out"

    assert _run(script, staged_repo, monkeypatch, emulator, "--sound-samples", "kept", out=out) == 0

    meta = json.loads((out / "meta.json").read_text(encoding="utf-8"))
    assert meta["sound_samples"] == "kept"
    assert set(emulator.archives) == {FAKE_ALL}


@BOTH
def test_a_malformed_archive_is_refused_and_leaves_no_stage(
    script: str,
    staged_repo: StagedRepo,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    staged_repo.film.with_suffix(".ALL").write_bytes(bytes(2))
    emulator = Emulator(script)

    assert _run(script, staged_repo, monkeypatch, emulator) == 2

    assert "declares no chunks" in capsys.readouterr().err
    assert emulator.launches == 0
    assert _stage_is_empty()


@BOTH
def test_an_out_inside_the_store_is_refused(
    script: str, staged_repo: StagedRepo, monkeypatch: pytest.MonkeyPatch
) -> None:
    inside = dataroot.data_root() / parity_layout.capture_root() / "somewhere"
    emulator = Emulator(script)

    assert _run(script, staged_repo, monkeypatch, emulator, out=inside) == 2
    assert emulator.launches == 0


@BOTH
def test_an_out_inside_the_video_store_is_refused(
    script: str, staged_repo: StagedRepo, monkeypatch: pytest.MonkeyPatch
) -> None:
    inside = dataroot.data_root() / parity_layout.video_root() / "somewhere"
    emulator = Emulator(script)

    assert _run(script, staged_repo, monkeypatch, emulator, out=inside) == 2
    assert emulator.launches == 0


def test_the_leftovers_of_a_run_that_died_are_cleared(tmp_path: Path) -> None:
    """Rasters without a meta.json are no capture: the same directory can be retried (ADR 0022)."""
    out = tmp_path / "out"
    (out / "frames").mkdir(parents=True)
    (out / "frames" / "tick_0001.idx").write_bytes(b"\x00")
    (out / "tick_0002.idx").write_bytes(b"\x00")
    (out / "palettes_0001.json").write_text("{}", encoding="utf-8")
    (out / "frames" / "notes.txt").write_text("mine", encoding="utf-8")
    assert capture_run.is_taken(out)  # a file that is not ours keeps the directory taken
    assert (out / "frames" / "notes.txt").read_text(encoding="utf-8") == "mine"
    assert not list((out / "frames").glob("tick_*"))
    (out / "frames" / "notes.txt").unlink()
    assert not capture_run.is_taken(out)
    assert list(out.iterdir()) == []
    (out / "tick_0001.idx").write_bytes(b"\x00")
    (out / "meta.json").write_text("{}", encoding="utf-8")
    assert capture_run.is_taken(out)
    assert (out / "tick_0001.idx").exists()


@BOTH
def test_name_overrides_the_slug_and_a_bad_one_is_refused(
    script: str, staged_repo: StagedRepo, monkeypatch: pytest.MonkeyPatch
) -> None:
    assert _run(script, staged_repo, monkeypatch, Emulator(script), "--name", "Bad Name") == 2
    assert not _store(_kind(script), "Bad Name").exists()


@BOTH
def test_a_film_with_no_archive_names_make_all_and_starts_nothing(
    script: str,
    staged_repo: StagedRepo,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    staged_repo.film.with_suffix(".ALL").unlink()
    emulator = Emulator(script)

    assert _run(script, staged_repo, monkeypatch, emulator) == 2

    assert "mise run film:archive -- make --film" in capsys.readouterr().err
    assert emulator.launches == 0


@BOTH
def test_a_missing_film_is_refused(
    script: str,
    staged_repo: StagedRepo,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    staged_repo.film.unlink()

    assert _run(script, staged_repo, monkeypatch, Emulator(script)) == 2
    assert "not found" in capsys.readouterr().err


def _stored_archive(staged_repo: StagedRepo, data: bytes, slug: str = "vault-ctry") -> None:
    """Remove the film's sibling archive and store *data* as the generated one for its hash."""
    staged_repo.film.with_suffix(".ALL").unlink()
    flm = staged_repo.film.read_bytes()
    meta = ArchiveMeta(
        film=staged_repo.film.name,
        flm_bytes=len(flm),
        flm_sha256=hashlib.sha256(flm).hexdigest(),
        all_bytes=len(data),
        all_sha256=hashlib.sha256(data).hexdigest(),
    )
    publish_archive(dataroot.data_root(), data, meta, slug=slug, film=staged_repo.film.name)


def test_a_capture_plays_the_stored_archive_and_records_its_hash(
    staged_repo: StagedRepo, monkeypatch: pytest.MonkeyPatch
) -> None:
    stored = build_all([b"stored"])
    _stored_archive(staged_repo, stored)
    played: list[bytes] = []
    emulator = Emulator(FRAMES)
    real = emulator.launch

    @contextmanager
    def launch(write_conf: Callable[[int], Path]) -> Iterator[automation.MockAutomation]:
        played.append((write_conf(1).parent / "mount" / "VAULT" / "CTRY.ALL").read_bytes())
        with real(write_conf) as runner:
            yield runner

    emulator.launch = launch  # type: ignore[method-assign]

    assert _run(FRAMES, staged_repo, monkeypatch, emulator) == 0

    assert set(played) == {stored}
    meta = json.loads((_store("frames") / "meta.json").read_text(encoding="utf-8"))
    assert meta["all_sha256"] == hashlib.sha256(stored).hexdigest()


def test_name_also_selects_where_the_stored_archive_is_looked_up(
    staged_repo: StagedRepo, monkeypatch: pytest.MonkeyPatch
) -> None:
    _stored_archive(staged_repo, build_all([b"named"]), slug="my-ctry")

    assert _run(FRAMES, staged_repo, monkeypatch, Emulator(FRAMES), "--name", "my-ctry") == 0
    assert (_store("frames", "my-ctry") / "meta.json").is_file()
    assert _run(FRAMES, staged_repo, monkeypatch, Emulator(FRAMES)) == 2


# ==============================================================================
# Build choice (ADR 0029)
# ==============================================================================


@BOTH
def test_the_films_row_chooses_the_build(
    script: str, staged_repo: StagedRepo, monkeypatch: pytest.MonkeyPatch, rows: Path
) -> None:
    _row(rows, playone_build="unpatched")
    emulator = Emulator(script)
    monkeypatch.setattr(references, "archive_makeone_build", lambda *_a: "patch3")

    assert _run(script, staged_repo, monkeypatch, emulator) == 0
    assert emulator.builds() == [b"unpatched PLAYONE.EXE"]


@BOTH
def test_a_game_root_that_the_row_does_not_name_is_refused_before_the_emulator(
    script: str,
    staged_repo: StagedRepo,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    rows: Path,
) -> None:
    """The row names patch3 and the engine reads as the unpatched build (the fixture's layout)."""
    _row(rows, playone_build="patch3")
    monkeypatch.setattr(references, "archive_makeone_build", lambda *_a: "patch3")
    emulator = Emulator(script)

    assert _run(script, staged_repo, monkeypatch, emulator) == 2

    err = capsys.readouterr().err
    assert "names patch3" in err
    # A capture that is not the reference gets the flags that skip the row.
    assert "--name" in err
    assert "--archive" in err
    assert emulator.launches == 0
    assert _stage_is_empty()


@BOTH
def test_an_archive_whose_build_cannot_be_determined_is_refused(
    script: str,
    staged_repo: StagedRepo,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    rows: Path,
) -> None:
    _row(rows, playone_build="unpatched")
    monkeypatch.setattr(references, "archive_makeone_build", lambda *_a: references.UNKNOWN_BUILD)
    emulator = Emulator(script)

    assert _run(script, staged_repo, monkeypatch, emulator) == 2

    assert "cannot be determined" in capsys.readouterr().err
    assert emulator.launches == 0


@BOTH
def test_a_missing_build_tree_names_the_task_that_makes_it(
    script: str,
    staged_repo: StagedRepo,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    (dataroot.data_root() / "builds" / "patch3" / "PLAYONE.EXE").unlink()

    assert _run(script, staged_repo, monkeypatch, Emulator(script)) == 2
    assert "mise run game-builds" in capsys.readouterr().err


@BOTH
def test_game_root_overrides_the_chosen_build(
    script: str, staged_repo: StagedRepo, monkeypatch: pytest.MonkeyPatch
) -> None:
    emulator = Emulator(script)
    tree = dataroot.data_root() / "builds" / "unpatched"

    assert _run(script, staged_repo, monkeypatch, emulator, "--game-root", str(tree)) == 0
    assert emulator.builds() == [b"unpatched PLAYONE.EXE"]


@BOTH
@pytest.mark.parametrize(
    ("error", "said"),
    [
        (automation.ScriptError("instruction limit exceeded"), "instruction limit exceeded"),
        (GuestTimeout("script still running after 120 s"), "still running"),
    ],
)
def test_a_stall_on_patch3_retries_on_unpatched_and_suggests_the_row(
    script: str,
    error: BaseException,
    said: str,
    staged_repo: StagedRepo,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    emulator = Emulator(script)
    emulator.fail_first = [error]

    assert _run(script, staged_repo, monkeypatch, emulator) == 0

    assert emulator.builds() == [b"patch3 PLAYONE.EXE", b"unpatched PLAYONE.EXE"]
    captured = capsys.readouterr()
    assert f"patch3 stalled ({error}); retrying on the unpatched build" in captured.err
    assert said in captured.err
    assert '[vault-ctry]\nfilm = "vault-ctry"\nplayone = "unpatched"\nreason = "' in captured.out
    assert "makeone" not in captured.out.split("[vault-ctry]")[1]
    assert capture_store.current(_store(_kind(script))) is not None
    assert _stage_is_empty()


@BOTH
def test_a_stall_on_both_builds_fails_and_stores_nothing(
    script: str, staged_repo: StagedRepo, monkeypatch: pytest.MonkeyPatch
) -> None:
    emulator = Emulator(script)
    emulator.fail_first = [
        automation.ScriptError("instruction limit exceeded"),
        automation.ScriptError("instruction limit exceeded"),
    ]

    assert _run(script, staged_repo, monkeypatch, emulator) == 1

    assert emulator.launches == 2
    assert not _store(_kind(script)).exists()
    assert _stage_is_empty()


@pytest.mark.parametrize(
    "why",
    [
        "row",
        "game-root",
        "out",
        "drift",
        "no-emulator",
        "plain-runtime",
        "disk",
        "broken-script",
        "launch-failed",
    ],
)
def test_the_fallback_is_only_for_a_stall_of_a_default_run_of_a_film_with_no_row(
    why: str, staged_repo: StagedRepo, monkeypatch: pytest.MonkeyPatch, rows: Path, tmp_path: Path
) -> None:
    emulator = Emulator(FRAMES)
    emulator.fail_first = [automation.ScriptError("instruction limit exceeded")]
    extra: list[str] = []
    out: Path | None = None
    if why == "row":
        _row(rows, playone_build="patch3")
        monkeypatch.setattr(references, "archive_makeone_build", lambda *_a: "patch3")
        monkeypatch.setattr(playone, "layout_for", lambda _exe: playone.PATCH3)
    elif why == "game-root":
        extra = ["--game-root", str(dataroot.data_root() / "builds" / "patch3")]
    elif why == "out":
        out = tmp_path / "out"
    elif why == "drift":
        emulator.fail_first = [plan.PlanDivergence("drifted")]
    elif why == "plain-runtime":
        emulator.fail_first = [RuntimeError("boom")]
    elif why == "launch-failed":
        emulator.fail_first = [LaunchFailed("dosbox-automation exited at launch 3 times in a row")]
    elif why == "disk":
        emulator.fail_first = [OSError("no space left")]
    elif why == "broken-script":
        emulator.fail_first = [automation.ScriptError("attempt to index a nil value")]
    else:
        emulator.fail_first = [EmulatorUnavailable("not installed")]

    assert _run(FRAMES, staged_repo, monkeypatch, emulator, *extra, out=out) == 1
    assert emulator.launches == 1


# ==============================================================================
# The video capture's own output
# ==============================================================================


def test_a_video_run_files_the_stripped_avi_and_a_meta_naming_the_film(
    staged_repo: StagedRepo, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    assert _run(VIDEO, staged_repo, monkeypatch, Emulator(VIDEO)) == 0

    store = _store("video")
    assert b"01wb" not in (store / "capture.avi").read_bytes()
    meta = json.loads((store / "meta.json").read_text(encoding="utf-8"))
    assert meta["film"]["name"] == "CTRY.FLM"
    assert meta["film"]["all_sha256"] == hashlib.sha256(FAKE_ALL).hexdigest()
    out = capsys.readouterr().out
    assert "[capture-video] recorded 3 frames (hold), film starts at frame 103" in out
    assert f"[capture-video] replaced the capture in {store}" in out


def test_a_video_run_with_a_recording_that_cannot_be_used_fails_cleanly(
    staged_repo: StagedRepo, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    emulator = Emulator(VIDEO, _video_log)  # no .avi is ever written

    tree = dataroot.data_root() / "builds" / "patch3"
    assert _run(VIDEO, staged_repo, monkeypatch, emulator, "--game-root", str(tree)) == 1

    assert "no .avi" in capsys.readouterr().err
    assert not _store("video").exists()
    assert _stage_is_empty()


# ==============================================================================
# Frame capture: the script keeps its progress lines and refusals
# ==============================================================================


def test_a_frame_run_reports_its_progress_and_what_it_stored(
    staged_repo: StagedRepo, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    assert _run(FRAMES, staged_repo, monkeypatch, Emulator(FRAMES)) == 0

    lines = capsys.readouterr().out.splitlines()
    assert any(line.startswith("[capture] pass 1") for line in lines)
    assert re.fullmatch(r"\[capture\] captured \d+ frames into .*\.partial-\w+", lines[-2])
    assert lines[-1] == f"[capture] replaced the capture in {_store('frames')}"


def test_a_frame_run_that_captures_no_frames_fails_and_replaces_nothing(
    staged_repo: StagedRepo,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    # The film's clock never runs, so no window finds a frame.
    emulator = Emulator(FRAMES, FakeFilm(tick_step=0).handler)
    tree = dataroot.data_root() / "builds" / "patch3"

    assert _run(FRAMES, staged_repo, monkeypatch, emulator, "--game-root", str(tree)) == 1

    assert capsys.readouterr().err.startswith("[capture] ")
    assert not _store("frames").exists()


def test_a_film_whose_clock_never_runs_stalls_on_both_builds(
    staged_repo: StagedRepo, monkeypatch: pytest.MonkeyPatch
) -> None:
    emulator = Emulator(FRAMES, FakeFilm(tick_step=0).handler)

    assert _run(FRAMES, staged_repo, monkeypatch, emulator) == 1

    assert emulator.builds() == [b"patch3 PLAYONE.EXE", b"unpatched PLAYONE.EXE"]
    assert not _store("frames").exists()
    assert _stage_is_empty()


_REAL_LAYOUT_FOR = playone.layout_for  # before staged_repo replaces it


def test_a_capture_after_the_fallback_records_the_build_that_ran(
    staged_repo: StagedRepo, monkeypatch: pytest.MonkeyPatch
) -> None:
    """Provenance names the unpatched engine the retry staged, not the patch3 one that stalled."""
    layouts = tuple(
        dataclasses.replace(
            playone.UNPATCHED,
            name=build,
            sha256=hashlib.sha256(f"{build} PLAYONE.EXE".encode()).hexdigest(),
        )
        for build in ("patch3", "unpatched")
    )
    monkeypatch.setattr(playone, "layout_for", _REAL_LAYOUT_FOR)
    monkeypatch.setattr(playone, "LAYOUTS", layouts)
    emulator = Emulator(FRAMES)
    emulator.fail_first = [automation.ScriptError("instruction limit exceeded")]

    assert _run(FRAMES, staged_repo, monkeypatch, emulator) == 0

    meta = json.loads((_store("frames") / "meta.json").read_text(encoding="utf-8"))
    assert (meta["playone_build"], meta["playone_sha256"]) == (layouts[1].name, layouts[1].sha256)


@BOTH
def test_a_failed_publish_after_a_good_capture_is_never_a_stall(
    script: str, staged_repo: StagedRepo, monkeypatch: pytest.MonkeyPatch
) -> None:
    def full_disk(*_args: object) -> Path:
        raise PermissionError("the old capture is locked")

    monkeypatch.setattr(capture_store, "publish", full_disk)
    emulator = Emulator(script)

    assert _run(script, staged_repo, monkeypatch, emulator) == 1

    assert emulator.builds() == [b"patch3 PLAYONE.EXE"]
    assert _stage_is_empty()


def test_the_suggested_row_is_valid_toml_whatever_the_reason_says() -> None:
    job = capture_run.Job(tag="t", task="t", kind="frames", film=Path("x"))
    row = capture_run._suggested_row("vault-ctry", job, 'C:\\data\\"quoted"')
    assert tomllib.loads(row)["vault-ctry"]["playone"] == "unpatched"


# ==============================================================================
# make-all
# ==============================================================================

ARCHIVE = build_all([b"one", b"two"])


@pytest.fixture
def _fast_makeone(monkeypatch: pytest.MonkeyPatch) -> None:
    """MAKEONE's real poll interval is 2 s per wait; the mock guest answers at once."""
    monkeypatch.setattr(makeone, "make_all", functools.partial(makeone.make_all, poll=0.0))


@pytest.mark.usefixtures("_fast_makeone")
def test_make_all_runs_the_chosen_builds_makeone_and_records_that_tree_in_the_manifest(
    staged_repo: StagedRepo, monkeypatch: pytest.MonkeyPatch
) -> None:
    launch, _state = makeone_launcher(text_after=1, archive=ARCHIVE)
    module = load_script("make_all")
    monkeypatch.setattr(sys, "argv", ["make_all.py", "--film", str(staged_repo.film)])
    seen: list[tuple[Any, ...]] = []
    monkeypatch.setattr(module, "extract_with_binary", lambda *call: seen.append(call))

    assert module.run(module.parse_args(), launch) == 0

    stored = capture_store.current(dataroot.data_root() / parity_layout.archive_path("vault-ctry"))
    assert stored is not None
    assert (stored / "CTRY.ALL").read_bytes() == ARCHIVE
    assert [call[2] for call in seen] == ["builds/patch3"]
    assert capture_store.current(stored) == stored


@pytest.mark.usefixtures("_fast_makeone")
def test_make_all_retries_a_makeone_that_wrote_no_archive_on_the_unpatched_build(
    staged_repo: StagedRepo,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    module = load_script("make_all")
    monkeypatch.setattr(module, "extract_with_binary", lambda *_call: None)
    monkeypatch.setattr(sys, "argv", ["make_all.py", "--film", str(staged_repo.film)])
    trees: list[str] = []
    good, _state = makeone_launcher(text_after=1, archive=ARCHIVE)
    bad, _bad_state = makeone_launcher(text_after=1, archive=None)

    def launch(staged: Any) -> Any:
        trees.append((staged.mount / "MAKEONE.EXE").read_bytes().decode())
        return (bad if len(trees) == 1 else good)(staged)

    assert module.run(module.parse_args(), launch) == 0

    assert trees == ["patch3 MAKEONE.EXE", "unpatched MAKEONE.EXE"]
    captured = capsys.readouterr()
    assert 'makeone = "unpatched"' in captured.out
    assert "playone" not in captured.out.split("[vault-ctry]")[1]


def test_a_capture_plays_the_archive_its_row_pins(
    staged_repo: StagedRepo, monkeypatch: pytest.MonkeyPatch, rows: Path
) -> None:
    pinned = build_all([b"pinned"])
    _stored_archive(staged_repo, pinned)
    staged_repo.film.with_suffix(".ALL").write_bytes(b"ALL")  # a sibling the pin passes over
    _row(rows, playone_build="unpatched")
    monkeypatch.setattr(references, "archive_makeone_build", lambda *_a: "patch3")
    with rows.open("a", encoding="utf-8") as handle:
        handle.write(f'all_sha256 = "{hashlib.sha256(pinned).hexdigest()}"\n')
    played: list[bytes] = []
    emulator = Emulator(FRAMES)
    real = emulator.launch

    @contextmanager
    def launch(write_conf: Callable[[int], Path]) -> Iterator[automation.MockAutomation]:
        played.append((write_conf(1).parent / "mount" / "VAULT" / "CTRY.ALL").read_bytes())
        with real(write_conf) as runner:
            yield runner

    emulator.launch = launch  # type: ignore[method-assign]

    assert _run(FRAMES, staged_repo, monkeypatch, emulator) == 0
    assert set(played) == {pinned}


# ==============================================================================
# Playing another archive (--archive)
# ==============================================================================


def test_archive_plays_the_given_file_and_names_it_in_meta(
    staged_repo: StagedRepo, monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    superset = archive_of([(0x0101, b"shape"), (0xC302, b"sample")])
    other = tmp_path / "SUPERSET.ALL"
    other.write_bytes(superset)
    out = tmp_path / "out"
    played: list[bytes] = []
    emulator = Emulator(FRAMES)
    real = emulator.launch

    @contextmanager
    def launch(write_conf: Callable[[int], Path]) -> Iterator[automation.MockAutomation]:
        played.append((write_conf(1).parent / "mount" / "VAULT" / "CTRY.ALL").read_bytes())
        with real(write_conf) as runner:
            yield runner

    emulator.launch = launch  # type: ignore[method-assign]

    assert _run(FRAMES, staged_repo, monkeypatch, emulator, "--archive", str(other), out=out) == 0

    assert set(played) == {stub_sound_samples(superset)}
    meta = json.loads((out / "meta.json").read_text(encoding="utf-8"))
    assert meta["all_sha256"] == hashlib.sha256(superset).hexdigest()
    assert not _store("frames").exists()


def test_archive_without_out_is_refused(
    staged_repo: StagedRepo, monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    superset = archive_of([(0x0101, b"shape"), (0xC302, b"sample")])
    other = tmp_path / "SUPERSET.ALL"
    other.write_bytes(superset)
    with pytest.raises(SystemExit) as exit_:
        _run(FRAMES, staged_repo, monkeypatch, Emulator(FRAMES), "--archive", str(other))
    assert exit_.value.code == 2


def test_a_missing_archive_is_refused_before_launch(
    staged_repo: StagedRepo, monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    emulator = Emulator(FRAMES)
    code = _run(
        FRAMES,
        staged_repo,
        monkeypatch,
        emulator,
        "--archive",
        str(tmp_path / "NONE.ALL"),
        out=tmp_path / "out",
    )
    assert code == 2
    assert emulator.launches == 0


def test_stream_needs_out(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    module = load_script(VIDEO)
    monkeypatch.setattr(sys, "argv", [f"{VIDEO}.py", "--stream"])
    with pytest.raises(SystemExit) as stopped:
        module.parse_args()
    assert stopped.value.code == 2
    assert "--stream needs --out" in capsys.readouterr().err


@pytest.mark.parametrize(
    ("flags", "message"),
    [
        (["--stream-segment", "700"], "--stream-segment needs --stream"),
        (["--stream", "--stream-segment", "99"], "at least 100"),
    ],
)
def test_stream_segment_is_validated(
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    tmp_path: Path,
    flags: list[str],
    message: str,
) -> None:
    module = load_script(VIDEO)
    out = ["--out", str(tmp_path / "out")] if "--stream" in flags else []
    monkeypatch.setattr(sys, "argv", [f"{VIDEO}.py", *out, *flags])
    with pytest.raises(SystemExit) as stopped:
        module.parse_args()
    assert stopped.value.code == 2
    assert message in capsys.readouterr().err


def test_stream_segment_is_read_with_stream_and_out(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    module = load_script(VIDEO)
    argv = [f"{VIDEO}.py", "--stream", "--out", str(tmp_path / "out"), "--stream-segment", "700"]
    monkeypatch.setattr(sys, "argv", argv)

    assert module.parse_args().stream_segment == 700


def test_a_refused_film_is_no_stall_but_a_makeone_timeout_is() -> None:
    """A refusal fails on every build, so the unpatched fallback would only repeat it."""
    assert not capture_run._is_stall(makeone.FilmRefused("A.FLM: no end marker"))
    assert capture_run._is_stall(makeone.MakeOneTimeout("no return to DOS"))
