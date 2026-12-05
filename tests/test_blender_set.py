"""Offline tests for the Blender `.SET` conversion helpers (no bpy needed)."""

from __future__ import annotations

import json
import math
import random
import re
import shutil
import struct
import subprocess
import sys
from pathlib import Path
from typing import Any

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools" / "blender-set"))

from stunt_set import convert  # type: ignore[import-not-found]

# isort: split
from stunt_set import rules  # type: ignore[import-not-found, unused-ignore]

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


_VOCAB: dict[str, Any] = {
    "format": "stuntreel-set-vocab/1",
    "if": [
        {"code": 0, "name": "never", "template": "never", "operands": []},
        {
            "code": 1,
            "name": "hits",
            "template": r"\1O hits \2O",
            "operands": [
                {
                    "name": "object",
                    "field": "if_object_1",
                    "part": "byte",
                    "kind": "object_if",
                },
                {
                    "name": "hit object",
                    "field": "if_object_2",
                    "part": "byte",
                    "kind": "object_if",
                },
            ],
        },
        {
            "code": 3,
            "name": "seconds elapsed",
            "template": r"\1p seconds have elapsed",
            "operands": [
                {
                    "name": "time",
                    "field": "if_operand",
                    "part": "word",
                    "kind": "ticks",
                }
            ],
        },
        {
            "code": 4,
            "name": "weapon count",
            "template": r"weapon count = \1w",
            "operands": [
                {
                    "name": "count",
                    "field": "if_operand",
                    "part": "word",
                    "kind": "count",
                }
            ],
        },
    ],
    "and": [
        {"code": 0, "name": "nothing", "template": "", "operands": []},
        {
            "code": 5,
            "name": "flag equals",
            "template": r"flag #\1b = \2b",
            "operands": [
                {
                    "name": "flag",
                    "field": "operand",
                    "part": "low_byte",
                    "kind": "flag",
                },
                {
                    "name": "value",
                    "field": "operand",
                    "part": "high_byte",
                    "kind": "flag_value",
                },
            ],
        },
        {
            "code": 7,
            "name": "speed below",
            "template": r"plane's speed < \1m mph",
            "operands": [
                {
                    "name": "speed",
                    "field": "operand",
                    "part": "word",
                    "kind": "mph",
                }
            ],
        },
    ],
    "then": [
        {"code": 0, "name": "do nothing", "template": "do nothing", "operands": []},
        {
            "code": 1,
            "name": "award",
            "template": r"award $\3w",
            "operands": [
                {
                    "name": "amount",
                    "field": "operand",
                    "part": "word",
                    "kind": "money",
                }
            ],
        },
        {
            "code": 2,
            "name": "play",
            "template": r"play \s",
            "operands": [
                {
                    "name": "sound",
                    "field": "operand",
                    "part": "word",
                    "kind": "sound",
                },
                {
                    "name": "flags",
                    "field": "sound_flags",
                    "part": "byte",
                    "kind": "sound_flags",
                },
                {
                    "name": "output",
                    "field": "sound_output",
                    "part": "byte",
                    "kind": "sound_output",
                },
            ],
        },
        {
            "code": 6,
            "name": "change",
            "template": r"change \1o's \2v to \x",
            "operands": [
                {
                    "name": "object",
                    "field": "target",
                    "part": "byte",
                    "kind": "object_then",
                },
                {
                    "name": "property",
                    "field": "secondary_operand",
                    "part": "byte",
                    "kind": "change_property",
                },
                {
                    "name": "value",
                    "field": "operand",
                    "part": "dword",
                    "kind": "change_value",
                },
            ],
        },
        {
            "code": 14,
            "name": "set flag",
            "template": r"set flag #\2b to \3b",
            "operands": [
                {
                    "name": "flag",
                    "field": "secondary_operand",
                    "part": "byte",
                    "kind": "flag",
                },
                {
                    "name": "value",
                    "field": "operand",
                    "part": "low_byte",
                    "kind": "flag_value",
                },
            ],
        },
    ],
    "finish_results": [
        "success",
        "general failure",
        "too high",
        "too low",
        "off to the right",
        "off to the left",
        "too far away",
        "too close",
        "too early",
        "too late",
        "missed mark",
        "hospital",
        "crash OK",
    ],
    "change_properties": [
        {"code": 0, "name": "shape", "scale": "shape"},
        {"code": 1, "name": "WE position", "scale": "position_we"},
        {"code": 2, "name": "altitude", "scale": "altitude"},
        {"code": 3, "name": "SN position", "scale": "position_sn"},
        {"code": 4, "name": "roll", "scale": "angle"},
        {"code": 5, "name": "pitch", "scale": "angle_pitch"},
        {"code": 6, "name": "yaw", "scale": "angle_negated"},
        {"code": 7, "name": "roll anim", "scale": "anim"},
        {"code": 9, "name": "yaw anim", "scale": "anim_negated"},
        {"code": 14, "name": "speed", "scale": "mph"},
        {"code": 15, "name": "acceleration", "scale": "acceleration"},
        {"code": 16, "name": "zoom", "scale": "zoom"},
        {"code": 17, "name": "watch obj", "scale": "object"},
        {"code": 18, "name": "method", "scale": "method"},
        {"code": 20, "name": "visibility", "scale": "switch"},
        {"code": 23, "name": "distance", "scale": "distance"},
    ],
    "methods": ["Face", "Free", "Seek", "Spot", "Follow", "Attach"],
}


