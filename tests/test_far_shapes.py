"""Offline tests for ``far_shapes`` and its table (synthetic trees and the committed CSV)."""

from __future__ import annotations

import importlib.util
import struct
import sys
import tomllib
from pathlib import Path
from typing import Any
lazy from types import ModuleType

import pytest

SCRIPTS_DIR = Path(__file__).resolve().parent.parent / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import prop_sheet  # noqa: E402

from stunt_reel import far_shapes, open_packs, open_props, scene_tree  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
OPEN_DIR = ROOT / "data/open"
RULES_DIR = OPEN_DIR / "rules/far-twins"
CSV_PATH = OPEN_DIR / "far-shapes.csv"


def _segment(nodes: dict[int, list[int]], size: int = 0x200) -> bytes:
    """A tree segment with word lists placed at byte offsets."""
    buf = bytearray(size)
    for off, words in nodes.items():
        struct.pack_into(f"<{len(words)}H", buf, off, *(word & 0xFFFF for word in words))
    return bytes(buf)


def _pos(x: int, y: int, z: int, nxt: int) -> list[int]:
    return [0, x, y, z, nxt]


def _posxz(x: int, z: int, nxt: int) -> list[int]:
    return [22, x, z, nxt]


def _one(obj: int, nxt: int) -> list[int]:
    return [2, obj, 0, 0, nxt]


def _two(ptr: int, nxt: int) -> list[int]:
    return [4, ptr, nxt]


def _list(*children: int) -> list[int]:
    return [20, *children, 0]


def _leaf(obj: int) -> list[int]:
    return [10, obj]


def _gleaf(nxt: int) -> list[int]:
    return [14, nxt, 0, 0, 0, 0, 0, 0]


def _ground(child: int, nxt: int) -> list[int]:
    return [12, 0, 0, 0, 0, 0, child, nxt]


def _build_models(packs_dir: Path, open_dir: Path) -> dict[int, far_shapes.Model]:
    """The default pack order's model for every prop in ``open_dir``."""
    packs = prop_sheet.read_packs(packs_dir, prop_sheet.DEFAULT_PACKS)
    props = prop_sheet.read_props(open_dir)
    cells = prop_sheet.mapped_cells(packs, props)
    yaw = {
        int(row["id"]): int(row.get("yaw", 0))
        for _, row in open_props.read_rows(open_dir)
        if isinstance(row.get("id"), int)
    }
    recipes: dict[str, dict[int, dict[str, Any]]] = {}
    models: dict[int, far_shapes.Model] = {}
    for cell in cells:
        source = cell.source
        if source == "box":
            models[cell.prop_id] = far_shapes.Model("box", "box")
        elif source.startswith("generator:"):
            models[cell.prop_id] = far_shapes.Model(
                "legacy", source.removeprefix("generator:"), yaw=yaw.get(cell.prop_id, 0)
            )
        elif source.startswith("plane:"):
            models[cell.prop_id] = far_shapes.Model("legacy", source)
        elif cell.model.startswith("recipe:"):
            if source not in recipes:
                table = open_packs.read_pack(packs_dir, source)
                recipes[source] = {int(row["id"]): row for row in table.get("recipe", [])}
            row = recipes[source][cell.prop_id]
            raw_params = row.get("params")
            params = raw_params if isinstance(raw_params, dict) else {}
            kind = str(params.get("kind") or params.get("species") or "")
            seed = int(row.get("seed", cell.prop_id))
            models[cell.prop_id] = far_shapes.Model(
                "recipe", cell.model.removeprefix("recipe:"), kind=kind, seed=seed
            )
        else:
            models[cell.prop_id] = far_shapes.Model("asset", f"{source}:{cell.model}")
    return models


def _exempt(open_dir: Path) -> set[int]:
    skip = tomllib.loads((open_dir / "skip.toml").read_text(encoding="utf-8"))
    hills = tomllib.loads((open_dir / "hills.toml").read_text(encoding="utf-8"))
    ids = {int(shape_id) for shape_id in skip["ids"]}
    ids.update(int(hill["id"]) for hill in hills["hill"])
    return ids


def _rules_file(model: far_shapes.Model | None) -> str:
    """The ``far-twins/`` file that lists a mismatched far id drawing ``model``."""
    family = far_shapes.family(model) or "other"
    return f"{family.split(':')[0]}.toml"


