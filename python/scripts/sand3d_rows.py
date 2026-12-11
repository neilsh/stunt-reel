#!/usr/bin/env python3
"""Scaffold a sand3d family's rows, or list the family's prop ids.

Usage: ``mise run sand3d-rows -- --family F [--ids 0x..,0x..] [--list]``. A family is one
template, ``assets/packs/sand3d/templates/<family>.py``, whose head function
``<family>(L, W, H, *, budget, seed=0, ...)`` draws a model, and one rows file
``assets/packs/sand3d/rows/<family>.toml`` with a ``[[row]]`` per prop id. ``--list`` prints
the ids of ``data/open/props/`` whose ``generator`` belongs to the family and that have a
triangle count in ``data/open/shapes.csv``; otherwise each id gets a row whose ``seed`` is
the id and whose remaining parameters are the template's defaults, skipping an id the pack
already has a row for. ``docs/howto/write-a-sand3d-family-template.md`` describes the
template.

Exit status: 0; 1 for an unknown family, a missing template or function, or a bad ``--ids``.
"""

import argparse
import ast
import json
import sys
from pathlib import Path

from stunt_reel import open_props, sand3d_pack

REPO_ROOT = Path(__file__).resolve().parents[2]
PACK = REPO_ROOT / "assets/packs/sand3d"
OPEN = REPO_ROOT / "data/open"
#: Each family's generator names: a prop whose generator is one of these, or starts with one
#: followed by ":", belongs to the family.
FAMILIES: dict[str, tuple[str, ...]] = {
    "car": ("vehicle:sports", "vehicle:van", "vehicle:pickup", "vehicle:limo", "vehicle:sedan"),
    "house": ("lot:house",),
    "tower": ("building:tower",),
    "tree": (
        "tree:lowpoly:round",
        "tree:lowpoly:pine",
        "tree:lowpoly:clump",
        "tree:lowpoly:palm",
        "tree:lowpoly:poplar",
    ),
    "boat": ("boat", "vehicle:sailboat", "vehicle:rowboat", "vehicle:tugboat", "vehicle:riverboat"),
}


class Sand3dRowsError(Exception):
    """A family, template or id the scaffold cannot use."""


def _hex(ident: int) -> str:
    """`ident` as the open-model tables spell it, such as ``0x3E13``."""
    return f"0x{ident:04X}"


def _prefixes(family: str) -> tuple[str, ...]:
    """`family`'s generator names.

    Raises:
        Sand3dRowsError: when `family` is not in :data:`FAMILIES`.
    """
    if family not in FAMILIES:
        families = ", ".join(FAMILIES)
        raise Sand3dRowsError(f"no family {family}; the families are {families}")
    return FAMILIES[family]


def family_ids(family: str) -> list[int]:
    """The ids of ``OPEN``'s props whose generator is `family`'s, ascending, measured by
    ``shapes.csv``.

    An id with no triangle count is left out, with a line on stderr.

    Raises:
        Sand3dRowsError: when `family` is not in :data:`FAMILIES`.
    """
    prefixes = _prefixes(family)
    inputs = sand3d_pack.budget_inputs(OPEN / "shapes.csv")
    ids: list[int] = []
    for _, row in open_props.read_rows(OPEN):
        generator = row.get("generator")
        ident = row.get("id")
        if (
            isinstance(generator, str)
            and isinstance(ident, int)
            and any(generator == name or generator.startswith(f"{name}:") for name in prefixes)
        ):
            if ident in inputs:
                ids.append(ident)
            else:
                print(
                    f"{_hex(ident)}: no tris in data/open/shapes.csv; left out",
                    file=sys.stderr,
                )
    return sorted(ids)


def parse_ids(text: str) -> list[int]:
    """The ids in `text`, comma-separated hex with a ``0x`` prefix, ascending and once each.

    Raises:
        Sand3dRowsError: when a part is not a ``0x``-prefixed hex id.
    """
    ids: list[int] = []
    for part in text.split(","):
        if not part.startswith("0x"):
            raise Sand3dRowsError(f"{part}: an id needs a 0x prefix")
        try:
            ids.append(int(part, 16))
        except ValueError as e:
            raise Sand3dRowsError(f"{part}: not a hex id") from e
    return sorted(set(ids))


