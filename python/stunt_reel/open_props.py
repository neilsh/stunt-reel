"""The ``data/open/props/`` group files: which file a prop row lives in, and reading them all.

Each ``<group>.toml`` file opens with ``group = "<group>"`` and holds its ``[[prop]]`` rows in
ascending id order.
``group_of`` is the rule for where an id lives; ``tests/test_open_props.py`` holds every
committed row to it.
``pack_files`` and ``pack_names`` find the ``data/open/packs/`` table files, a pack being one
file or a folder.
"""

import csv
import tomllib
from typing import Any
lazy from pathlib import Path

#: Every group file, with what it holds.
GROUPS: dict[str, str] = {
    "actors-billboard": "the actors' billboard rows, split out when actors outgrew 24 KiB",
    "actors-boat": "the actors' boat rows, split out when actors outgrew 24 KiB",
    "actors-bridge": "the actors' bridge rows, split out when actors outgrew 24 KiB",
    "actors-fence": "the actors' fence rows, split out when actors outgrew 24 KiB",
    "actors-flag": "the actors' flag rows, split out when actors outgrew 24 KiB",
    "actors-plate": "the actors' plate rows, split out when actors outgrew 24 KiB",
    "actors-post": "the actors' post rows, split out when actors outgrew 24 KiB",
    "actors-pylon": "the actors' pylon rows, split out when actors outgrew 24 KiB",
    "actors-prop": "the actors' `prop:` street-furniture rows, split out when actors outgrew 24 KiB",
    "actors-tower": "the actors' tower rows, split out when actors outgrew 24 KiB",
    "actors-tree": "the actors' tree rows, split out when actors outgrew 24 KiB",
    "actors-wall": "the actors' wall rows, split out when actors outgrew 24 KiB",
    "actors-wires": "the actors' wires rows, split out when actors outgrew 24 KiB",
    "actors": "vault and actor shapes that are no vehicle or letter: eggs, birds, the camera rig, plates, spheres",
    "actors-building": "the actors' building rows, split out when actors outgrew 24 KiB",
    "actors-flat": "the actors' flat ground and fill rows, split out when actors outgrew 24 KiB",
    "actors-dock": "the actors' dock and pier rows, split out when actors outgrew 24 KiB",
    "actors-scenery": "the actors' one-off scenery rows (#2121), split out when actors outgrew 24 KiB",
    "actors-letters": "the block letters and symbols, drawn by letter generators",
    "actors-ramp": "the actors' ramp rows, split out when actors outgrew 24 KiB",
    "actors-rock": "the actors' rock rows, split out when actors outgrew 24 KiB",
    "buildings": "buildings, hangars, churches and small building props",
    "buildings-lots": "house lots and town blocks",
    "ground-fill": "flat fields, patches, triangles and fills that are not road or water",
    "ground-roads": "flat roads, highways, runways and grey paving",
    "ground-water": "flat coasts, lakes and water",
    "hills": "hills and rock mounds",
    "markers": "flags, signs, pylons, totems, fingers, targets and the other MARKERS catalog shapes",
    "nature": "trees and bushes",
    "planes": "fixed-wing planes, the rows planes.toml dresses",
    "structures": "bridges, ramps, fences, walls, tunnels, towers, masts, docks, signs and stands",
    "vehicles-air": "helicopters, balloons, airships, UFOs and the paraglider",
    "vehicles-military": "tanks, missiles, guns and the rest of the MILITARY catalog",
    "vehicles-rail": "locomotives and rail cars",
    "vehicles-road": "cars, trucks, buses and other road vehicles",
    "vehicles-water": "ships and boats",
}

#: A file over this many bytes splits by kind into ``<group>-<kind>.toml``.
MAX_FILE_BYTES = 24 * 1024

STRUCTURE_CATEGORIES = frozenset(
    {
        "bridge",
        "fence and wall",
        "tunnel",
        "tower and mast",
        "water and dock",
        "sign and small prop",
        "stadium and stand",
    }
)
ROAD_GROUND = (
    "flat:road",
    "flat:highway",
    "flat:runways",
    "flat:air",
    "flat:plan:grey",
    "flat:plan:apron",
    "flat:plan:tar",
    "flat:plan:concrete",
    "flat:curve",
    "flat:fill:grey",
    "flat:triangle:grey",
    "flat:link",
    "flat:apron",
    "flat:spur",
    "flat:tile:grey",
    "flat:tile:none:grey",
    "flat:tile:none:moss",
)
WATER_GROUND = (
    "flat:coast",
    "flat:lake",
    "flat:fill:water",
    "flat:cut:water",
    "flat:tile:water",
    "flat:tile:field:water",
    "flat:tile:none:water",
)
AIR_KINDS = frozenset({"helicopter", "balloon", "zeppelin", "ufo", "paraglider", "satellite"})
#: ``actors`` kinds that hold their own ``actors-<kind>.toml``; the group outgrew 24 KiB.
ACTOR_SPLIT_KINDS = frozenset(
    {
        "building",
        "dock",
        "flat",
        "ramp",
        "rock",
        "scenery",
        "billboard",
        "boat",
        "bridge",
        "fence",
        "flag",
        "plate",
        "plate:outline",
        "post",
        "prop",
        "pylon",
        "sign",
        "tower",
        "tree",
        "wall",
        "wires",
    }
)


