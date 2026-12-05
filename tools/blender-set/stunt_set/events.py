"""The Stunt Set sidebar panel: list a set's rules and edit each as IF / AND / THEN."""

from __future__ import annotations

import bpy

from . import rules

_IF_FIELDS = ("if_type", "if_object_1", "if_object_2", "if_operand", "if_flags")
_AND_FIELDS = ("kind", "operand")
_THEN_FIELDS = (
    "action_type",
    "target",
    "secondary_operand",
    "operand",
    "sound_flags",
    "sound_output",
)

_EnumItem = tuple[str, str, str, int]
_CLAUSE_ITEMS: dict[tuple[int, str, int], list[_EnumItem]] = {}
_OBJECT_ITEMS: dict[tuple[int, int, bool, tuple[tuple[int, str], ...]], list[_EnumItem]] = {}
_SPECIAL_ITEMS: dict[tuple[int, str, int], list[_EnumItem]] = {}
_VOCAB_CACHE: dict[str, dict[str, object]] = {}


def _if_flat(item: object) -> dict[str, int]:
    """The event's IF fields as a flat record."""
    return {field: int(getattr(item, field)) for field in _IF_FIELDS}


def _if_apply(item: object, flat: dict[str, int]) -> None:
    """Write a flat record's IF fields back to *item*."""
    for field in _IF_FIELDS:
        setattr(item, field, flat[field])


def _and_flat(item: object) -> dict[str, int]:
    """The AND clause's fields as a flat record."""
    return {field: int(getattr(item, field)) for field in _AND_FIELDS}


def _and_apply(item: object, flat: dict[str, int]) -> None:
    """Write a flat record's AND fields back to *item*."""
    for field in _AND_FIELDS:
        setattr(item, field, flat[field])


def _then_flat(item: object) -> dict[str, int]:
    """The THEN slot's fields as a flat record."""
    return {field: int(getattr(item, field)) for field in _THEN_FIELDS}


def _then_apply(item: object, flat: dict[str, int]) -> None:
    """Write a flat record's THEN fields back to *item*."""
    for field in _THEN_FIELDS:
        setattr(item, field, flat[field])


def _read_field(item: object, fields: tuple[str, ...], field: str, part: str) -> int:
    """Read an operand's *part* from a flattened view of *item*."""
    record = {name: int(getattr(item, name)) for name in fields}
    return rules.read_part(record, field, part)


def _write_field(item: object, fields: tuple[str, ...], field: str, part: str, value: int) -> None:
    """Write *value* to an operand's *part* through a flattened view of *item*."""
    record = {name: int(getattr(item, name)) for name in fields}
    rules.write_part(record, field, part, value)
    for name in fields:
        setattr(item, name, record[name])


def event_to_dict(item: object) -> dict[str, object]:
    """Return a StuntEvent's raw fields as the dump event dict."""
    flat = _if_flat(item)
    for index in range(rules.AND_CLAUSES):
        clause_item = item.ands[index]
        for field in _AND_FIELDS:
            flat[f"and_{index}_{field}"] = int(getattr(clause_item, field))
    for index in range(rules.THEN_SLOTS):
        slot = item.thens[index]
        for field in _THEN_FIELDS:
            flat[f"then_{index}_{field}"] = int(getattr(slot, field))
    return rules.unflatten_event(flat)


def dict_to_event(item: object, event: dict[str, object]) -> None:
    """Fill a StuntEvent from a dump event dict, creating its two AND and eight THEN items."""
    flat = rules.flatten_event(event)
    _if_apply(item, flat)
    for index in range(rules.AND_CLAUSES):
        while len(item.ands) <= index:
            item.ands.add()
        clause_item = item.ands[index]
        for field in _AND_FIELDS:
            setattr(clause_item, field, flat[f"and_{index}_{field}"])
    while len(item.ands) > rules.AND_CLAUSES:
        item.ands.remove(len(item.ands) - 1)
    for index in range(rules.THEN_SLOTS):
        while len(item.thens) <= index:
            item.thens.add()
        slot = item.thens[index]
        for field in _THEN_FIELDS:
            setattr(slot, field, flat[f"then_{index}_{field}"])
    while len(item.thens) > rules.THEN_SLOTS:
        item.thens.remove(len(item.thens) - 1)


def load_events(scene: bpy.types.Scene, events: list[dict[str, object]]) -> None:
    """Replace the scene's events with *events*."""
    scene.stuntreel_events.clear()
    for event in events:
        dict_to_event(scene.stuntreel_events.add(), event)
    scene.stuntreel_event_index = 0


