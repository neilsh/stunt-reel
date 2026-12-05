"""Offline tests for the Blender `.SET` conversion helpers (no bpy needed)."""

from __future__ import annotations

import math
import random
import shutil
import struct
import subprocess
import sys
from pathlib import Path
from typing import Any

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools" / "blender-set"))

from stunt_set import convert  # type: ignore[import-not-found]

_HEADER = {
    "stunt_name": "TEST",
    "recording_mode": 0,
    "first_take_bonus": 0,
    "crash_penalty": 0,
    "vehicle_flags": 0,
    "time_of_day": 0,
    "initial_view_mode": 0,
    "default_camera": 0,
    "weapon_type": 0,
    "max_takes": 0,
    "take_penalty": 0,
}


def _prop(**overrides: object) -> dict[str, Any]:
    """A complete prop JSON object, with *overrides* applied."""
    prop: dict[str, Any] = {
        "slot": 0,
        "position_x": 0,
        "position_y": 0,
        "position_z": 0,
        "behavior_flags": 0,
        "placement_flags": 0,
        "display_flags": 0,
        "object_model_id": 0,
        "roll": 0,
        "pitch": 0,
        "yaw": 0,
        "watch_object": -1,
        "method_object": -1,
        "speed": 0,
        "zoom": 0,
        "method": 0,
        "acceleration": 0,
        "hidden": False,
        "watch": False,
        "autozoom": False,
        "collision": False,
        "explode": False,
        "shadow": False,
        "placed": False,
        "locked": False,
    }
    prop.update(overrides)
    return prop


def _base_doc() -> dict[str, Any]:
    """A dump document with two props and a full header."""
    return {
        "format": "stuntreel-set/1",
        "header": dict(_HEADER),
        "events": [],
        "props": [
            _prop(slot=0, position_x=65536, position_y=-131072, position_z=6553600),
            _prop(slot=3, position_x=-65536, yaw=0x2000),
        ],
    }


def _signed(word: int) -> int:
    """*word* as a signed 16-bit integer."""
    word &= 0xFFFF
    return word - 0x10000 if word >= 0x8000 else word


def test_bam_round_trip_drops_the_low_bits_and_stays_in_the_bam_grid() -> None:
    words = [
        *range(0, 0x10000, 16),
        0,
        16,
        0x7FF0,
        0x8000,
        0xFFF0,
        -1,
        -16,
        -0x2000,
        -32768,
    ]
    for word in words:
        assert convert.radians_to_bam(convert.bam_to_radians(word)) == _signed(word & 0xFFF0)


@pytest.mark.parametrize(
    "position",
    [
        (0, 0, 0),
        (-1, 0, 0),
        (65536, -131072, 6553600),
        (-6553600 * 5, 3276800, -65536),
    ],
)
def test_position_round_trip_is_exact_for_integer_inputs(position: tuple[int, int, int]) -> None:
    prop = _prop(position_x=position[0], position_y=position[1], position_z=position[2])
    location, matrix = convert.prop_to_blender(prop)
    fields = convert.blender_to_prop_fields(location, matrix)
    actual = (fields["position_x"], fields["position_y"], fields["position_z"])
    assert actual == position


@pytest.mark.parametrize(
    ("roll", "pitch", "yaw"),
    [
        (0x1230, 0x0450, -0x2000),
        (0x3000, 0x1000, 0x2000),
        (-0x2340, -0x0450, 0x1230),
    ],
)
def test_rotation_round_trip_returns_the_same_bams(roll: int, pitch: int, yaw: int) -> None:
    prop = _prop(roll=roll, pitch=pitch, yaw=yaw)
    location, matrix = convert.prop_to_blender(prop)
    fields = convert.blender_to_prop_fields(location, matrix)
    assert (fields["roll"], fields["pitch"], fields["yaw"]) == (roll, pitch, yaw)