def _load_script() -> ModuleType:
    spec = importlib.util.spec_from_file_location(
        "far_shapes_script", SCRIPTS_DIR / "far_shapes.py"
    )
    if spec is None or spec.loader is None:
        raise ImportError("far_shapes.py not found in python/scripts")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def test_stand_in_replacing_a_stand_in_is_a_chain() -> None:
    seg = _segment({0x00: _one(0x0100, 0x10), 0x10: _one(0x0101, 0x20), 0x20: _leaf(0x0102)})
    assert scene_tree.walk(seg).stand_in_nodes == [0x00, 0x10]
    assert far_shapes.stand_ins(seg) == [
        far_shapes.StandIn(0x0100, "one", (0x0101,), 1),
        far_shapes.StandIn(0x0101, "one", (0x0102,), 1),
    ]


def test_stand_ins_group_accumulates_offsets_over_branches() -> None:
    seg = _segment(
        {
            0x00: _one(0x0200, 0x10),
            0x10: _pos(1, 2, 3, 0x20),
            0x20: _two(0x30, 0x40),
            0x30: _leaf(0x0201),
            0x40: _list(0x50, 0x60),
            0x50: _leaf(0x0202),
            0x60: _leaf(0x0203),
        }
    )
    assert far_shapes.stand_ins(seg) == [
        far_shapes.StandIn(0x0200, "group", (0x0201, 0x0202, 0x0203), 1)
    ]


def test_stand_ins_copies_are_one_id_at_different_places() -> None:
    seg = _segment(
        {
            0x00: _one(0x0300, 0x10),
            0x10: _list(0x20, 0x30),
            0x20: _leaf(0x0301),
            0x30: _pos(10, 0, 0, 0x40),
            0x40: _leaf(0x0301),
        }
    )
    assert far_shapes.stand_ins(seg) == [far_shapes.StandIn(0x0300, "copies", (0x0301,), 1)]


def test_stand_ins_varies_when_two_nodes_have_different_finer_sets() -> None:
    seg = _segment(
        {
            0x00: _two(0x10, 0x30),
            0x10: _one(0x0400, 0x20),
            0x20: _leaf(0x0401),
            0x30: _one(0x0400, 0x40),
            0x40: _leaf(0x0402),
        }
    )
    assert far_shapes.stand_ins(seg) == [far_shapes.StandIn(0x0400, "varies", (0x0401, 0x0402), 1)]


def test_stand_ins_empty_next_is_none() -> None:
    seg = _segment({0x00: _one(0x0500, 0)})
    assert far_shapes.stand_ins(seg) == [far_shapes.StandIn(0x0500, "none", (), 1)]


def test_stand_ins_walks_a_shared_subtree_once_but_counts_each_placement() -> None:
    seg = _segment(
        {
            0x00: _list(0x10, 0x20),
            0x10: _pos(5, 0, 0, 0x30),
            0x20: _pos(-5, 0, 0, 0x30),
            0x30: _one(0x0600, 0x40),
            0x40: _leaf(0x0601),
        }
    )
    assert scene_tree.walk(seg).stand_in_nodes == [0x30]
    assert far_shapes.stand_ins(seg) == [far_shapes.StandIn(0x0600, "one", (0x0601,), 2)]


def test_finer_walk_handles_gleaf_posxz_ground_and_planes() -> None:
    seg = _segment(
        {
            0x00: _one(0x0700, 0x10),
            0x10: _gleaf(0x20),
            0x20: _posxz(2, 3, 0x30),
            0x30: _ground(0x40, 0x50),
            0x40: _leaf(0x0701),
            0x50: [6, 0x60, 0x70, 0],  # SP_XPLANE
            0x60: _leaf(0x0702),
            0x70: _leaf(0x0703),
        }
    )
    assert far_shapes.stand_ins(seg) == [
        far_shapes.StandIn(0x0700, "group", (0x0701, 0x0702, 0x0703), 1)
    ]


def test_stand_ins_rejects_an_unknown_node_type() -> None:
    seg = _segment({0x00: _one(0x0800, 0x10), 0x10: [7, 0]})
    with pytest.raises(ValueError, match="unknown node type"):
        far_shapes.stand_ins(seg)