def _random_event(rng: random.Random) -> dict[str, Any]:
    """A random event with the dump document's shape."""
    event: dict[str, Any] = {
        "if_type": rng.randrange(256),
        "if_object_1": rng.randint(-128, 127),
        "if_object_2": rng.randint(-128, 127),
        "if_operand": rng.randrange(65536),
        "if_flags": rng.randrange(256),
        "and": [{"kind": rng.randrange(256), "operand": rng.randrange(65536)} for _ in range(2)],
        "then": [
            {
                "action_type": rng.randrange(256),
                "target": rng.randint(-128, 127),
                "secondary_operand": rng.randrange(256),
                "operand": rng.randrange(65536),
                "sound_flags": rng.randrange(256),
                "sound_output": rng.randrange(256),
            }
            for _ in range(8)
        ],
    }
    return event


def test_load_vocab_requires_the_format_tag() -> None:
    loaded = rules.load_vocab(json.dumps(_VOCAB))
    assert loaded["format"] == "stuntreel-set-vocab/1"
    assert rules.clause(loaded, "then", 6) is not None
    assert rules.clause(loaded, "then", 99) is None
    with pytest.raises(ValueError, match="stuntreel-set-vocab/1"):
        rules.load_vocab('{"format": "other"}')


def test_ticks_round_trip_every_word() -> None:
    for ticks in range(65536):
        assert rules.seconds_to_ticks(rules.ticks_to_seconds(ticks)) == ticks


def test_mph_round_trip_every_word() -> None:
    for word in range(65536):
        assert rules.mph_to_word(rules.word_to_mph(word)) == word


def test_minutes_round_trip_every_word() -> None:
    for word in range(65536):
        assert rules.minutes_to_word(rules.word_to_minutes(word)) == word


def test_time_of_day_zero_is_noon() -> None:
    assert rules.word_to_minutes(0) == 720.0
    assert rules.format_time_of_day(0) == "12:00"


def test_read_and_write_each_part_round_trip() -> None:
    byte_record = {"if_object_1": 0, "if_object_2": 0, "if_operand": 0}
    rules.write_part(byte_record, "if_object_1", "byte", -5)
    assert rules.read_part(byte_record, "if_object_1", "byte") == -5
    rules.write_part(byte_record, "if_object_2", "byte", 7)
    assert rules.read_part(byte_record, "if_object_2", "byte") == 7

    word_record = {"operand": 0}
    rules.write_part(word_record, "operand", "word", 0x1234)
    assert rules.read_part(word_record, "operand", "word") == 0x1234

    byte_parts = {"operand": 0}
    rules.write_part(byte_parts, "operand", "low_byte", 0x12)
    assert rules.read_part(byte_parts, "operand", "low_byte") == 0x12
    rules.write_part(byte_parts, "operand", "high_byte", -1)
    assert rules.read_part(byte_parts, "operand", "high_byte") == -1

    dword = {"operand": 0, "sound_flags": 0, "sound_output": 0}
    rules.write_part(dword, "operand", "dword", -2)
    assert rules.read_part(dword, "operand", "dword") == -2