def scene_events(scene: bpy.types.Scene) -> list[dict[str, object]]:
    """Return the scene's events as dump event dicts."""
    return [event_to_dict(item) for item in scene.stuntreel_events]


def _vocab(scene: bpy.types.Scene) -> dict[str, object] | None:
    """Return the scene's parsed rule vocabulary, or None when missing or invalid."""
    text = scene.get("stuntreel_set_vocab")
    if not isinstance(text, str):
        return None
    if text not in _VOCAB_CACHE:
        try:
            _VOCAB_CACHE[text] = rules.load_vocab(text)
        except ValueError:
            return None
    return _VOCAB_CACHE[text]


def _clause_items(vocab: dict[str, object] | None, kind: str, code: int) -> list[_EnumItem]:
    """The enum items for a clause type, including a raw item past the table."""
    key = (id(vocab), kind, code)
    cached = _CLAUSE_ITEMS.get(key)
    if cached is not None:
        return cached
    items: list[_EnumItem] = []
    entries = vocab.get(kind) if vocab is not None else None
    if isinstance(entries, list):
        for entry in entries:
            if isinstance(entry, dict):
                item_code = int(entry.get("code", -1))
                items.append(
                    (
                        str(item_code),
                        str(entry.get("name", item_code)),
                        str(entry.get("template", "")),
                        item_code,
                    )
                )
    if not any(item[3] == code for item in items):
        items.append(("raw", f"raw {code}", "", code))
    _CLAUSE_ITEMS[key] = items
    return items


def _special_items(
    vocab: dict[str, object] | None, kind: str, names: object, code: int
) -> list[_EnumItem]:
    """The enum items for a name table, including a raw item past the table."""
    key = (id(vocab), kind, code)
    cached = _SPECIAL_ITEMS.get(key)
    if cached is not None:
        return cached
    items: list[_EnumItem] = []
    if isinstance(names, list):
        for index, name in enumerate(names):
            items.append((str(index), str(name), "", index))
    if not 0 <= code < len(items):
        items.append(("raw", f"raw {code}", "", code))
    _SPECIAL_ITEMS[key] = items
    return items


def _object_items(scene: bpy.types.Scene, code: int, *, then: bool) -> list[_EnumItem]:
    """The enum items for an object operand, including the two IF-object choices."""
    objects = [
        (int(slot), obj.name)
        for obj in scene.objects
        if (slot := obj.get("stuntreel_slot")) is not None
    ]
    key = (id(scene), code, then, tuple(objects))
    cached = _OBJECT_ITEMS.get(key)
    if cached is not None:
        return cached
    items: list[_EnumItem] = []
    if then:
        items.append(("-1", "IF object 1", "", -1))
        items.append(("-2", "IF object 2", "", -2))
    else:
        items.append(("-1", "any object", "", -1))
        items.append(("-2", "any weapon", "", -2))
    for slot, name in objects:
        items.append((str(slot), f"{slot}: {name}", "", slot))
    if not any(item[3] == code for item in items):
        items.append(("raw", f"raw {code}", "", code))
    _OBJECT_ITEMS[key] = items
    return items


def _get_if_type(item: object) -> int:
    """The event's IF type code."""
    return int(item.if_type)


def _set_if_type(item: object, value: int | str) -> None:
    """Set the event's IF type, clearing its operands when the type changes."""
    flat = _if_flat(item)
    rules.set_clause_type(flat, "if", int(value))
    _if_apply(item, flat)


def _get_one_shot(item: object) -> bool:
    """True when the event's one-shot bit is set."""
    return rules.is_one_shot(int(item.if_flags))


def _set_one_shot(item: object, value: bool) -> None:
    """Set the event's one-shot bit, keeping its run-state bits."""
    item.if_flags = rules.with_one_shot(int(item.if_flags), value)


def _get_if_object_1(item: object) -> int:
    """The first IF object."""
    return _read_field(item, _IF_FIELDS, "if_object_1", "byte")


def _set_if_object_1(item: object, value: int | str) -> None:
    """Set the first IF object."""
    _write_field(item, _IF_FIELDS, "if_object_1", "byte", int(value))


def _get_if_object_2(item: object) -> int:
    """The second IF object."""
    return _read_field(item, _IF_FIELDS, "if_object_2", "byte")