def template_defaults(family: str) -> dict[str, object]:
    """The defaults of ``PACK/templates/<family>.py``'s top-level `family` function, keyword-only
    and in order, except ``budget`` and ``seed``.

    Raises:
        Sand3dRowsError: when the template or its function is missing, or a default is not a
            Python literal.
    """
    relative = Path("templates") / f"{family}.py"
    path = PACK / relative
    if not path.is_file():
        raise Sand3dRowsError(f"no template {relative.as_posix()}")
    module = ast.parse(path.read_text(encoding="utf-8"), filename=str(path))
    function = next(
        (node for node in module.body if isinstance(node, ast.FunctionDef) and node.name == family),
        None,
    )
    if function is None:
        raise Sand3dRowsError(f"{relative.as_posix()} has no {family} function")
    values: dict[str, object] = {}
    for arg, default in zip(function.args.kwonlyargs, function.args.kw_defaults, strict=True):
        if arg.arg in {"budget", "seed"} or default is None:
            continue
        try:
            values[arg.arg] = ast.literal_eval(default)
        except ValueError as e:
            raise Sand3dRowsError(
                f"{relative.as_posix()}: {arg.arg}'s default is no literal"
            ) from e
    return values


def _value(value: object) -> str:
    """`value` as TOML: a bool as ``true``/``false``, a string JSON-quoted, a number as ``repr``.

    Raises:
        Sand3dRowsError: when `value` is none of those.
    """
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, str):
        return json.dumps(value)
    if isinstance(value, int | float):
        return repr(value)
    raise Sand3dRowsError(f"cannot write {value!r} as a TOML value")


def _header(family: str) -> str:
    """The two lines a new rows file opens with."""
    return (
        f"# The {family} family's rows: templates/{family}.py draws each id "
        "(docs/howto/write-a-sand3d-family-template.md).\n"
        f"# `mise run sand3d-rows -- --family {family}` scaffolds a row per id; "
        "fill its params from the shape's sheet.\n"
    )


def _row_text(family: str, ident: int, defaults: dict[str, object]) -> str:
    """One ``[[row]]``: `ident`'s seed, then `defaults` in order, as an inline table."""
    params = {"seed": ident, **defaults}
    table = ", ".join(f"{key} = {_value(value)}" for key, value in params.items())
    return (
        "[[row]]\n"
        f"id = {_hex(ident)}\n"
        f'program = "templates/{family}.py"\n'
        f'entry = "{family}"\n'
        f"params = {{ {table} }}\n"
    )


def scaffold(family: str, ids: list[int]) -> int:
    """Appends a row for each of `ids` the pack lacks to ``PACK/rows/<family>.toml``, in order;
    the number added.

    Raises:
        Sand3dRowsError: when the template is missing or a default is not a TOML value.
    """
    defaults = template_defaults(family)
    existing = {row.id for row in sand3d_pack.read_rows(PACK)}
    new: list[int] = []
    for ident in sorted(set(ids)):
        if ident in existing:
            print(f"{_hex(ident)}: already has a row", file=sys.stderr)
        else:
            new.append(ident)
    if not new:
        return 0
    path = PACK / "rows" / f"{family}.toml"
    if path.is_file():
        text = path.read_text(encoding="utf-8")
        if not text.endswith("\n"):
            text += "\n"
    else:
        path.parent.mkdir(parents=True, exist_ok=True)
        text = _header(family)
    text += "".join(f"\n{_row_text(family, ident, defaults)}" for ident in new)
    path.write_text(text, encoding="utf-8", newline="\n")
    return len(new)


def main(argv: list[str]) -> int:
    """The ``sand3d-rows`` command; the exit status."""
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--family", required=True, help="the family, such as car")
    parser.add_argument("--ids", help="comma-separated 0x-prefixed ids, such as 0x3E13")
    parser.add_argument("--list", action="store_true", help="print the family's ids, write nothing")
    args = parser.parse_args(argv)
    try:
        _prefixes(args.family)
        if args.list:
            print(",".join(_hex(ident) for ident in family_ids(args.family)))
            return 0
        ids = parse_ids(args.ids) if args.ids is not None else family_ids(args.family)
        added = scaffold(args.family, ids)
    except Sand3dRowsError as e:
        print(f"sand3d-rows: {e}", file=sys.stderr)
        return 1
    print(f"sand3d-rows: {added} rows added to rows/{args.family}.toml")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