@pytest.mark.parametrize("pitch", [0x4000, -0x4000])
def test_rotation_at_gimbal_lock_sets_roll_to_zero_and_keeps_the_matrix(pitch: int) -> None:
    prop = _prop(roll=0x1230, pitch=pitch, yaw=0x2000)
    location, matrix = convert.prop_to_blender(prop)
    fields = convert.blender_to_prop_fields(location, matrix)
    assert fields["roll"] == 0
    assert fields["pitch"] == pitch
    rebuilt, rebuilt_matrix = convert.prop_to_blender(_prop(**fields))
    assert rebuilt == pytest.approx(location)
    for actual_row, expected_row in zip(rebuilt_matrix, matrix, strict=True):
        assert actual_row == pytest.approx(expected_row)


def test_known_node_yaw_is_a_gltf_rotation_about_y() -> None:
    _, rotation = convert.prop_to_gltf(_prop(yaw=0x4000))
    half_pi = math.pi / 2.0
    expected = [
        [math.cos(half_pi), 0.0, math.sin(half_pi)],
        [0.0, 1.0, 0.0],
        [-math.sin(half_pi), 0.0, math.cos(half_pi)],
    ]
    for actual_row, expected_row in zip(rotation, expected, strict=True):
        assert actual_row == pytest.approx(expected_row)


def test_known_node_positions_map_through_gltf_and_blender_axes() -> None:
    translation, _ = convert.prop_to_gltf(_prop(position_x=65536))
    assert translation == (-1.0, 0.0, 0.0)
    location, _ = convert.prop_to_blender(_prop(position_x=65536))
    assert location == (-1.0, 0.0, 0.0)

    translation, _ = convert.prop_to_gltf(_prop(position_z=65536))
    assert translation == (0.0, 0.0, 1.0)
    location, _ = convert.prop_to_blender(_prop(position_z=65536))
    assert location == (0.0, -1.0, 0.0)


def test_merge_prop_keeps_an_unchanged_transform_verbatim() -> None:
    original = _prop(
        position_x=65537,
        position_y=-131073,
        position_z=6553601,
        roll=0x1237,
        pitch=0x0456,
        yaw=-0x2003,
    )
    location, matrix = convert.prop_to_blender(original)
    merged = convert.merge_prop(original, location, matrix)
    assert merged == original
    assert merged is not original


@pytest.mark.parametrize(
    ("axis", "field"),
    [(0, "position_x"), (1, "position_z"), (2, "position_y")],
)
def test_merge_prop_moves_only_the_field_that_axis_controls(axis: int, field: str) -> None:
    original = _prop(
        position_x=65536,
        position_y=-131072,
        position_z=6553600,
        roll=0x1237,
        pitch=0x0450,
        yaw=-0x2000,
    )
    location, matrix = convert.prop_to_blender(original)
    moved = list(location)
    moved[axis] += 0.5
    merged = convert.merge_prop(original, moved, matrix)

    expected = convert.blender_to_prop_fields(moved, matrix)
    assert merged[field] == expected[field]
    assert merged[field] != original[field]
    for key in ("position_x", "position_y", "position_z"):
        if key != field:
            assert merged[key] == original[key]
    for key in ("roll", "pitch", "yaw"):
        assert merged[key] == original[key]


def test_merge_prop_replaces_all_three_angles_when_the_matrix_turns() -> None:
    original = _prop(position_x=65536, roll=0x1230, pitch=0x0450, yaw=-0x2000)
    location, _ = convert.prop_to_blender(original)
    _, turned = convert.prop_to_blender(_prop(roll=0x3000, pitch=0x1000, yaw=0x2000))
    merged = convert.merge_prop(original, location, turned)
    assert (merged["roll"], merged["pitch"], merged["yaw"]) == (0x3000, 0x1000, 0x2000)
    assert (merged["position_x"], merged["position_y"], merged["position_z"]) == (
        original["position_x"],
        original["position_y"],
        original["position_z"],
    )


def test_build_doc_without_changes_returns_a_copy_of_the_base() -> None:
    base = _base_doc()
    doc = convert.build_doc(base, None, {})
    assert doc == base
    assert doc is not base


def test_build_doc_one_moved_prop_changes_only_its_position() -> None:
    base = _base_doc()
    original = base["props"][0]
    location, matrix = convert.prop_to_blender(original)
    moved = (location[0] + 1.0, location[1], location[2])
    merged = convert.merge_prop(original, moved, matrix)
    doc = convert.build_doc(base, None, {0: {**merged, "stuntreel_slot": 0}})

    assert convert.doc_changes(base, doc) == ["props[0].position_x"]
    assert "stuntreel_slot" not in doc["props"][0]
    assert doc["props"][0].keys() == base["props"][0].keys()
    assert doc["props"][1] == base["props"][1]
    assert doc["header"] == base["header"]


