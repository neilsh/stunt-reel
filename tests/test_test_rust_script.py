"""Tests for python/scripts/test_rust.py, which splits the ``gpu`` test binary into shards."""

from __future__ import annotations

import sys
from pathlib import Path

import pytest

SCRIPTS_DIR = Path(__file__).resolve().parent.parent / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import test_rust  # noqa: E402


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


def test_shard_count_refuses_a_non_number() -> None:
    with pytest.raises(SystemExit, match="whole number"):
        test_rust.shard_count({test_rust.SHARDS_ENV: "three"})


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
