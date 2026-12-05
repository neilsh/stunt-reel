"""Pure .SET rule logic for the events panel: vocabulary lookup, operand units and byte packing.

No Blender import, so the rules are testable without bpy.
"""

from __future__ import annotations

import json
from typing import Any

TICKS_PER_SECOND = 50
MAX_EVENTS = 64  # the authoring limit
THEN_SLOTS = 8
AND_CLAUSES = 2
MAX_TICKS = 0x7FFF  # 655.34 s, the longest time the game prints right
MAX_SECONDS = MAX_TICKS / TICKS_PER_SECOND

_FORMAT = "stuntreel-set-vocab/1"
_MAX_WORD = 0xFFFF
_THEN_FIELDS = (
    "action_type",
    "target",
    "secondary_operand",
    "operand",
    "sound_flags",
    "sound_output",
)


def load_vocab(text: str) -> dict[str, Any]:
    """Parse *text* as the rule vocabulary document."""
    value: object = json.loads(text)
    if not isinstance(value, dict) or value.get("format") != _FORMAT:
        raise ValueError(f"expected a {_FORMAT} document")
    return value


def clause(vocab: dict[str, Any], kind: str, code: int) -> dict[str, Any] | None:
    """Return the *kind* clause with *code*, or None when the table lacks it."""
    entries = vocab.get(kind)
    if not isinstance(entries, list):
        return None
    for entry in entries:
        if isinstance(entry, dict) and entry.get("code") == code:
            return entry
    return None


def ticks_to_seconds(ticks: int) -> float:
    """Convert 50 Hz *ticks* to seconds."""
    return ticks / TICKS_PER_SECOND


def seconds_to_ticks(seconds: float) -> int:
    """Convert *seconds* to the nearest 50 Hz tick count, clamped to 0..MAX_TICKS."""
    return max(0, min(MAX_TICKS, round(seconds * TICKS_PER_SECOND)))


def word_to_mph(word: int) -> float:
    """Convert a speed *word* to mph."""
    return word * 5454 / 65536


def mph_to_word(mph: float) -> int:
    """Convert *mph* to the nearest speed word."""
    return max(0, min(_MAX_WORD, round(mph * 65536 / 5454)))


def word_to_minutes(word: int) -> float:
    """Convert a time-of-day *word* to minutes after midnight."""
    return ((word + 0x8000) & _MAX_WORD) * 1440 / 65536


def minutes_to_word(minutes: float) -> int:
    """Convert minutes after midnight to the nearest time-of-day word."""
    return (round((minutes % 1440) * 65536 / 1440) - 0x8000) & _MAX_WORD


def format_time_of_day(word: int) -> str:
    """Format a time-of-day *word* as HH:MM."""
    minutes = int(word_to_minutes(word))
    return f"{minutes // 60:02d}:{minutes % 60:02d}"


def signed(value: int, bits: int) -> int:
    """Read the low *bits* of *value* as two's complement."""
    mask = (1 << bits) - 1
    value &= mask
    sign = 1 << (bits - 1)
    return value - (1 << bits) if value >= sign else value


def unsigned(value: int, bits: int) -> int:
    """Keep the low *bits* of *value*."""
    return value & ((1 << bits) - 1)


def read_part(record: dict[str, int], field: str, part: str) -> int:
    """Read an operand's *part* from *record*'s *field*."""
    if part in ("byte", "word"):
        return record[field]
    if part == "low_byte":
        return signed(record[field] & 0xFF, 8)
    if part == "high_byte":
        return signed(record[field] >> 8, 8)
    if part == "dword":
        return signed(
            record["operand"] | record["sound_flags"] << 16 | record["sound_output"] << 24,
            32,
        )
    raise ValueError(f"unknown part {part}")


_I8_FIELDS = frozenset({"if_object_1", "if_object_2", "target"})


