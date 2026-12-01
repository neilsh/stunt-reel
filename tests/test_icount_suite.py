"""Offline tests for `python/scripts/icount_suite.py`: the verdict arithmetic, the report line and
a suite run with the counting stubbed. Nothing here starts Valgrind or reads the corpus."""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path

import pytest

SCRIPTS_DIR = Path(__file__).resolve().parent.parent / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import icount_suite  # noqa: E402

pytestmark = pytest.mark.windows

BASE = [1_000_000, 1_000_100, 1_000_050]


def test_a_change_inside_the_noise_is_inside_the_threshold() -> None:
    assert icount_suite.verdict(BASE, [1_000_080] * 3, 0.006) == "inside the threshold"


def test_a_large_drop_moved_down() -> None:
    assert icount_suite.verdict(BASE, [900_000] * 3, 0.006) == "moved down"


def test_a_large_rise_moved_up() -> None:
    assert icount_suite.verdict(BASE, [1_100_000] * 3, 0.006) == "moved up"


def test_the_measured_spread_floors_a_zero_range() -> None:
    same = [1_000_000] * 3
    assert icount_suite.verdict(same, [1_000_100] * 3, 0.026) == "inside the threshold"
    assert icount_suite.verdict(same, [1_001_000] * 3, 0.026) == "moved up"


def test_the_report_names_span_change_and_verdict() -> None:
    line = icount_suite.report(icount_suite.SPANS[0], {"base": BASE, "new": [900_000] * 3})
    assert line.startswith("LOCATION 3680..=3709: outside the allocator -100,050")
    assert line.endswith("moved down")


def test_run_refuses_without_builds(capsys: pytest.CaptureFixture[str]) -> None:
    args = icount_suite._parser().parse_args(["--out", "x"])
    assert icount_suite.run(args, Path()) == 2
    assert "--baseline" in capsys.readouterr().err


def test_run_counts_every_span_and_prints_a_line_each(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    def fake(argv: list[str], **kw: object) -> subprocess.CompletedProcess[str]:
        assert "cwd" not in kw, "relative paths resolve against the caller's directory"
        assert argv[:2] == [sys.executable, str(icount_suite.ICOUNT)]
        opt = {argv[i]: argv[i + 1] for i in range(2, len(argv) - 1, 2)}
        rows = ["span,variant,repeat,ir_total,ir_outside_allocator"]
        for variant, ir in (("base", 1_000_000), ("new", 900_000)):
            rows += [f"{opt['--span']},{variant},{i},{ir},{ir}" for i in range(3)]
        out = Path(opt["--out"]) / f"{opt['--name']}.csv"
        out.write_text("\n".join(rows) + "\n", encoding="utf-8")
        return subprocess.CompletedProcess(argv, 0)

    monkeypatch.setattr(subprocess, "run", fake)
    (tmp_path / "out").mkdir()
    args = icount_suite._parser().parse_args(
        ["--out", str(tmp_path / "out"), "--baseline", "a", "--new", "b"]
    )
    assert icount_suite.run(args, tmp_path) == 0
    lines = [x for x in capsys.readouterr().out.splitlines() if "outside the allocator" in x]
    assert len(lines) == len(icount_suite.SPANS)
    assert all(x.endswith("moved down") for x in lines)


def test_a_span_that_stopped_prints_a_stopped_line(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    monkeypatch.setattr(subprocess, "run", lambda argv, **_kw: subprocess.CompletedProcess(argv, 2))
    args = icount_suite._parser().parse_args(
        ["--out", str(tmp_path), "--baseline", "a", "--new", "b"]
    )
    assert icount_suite.run(args, tmp_path) == 2
    lines = [x for x in capsys.readouterr().out.splitlines() if "stopped" in x]
    assert len(lines) == len(icount_suite.SPANS)