def test_writing_an_if_object_sets_the_overlapping_operand_bytes() -> None:
    record = {"if_object_1": 0, "if_object_2": 0, "if_operand": 0}
    rules.write_part(record, "if_object_1", "byte", -1)
    assert record["if_operand"] & 0xFF == 0xFF
    rules.write_part(record, "if_object_2", "byte", -2)
    assert record["if_operand"] == 0xFEFF
    assert rules.read_part(record, "if_object_2", "byte") == -2
    rules.write_part(record, "if_operand", "word", 0x0102)
    assert record["if_object_1"] == 2
    assert record["if_object_2"] == 1


def test_a_dword_change_splits_into_its_three_bytes() -> None:
    record = {"operand": 0, "sound_flags": 0, "sound_output": 0}
    rules.write_part(record, "operand", "dword", -2)
    assert record["operand"] == 0xFFFE
    assert record["sound_flags"] == 0xFF
    assert record["sound_output"] == 0xFF


def test_and_flag_operands_are_the_words_low_and_high_bytes() -> None:
    record = {"operand": 0}
    rules.write_part(record, "operand", "low_byte", -1)
    rules.write_part(record, "operand", "high_byte", 2)
    assert record["operand"] == 0x02FF
    assert rules.read_part(record, "operand", "low_byte") == -1
    assert rules.read_part(record, "operand", "high_byte") == 2


def test_one_shot_toggling_keeps_the_run_state_bits() -> None:
    assert rules.is_one_shot(0x00)
    assert not rules.is_one_shot(0x80)
    assert rules.with_one_shot(0x85, True) == 0x05
    assert rules.with_one_shot(0x05, False) == 0x85
    assert rules.with_one_shot(0x7F, True) == 0x7F
    assert rules.with_one_shot(0x00, False) == 0x80


def test_sound_flags_and_output_pack_and_unpack() -> None:
    flags = rules.pack_sound_flags(True, 2, 4)
    assert flags == 0x9C
    assert rules.sound_flags_fields(flags) == (True, 2, 4)
    assert rules.pack_sound_flags(False, 1, 1, keep=0xA5) == 0x21
    output = rules.pack_sound_output(True, True)
    assert output == 0x02
    assert rules.sound_output_fields(output) == (True, False)
    assert rules.pack_sound_output(False, True, keep=0xFC) == 0xFD
    assert rules.sound_output_fields(0xFD) == (False, True)


def test_set_clause_type_clears_operands_only_when_the_type_changes() -> None:
    event = {
        "if_type": 1,
        "if_object_1": 3,
        "if_object_2": 4,
        "if_operand": 0x0403,
        "if_flags": 0x81,
    }
    rules.set_clause_type(event, "if", 1)
    assert event["if_object_1"] == 3
    assert event["if_operand"] == 0x0403
    rules.set_clause_type(event, "if", 2)
    assert event["if_object_1"] == 0
    assert event["if_object_2"] == 0
    assert event["if_operand"] == 0
    assert event["if_flags"] == 0x81

    clause_record = {"kind": 5, "operand": 0x1234}
    rules.set_clause_type(clause_record, "and", 5)
    assert clause_record["operand"] == 0x1234
    rules.set_clause_type(clause_record, "and", 7)
    assert clause_record == {"kind": 7, "operand": 0}

    then = {
        "action_type": 1,
        "target": 3,
        "secondary_operand": 4,
        "operand": 5,
        "sound_flags": 6,
        "sound_output": 7,
    }
    rules.set_clause_type(then, "then", 1)
    assert then["operand"] == 5
    rules.set_clause_type(then, "then", 6)
    assert then == {
        "action_type": 6,
        "target": 0,
        "secondary_operand": 0,
        "operand": 0,
        "sound_flags": 0,
        "sound_output": 0,
    }


def test_flatten_and_unflatten_are_inverse_on_random_events() -> None:
    rng = random.Random(1797)  # noqa: S311 -- seeded test data
    for _ in range(200):
        event = _random_event(rng)
        assert rules.unflatten_event(rules.flatten_event(event)) == event


