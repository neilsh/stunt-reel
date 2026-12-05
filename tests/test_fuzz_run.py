"""mise run fuzz: the target list matches `fuzz/` and every seed is a committed fixture."""

from __future__ import annotations

import tomllib
from pathlib import Path

import fuzz_run

REPO_ROOT = Path(__file__).resolve().parent.parent


def test_seeds_name_every_fuzz_target() -> None:
    manifest = tomllib.loads((REPO_ROOT / "fuzz" / "Cargo.toml").read_text(encoding="utf-8"))
    bins = {b["name"] for b in manifest["bin"]}
    assert set(fuzz_run.SEEDS) == bins
    for name in bins:
        assert (REPO_ROOT / "fuzz" / "fuzz_targets" / f"{name}.rs").is_file()


def test_every_seed_is_a_fixture() -> None:
    for target, names in fuzz_run.SEEDS.items():
        for name in names:
            assert (REPO_ROOT / "tests" / "fixtures" / name).is_file(), (target, name)


def test_the_workspace_excludes_the_fuzz_crate() -> None:
    root = tomllib.loads((REPO_ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    assert "fuzz" in root["workspace"]["exclude"]


def test_fuzz_command_time_boxes_with_debug_assertions() -> None:
    cmd = fuzz_run.fuzz_command("set", Path("corpus"), 7)
    assert cmd[:4] == ["cargo", "+nightly", "fuzz", "run"]
    assert "--debug-assertions" in cmd
    assert "-max_total_time=7" in cmd


def test_unknown_target_exits_2() -> None:
    assert fuzz_run.main(["--targets", "nope"]) == 2
