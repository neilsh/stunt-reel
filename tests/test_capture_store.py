"""A film's one capture of each kind: the complete-or-none read and the swap (ADR 0028)."""

from __future__ import annotations

import os
import shutil
import threading
import time
from typing import TYPE_CHECKING

import pytest

from stunt_reel import capture_store

pytestmark = pytest.mark.windows

if TYPE_CHECKING:
    from pathlib import Path


def _fill(directory: Path, text: str, *, complete: bool = True) -> Path:
    (directory / "frame.idx").write_text(text, encoding="utf-8")
    if complete:
        (directory / capture_store.META_FILE).write_text("{}", encoding="utf-8")
    return directory


def test_a_capture_without_meta_json_is_none(tmp_path: Path) -> None:
    directory = tmp_path / "frames"
    assert capture_store.current(directory) is None
    directory.mkdir()
    _fill(directory, "half", complete=False)
    assert capture_store.current(directory) is None
    _fill(directory, "whole")
    assert capture_store.current(directory) == directory


def test_publish_replaces_the_old_capture(tmp_path: Path) -> None:
    target = tmp_path / "captures" / "vault-ctry" / "frames"
    first = capture_store.publish(_fill(capture_store.stage(target), "one"), target)
    assert first == target
    capture_store.publish(_fill(capture_store.stage(target), "two"), target)
    assert (target / "frame.idx").read_text(encoding="utf-8") == "two"
    assert [p.name for p in target.parent.iterdir() if p.suffix != ".lock"] == ["frames"]


def test_two_stages_of_one_film_do_not_collide(tmp_path: Path) -> None:
    target = tmp_path / "frames"
    assert capture_store.stage(target) != capture_store.stage(target)


def test_an_incomplete_capture_is_never_published(tmp_path: Path) -> None:
    target = tmp_path / "frames"
    capture_store.publish(_fill(capture_store.stage(target), "good"), target)
    staged = _fill(capture_store.stage(target), "half", complete=False)
    with pytest.raises(ValueError, match="incomplete"):
        capture_store.publish(staged, target)
    assert (target / "frame.idx").read_text(encoding="utf-8") == "good"
    capture_store.discard(staged)
    assert not staged.exists()


def test_a_directory_that_is_not_a_capture_is_never_replaced(tmp_path: Path) -> None:
    """The numbered runs of the old layout are never replaced, and the error says what to keep."""
    target = tmp_path / "frames"
    (target / "004").mkdir(parents=True)
    _fill(target / "004", "pinned")
    with pytest.raises(ValueError, match=r"move the run a references\.toml pin names"):
        capture_store.check_replaceable(target)
    staged = _fill(capture_store.stage(target), "new")
    with pytest.raises(ValueError, match="no complete capture"):
        capture_store.publish(staged, target)
    assert (target / "004" / "frame.idx").read_text(encoding="utf-8") == "pinned"