def write_part(record: dict[str, int], field: str, part: str, value: int) -> None:
    """Write *value* to an operand's *part* in *record*'s *field*."""
    if part == "byte":
        record[field] = signed(value, 8) if field in _I8_FIELDS else unsigned(value, 8)
    elif part == "word":
        record[field] = unsigned(value, 16)
    elif part == "low_byte":
        record[field] = (record[field] & 0xFF00) | unsigned(value, 8)
    elif part == "high_byte":
        record[field] = (record[field] & 0x00FF) | (unsigned(value, 8) << 8)
    elif part == "dword":
        bits = unsigned(value, 32)
        record["operand"] = bits & _MAX_WORD
        record["sound_flags"] = (bits >> 16) & 0xFF
        record["sound_output"] = (bits >> 24) & 0xFF
    else:
        raise ValueError(f"unknown part {part}")
    if field in ("if_object_1", "if_object_2"):
        record["if_operand"] = (
            unsigned(record["if_object_1"], 8) | unsigned(record["if_object_2"], 8) << 8
        )
    elif field == "if_operand":
        record["if_object_1"] = signed(record["if_operand"] & 0xFF, 8)
        record["if_object_2"] = signed(record["if_operand"] >> 8, 8)


def is_one_shot(if_flags: int) -> bool:
    """True when *if_flags* marks the event one-shot."""
    return not if_flags & 0x80


def with_one_shot(if_flags: int, one_shot: bool) -> int:
    """Set or clear the one-shot bit of *if_flags*, keeping bits 0-6."""
    kept = if_flags & 0x7F
    return kept if one_shot else kept | 0x80


def sound_flags_fields(flags: int) -> tuple[bool, int, int]:
    """Split a sound-flags byte into loop, channel and volume."""
    return (bool(flags & 0x80), 1 + ((flags >> 4) & 0x01), 1 + ((flags >> 2) & 0x03))


def pack_sound_flags(loop: bool, channel: int, volume: int, keep: int = 0) -> int:
    """Pack loop, channel and volume into a sound-flags byte, keeping the other bits of *keep*."""
    bits = keep & 0x63
    if loop:
        bits |= 0x80
    if channel == 2:
        bits |= 0x10
    return bits | (((volume - 1) & 0x03) << 2)


def sound_output_fields(output: int) -> tuple[bool, bool]:
    """Split a sound-output byte into pilot-only and tape-only."""
    pilot_only = bool(output & 0x02)
    return (pilot_only, bool(output & 0x01) and not pilot_only)


def pack_sound_output(pilot_only: bool, tape_only: bool, keep: int = 0) -> int:
    """Pack pilot-only and tape-only into a sound-output byte, keeping bits 2-7 of *keep*."""
    bits = keep & 0xFC
    if pilot_only:
        bits |= 0x02
    elif tape_only:
        bits |= 0x01
    return bits


def set_clause_type(record: dict[str, int], kind: str, code: int) -> None:
    """Set a clause's type, clearing its operands unless the type is unchanged."""
    if kind == "if":
        if record["if_type"] == code:
            return
        record["if_type"] = code
        record["if_object_1"] = 0
        record["if_object_2"] = 0
        record["if_operand"] = 0
    elif kind == "and":
        if record["kind"] == code:
            return
        record["kind"] = code
        record["operand"] = 0
    elif kind == "then":
        if record["action_type"] == code:
            return
        record["action_type"] = code
        record["target"] = 0
        record["secondary_operand"] = 0
        record["operand"] = 0
        record["sound_flags"] = 0
        record["sound_output"] = 0
    else:
        raise ValueError(f"unknown clause kind {kind}")


def _change_property(vocab: dict[str, Any], code: int) -> dict[str, Any] | None:
    """Return the change property with *code*, or None when the table lacks it."""
    entries = vocab.get("change_properties")
    if not isinstance(entries, list):
        return None
    for entry in entries:
        if isinstance(entry, dict) and entry.get("code") == code:
            return entry
    return None


def _angle(v16: int) -> float:
    """Convert a signed word to degrees."""
    return v16 * 360 / 65536


def _fold(angle: float) -> float:
    """Fold *angle* into [-180, 180]."""
    if angle > 180:
        return angle - 360
    if angle < -180:
        return angle + 360
    return angle


