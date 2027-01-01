"""Tests for python/scripts/test_rust.py, which splits the ``gpu`` test binary into shards."""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path

import pytest

SCRIPTS_DIR = Path(__file__).resolve().parent.parent / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import test_rust  # noqa: E402

pytestmark = pytest.mark.windows


def test_deal_puts_every_test_in_exactly_one_shard() -> None:
    names = [f"m{i % 4}::t{i}" for i in range(11)]
    hands = test_rust.deal(names, 3)
    assert len(hands) == 3
    assert sorted(name for hand in hands for name in hand) == sorted(names)
    assert max(map(len, hands)) - min(map(len, hands)) <= 1


def test_deal_drops_empty_shards() -> None:
    assert test_rust.deal(["a", "b"], 5) == [["a"], ["b"]]


def test_deal_spreads_a_module_across_shards() -> None:
    hands = test_rust.deal([f"modern::t{i}" for i in range(6)], 3)
    assert all(len(hand) == 2 for hand in hands)


def test_parse_list_keeps_tests_and_drops_benches_and_summary() -> None:
    output = "lines::a: test\nmodern::b: test\nx: benchmark\n\n2 tests, 1 benchmark\n"
    assert test_rust.parse_list(output) == ["lines::a", "modern::b"]


@pytest.mark.parametrize(("raw", "expected"), [("", 3), ("1", 1), ("0", 1), (" 4 ", 4)])
def test_shard_count(raw: str, expected: int) -> None:
    assert test_rust.shard_count({test_rust.SHARDS_ENV: raw}) == expected


@pytest.mark.parametrize(
    ("raw", "kib", "expected"), [("", 16_000_000, 1), ("", 64_000_000, 3), ("4", 16_000_000, 4)]
)
def test_shard_count_is_one_on_a_small_machine(
    tmp_path: Path, raw: str, kib: int, expected: int
) -> None:
    meminfo = tmp_path / "meminfo"
    meminfo.write_text(f"MemTotal:       {kib} kB\nMemFree: 1 kB\n", encoding="ascii")
    env = {test_rust.SHARDS_ENV: raw}
    default = test_rust.default_shards(meminfo, env={}, platform="linux")
    assert test_rust.shard_count(env, default) == expected


def test_default_shards_where_memory_cannot_be_read(tmp_path: Path) -> None:
    default = test_rust.default_shards(tmp_path / "none", env={}, platform="linux")
    assert default == test_rust.DEFAULT_SHARDS


@pytest.mark.parametrize(
    ("platform", "env", "expected"),
    [
        ("win32", {}, 1),
        ("win32", {"CI": ""}, 1),
        ("win32", {"CI": "false"}, 1),
        ("win32", {"CI": "0"}, 1),
        ("win32", {"CI": "true"}, 3),
        ("linux", {}, 3),
        ("darwin", {}, 3),
    ],
)
def test_default_shards_on_local_windows(
    tmp_path: Path, platform: str, env: dict[str, str], expected: int
) -> None:
    assert test_rust.default_shards(tmp_path / "none", env=env, platform=platform) == expected


@pytest.mark.parametrize(("raw", "shards"), [("", 1), ("2", 2)])
def test_main_shards_on_local_windows(
    monkeypatch: pytest.MonkeyPatch, raw: str, shards: int
) -> None:
    monkeypatch.setattr(sys, "platform", "win32")
    monkeypatch.delenv("CI", raising=False)
    monkeypatch.delenv(test_rust.PART_ENV, raising=False)
    monkeypatch.setenv(test_rust.SHARDS_ENV, raw)
    monkeypatch.delenv("GITHUB_STEP_SUMMARY", raising=False)
    monkeypatch.setattr(test_rust, "SHARDING_MIN_KIB", 0)  # memory never decides here
    monkeypatch.setattr(test_rust, "gpu_executable", lambda: Path("gpu"))
    gpu_runs: list[list[str]] = []

    def fake_run(argv: list[str], **_: object) -> subprocess.CompletedProcess[str]:
        if "--exact" in argv:
            gpu_runs.append(argv)
        listed = "a: test\nb: test\nc: test\n"
        return subprocess.CompletedProcess(argv, 0, stdout=listed)

    monkeypatch.setattr(subprocess, "run", fake_run)
    assert test_rust.main([]) == 0
    assert len(gpu_runs) == shards