def test_unflatten_uses_the_dump_document_key_order() -> None:
    event = rules.unflatten_event(
        rules.flatten_event(_random_event(random.Random(7)))  # noqa: S311
    )
    assert list(event) == [
        "if_type",
        "if_object_1",
        "if_object_2",
        "if_operand",
        "if_flags",
        "and",
        "then",
    ]
    assert list(event["and"][0]) == ["kind", "operand"]
    assert list(event["then"][3]) == [
        "action_type",
        "target",
        "secondary_operand",
        "operand",
        "sound_flags",
        "sound_output",
    ]


def test_empty_event_has_every_field_zero() -> None:
    event = rules.empty_event()
    assert event["if_flags"] == 0
    assert len(event["and"]) == 2
    assert len(event["then"]) == 8
    assert all(entry["kind"] == 0 for entry in event["and"])
    assert all(slot["action_type"] == 0 for slot in event["then"])


def test_change_display_scales_the_32_bit_value() -> None:
    assert rules.change_display(_VOCAB, 1, 65536) == "100010.0"
    assert rules.change_display(_VOCAB, 2, -65536) == "10.0"
    assert rules.change_display(_VOCAB, 3, 0) == "100000.0"
    assert rules.change_display(_VOCAB, 4, 16384) == "90.0 deg"
    assert rules.change_display(_VOCAB, 5, -32768) == "-180.0 deg"
    assert rules.change_display(_VOCAB, 6, 16384) == "-90.0 deg"
    assert rules.change_display(_VOCAB, 7, 16384) == "4500.0 deg/s"
    assert rules.change_display(_VOCAB, 9, 16384) == "-4500.0 deg/s"
    assert rules.change_display(_VOCAB, 14, 6554) == "545.4 mph"
    assert rules.change_display(_VOCAB, 15, 16384) == "4261.2"
    assert rules.change_display(_VOCAB, 16, 8192) == "1.00"
    assert rules.change_display(_VOCAB, 17, 4) == "object 5"
    assert rules.change_display(_VOCAB, 18, 2) == "Seek"
    assert rules.change_display(_VOCAB, 18, 7) == "method 7"
    assert rules.change_display(_VOCAB, 20, 0x0202) == "on"
    assert rules.change_display(_VOCAB, 20, 0) == "off"
    assert rules.change_display(_VOCAB, 0, 0x1234) == "shape 0x1234"
    assert rules.change_display(_VOCAB, 23, 16384) == "320.0"
    assert rules.change_display(_VOCAB, 99, 5) == "5"


def test_describe_names_the_clauses_and_skips_empty_slots() -> None:
    event: dict[str, Any] = rules.empty_event()
    event["if_type"] = 1
    event["and"][0]["kind"] = 5
    event["then"][0]["action_type"] = 1
    event["then"][1]["action_type"] = 2
    assert rules.describe(_VOCAB, event) == "IF hits AND flag equals THEN award, play"


def test_describe_prints_unknown_codes_as_raw_numbers() -> None:
    event: dict[str, Any] = rules.empty_event()
    event["if_type"] = 9
    assert rules.describe(_VOCAB, event) == "IF if 9 THEN do nothing"
    event["then"][0]["action_type"] = 99
    assert rules.describe(_VOCAB, event) == "IF if 9 THEN then 99"


def test_build_doc_with_events_replaces_the_list_and_without_keeps_it() -> None:
    base = _base_doc()
    first: dict[str, Any] = rules.empty_event()
    other: dict[str, Any] = rules.empty_event()
    other["if_type"] = 3
    base["events"] = [first]
    kept = convert.build_doc(base, None, {})
    assert kept["events"] == [first]
    replaced = convert.build_doc(base, None, {}, [other])
    assert replaced["events"] == [other]
    assert base["events"] == [first]


def test_rules_source_has_no_blender_import() -> None:
    source = (
        Path(__file__).resolve().parents[1] / "tools" / "blender-set" / "stunt_set" / "rules.py"
    ).read_text(encoding="utf-8")
    assert (
        re.search(
            r"^(?:from|import)\s+(?:bpy|bpy_extras|mathutils)\b",
            source,
            re.MULTILINE,
        )
        is None
    )