def _set_if_object_2(item: object, value: int | str) -> None:
    """Set the second IF object."""
    _write_field(item, _IF_FIELDS, "if_object_2", "byte", int(value))


def _get_if_seconds(item: object) -> float:
    """The IF time in seconds."""
    return rules.ticks_to_seconds(_read_field(item, _IF_FIELDS, "if_operand", "word"))


def _set_if_seconds(item: object, value: float) -> None:
    """Set the IF time from seconds."""
    _write_field(item, _IF_FIELDS, "if_operand", "word", rules.seconds_to_ticks(value))


def _get_if_count(item: object) -> int:
    """The IF weapon count."""
    return _read_field(item, _IF_FIELDS, "if_operand", "word")


def _set_if_count(item: object, value: int) -> None:
    """Set the IF weapon count."""
    _write_field(item, _IF_FIELDS, "if_operand", "word", value)


def _get_kind(item: object) -> int:
    """The AND type code."""
    return int(item.kind)


def _set_kind(item: object, value: int | str) -> None:
    """Set the AND type, clearing the operand when the type changes."""
    flat = _and_flat(item)
    rules.set_clause_type(flat, "and", int(value))
    _and_apply(item, flat)


def _get_and_word(item: object) -> int:
    """The AND word operand."""
    return _read_field(item, _AND_FIELDS, "operand", "word")


def _set_and_word(item: object, value: int) -> None:
    """Set the AND word operand."""
    _write_field(item, _AND_FIELDS, "operand", "word", value)


def _get_and_flag(item: object) -> int:
    """The AND flag number."""
    return _read_field(item, _AND_FIELDS, "operand", "low_byte")


def _set_and_flag(item: object, value: int) -> None:
    """Set the AND flag number."""
    _write_field(item, _AND_FIELDS, "operand", "low_byte", value)


def _get_and_flag_value(item: object) -> int:
    """The AND flag value."""
    return _read_field(item, _AND_FIELDS, "operand", "high_byte")


def _set_and_flag_value(item: object, value: int) -> None:
    """Set the AND flag value."""
    _write_field(item, _AND_FIELDS, "operand", "high_byte", value)


def _get_and_seconds(item: object) -> float:
    """The AND time in seconds."""
    return rules.ticks_to_seconds(_read_field(item, _AND_FIELDS, "operand", "word"))


def _set_and_seconds(item: object, value: float) -> None:
    """Set the AND time from seconds."""
    _write_field(item, _AND_FIELDS, "operand", "word", rules.seconds_to_ticks(value))


def _get_and_mph(item: object) -> float:
    """The AND speed in mph."""
    return rules.word_to_mph(_read_field(item, _AND_FIELDS, "operand", "word"))


def _set_and_mph(item: object, value: float) -> None:
    """Set the AND speed from mph."""
    _write_field(item, _AND_FIELDS, "operand", "word", rules.mph_to_word(value))


def _get_action_type(item: object) -> int:
    """The THEN action type code."""
    return int(item.action_type)


def _set_action_type(item: object, value: int | str) -> None:
    """Set the THEN action type, clearing the slot when the type changes."""
    flat = _then_flat(item)
    rules.set_clause_type(flat, "then", int(value))
    _then_apply(item, flat)


def _get_target(item: object) -> int:
    """The THEN target object."""
    return _read_field(item, _THEN_FIELDS, "target", "byte")


def _set_target(item: object, value: int | str) -> None:
    """Set the THEN target object."""
    _write_field(item, _THEN_FIELDS, "target", "byte", int(value))


def _get_then_seconds(item: object) -> float:
    """The THEN time in seconds."""
    return rules.ticks_to_seconds(_read_field(item, _THEN_FIELDS, "operand", "word"))


def _set_then_seconds(item: object, value: float) -> None:
    """Set the THEN time from seconds."""
    _write_field(item, _THEN_FIELDS, "operand", "word", rules.seconds_to_ticks(value))


def _get_time_minutes(item: object) -> float:
    """The THEN time of day in minutes after midnight."""
    return rules.word_to_minutes(_read_field(item, _THEN_FIELDS, "operand", "word"))


def _set_time_minutes(item: object, value: float) -> None:
    """Set the THEN time of day from minutes after midnight."""
    _write_field(item, _THEN_FIELDS, "operand", "word", rules.minutes_to_word(value))


def _get_finish(item: object) -> int:
    """The THEN finish result code."""
    return _read_field(item, _THEN_FIELDS, "operand", "word")