def test_stand_ins_stops_a_cycle_at_the_step_bound(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(scene_tree, "PLACEMENT_STEPS", 20)
    seg = _segment({0x00: _one(0x0900, 0x10), 0x10: _pos(0, 0, 0, 0x10)})
    with pytest.raises(ValueError, match="did not end"):
        far_shapes.stand_ins(seg)


def test_script_a_bad_tree_exits_one(
    tmp_path: Path, capsys: pytest.CaptureFixture[str], monkeypatch: pytest.MonkeyPatch
) -> None:
    script = _load_script()
    image = bytearray(scene_tree.TREE_IMAGE_OFFSET + 4)
    struct.pack_into("<HH", image, scene_tree.TREE_IMAGE_OFFSET, 7, 0)

    def fake_unpack(_data: bytes) -> tuple[bytearray, dict[str, object]]:
        return image, {}

    monkeypatch.setattr(script.unlzexe, "unpack", fake_unpack)
    exe = tmp_path / "PLAYONE.EXE"
    exe.write_bytes(b"MZ")
    out = tmp_path / "out.csv"
    assert script.main(["--exe", str(exe), "--out", str(out)]) == 1
    assert "[far-shapes] unknown node type 7" in capsys.readouterr().err
    assert not out.exists()


def test_csv_round_trips_with_lf_and_hex_ids() -> None:
    rows = [
        far_shapes.StandIn(0x0500, "none", (), 1),
        far_shapes.StandIn(0x067A, "one", (0x0679,), 3),
        far_shapes.StandIn(0x06CE, "group", (0x06CD, 0x06D0), 5),
    ]
    text = far_shapes.to_csv(rows)
    assert text == (
        "far,relation,finer,placed\n"
        "0x0500,none,,1\n"
        "0x067A,one,0x0679,3\n"
        "0x06CE,group,0x06CD 0x06D0,5\n"
    )
    assert far_shapes.from_csv(text) == rows


@pytest.mark.parametrize(
    ("far", "near", "expected"),
    [
        (None, far_shapes.Model("recipe", "tree", "round"), "model"),
        (far_shapes.Model("recipe", "tree", "round"), None, "model"),
        (
            far_shapes.Model("recipe", "building", "house", 1),
            far_shapes.Model("recipe", "wall", "house", 1),
            "model",
        ),
        (
            far_shapes.Model("recipe", "building", "house", 1),
            far_shapes.Model("recipe", "building", "low_block", 1),
            "model",
        ),
        (
            far_shapes.Model("recipe", "building", "house", 1),
            far_shapes.Model("recipe", "building", "house", 2),
            "seed",
        ),
        (
            far_shapes.Model("recipe", "islet", "lighthouse", 1),
            far_shapes.Model("recipe", "islet", "lighthouse", 2),
            "seed",
        ),
        (
            far_shapes.Model("recipe", "tree", "round", 1),
            far_shapes.Model("recipe", "tree", "round", 2),
            None,
        ),
        (
            far_shapes.Model("legacy", "barn", yaw=0),
            far_shapes.Model("legacy", "barn", yaw=2),
            None,
        ),
        (
            far_shapes.Model("legacy", "barn", yaw=0),
            far_shapes.Model("legacy", "arch", yaw=0),
            "model",
        ),
        (
            far_shapes.Model("legacy", "barn", yaw=0),
            far_shapes.Model("recipe", "building", "house", 1),
            "model",
        ),
        (
            far_shapes.Model("asset", "picks:a.glb"),
            far_shapes.Model("asset", "picks:a.glb"),
            "model",
        ),
        (far_shapes.Model("box", "box"), far_shapes.Model("box", "box"), "model"),
    ],
)
def test_pair_mismatch_table_rows(
    far: far_shapes.Model | None, near: far_shapes.Model | None, expected: str | None
) -> None:
    assert far_shapes.pair_mismatch(far, near) == expected


def test_family_uses_recipe_names_and_legacy_prefixes() -> None:
    assert far_shapes.family(far_shapes.Model("recipe", "wall", "flat")) == "wall"
    assert far_shapes.family(far_shapes.Model("legacy", "vehicle:tank:olive")) == "vehicle"
    assert far_shapes.family(far_shapes.Model("legacy", "scenery:line:moss")) == "scenery:line"
    assert far_shapes.family(far_shapes.Model("legacy", "prop:bench")) == "prop:bench"
    assert far_shapes.family(far_shapes.Model("asset", "picks:a.glb")) is None
    assert far_shapes.family(far_shapes.Model("box", "box")) is None
    assert far_shapes.family(None) is None


def test_group_mismatch_exemptions_and_family_match() -> None:
    wall = far_shapes.Model("recipe", "wall", "flat")
    flat = far_shapes.Model("recipe", "flat", "ground")
    rail = far_shapes.Model("recipe", "rail", "bar")
    assert far_shapes.group_mismatch(None, [flat, rail]) is False
    assert far_shapes.group_mismatch(wall, []) is False
    assert far_shapes.group_mismatch(wall, [None, None]) is False
    assert far_shapes.group_mismatch(wall, [wall, rail]) is False
    assert far_shapes.group_mismatch(wall, [None, flat]) is True
    assert far_shapes.group_mismatch(wall, [flat, rail]) is True
    assert far_shapes.group_mismatch(far_shapes.Model("asset", "picks:a.glb"), [flat]) is True


def test_mismatches_use_the_message_formats_and_exempt_one_pairs() -> None:
    rows = [
        far_shapes.StandIn(0x0500, "none", (), 1),
        far_shapes.StandIn(0x067A, "one", (0x0679,), 1),
        far_shapes.StandIn(0x04F9, "one", (0x04F8,), 1),
        far_shapes.StandIn(0x06CE, "group", (0x06CD, 0x06D0), 1),
        far_shapes.StandIn(0x0700, "one", (0x0701,), 1),
    ]
    models = {
        0x067A: far_shapes.Model("legacy", "barn", yaw=0),
        0x0679: far_shapes.Model("recipe", "building", "house", 1657),
        0x04F9: far_shapes.Model("recipe", "islet", "lighthouse", 1273),
        0x04F8: far_shapes.Model("recipe", "islet", "lighthouse", 1272),
        0x06CE: far_shapes.Model("recipe", "wall", "flat"),
        0x06CD: far_shapes.Model("recipe", "flat", "ground"),
        0x06D0: far_shapes.Model("recipe", "rail", "bar"),
    }
    result = far_shapes.mismatches(rows, models, {0x0700})
    assert result == {
        0x04F9: "0x04F9: seed 1273, near 0x04F8 has seed 1272; give the far row the near row's seed",
        0x067A: "0x067A: far draws legacy barn (yaw 0), near 0x0679 draws recipe building "
        "kind=house seed=1657; copy the near row",
        0x06CE: "0x06CE: family wall matches none of its members: flat (0x06CD), rail (0x06D0)",
    }


def test_committed_mismatches_are_listed() -> None:
    models = _build_models(OPEN_DIR / "packs", OPEN_DIR)
    rows = far_shapes.from_csv(CSV_PATH.read_text(encoding="utf-8"))
    mismatches = far_shapes.mismatches(rows, models, _exempt(OPEN_DIR))

    listed: dict[int, str] = {}
    failure: list[str] = []
    for path in sorted(RULES_DIR.glob("*.toml")):
        rules = tomllib.loads(path.read_text(encoding="utf-8"))
        assert set(rules) <= {"todo", "waived"}, f"{path.name}: unknown table"
        for name, table in rules.items():
            written = [int(key, 16) for key in table]
            assert written == sorted(written), f"{path.name} [{name}] keys are not sorted ascending"
            for far in written:
                if far in listed:
                    failure.append(f"0x{far:04X}: in both {listed[far]} and {path.name}")
                listed[far] = path.name

    for far, message in mismatches.items():
        expected = _rules_file(models.get(far))
        if far not in listed:
            failure.append(f"{message} (or waive it in far-twins/{expected})")
        elif listed[far] != expected:
            failure.append(f"0x{far:04X}: listed in {listed[far]}, belongs in {expected}")
    failure += [
        f"0x{far:04X}: listed in {listed[far]} but now passes"
        for far in sorted(set(listed) - set(mismatches))
    ]
    assert not failure, "\n".join(failure)
