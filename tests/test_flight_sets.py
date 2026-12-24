"""The STUNT.EXE flight-test set variants and the files ``main`` writes."""

from __future__ import annotations

import json
import re
import subprocess
from pathlib import Path
from typing import cast

import flight_sets
lazy import pytest

from cargo_bins import cargo_test_binary
from stunt_reel import link

REPO = Path(__file__).resolve().parents[1]
NAMES = [
    "SEEK1",
    "SEEK2",
    "SEEK3",
    "SEEK4",
    "CLAMPU",
    "CLAMPD",
    "ATTFLAT",
    "ATTPIT",
    "ATTROL",
    "FOLPIT",
]


def test_variants_are_the_ten_named_sets_in_order() -> None:
    got = flight_sets.variants(3, 1)
    assert list(got) == NAMES
    assert all(re.fullmatch(r"[A-Z0-9]{1,8}", name) for name in got)


def test_every_variant_targets_the_subject_and_object() -> None:
    for specs in flight_sets.variants(3, 1).values():
        assert any(spec.startswith("3.method=") for spec in specs)
        assert "3.method_object=1" in specs


def test_seek_and_attach_extras() -> None:
    specs = flight_sets.variants(3, 1)
    assert "3.speed=0x7FFF" in specs["SEEK4"]
    assert "1.roll=0x2000" in specs["ATTROL"]


def _method_and_speed(path: Path) -> tuple[int, int]:
    """Slot 0's ``method`` and ``speed``, as ``stuntreel set dump`` prints them."""
    done = subprocess.run(  # noqa: S603 - argv built here: the release binary
        [str(link.ensure_binary()), "set", "dump", str(path)],
        capture_output=True,
        text=True,
        check=True,
    )
    props = cast("list[dict[str, int]]", json.loads(done.stdout)["props"])
    prop = next(prop for prop in props if prop["slot"] == 0)
    return prop["method"], prop["speed"]


def test_main_writes_every_variant_from_the_default_slots(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    binary = cargo_test_binary("stuntreel")
    monkeypatch.setattr(link, "ensure_binary", lambda: binary)
    out = tmp_path / "flight-sets"
    set_path = REPO / "tests/fixtures/synthetic_prop_gap.set"
    assert flight_sets.main(["--set", str(set_path), "--out", str(out)]) == 0

    assert {path.name for path in out.glob("*.SET")} == {f"{name}.SET" for name in NAMES}
    assert json.loads((out / "variants.json").read_text(encoding="utf-8")) == (
        flight_sets.variants(0, 1)
    )
    assert _method_and_speed(out / "SEEK2.SET") == (2, 0x800)
    assert _method_and_speed(out / "CLAMPU.SET") == (4, 0x2000)