def _set_finish(item: object, value: int | str) -> None:
    """Set the THEN finish result code."""
    _write_field(item, _THEN_FIELDS, "operand", "word", int(value))


def _get_property(item: object) -> int:
    """The THEN change property code."""
    return _read_field(item, _THEN_FIELDS, "secondary_operand", "byte")


def _set_property(item: object, value: int | str) -> None:
    """Set the THEN change property code."""
    _write_field(item, _THEN_FIELDS, "secondary_operand", "byte", int(value))


def _get_change_value(item: object) -> int:
    """The THEN change value as a signed 32-bit integer."""
    return _read_field(item, _THEN_FIELDS, "operand", "dword")


def _set_change_value(item: object, value: int) -> None:
    """Set the THEN change value."""
    _write_field(item, _THEN_FIELDS, "operand", "dword", value)


def _get_loop(item: object) -> bool:
    """True when the sound loops."""
    loop, _, _ = rules.sound_flags_fields(_read_field(item, _THEN_FIELDS, "sound_flags", "byte"))
    return loop


def _set_loop(item: object, value: bool) -> None:
    """Set the sound's loop bit, keeping channel and volume."""
    flags = _read_field(item, _THEN_FIELDS, "sound_flags", "byte")
    _, channel, volume = rules.sound_flags_fields(flags)
    _write_field(
        item,
        _THEN_FIELDS,
        "sound_flags",
        "byte",
        rules.pack_sound_flags(value, channel, volume, keep=flags),
    )


def _get_channel(item: object) -> int:
    """The sound channel, 1 or 2."""
    _, channel, _ = rules.sound_flags_fields(_read_field(item, _THEN_FIELDS, "sound_flags", "byte"))
    return channel


def _set_channel(item: object, value: int) -> None:
    """Set the sound channel, keeping loop and volume."""
    flags = _read_field(item, _THEN_FIELDS, "sound_flags", "byte")
    loop, _, volume = rules.sound_flags_fields(flags)
    _write_field(
        item,
        _THEN_FIELDS,
        "sound_flags",
        "byte",
        rules.pack_sound_flags(loop, value, volume, keep=flags),
    )


def _get_volume(item: object) -> int:
    """The sound volume, 1 to 4."""
    _, _, volume = rules.sound_flags_fields(_read_field(item, _THEN_FIELDS, "sound_flags", "byte"))
    return volume


def _set_volume(item: object, value: int) -> None:
    """Set the sound volume, keeping loop and channel."""
    flags = _read_field(item, _THEN_FIELDS, "sound_flags", "byte")
    loop, channel, _ = rules.sound_flags_fields(flags)
    _write_field(
        item,
        _THEN_FIELDS,
        "sound_flags",
        "byte",
        rules.pack_sound_flags(loop, channel, value, keep=flags),
    )


def _get_pilot_only(item: object) -> bool:
    """True when the sound is pilot-only."""
    pilot_only, _ = rules.sound_output_fields(
        _read_field(item, _THEN_FIELDS, "sound_output", "byte")
    )
    return pilot_only


def _set_pilot_only(item: object, value: bool) -> None:
    """Set the pilot-only output bit, keeping tape-only."""
    output = _read_field(item, _THEN_FIELDS, "sound_output", "byte")
    _, tape_only = rules.sound_output_fields(output)
    _write_field(
        item,
        _THEN_FIELDS,
        "sound_output",
        "byte",
        rules.pack_sound_output(value, tape_only, keep=output),
    )


def _get_tape_only(item: object) -> bool:
    """True when the sound is tape-only."""
    _, tape_only = rules.sound_output_fields(
        _read_field(item, _THEN_FIELDS, "sound_output", "byte")
    )
    return tape_only


def _set_tape_only(item: object, value: bool) -> None:
    """Set the tape-only output bit, keeping pilot-only."""
    output = _read_field(item, _THEN_FIELDS, "sound_output", "byte")
    pilot_only, _ = rules.sound_output_fields(output)
    _write_field(
        item,
        _THEN_FIELDS,
        "sound_output",
        "byte",
        rules.pack_sound_output(pilot_only, value, keep=output),
    )


def _get_then_word(item: object) -> int:
    """The THEN word operand."""
    return _read_field(item, _THEN_FIELDS, "operand", "word")


def _set_then_word(item: object, value: int) -> None:
    """Set the THEN word operand."""
    _write_field(item, _THEN_FIELDS, "operand", "word", value)