def test_shard_count_refuses_a_non_number() -> None:
    with pytest.raises(SystemExit, match="whole number"):
        test_rust.shard_count({test_rust.SHARDS_ENV: "three"})


@pytest.mark.parametrize(
    ("raw", "expected"), [("", None), ("2/3", (2, 3)), (" 1/2 ", (1, 2)), ("0/3", (0, 3))]
)
def test_gpu_part(raw: str, expected: tuple[int, int] | None) -> None:
    assert test_rust.gpu_part({test_rust.PART_ENV: raw}) == expected


@pytest.mark.parametrize("raw", ["3", "-1/2", "3/2", "0/0", "a/b"])
def test_gpu_part_refuses_a_bad_value(raw: str) -> None:
    with pytest.raises(SystemExit):
        test_rust.gpu_part({test_rust.PART_ENV: raw})


@pytest.mark.parametrize(
    ("args", "expected"),
    [
        (["-p", "stunt-core"], ["cargo", "test", "--locked", "--all-features", "-p", "stunt-core"]),
        (
            ["--test", "gpu"],
            ["cargo", "test", "--locked", "--workspace", "--all-features", "--test", "gpu"],
        ),
    ],
)
def test_passthrough(args: list[str], expected: list[str]) -> None:
    assert test_rust.passthrough(args) == expected


def test_main_with_arguments_runs_one_cargo_test_and_returns_its_code(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    calls: list[list[str]] = []

    def fake_run(argv: list[str], **_: object) -> subprocess.CompletedProcess[str]:
        calls.append(argv)
        return subprocess.CompletedProcess(argv, 7)

    monkeypatch.setattr(subprocess, "run", fake_run)
    assert test_rust.main(["-p", "stunt-core"]) == 7
    assert calls == [test_rust.passthrough(["-p", "stunt-core"])]


def test_main_fails_when_the_gpu_binary_lists_no_tests(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr(test_rust, "gpu_executable", lambda: Path("gpu"))

    def fake_run(argv: list[str], **_: object) -> subprocess.CompletedProcess[str]:
        return subprocess.CompletedProcess(argv, 0, stdout="0 tests, 0 benchmarks\n")

    monkeypatch.setattr(subprocess, "run", fake_run)
    assert test_rust.main([]) == 1


@pytest.mark.parametrize(
    ("part", "built_gpu", "ran_workspace", "gpu_tests"),
    [
        ("", True, True, ["a", "b", "c", "d"]),
        ("0/2", False, True, []),
        ("2/2", True, False, ["b", "d"]),
    ],
)
def test_main_runs_what_the_gpu_part_names(
    monkeypatch: pytest.MonkeyPatch,
    part: str,
    built_gpu: bool,
    ran_workspace: bool,
    gpu_tests: list[str],
) -> None:
    monkeypatch.setenv(test_rust.PART_ENV, part)
    monkeypatch.setenv(test_rust.SHARDS_ENV, "1")
    monkeypatch.delenv("GITHUB_STEP_SUMMARY", raising=False)
    built: list[bool] = []

    def fake_executable() -> Path:
        built.append(True)
        return Path("gpu")

    monkeypatch.setattr(test_rust, "gpu_executable", fake_executable)
    listing = "".join(f"{name}: test\n" for name in "abcd")

    def fake_run(argv: list[str], **_: object) -> subprocess.CompletedProcess[str]:
        return subprocess.CompletedProcess(argv, 0, stdout=listing)

    monkeypatch.setattr(subprocess, "run", fake_run)
    ran: list[list[str]] = []

    def fake_job(argv: list[str], _cwd: object, _env: object) -> tuple[int, str, float, float]:
        ran.append(list(argv))
        return 0, "", 0.0, 0.0

    monkeypatch.setattr(test_rust, "_run", fake_job)
    assert test_rust.main([]) == 0
    assert bool(built) == built_gpu
    assert (test_rust.CARGO in ran) == ran_workspace
    assert [
        name for argv in ran if argv[:2] == ["gpu", "--exact"] for name in argv[2:]
    ] == gpu_tests
