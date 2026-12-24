"""``mise run capture:pin -- swap``: a finished capture swapped in, the replaced one kept aside (#1389)."""

from __future__ import annotations

import sys
from pathlib import Path

import pytest

from stunt_reel import capture_store, parity_layout, references

SCRIPTS_DIR = Path(__file__).resolve().parent.parent / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import capture_swap  # noqa: E402

pytestmark = pytest.mark.windows


def _capture(directory: Path, text: str) -> Path:
    directory.mkdir(parents=True)
    (directory / "tick_0001.idx").write_text(text, encoding="utf-8")
    (directory / capture_store.META_FILE).write_text("{}", encoding="utf-8")
    return directory


def _kept_name(directory: Path) -> str:
    return f"pinned-{references.capture_digest(directory)[:8]}"


def test_the_replaced_capture_is_kept_aside_and_swapping_it_back_restores_it(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    store = tmp_path / "store"
    stored = _capture(store / parity_layout.frames_path("vault-ctry"), "pinned")
    old_digest = references.capture_digest(stored)
    run = _capture(tmp_path / "run", "candidate")
    run_before = references.capture_digest(run)

    assert capture_swap.main(["vault-ctry", str(run)], root=store) == 0

    target = store / parity_layout.frames_path("vault-ctry")
    kept = store / parity_layout.bench_path("vault-ctry") / f"pinned-{old_digest[:8]}"
    assert references.capture_digest(target) == run_before
    assert references.capture_digest(kept) == old_digest
    assert references.capture_digest(run) == run_before, "the run directory is left as it was"
    out = capsys.readouterr().out
    assert f"to swap it back: mise run capture:pin -- swap vault-ctry {kept}" in out

    # Swapping the kept capture back restores the old digest; the candidate is kept aside.
    assert capture_swap.main(["vault-ctry", str(kept)], root=store) == 0
    assert references.capture_digest(target) == old_digest
    candidate_kept = store / parity_layout.bench_path("vault-ctry") / _kept_name(run)
    assert references.capture_digest(candidate_kept) == run_before


def test_a_film_with_no_capture_keeps_nothing(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    store = tmp_path / "store"
    run = _capture(tmp_path / "run", "first")
    assert capture_swap.main(["vault-ctry", str(run)], root=store) == 0
    assert capture_store.current(store / parity_layout.frames_path("vault-ctry"))
    assert not (store / parity_layout.bench_path("vault-ctry")).exists()
    assert "none was kept aside" in capsys.readouterr().out


def test_an_incomplete_run_is_refused_and_the_store_is_untouched(tmp_path: Path) -> None:
    store = tmp_path / "store"
    stored = _capture(store / parity_layout.frames_path("vault-ctry"), "pinned")
    before = references.capture_digest(stored)
    run = tmp_path / "run"
    run.mkdir()
    (run / "tick_0001.idx").write_text("half", encoding="utf-8")
    with pytest.raises(SystemExit):
        capture_swap.main(["vault-ctry", str(run)], root=store)
    assert references.capture_digest(stored) == before


def test_a_run_inside_the_capture_store_is_refused(tmp_path: Path) -> None:
    store = tmp_path / "store"
    stored = _capture(store / parity_layout.frames_path("vault-ctry"), "pinned")
    before = references.capture_digest(stored)
    with pytest.raises(SystemExit):
        capture_swap.main(["vault-ctry", str(stored)], root=store)
    assert references.capture_digest(stored) == before