def change_display(vocab: dict[str, Any], prop_code: int, value: int) -> str:
    """Format a change slot's 32-bit *value* for the property *prop_code*."""
    prop = _change_property(vocab, prop_code)
    if prop is None:
        return str(value)
    v16 = signed(value & _MAX_WORD, 16)
    scale = prop.get("scale")
    if scale in {"position_we", "position_sn"}:
        return f"{(value / 65536 + 10000) * 10:.1f}"
    if scale == "altitude":
        return f"{-value / 65536 * 10:.1f}"
    if scale == "angle":
        return f"{_angle(v16):.1f} deg"
    if scale == "angle_pitch":
        return f"{_fold(_angle(v16)):.1f} deg"
    if scale == "angle_negated":
        return f"{-_angle(v16):.1f} deg"
    if scale == "anim":
        return f"{v16 * 18000 / 65536:.1f} deg/s"
    if scale == "anim_negated":
        return f"{-v16 * 18000 / 65536:.1f} deg/s"
    if scale == "mph":
        return f"{v16 * 5454 / 65536:.1f} mph"
    if scale == "acceleration":
        return f"{v16 * 17045 / 65536:.1f}"
    if scale == "distance":
        return f"{v16 * 1280 / 65536:.1f}"
    if scale == "zoom":
        return f"{v16 / 8192:.2f}"
    if scale == "object":
        return f"object {v16 + 1}"
    if scale == "method":
        methods = vocab.get("methods")
        if isinstance(methods, list) and 0 <= v16 < len(methods):
            return str(methods[v16])
        return f"method {v16}"
    if scale == "switch":
        return "on" if value & 0xFF else "off"
    if scale == "shape":
        return f"shape 0x{value & 0xFFFF:04X}"
    return str(value)


def describe(vocab: dict[str, Any], event: dict[str, Any]) -> str:
    """Describe an event as IF / AND / THEN names."""
    flat = flatten_event(event)
    text = f"IF {_clause_name(vocab, 'if', flat['if_type'], 'if')}"
    for index in range(AND_CLAUSES):
        code = flat[f"and_{index}_kind"]
        if code != 0:
            text += f" AND {_clause_name(vocab, 'and', code, 'and')}"
    actions = [
        _clause_name(vocab, "then", flat[f"then_{index}_action_type"], "then")
        for index in range(THEN_SLOTS)
        if flat[f"then_{index}_action_type"] != 0
    ]
    return f"{text} THEN {', '.join(actions) if actions else 'do nothing'}"


def _clause_name(vocab: dict[str, Any], kind: str, code: int, fallback: str) -> str:
    """Return a clause's name, or a raw-code fallback."""
    entry = clause(vocab, kind, code)
    if entry is None:
        return f"{fallback} {code}"
    return str(entry.get("name", f"{fallback} {code}"))


def flatten_event(event: dict[str, Any]) -> dict[str, int]:
    """Flatten a nested event into the panel's flat integer keys."""
    flat: dict[str, int] = {
        "if_type": event["if_type"],
        "if_object_1": event["if_object_1"],
        "if_object_2": event["if_object_2"],
        "if_operand": event["if_operand"],
        "if_flags": event["if_flags"],
    }
    for index in range(AND_CLAUSES):
        entry = event["and"][index]
        flat[f"and_{index}_kind"] = entry["kind"]
        flat[f"and_{index}_operand"] = entry["operand"]
    for index in range(THEN_SLOTS):
        entry = event["then"][index]
        for field in _THEN_FIELDS:
            flat[f"then_{index}_{field}"] = entry[field]
    return flat


def unflatten_event(flat: dict[str, int]) -> dict[str, Any]:
    """Rebuild a nested event from the panel's flat integer keys."""
    return {
        "if_type": flat["if_type"],
        "if_object_1": flat["if_object_1"],
        "if_object_2": flat["if_object_2"],
        "if_operand": flat["if_operand"],
        "if_flags": flat["if_flags"],
        "and": [
            {"kind": flat[f"and_{index}_kind"], "operand": flat[f"and_{index}_operand"]}
            for index in range(AND_CLAUSES)
        ],
        "then": [
            {field: flat[f"then_{index}_{field}"] for field in _THEN_FIELDS}
            for index in range(THEN_SLOTS)
        ],
    }


def empty_event() -> dict[str, Any]:
    """Return an event with every field zero."""
    return {
        "if_type": 0,
        "if_object_1": 0,
        "if_object_2": 0,
        "if_operand": 0,
        "if_flags": 0,
        "and": [{"kind": 0, "operand": 0} for _ in range(AND_CLAUSES)],
        "then": [dict.fromkeys(_THEN_FIELDS, 0) for _ in range(THEN_SLOTS)],
    }