def _get_then_flag(item: object) -> int:
    """The THEN flag number."""
    return _read_field(item, _THEN_FIELDS, "secondary_operand", "byte")


def _set_then_flag(item: object, value: int) -> None:
    """Set the THEN flag number."""
    _write_field(item, _THEN_FIELDS, "secondary_operand", "byte", value)


def _get_then_flag_value(item: object) -> int:
    """The THEN flag value."""
    return _read_field(item, _THEN_FIELDS, "operand", "low_byte")


def _set_then_flag_value(item: object, value: int) -> None:
    """Set the THEN flag value."""
    _write_field(item, _THEN_FIELDS, "operand", "low_byte", value)


def _get_signed_word(item: object) -> int:
    """The THEN word operand as a signed value."""
    return rules.signed(_read_field(item, _THEN_FIELDS, "operand", "word"), 16)


def _set_signed_word(item: object, value: int) -> None:
    """Set the THEN word operand from a signed value."""
    _write_field(item, _THEN_FIELDS, "operand", "word", rules.unsigned(value, 16))


def _if_items(item: object, context: bpy.types.Context) -> list[_EnumItem]:
    """The IF type dropdown's items."""
    return _clause_items(_vocab(context.scene), "if", int(item.if_type))


def _and_items(item: object, context: bpy.types.Context) -> list[_EnumItem]:
    """The AND type dropdown's items."""
    return _clause_items(_vocab(context.scene), "and", int(item.kind))


def _then_items(item: object, context: bpy.types.Context) -> list[_EnumItem]:
    """The THEN type dropdown's items."""
    return _clause_items(_vocab(context.scene), "then", int(item.action_type))


def _object_1_items(item: object, context: bpy.types.Context) -> list[_EnumItem]:
    """The first IF object dropdown's items."""
    return _object_items(context.scene, _get_if_object_1(item), then=False)


def _object_2_items(item: object, context: bpy.types.Context) -> list[_EnumItem]:
    """The second IF object dropdown's items."""
    return _object_items(context.scene, _get_if_object_2(item), then=False)


def _target_items(item: object, context: bpy.types.Context) -> list[_EnumItem]:
    """The THEN target dropdown's items."""
    return _object_items(context.scene, _get_target(item), then=True)


def _finish_items(item: object, context: bpy.types.Context) -> list[_EnumItem]:
    """The finish result dropdown's items."""
    vocab = _vocab(context.scene)
    names = vocab.get("finish_results") if vocab is not None else None
    return _special_items(vocab, "finish_results", names, _get_finish(item))


def _property_items(item: object, context: bpy.types.Context) -> list[_EnumItem]:
    """The change property dropdown's items."""
    vocab = _vocab(context.scene)
    code = _get_property(item)
    key = (id(vocab), "change_properties", code)
    cached = _SPECIAL_ITEMS.get(key)
    if cached is not None:
        return cached
    items: list[_EnumItem] = []
    entries = vocab.get("change_properties") if vocab is not None else None
    if isinstance(entries, list):
        for entry in entries:
            if isinstance(entry, dict):
                item_code = int(entry.get("code", -1))
                items.append((str(item_code), str(entry.get("name", item_code)), "", item_code))
    if not any(item[3] == code for item in items):
        items.append(("raw", f"raw {code}", "", code))
    _SPECIAL_ITEMS[key] = items
    return items


class StuntAnd(bpy.types.PropertyGroup):
    """One AND clause's raw fields."""

    kind: bpy.props.IntProperty(name="AND type", default=0, min=0, max=255)
    operand: bpy.props.IntProperty(name="Operand", default=0, min=0, max=65535)

    kind_enum: bpy.props.EnumProperty(
        name="AND",
        items=_and_items,
        get=_get_kind,
        set=_set_kind,
    )

    word: bpy.props.IntProperty(
        name="Word",
        get=_get_and_word,
        set=_set_and_word,
        min=0,
        max=65535,
    )
    flag: bpy.props.IntProperty(
        name="Flag",
        get=_get_and_flag,
        set=_set_and_flag,
        min=-128,
        max=127,
    )
    flag_value: bpy.props.IntProperty(
        name="Value",
        get=_get_and_flag_value,
        set=_set_and_flag_value,
        min=-128,
        max=127,
    )
    seconds: bpy.props.FloatProperty(
        name="Seconds",
        get=_get_and_seconds,
        set=_set_and_seconds,
        precision=2,
        min=0.0,
    )
    mph: bpy.props.FloatProperty(
        name="Mph",
        get=_get_and_mph,
        set=_set_and_mph,
        precision=1,
        min=0.0,
    )


