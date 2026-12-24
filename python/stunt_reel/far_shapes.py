"""The scene tree's far stand-in shapes, their finer shapes, and the default open models' rules."""

from __future__ import annotations

from collections import Counter
from dataclasses import dataclass
lazy from collections.abc import Iterable, Mapping
lazy from collections.abc import Set as AbstractSet

from stunt_reel import scene_tree

_SEED_RECIPES = frozenset({"building", "islet"})
_RELATIONS = ("one", "copies", "group", "varies", "none")


@dataclass(frozen=True)
class StandIn:
    """One far stand-in shape and the finer shapes its nodes replace it with."""

    far: int
    relation: str
    finer: tuple[int, ...]
    placed: int


@dataclass(frozen=True)
class Model:
    """What the default pack order draws for a shape id."""

    source: str
    name: str
    kind: str = ""
    seed: int = 0
    yaw: int = 0


def stand_ins(seg: bytes, root: int = 0) -> list[StandIn]:
    """Every far stand-in shape the tree visits, ascending by far id."""
    sets_by_far = scene_tree.stand_in_sets(seg, root)
    placed = Counter(
        placement.obj for placement in scene_tree.placements(seg, root) if placement.stand_in
    )
    rows: list[StandIn] = []
    for far in sorted(sets_by_far):
        sets = sets_by_far[far]
        finer = tuple(sorted({entry[0] for entries in sets for entry in entries}))
        if len(sets) > 1:
            relation = "varies"
        else:
            (only,) = sets
            if not only:
                relation = "none"
            elif len(only) == 1:
                relation = "one"
            elif len({entry[0] for entry in only}) == 1:
                relation = "copies"
            else:
                relation = "group"
        rows.append(StandIn(far, relation, finer, placed[far]))
    return rows


def to_csv(rows: Iterable[StandIn]) -> str:
    """The CSV text: header, LF line ends, hex ids and space-separated finer ids."""
    lines = ["far,relation,finer,placed"]
    for row in rows:
        finer = " ".join(f"0x{shape_id:04X}" for shape_id in row.finer)
        lines.append(f"0x{row.far:04X},{row.relation},{finer},{row.placed}")
    return "\n".join(lines) + "\n"


def from_csv(text: str) -> list[StandIn]:
    """The rows of :func:`to_csv` text."""
    lines = text.splitlines()
    if not lines or lines[0] != "far,relation,finer,placed":
        raise ValueError("far-shapes CSV must start with far,relation,finer,placed")
    rows: list[StandIn] = []
    for line in lines[1:]:
        if not line:
            continue
        fields = line.split(",")
        if len(fields) != 4 or fields[1] not in _RELATIONS:
            raise ValueError(f"bad far-shapes CSV row: {line!r}")
        rows.append(
            StandIn(
                int(fields[0], 16),
                fields[1],
                tuple(int(token, 16) for token in fields[2].split()),
                int(fields[3]),
            )
        )
    return rows


def pair_mismatch(far: Model | None, near: Model | None) -> str | None:
    """``"model"``, ``"seed"`` or ``None`` for one far/near pair."""
    if far is None or near is None:
        return "model"
    if far.source == "recipe" and near.source == "recipe":
        if far.name != near.name or far.kind != near.kind:
            return "model"
        if far.name in _SEED_RECIPES and far.seed != near.seed:
            return "seed"
        return None
    if far.source == "legacy" and near.source == "legacy":
        return None if far.name == near.name else "model"
    return "model"


def family(model: Model | None) -> str | None:
    """The model's family: a recipe name, or a legacy generator's leading segments."""
    if model is None:
        return None
    if model.source == "recipe":
        return model.name
    if model.source == "legacy":
        parts = model.name.split(":")
        if parts[0] in {"scenery", "prop"} and len(parts) > 1:
            return ":".join(parts[:2])
        return parts[0]
    return None


def group_mismatch(far: Model | None, members: Iterable[Model | None]) -> bool:
    """Whether ``far``'s family matches none of the members that have a row."""
    if far is None:
        return False
    families = [family(member) for member in members if member is not None]
    if not families:
        return False
    far_family = family(far)
    return far_family is None or far_family not in families


def _draws(model: Model | None) -> str:
    """What a model draws, for the mismatch messages."""
    if model is None:
        return "no row"
    if model.source == "recipe":
        return f"recipe {model.name} kind={model.kind} seed={model.seed}"
    if model.source == "legacy":
        return f"legacy {model.name} (yaw {model.yaw})"
    if model.source == "asset":
        return f"asset {model.name}"
    return model.source if model.source == "box" else f"{model.source} {model.name}"


def _group_message(row: StandIn, models: Mapping[int, Model]) -> str:
    """The group mismatch message, one id per member family."""
    far_family = family(models.get(row.far))
    members: dict[str | None, int] = {}
    for member_id in row.finer:
        model = models.get(member_id)
        if model is None:
            continue
        members.setdefault(family(model), member_id)
    listed = ", ".join(
        f"{name if name is not None else 'none'} (0x{member_id:04X})"
        for name, member_id in members.items()
    )
    far_name = far_family if far_family is not None else "none"
    return f"0x{row.far:04X}: family {far_name} matches none of its members: {listed}"


def mismatches(
    rows: Iterable[StandIn], models: Mapping[int, Model], exempt: AbstractSet[int]
) -> dict[int, str]:
    """The far ids whose open model misses the near one, ascending, with a message each."""
    found: dict[int, str] = {}
    for row in sorted(rows, key=lambda item: item.far):
        if row.relation == "none":
            continue
        if row.relation == "one":
            near_id = row.finer[0]
            if row.far in exempt or near_id in exempt:
                continue
            far_model = models.get(row.far)
            near_model = models.get(near_id)
            mismatch = pair_mismatch(far_model, near_model)
            if mismatch == "model":
                found[row.far] = (
                    f"0x{row.far:04X}: far draws {_draws(far_model)}, "
                    f"near 0x{near_id:04X} draws {_draws(near_model)}; copy the near row"
                )
            elif mismatch == "seed" and far_model is not None and near_model is not None:
                found[row.far] = (
                    f"0x{row.far:04X}: seed {far_model.seed}, near 0x{near_id:04X} has seed "
                    f"{near_model.seed}; give the far row the near row's seed"
                )
        else:
            members = [models.get(member_id) for member_id in row.finer]
            if group_mismatch(models.get(row.far), members):
                found[row.far] = _group_message(row, models)
    return found
