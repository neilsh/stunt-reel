"""``data/open/person_poses.toml`` rows name known rigs, props and palette colours, one per person."""

import hashlib
import importlib.util
import tomllib
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
OPEN = ROOT / "data" / "open"
POSED = ROOT / "assets" / "packs" / "quaternius" / "posed"
SPEC = tomllib.loads((OPEN / "person_poses.toml").read_text())
ROWS = SPEC["person"]
ANCHORS = {tuple(c) for c in tomllib.loads((OPEN / "palette.toml").read_text())["anchors"]}
PROPS = {
    "",
    "boom",
    "camera",
    "cap",
    "clapperboard",
    "clipboard",
    "hook",
    "radio_set",
    "sound_kit",
}
COLOURS = ("skin", "hair", "shirt", "trousers", "shoes", "cap")


def person_ids() -> set[int]:
    actors = tomllib.loads((OPEN / "props" / "actors.toml").read_text())["prop"]
    return {p["id"] for p in actors if p.get("generator", "").startswith("person:")}


def test_one_row_per_person_shape() -> None:
    ids = [row["id"] for row in ROWS]
    assert len(ids) == len(set(ids))
    assert set(ids) == person_ids()


def test_rows_name_known_rigs_props_and_palette_colours() -> None:
    for row in ROWS:
        assert row["rig"] in {"men", "women"}, hex(row["id"])
        assert row.get("prop", "") in PROPS, hex(row["id"])
        for key in COLOURS:
            if key in row:
                assert tuple(row[key]) in ANCHORS, (hex(row["id"]), key)
    for colour in SPEC["props"].values():
        assert tuple(colour) in ANCHORS


def test_every_row_has_its_baked_glb_and_hash() -> None:
    hashes = dict(
        line.split("\t")
        for line in (POSED.parent / "HASHES.tsv").read_text().splitlines()
        if line.startswith("posed/")
    )
    assert len(hashes) == len(ROWS)
    for row in ROWS:
        glb = POSED / f"{row['id']:04x}.glb"
        assert hashes[f"posed/{glb.name}"] == hashlib.sha256(glb.read_bytes()).hexdigest()


def load_bake_people() -> Any:
    spec = importlib.util.spec_from_file_location(
        "bake_people", ROOT / "python" / "scripts" / "bake_people.py"
    )
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def test_refresh_hashes_replaces_only_the_posed_lines(tmp_path: Path) -> None:
    (tmp_path / "posed").mkdir()
    (tmp_path / "posed" / "3b02.glb").write_bytes(b"x")
    hashes = tmp_path / "HASHES.tsv"
    hashes.write_text("A/b.glb\t00\nposed/old.glb\t11\n")
    load_bake_people().refresh_hashes(hashes, tmp_path)
    digest = hashlib.sha256(b"x").hexdigest()
    assert hashes.read_text() == f"A/b.glb\t00\nposed/3b02.glb\t{digest}\n"


def test_the_people_pack_maps_each_person_to_its_posed_glb_once() -> None:
    """Each person id has one people pack row naming its baked glb (#2125, #2491); no id is
    mapped twice."""
    rows = tomllib.loads((OPEN / "packs" / "people.toml").read_text())["asset"]
    ids = [row["id"] for row in rows if "id" in row]
    assert len(ids) == len(set(ids))
    for row in ROWS:
        assert row["id"] in ids, hex(row["id"])
        model = f"quaternius/posed/{row['id']:04x}.glb"
        assert [model] == next(r for r in rows if r.get("id") == row["id"])["models"]