class StuntThen(bpy.types.PropertyGroup):
    """One THEN slot's raw fields."""

    action_type: bpy.props.IntProperty(name="Action type", default=0, min=0, max=255)
    target: bpy.props.IntProperty(name="Target", default=0, min=-128, max=127)
    secondary_operand: bpy.props.IntProperty(name="Secondary operand", default=0, min=0, max=255)
    operand: bpy.props.IntProperty(name="Operand", default=0, min=0, max=65535)
    sound_flags: bpy.props.IntProperty(name="Sound flags", default=0, min=0, max=255)
    sound_output: bpy.props.IntProperty(name="Sound output", default=0, min=0, max=255)

    action_enum: bpy.props.EnumProperty(
        name="THEN",
        items=_then_items,
        get=_get_action_type,
        set=_set_action_type,
    )
    target_enum: bpy.props.EnumProperty(
        name="Target",
        items=_target_items,
        get=_get_target,
        set=_set_target,
    )
    seconds: bpy.props.FloatProperty(
        name="Seconds",
        get=_get_then_seconds,
        set=_set_then_seconds,
        precision=2,
        min=0.0,
    )
    time_minutes: bpy.props.FloatProperty(
        name="Time",
        get=_get_time_minutes,
        set=_set_time_minutes,
        precision=2,
        min=0.0,
        max=1440.0,
    )
    finish_enum: bpy.props.EnumProperty(
        name="Finish",
        items=_finish_items,
        get=_get_finish,
        set=_set_finish,
    )
    property_enum: bpy.props.EnumProperty(
        name="Property",
        items=_property_items,
        get=_get_property,
        set=_set_property,
    )
    change_value: bpy.props.IntProperty(
        name="Value",
        get=_get_change_value,
        set=_set_change_value,
        min=-2_147_483_648,
        max=2_147_483_647,
    )
    loop: bpy.props.BoolProperty(name="Loop", get=_get_loop, set=_set_loop)
    channel: bpy.props.IntProperty(
        name="Channel",
        get=_get_channel,
        set=_set_channel,
        min=1,
        max=2,
    )
    volume: bpy.props.IntProperty(
        name="Volume",
        get=_get_volume,
        set=_set_volume,
        min=1,
        max=4,
    )
    pilot_only: bpy.props.BoolProperty(name="Pilot only", get=_get_pilot_only, set=_set_pilot_only)
    tape_only: bpy.props.BoolProperty(name="Tape only", get=_get_tape_only, set=_set_tape_only)
    word: bpy.props.IntProperty(
        name="Word",
        get=_get_then_word,
        set=_set_then_word,
        min=0,
        max=65535,
    )
    flag: bpy.props.IntProperty(
        name="Flag",
        get=_get_then_flag,
        set=_set_then_flag,
        min=0,
        max=255,
    )
    flag_value: bpy.props.IntProperty(
        name="Value",
        get=_get_then_flag_value,
        set=_set_then_flag_value,
        min=-128,
        max=127,
    )
    signed_word: bpy.props.IntProperty(
        name="Value",
        get=_get_signed_word,
        set=_set_signed_word,
    )


class StuntEvent(bpy.types.PropertyGroup):
    """One event's raw fields and its AND and THEN items."""

    if_type: bpy.props.IntProperty(name="IF type", default=0, min=0, max=255)
    if_object_1: bpy.props.IntProperty(name="Object 1", default=0, min=-128, max=127)
    if_object_2: bpy.props.IntProperty(name="Object 2", default=0, min=-128, max=127)
    if_operand: bpy.props.IntProperty(name="Operand", default=0, min=0, max=65535)
    if_flags: bpy.props.IntProperty(name="Flags", default=0, min=0, max=255)
    ands: bpy.props.CollectionProperty(type=StuntAnd)
    thens: bpy.props.CollectionProperty(type=StuntThen)

    if_enum: bpy.props.EnumProperty(
        name="IF",
        items=_if_items,
        get=_get_if_type,
        set=_set_if_type,
    )
    object_1_enum: bpy.props.EnumProperty(
        name="Object",
        items=_object_1_items,
        get=_get_if_object_1,
        set=_set_if_object_1,
    )
    object_2_enum: bpy.props.EnumProperty(
        name="Hit object",
        items=_object_2_items,
        get=_get_if_object_2,
        set=_set_if_object_2,
    )
    if_seconds: bpy.props.FloatProperty(
        name="Seconds",
        get=_get_if_seconds,
        set=_set_if_seconds,
        precision=2,
        min=0.0,
    )
    if_count: bpy.props.IntProperty(
        name="Count",
        get=_get_if_count,
        set=_set_if_count,
        min=0,
        max=65535,
    )
    one_shot: bpy.props.BoolProperty(
        name="One Shot",
        get=_get_one_shot,
        set=_set_one_shot,
    )


