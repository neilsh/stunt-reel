"""Directory and file packs under ``data/open/packs/``."""

from __future__ import annotations

lazy from pathlib import Path

import pytest

from stunt_reel import open_packs


def test_a_file_pack_is_its_one_file(tmp_path: Path) -> None:
    (tmp_path / "kenney.toml").write_text("[pack]\nx = 1\n\n[[asset]]\nid = 1\n", encoding="utf-8")

    assert open_packs.pack_files(tmp_path, "kenney") == [tmp_path / "kenney.toml"]
    assert open_packs.read_pack(tmp_path, "kenney") == {"pack": {"x": 1}, "asset": [{"id": 1}]}


def test_a_directory_pack_reads_pack_first_then_the_rest_sorted(tmp_path: Path) -> None:
    pack = tmp_path / "stunt-gen"
    pack.mkdir()
    (pack / "tree.toml").write_text('[[recipe]]\nid = 2\nrecipe = "tree"\n', encoding="utf-8")
    (pack / "pack.toml").write_text("[pack]\nkeep = true\n", encoding="utf-8")
    (pack / "bin.toml").write_text(
        '[[recipe]]\nid = 1\nrecipe = "bin"\n\n[[asset]]\nid = 3\n', encoding="utf-8"
    )

    assert open_packs.pack_files(tmp_path, "stunt-gen") == [
        pack / "pack.toml",
        pack / "bin.toml",
        pack / "tree.toml",
    ]
    assert open_packs.read_pack(tmp_path, "stunt-gen") == {
        "pack": {"keep": True},
        "asset": [{"id": 3}],
        "recipe": [{"id": 1, "recipe": "bin"}, {"id": 2, "recipe": "tree"}],
    }


def test_both_forms_raise_naming_both_paths(tmp_path: Path) -> None:
    (tmp_path / "stunt-gen.toml").write_text("", encoding="utf-8")
    pack = tmp_path / "stunt-gen"
    pack.mkdir()
    (pack / "pack.toml").write_text("", encoding="utf-8")

    with pytest.raises(ValueError, match="exists as both") as err:
        open_packs.pack_files(tmp_path, "stunt-gen")
    assert str(tmp_path / "stunt-gen.toml") in str(err.value)
    assert str(pack) in str(err.value)


def test_a_file_beside_header_less_shards_raises(tmp_path: Path) -> None:
    (tmp_path / "stunt-gen.toml").write_text("", encoding="utf-8")
    (tmp_path / "stunt-gen").mkdir()
    (tmp_path / "stunt-gen" / "tree.toml").write_text("", encoding="utf-8")

    with pytest.raises(ValueError, match="exists as both"):
        open_packs.pack_files(tmp_path, "stunt-gen")


def test_a_missing_pack_has_no_files(tmp_path: Path) -> None:
    assert open_packs.pack_files(tmp_path, "absent") == []
    assert open_packs.read_pack(tmp_path, "absent") == {}


def test_pack_names_lists_file_and_directory_packs_sorted(tmp_path: Path) -> None:
    (tmp_path / "kenney.toml").write_text("", encoding="utf-8")
    (tmp_path / "people.toml").write_text("", encoding="utf-8")
    pack = tmp_path / "stunt-gen"
    pack.mkdir()
    (pack / "pack.toml").write_text("", encoding="utf-8")
    (tmp_path / "stray").mkdir()

    assert open_packs.pack_names(tmp_path) == ["kenney", "people", "stunt-gen"]
    assert open_packs.pack_names(tmp_path / "absent") == []