def test_publish_waits_for_a_held_swap_lock_then_proceeds_once_released(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    target = tmp_path / "frames"
    monkeypatch.setattr(capture_store, "_SWAP_WAIT_SECONDS", 0.2)
    staged = _fill(capture_store.stage(target), "blocked")
    with (
        capture_store._swap_lock(target),
        pytest.raises(TimeoutError, match="held by another publish"),
    ):
        capture_store.publish(staged, target)
    capture_store.publish(_fill(capture_store.stage(target), "after"), target)
    assert (target / "frame.idx").read_text(encoding="utf-8") == "after"


def test_the_old_capture_is_removed_after_the_lock_is_released(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A slow removal of the old capture must not hold up another publisher's swap."""
    target = tmp_path / "frames"
    capture_store.publish(_fill(capture_store.stage(target), "one"), target)
    seen: list[bool] = []
    real_rmtree = shutil.rmtree

    def rmtree(path: Path, *, ignore_errors: bool = False) -> None:
        if path.name.startswith("frames.old-"):
            monkeypatch.setattr(capture_store, "_SWAP_WAIT_SECONDS", 0.0)
            with capture_store._swap_lock(target):
                seen.append(True)
        real_rmtree(path, ignore_errors=ignore_errors)

    monkeypatch.setattr("stunt_reel.capture_store.shutil.rmtree", rmtree)
    capture_store.publish(_fill(capture_store.stage(target), "two"), target)
    assert seen == [True]


def test_an_output_inside_the_store_is_refused(tmp_path: Path) -> None:
    store = tmp_path / "captures"
    with pytest.raises(ValueError, match="inside the capture store"):
        capture_store.check_outside(store / "vault-ctry" / "frames", store)
    capture_store.check_outside(tmp_path / "elsewhere", store)


def _names(parent: Path) -> list[str]:
    """The entries of *parent* apart from the swap lock, which may stay beside a capture."""
    return sorted(p.name for p in parent.iterdir() if p.suffix != ".lock")


def test_a_snapshot_keeps_the_capture_it_linked_across_a_swap(tmp_path: Path) -> None:
    target = tmp_path / "frames"
    capture_store.publish(_fill(capture_store.stage(target), "one"), target)
    with capture_store.snapshot(target) as held:
        capture_store.publish(_fill(capture_store.stage(target), "two"), target)
        assert (held / "frame.idx").read_text(encoding="utf-8") == "one"
        assert (target / "frame.idx").read_text(encoding="utf-8") == "two"
    assert _names(tmp_path) == ["frames"]


def test_there_is_no_snapshot_of_an_incomplete_capture(tmp_path: Path) -> None:
    target = tmp_path / "captures" / "frames"
    with pytest.raises(ValueError, match="no complete capture"), capture_store.snapshot(target):
        pass
    target.mkdir(parents=True)
    _fill(target, "half", complete=False)
    with pytest.raises(ValueError, match="no complete capture"), capture_store.snapshot(target):
        pass
    assert _names(target.parent) == ["frames"]


def test_a_publish_waits_while_a_snapshot_is_linked(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A swap cannot land between two links, so a snapshot never mixes two captures."""
    target = tmp_path / "frames"
    capture_store.publish(_fill(capture_store.stage(target), "one"), target)
    staged = _fill(capture_store.stage(target), "two")
    link = capture_store._link_tree
    writer = threading.Thread(target=capture_store.publish, args=(staged, target))

    def slow(source: Path, held: Path) -> None:
        writer.start()
        time.sleep(0.3)
        link(source, held)

    monkeypatch.setattr(capture_store, "_link_tree", slow)
    with capture_store.snapshot(target) as held:
        writer.join(timeout=10)
        assert (held / "frame.idx").read_text(encoding="utf-8") == "one"
        assert (target / "frame.idx").read_text(encoding="utf-8") == "two"
    assert _names(tmp_path) == ["frames"]


def test_a_file_system_without_hard_links_gets_a_copy(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    target = tmp_path / "frames"
    capture_store.publish(_fill(capture_store.stage(target), "one"), target)

    def refuse(_source: Path, _destination: Path) -> None:
        raise OSError("hard links are not supported")

    monkeypatch.setattr(os, "link", refuse)
    with capture_store.snapshot(target) as held:
        assert (held / "frame.idx").read_text(encoding="utf-8") == "one"


def test_a_snapshot_removes_the_leftovers_of_dead_readers(tmp_path: Path) -> None:
    target = tmp_path / "frames"
    capture_store.publish(_fill(capture_store.stage(target), "one"), target)
    dead, live = tmp_path / "frames.read-dead", tmp_path / "frames.read-live"
    old, writing = tmp_path / "frames.old-kept", tmp_path / "frames.partial-busy"
    for sibling in (dead, live, old, writing):
        sibling.mkdir()
    a_day_ago = time.time() - 2 * 86400
    os.utime(dead, (a_day_ago, a_day_ago))
    with capture_store.snapshot(target):
        pass
    assert _names(tmp_path) == ["frames", "frames.partial-busy", "frames.read-live"]


def test_publish_moves_the_replaced_capture_to_keep_as_instead_of_removing_it(
    tmp_path: Path,
) -> None:
    target = tmp_path / "captures" / "vault-ctry" / "frames"
    capture_store.publish(_fill(capture_store.stage(target), "one"), target)
    kept = tmp_path / "bench" / "vault-ctry" / "pinned"
    capture_store.publish(
        _fill(capture_store.stage(target), "two"), target, keep_as=lambda _old: kept
    )
    assert (target / "frame.idx").read_text(encoding="utf-8") == "two"
    assert (kept / "frame.idx").read_text(encoding="utf-8") == "one"
    assert not list(target.parent.glob("*.old-*"))


def test_publish_refuses_a_kept_name_that_exists_and_swaps_nothing(tmp_path: Path) -> None:
    target = tmp_path / "frames"
    capture_store.publish(_fill(capture_store.stage(target), "one"), target)
    kept = tmp_path / "kept"
    kept.mkdir()
    staged = _fill(capture_store.stage(target), "two")
    with pytest.raises(ValueError, match="already exists"):
        capture_store.publish(staged, target, keep_as=lambda _old: kept)
    assert (target / "frame.idx").read_text(encoding="utf-8") == "one"
    capture_store.discard(staged)