class STUNTSET_UL_events(bpy.types.UIList):  # noqa: N801
    """The set events list."""

    def draw_item(
        self,
        context: bpy.types.Context,
        layout: bpy.types.UILayout,
        _data: object,
        item: object,
        _icon: int,
        _active_data: object,
        _active_propname: str,
        index: int,
    ) -> None:
        """Draw one event's summary row."""
        vocab = _vocab(context.scene)
        if vocab is None:
            text = f"{index}: if {int(item.if_type)}"
        else:
            text = f"{index}: {rules.describe(vocab, event_to_dict(item))}"
        layout.label(text=text)


class STUNTSET_OT_event_add(bpy.types.Operator):  # noqa: N801
    """Append an empty event to the scene."""

    bl_idname = "stuntset.event_add"
    bl_label = "Add set event"
    bl_options = {"UNDO"}  # noqa: RUF012

    def execute(self, context: bpy.types.Context) -> set[str]:
        """Append an empty event, refusing past the authoring limit."""
        events = context.scene.stuntreel_events
        if len(events) >= rules.MAX_EVENTS:
            self.report({"ERROR"}, f"At most {rules.MAX_EVENTS} events fit")
            return {"CANCELLED"}
        dict_to_event(events.add(), rules.empty_event())
        context.scene.stuntreel_event_index = len(events) - 1
        return {"FINISHED"}


class STUNTSET_OT_event_remove(bpy.types.Operator):  # noqa: N801
    """Remove the active event from the scene."""

    bl_idname = "stuntset.event_remove"
    bl_label = "Remove set event"
    bl_options = {"UNDO"}  # noqa: RUF012

    def execute(self, context: bpy.types.Context) -> set[str]:
        """Remove the active event."""
        events = context.scene.stuntreel_events
        index = context.scene.stuntreel_event_index
        if 0 <= index < len(events):
            events.remove(index)
        context.scene.stuntreel_event_index = max(0, min(index, len(events) - 1))
        return {"FINISHED"}


def _draw_if_operands(
    layout: bpy.types.UILayout,
    item: object,
    entry: dict[str, object],
) -> None:
    """Draw the operand widgets an IF clause lists."""
    operands = entry.get("operands")
    if not isinstance(operands, list):
        return
    for operand in operands:
        if not isinstance(operand, dict):
            continue
        kind = operand.get("kind")
        if kind == "object_if":
            name = "object_1_enum" if operand.get("field") == "if_object_1" else "object_2_enum"
            layout.prop(item, name)
        elif kind == "ticks":
            layout.prop(item, "if_seconds")
        elif kind == "count":
            layout.prop(item, "if_count")


_AND_WIDGETS = {
    "ticks": "seconds",
    "event": "word",
    "flag": "flag",
    "flag_value": "flag_value",
    "mph": "mph",
}


def _draw_and_operands(
    layout: bpy.types.UILayout,
    item: object,
    entry: dict[str, object],
) -> None:
    """Draw the operand widgets an AND clause lists."""
    operands = entry.get("operands")
    if not isinstance(operands, list):
        return
    for operand in operands:
        if isinstance(operand, dict):
            name = _AND_WIDGETS.get(str(operand.get("kind")))
            if name is not None:
                layout.prop(item, name)