def test_build_doc_overwrites_only_header_keys_the_base_has() -> None:
    base = _base_doc()
    doc = convert.build_doc(base, {"time_of_day": 7, "stuntreel_slot": 4}, {})
    assert doc["header"]["time_of_day"] == 7
    assert "stuntreel_slot" not in doc["header"]
    assert doc["header"].keys() == base["header"].keys()
    assert convert.doc_changes(base, doc) == ["header.time_of_day"]


_BLENDER_ROUND_TRIP = """
import sys
import addon_utils
import bpy

tools, stuntreel, res, source, out = sys.argv[sys.argv.index("--") + 1 :]
sys.path.insert(0, tools)
addon_utils.enable("stunt_set", default_set=True)
prefs = bpy.context.preferences.addons["stunt_set"].preferences
prefs.stuntreel, prefs.res_dir = stuntreel, res
bpy.ops.import_scene.stunt_set(filepath=source)
bpy.ops.export_scene.stunt_set(filepath=out)
"""


@pytest.mark.skipif(
    shutil.which("blender") is None or shutil.which("stuntreel") is None,
    reason="needs blender and stuntreel on PATH",
)
def test_blender_exports_an_untouched_import_byte_identical(tmp_path: Path) -> None:
    source = Path(__file__).resolve().parent / "fixtures" / "synthetic_minimal.set"
    script = tmp_path / "round_trip.py"
    script.write_text(_BLENDER_ROUND_TRIP, encoding="utf-8")
    res = tmp_path / "RES"
    res.mkdir()
    out = tmp_path / "OUT.SET"
    tools = Path(__file__).resolve().parents[1] / "tools" / "blender-set"
    subprocess.run(  # noqa: S603 -- fixed argv from PATH and tmp_path
        [
            str(shutil.which("blender")),
            "-b",
            "--factory-startup",
            "--python",
            str(script),
            "--",
            str(tools),
            str(shutil.which("stuntreel")),
            str(res),
            str(source),
            str(out),
        ],
        check=True,
        timeout=300,
    )
    assert out.read_bytes() == source.read_bytes()


def _f32(value: float) -> float:
    """Round *value* to single precision, as glTF and Blender store it."""
    return float(struct.unpack("<f", struct.pack("<f", value))[0])


def _imported(prop: dict[str, Any]) -> tuple[tuple[float, ...], list[list[float]]]:
    """A prop's transform after the glTF file and Blender each round it to f32."""
    translation, rotation = convert.prop_to_gltf(prop)
    gltf = tuple(_f32(v) for v in translation)
    location = tuple(_f32(v) for v in convert.gltf_to_blender_vec(gltf))
    matrix = [[_f32(v) for v in row] for row in convert.gltf_to_blender_mat(rotation)]
    return location, matrix


def test_merge_prop_keeps_far_out_untouched_props_verbatim() -> None:
    rng = random.Random(1802)  # noqa: S311 -- seeded test data
    far = 10000 * 65536
    for _ in range(2000):
        original = _prop(
            position_x=rng.randint(-far, far),
            position_y=rng.randint(-far, far),
            position_z=rng.randint(-far, far),
            roll=rng.randint(-32768, 32767),
            pitch=rng.randint(-16384, 16384),
            yaw=rng.randint(-32768, 32767),
        )
        location, matrix = _imported(original)
        assert convert.merge_prop(original, location, matrix) == original
        assert convert.merge_prop(original, location, matrix, (location, matrix)) == original


def test_merge_prop_with_a_baseline_writes_a_far_out_move() -> None:
    original = _prop(position_x=327680077, position_z=-655360000)
    location, matrix = _imported(original)
    moved = (location[0] + 0.01, location[1], location[2])
    merged = convert.merge_prop(original, moved, matrix, (location, matrix))
    assert merged["position_x"] != original["position_x"]
    assert merged["position_z"] == original["position_z"]