def _kind(generator: str) -> str:
    """The generator's kind: ``tank`` for ``vehicle:tank:olive``, ``tree`` for ``tree:round``."""
    parts = generator.split(":")
    return parts[1] if parts[0] == "vehicle" and len(parts) > 1 else parts[0]


def group_of(row: dict[str, Any], shape: dict[str, str] | None) -> str:
    """The group file ``row`` belongs in, given its ``shapes.csv`` row, when it has one."""
    generator = row.get("generator") or ""
    cls = row.get("class", "other")
    category = (shape or {}).get("category", "")
    res = (shape or {}).get("res", "")
    if "plane" in row:
        return "planes"
    if category == "flat piece":
        if generator.startswith(WATER_GROUND):
            return "ground-water"
        return "ground-roads" if generator.startswith(ROAD_GROUND) else "ground-fill"
    if category == "hill":
        return "structures" if generator.startswith("tunnel") else "hills"
    if category == "tree":
        return "nature"
    if generator.startswith("crater"):
        return "hills"
    if category == "town block" or (category == "building" and generator.startswith("lot:")):
        return "buildings-lots"
    if category == "building":
        return "buildings"
    if category in STRUCTURE_CATEGORIES:
        return "structures"
    kind = _kind(generator)
    if cls == "boat":
        return "vehicles-water"
    if kind in AIR_KINDS or cls == "plane":
        return "vehicles-air"
    if res == "MILITARY":
        return "vehicles-military"
    if res == "MARKERS":
        return "markers"
    if kind == "hill":
        return "hills"
    if kind in {"tunnel", "stadium", "stonehenge"}:
        return "structures"
    if cls == "train":
        return "vehicles-rail"
    if cls == "car" or generator.startswith("vehicle:"):
        return "vehicles-road"
    if cls == "building":
        return "buildings"
    if kind == "letter":
        return "actors-letters"
    if kind in ACTOR_SPLIT_KINDS:
        return f"actors-{kind}"
    return "actors"


def read_shapes(open_dir: Path) -> dict[int, dict[str, str]]:
    """``open_dir``'s ``shapes.csv`` rows by id."""
    with (open_dir / "shapes.csv").open(newline="", encoding="utf-8") as f:
        return {int(r["id"], 16): r for r in csv.DictReader(f)}


def prop_files(open_dir: Path) -> list[Path]:
    """The prop files of ``open_dir``: its ``props/*.toml`` in name order, else ``props.toml``."""
    folder = open_dir / "props"
    single = open_dir / "props.toml"
    if folder.is_dir():
        if single.exists():
            raise ValueError(f"{open_dir}: both props/ and props.toml; keep one")
        return sorted(folder.glob("*.toml"))
    return [single]


def read_rows(open_dir: Path) -> list[tuple[Path, dict[str, Any]]]:
    """Every ``[[prop]]`` row of ``open_dir`` with the file it came from, rejecting a repeated id."""
    rows: list[tuple[Path, dict[str, Any]]] = []
    seen: dict[int, Path] = {}
    for path in prop_files(open_dir):
        props = tomllib.loads(path.read_text(encoding="utf-8")).get("prop", [])
        if not isinstance(props, list):
            raise TypeError(f"{path}: prop must be an array of tables")
        for row in props:
            ident = row.get("id")
            if isinstance(ident, int) and ident in seen:
                raise ValueError(f"prop {ident:#06x} is in both {seen[ident].name} and {path.name}")
            if isinstance(ident, int):
                seen[ident] = path
            rows.append((path, row))
    return rows


#: A folder pack's header file, beside its ``<recipe>.toml`` row files.
PACK_HEADER = "pack.toml"


def pack_files(packs_dir: Path, name: str) -> list[Path]:
    """Pack *name*'s table files under *packs_dir*: ``<name>.toml``, or ``<name>/pack.toml``
    then the folder's other ``*.toml`` files in name order; empty when it has neither.

    Raises ValueError when it has both.
    """
    single = packs_dir / f"{name}.toml"
    folder = packs_dir / name
    if single.is_file() and folder.is_dir():
        raise ValueError(f"{packs_dir}: both {name}.toml and {name}/; keep one")
    if single.is_file():
        return [single]
    header = folder / PACK_HEADER
    if header.is_file():
        rest = sorted(p for p in folder.glob("*.toml") if p.name != PACK_HEADER)
        return [header, *rest]
    return []


def pack_names(packs_dir: Path) -> list[str]:
    """The table packs under *packs_dir*, sorted: each ``<name>.toml`` and each ``<name>/``
    holding ``pack.toml``."""
    return sorted(
        {p.stem for p in packs_dir.glob("*.toml")}
        | {p.parent.name for p in packs_dir.glob(f"*/{PACK_HEADER}")}
    )