def _draw_then_operands(
    layout: bpy.types.UILayout,
    item: object,
    vocab: dict[str, object],
    entry: dict[str, object],
) -> None:
    """Draw the operand widgets a THEN clause lists."""
    operands = entry.get("operands")
    if not isinstance(operands, list):
        return
    for operand in operands:
        if not isinstance(operand, dict):
            continue
        kind = operand.get("kind")
        if kind in ("money", "percent"):
            layout.prop(item, "signed_word")
        elif kind == "sound":
            layout.prop(item, "word")
        elif kind == "sound_flags":
            layout.prop(item, "loop")
            layout.prop(item, "channel")
            layout.prop(item, "volume")
        elif kind == "sound_output":
            layout.prop(item, "pilot_only")
            layout.prop(item, "tape_only")
        elif kind == "object_then":
            layout.prop(item, "target_enum")
        elif kind == "time_of_day":
            layout.prop(item, "time_minutes")
            label = rules.format_time_of_day(_read_field(item, _THEN_FIELDS, "operand", "word"))
            layout.label(text=label)
        elif kind == "finish":
            layout.prop(item, "finish_enum")
        elif kind == "change_property":
            layout.prop(item, "property_enum")
        elif kind == "change_value":
            layout.prop(item, "change_value")
            label = rules.change_display(
                vocab,
                int(item.secondary_operand),
                int(item.change_value),
            )
            layout.label(text=label)
        elif kind == "ticks":
            layout.prop(item, "seconds")
        elif kind == "flag":
            layout.prop(item, "flag")
        elif kind == "flag_value":
            layout.prop(item, "flag_value")


def _draw_raw(layout: bpy.types.UILayout, item: object) -> None:
    """Draw every clause's raw integer fields."""
    for field in _IF_FIELDS:
        layout.prop(item, field)
    for index in range(rules.AND_CLAUSES):
        clause_item = item.ands[index]
        for field in _AND_FIELDS:
            layout.prop(clause_item, field)
    for index in range(rules.THEN_SLOTS):
        slot = item.thens[index]
        for field in _THEN_FIELDS:
            layout.prop(slot, field)


class STUNTSET_PT_events(bpy.types.Panel):  # noqa: N801
    """The Stunt Set sidebar's events panel."""

    bl_space_type = "VIEW_3D"
    bl_region_type = "UI"
    bl_category = "Stunt Set"
    bl_label = "Set events"

    def draw(self, context: bpy.types.Context) -> None:
        """Draw the event list and the active event's clauses."""
        layout = self.layout
        scene = context.scene
        vocab = _vocab(scene)
        events = scene.stuntreel_events
        row = layout.row()
        row.template_list(
            "STUNTSET_UL_events",
            "",
            scene,
            "stuntreel_events",
            scene,
            "stuntreel_event_index",
        )
        buttons = row.column(align=True)
        buttons.operator("stuntset.event_add", icon="ADD", text="")
        buttons.operator("stuntset.event_remove", icon="REMOVE", text="")
        if not len(events):
            return
        index = min(max(scene.stuntreel_event_index, 0), len(events) - 1)
        item = events[index]
        layout.prop(item, "one_shot")
        if vocab is None:
            layout.label(text="Re-import the set to load the rule vocabulary")
            _draw_raw(layout, item)
            return
        box = layout.box()
        box.prop(item, "if_enum")
        entry = rules.clause(vocab, "if", int(item.if_type))
        if entry is not None:
            _draw_if_operands(box, item, entry)
        for and_index in range(rules.AND_CLAUSES):
            clause_item = item.ands[and_index]
            box = layout.box()
            box.label(text=f"AND {and_index + 1}")
            box.prop(clause_item, "kind_enum")
            entry = rules.clause(vocab, "and", int(clause_item.kind))
            if entry is not None:
                _draw_and_operands(box, clause_item, entry)
        for then_index in range(rules.THEN_SLOTS):
            slot = item.thens[then_index]
            box = layout.box()
            box.label(text=f"THEN {then_index + 1}")
            box.prop(slot, "action_enum")
            entry = rules.clause(vocab, "then", int(slot.action_type))
            if entry is not None:
                _draw_then_operands(box, slot, vocab, entry)


CLASSES = (
    StuntAnd,
    StuntThen,
    StuntEvent,
    STUNTSET_UL_events,
    STUNTSET_OT_event_add,
    STUNTSET_OT_event_remove,
    STUNTSET_PT_events,
)


def register() -> None:
    """Register the event classes and the scene's event collection."""
    for cls in CLASSES:
        bpy.utils.register_class(cls)
    bpy.types.Scene.stuntreel_events = bpy.props.CollectionProperty(type=StuntEvent)
    bpy.types.Scene.stuntreel_event_index = bpy.props.IntProperty()


def unregister() -> None:
    """Remove the scene's event properties and the event classes."""
    del bpy.types.Scene.stuntreel_events
    del bpy.types.Scene.stuntreel_event_index
    for cls in reversed(CLASSES):
        bpy.utils.unregister_class(cls)
