"""Tests for ``python/scripts/shard_stunt_gen.py`` (plan #2782 step 1)."""

lazy from pathlib import Path

import shard_stunt_gen
lazy import pytest

HEADER = "# The pack.\n\n# Orientation note.\n[pack]\nkeep_orientation = true\n"

ROW3 = '[[recipe]]\nid = 0x0003\nrecipe = "tree"\nseed = 3\nparams = { species = "round" }'
ROW1 = (
    '[[recipe]]\nid = 0x0001 # first tree\nrecipe = "tree"\nseed = 1\n'
    'params = { species = "round" }'
)
BIN2 = '[[recipe]]\nid = 0x0002\nrecipe = "bin"\nparams = { kind = "trash_can" }'
ROW4 = '[[recipe]]\nid = 0x0004\nrecipe = "tree"\nseed = 4\nparams = { species = "round" }'


def _old_file(tmp_path: Path, body: str) -> tuple[Path, Path]:
    packs = tmp_path / "data" / "open" / "packs"
    packs.mkdir(parents=True)
    old = packs / "stunt-gen.toml"
    old.write_text(body, encoding="utf-8")
    return packs, old


def _body(*rows: str) -> str:
    return HEADER + "\n" + "\n\n".join(rows) + "\n"


def test_a_first_run_writes_the_header_and_one_id_sorted_file_per_recipe(tmp_path: Path) -> None:
    packs, old = _old_file(tmp_path, _body(ROW3, ROW1, BIN2))

    assert shard_stunt_gen.main(["--root", str(tmp_path)]) == 0

    pack_dir = packs / "stunt-gen"
    assert (pack_dir / "pack.toml").read_text(encoding="utf-8") == HEADER
    assert (pack_dir / "tree.toml").read_text(encoding="utf-8") == (ROW1 + "\n\n" + ROW3 + "\n")
    assert (pack_dir / "bin.toml").read_text(encoding="utf-8") == BIN2 + "\n"
    assert not old.exists()


def test_a_comment_block_goes_to_the_recipe_most_rows_below_it_name(tmp_path: Path) -> None:
    body = HEADER + "\n# Tall things.\n" + ROW1 + "\n\n" + ROW3 + "\n\n" + BIN2 + "\n"
    packs, _ = _old_file(tmp_path, body)

    assert shard_stunt_gen.main(["--root", str(tmp_path)]) == 0

    tree = (packs / "stunt-gen" / "tree.toml").read_text(encoding="utf-8")
    assert tree.startswith("# Tall things.\n\n[[recipe]]")
    assert "# Tall things." not in (packs / "stunt-gen" / "bin.toml").read_text(encoding="utf-8")


def test_a_merge_run_adds_new_rows_and_skips_equal_ones(tmp_path: Path) -> None:
    packs, old = _old_file(tmp_path, _body(ROW3, ROW1, BIN2))
    assert shard_stunt_gen.main(["--root", str(tmp_path)]) == 0

    old.write_text(_body(ROW1, ROW3, ROW4, BIN2), encoding="utf-8")
    assert shard_stunt_gen.main(["--root", str(tmp_path)]) == 0

    tree = (packs / "stunt-gen" / "tree.toml").read_text(encoding="utf-8")
    for prop in ("0x0001", "0x0003", "0x0004"):
        assert tree.count(prop) == 1
    assert not old.exists()


def test_a_merge_run_counts_folder_rows_the_branch_does_not_have(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    packs, old = _old_file(tmp_path, _body(ROW1, BIN2))
    assert shard_stunt_gen.main(["--root", str(tmp_path)]) == 0
    capsys.readouterr()

    old.write_text(_body(ROW1), encoding="utf-8")
    assert shard_stunt_gen.main(["--root", str(tmp_path)]) == 0

    out = capsys.readouterr().out
    assert (
        "1 rows in the folder are not in the branch's file; "
        "delete any your branch retired by hand" in out
    )
    assert (packs / "stunt-gen" / "bin.toml").is_file()
    assert not old.exists()


def test_a_merge_run_refuses_a_changed_row_and_writes_nothing(tmp_path: Path) -> None:
    packs, old = _old_file(tmp_path, _body(ROW1, BIN2))
    assert shard_stunt_gen.main(["--root", str(tmp_path)]) == 0
    before = {p.name: p.read_bytes() for p in (packs / "stunt-gen").glob("*.toml")}

    changed = ROW1.replace("seed = 1", "seed = 9")
    old.write_text(_body(changed, BIN2), encoding="utf-8")
    assert shard_stunt_gen.main(["--root", str(tmp_path)]) == 1

    after = {p.name: p.read_bytes() for p in (packs / "stunt-gen").glob("*.toml")}
    assert after == before
    assert old.exists()


def test_an_id_twice_in_the_old_file_is_refused(tmp_path: Path) -> None:
    packs, old = _old_file(tmp_path, _body(ROW1, ROW1))

    assert shard_stunt_gen.main(["--root", str(tmp_path)]) == 1

    assert old.exists()
    assert not (packs / "stunt-gen").exists()


def test_no_old_file_is_nothing_to_do(tmp_path: Path) -> None:
    assert shard_stunt_gen.main(["--root", str(tmp_path)]) == 0
    assert not (tmp_path / "data").exists()
