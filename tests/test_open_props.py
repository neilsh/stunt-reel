"""Each ``data/open/props/`` row is in the group file ``group_of`` names, and each file stays small."""

import re
import tomllib
from pathlib import Path

import pytest

from stunt_reel import open_props

ROOT = Path(__file__).resolve().parents[1]
OPEN = ROOT / "data" / "open"
FILES = sorted((OPEN / "props").glob("*.toml"))

PERSON_GENERATOR = re.compile(
    r"person:(standing|holding|camera|arms_out|hanging|running|kneeling):"
    r"(white|grey|black|red|yellow|tan|olive|blue|green|sky|brown)"
)


def _recipe_ids() -> set[int]:
    """The ids the ``stunt-gen`` pack has a ``[[recipe]]`` row for."""
    return {
        row["id"]
        for path in (OPEN / "packs" / "stunt-gen").glob("*.toml")
        for row in tomllib.loads(path.read_text(encoding="utf-8")).get("recipe", [])
    }


def test_every_group_has_its_file() -> None:
    assert {path.stem for path in FILES} == set(open_props.GROUPS)


@pytest.mark.parametrize("path", FILES, ids=lambda path: path.name)
def test_a_group_file_is_small_named_and_in_id_order(path: Path) -> None:
    data = tomllib.loads(path.read_text(encoding="utf-8"))
    assert data.get("group") == path.stem
    ids = [row["id"] for row in data["prop"]]
    assert ids == sorted(set(ids)), f"{path.name}: ids out of order or repeated"
    size = path.stat().st_size
    assert size <= open_props.MAX_FILE_BYTES, (
        f"{path.name} is {size} bytes: split it by kind into {path.stem}-<kind>.toml"
    )


def test_every_row_is_in_its_group_file() -> None:
    shapes = open_props.read_shapes(OPEN)
    recipes = _recipe_ids()
    misplaced = [
        f"{row['id']:#06x} is in {path.name}, belongs in {group}.toml"
        for path, row in open_props.read_rows(OPEN)
        if ("generator" in row or row["id"] not in recipes)
        and (group := open_props.group_of(row, shapes.get(row["id"]))) != path.stem
    ]
    assert not misplaced, "\n".join(misplaced)


def test_a_row_leaves_out_its_defaults() -> None:
    written = [
        f"{row['id']:#06x} {key}"
        for _, row in open_props.read_rows(OPEN)
        for key, default in (
            ("class", "other"),
            ("solid", False),
            ("pass_through", False),
            ("flat", False),
            ("sprite", False),
        )
        if row.get(key) is not None and row.get(key) == default
    ]
    assert not written, "rows restating a default:\n" + "\n".join(written)


def test_every_person_row_names_a_known_person_generator() -> None:
    wrong = [
        f"{row['id']:#06x} in {path.name}: {row.get('generator')!r}"
        for path, row in open_props.read_rows(OPEN)
        if row.get("class") == "person"
        and not PERSON_GENERATOR.fullmatch(row.get("generator") or "")
    ]
    assert not wrong, "person row naming an unknown person generator:\n" + "\n".join(wrong)


def test_every_plane_row_has_its_box_in_the_planes_file() -> None:
    planes = tomllib.loads((OPEN / "planes.toml").read_text(encoding="utf-8"))["plane"]
    boxes = tomllib.loads((OPEN / "props" / "planes.toml").read_text(encoding="utf-8"))["prop"]
    assert {p["id"] for p in planes} <= {b["id"] for b in boxes}


@pytest.mark.parametrize(
    ("plane_id", "wings", "tail", "engines"),
    [
        (0x7F0A, 1, "twin", []),
        (0x7F0C, 1, "conventional", []),
        (0x7F0D, 1, "twin", []),
        (0x7F10, 1, "conventional", []),
        (0x7F16, 1, "conventional", []),
        (0x7F17, 1, "twin", []),
        (0x7F21, 1, "t", ["jet"] * 3),
        (0x7F25, 1, "twin", ["prop"] * 2),
        (0x7F2D, 3, "conventional", ["prop"]),
        (0x7F2F, 1, "conventional", ["prop"] * 2),
    ],
)
def test_a_plane_has_its_aircrafts_wings_fins_and_engines(
    plane_id: int, wings: int, tail: str, engines: list[str]
) -> None:
    planes = tomllib.loads((OPEN / "planes.toml").read_text(encoding="utf-8"))["plane"]
    plane = next(p for p in planes if p["id"] == plane_id)
    drawn = [e["kind"] for e in plane.get("engines", []) for _ in range(1 + e.get("mirror", False))]
    assert (len(plane["wings"]), plane["tail"]["kind"], drawn) == (wings, tail, engines)


def test_both_layouts_at_once_are_refused(tmp_path: Path) -> None:
    (tmp_path / "props").mkdir()
    (tmp_path / "props.toml").write_text("", encoding="utf-8")
    with pytest.raises(ValueError, match=re.escape("both props/ and props.toml")):
        open_props.read_rows(tmp_path)


def test_an_id_in_two_files_is_refused(tmp_path: Path) -> None:
    folder = tmp_path / "props"
    folder.mkdir()
    row = "[[prop]]\nid = 0x0101\nmin = [0, 0, 0]\nmax = [1, 1, 1]\n"
    for name in ("a", "b"):
        (folder / f"{name}.toml").write_text(f'group = "{name}"\n{row}', encoding="utf-8")
    with pytest.raises(ValueError, match=re.escape("0x0101 is in both a.toml and b.toml")):
        open_props.read_rows(tmp_path)


# Rows whose box departs from shapes.csv, id to reason.
BOX_EXCEPTIONS = {
    0x0456: "far stand-in that keeps the box of 0x0455 (#3198)",
    0x045E: "far stand-in that keeps the box of 0x045D (#3198)",
    0x0739: "flat far stand-in laid on the ground (#3198)",
    0x073D: "flat far stand-in laid on the ground (#3198)",
    0x0741: "far stand-in that keeps the box of 0x0738 (#3198)",
    0x0105: "sprite, no shapes.csv box",
    0x0106: "sprite, no shapes.csv box",
    0x0107: "sprite, no shapes.csv box",
    0x010E: "tiny actor sized by hand",
    0x010F: "tiny actor sized by hand",
    **dict.fromkeys(
        [*range(0x0272, 0x0282), *range(0x02E8, 0x02F8), 0x0295, 0x0296, 0x0306],
        "far row of the red bridge, drawn in its near row's box (#3027)",
    ),
    **dict.fromkeys(
        [*range(0x02B4, 0x02B8), *range(0x02BB, 0x02C7)],
        "cable span of the red bridge, its box turned about x so the cable meets its tower (#3027)",
    ),
    **dict.fromkeys(
        [0x0292, 0x0293, 0x0294, 0x0303, 0x0304, 0x0305, 0x03CF, 0x03D8, 0x03D9],
        "red bridge deck, widened so that its cables' hangers land on it (#3027)",
    ),
    0x0215: "far stand-in of 0x0214, drawn in its box so it keeps its size at the swap (#3120)",
    0x023A: "far stand-in of 0x0234, drawn in its box so it keeps its size at the swap (#2345)",
    0x0241: "far stand-in of 0x023E, drawn in its box so it keeps its size at the swap (#3120)",
    0x0247: "far stand-in of 0x0246, drawn in its box so it keeps its size at the swap (#3120)",
    0x0252: "far stand-in of 0x0253, drawn in its box so it keeps its size at the swap (#3120)",
    0x0254: "far stand-in of 0x0255, drawn in its box so it keeps its size at the swap (#3120)",
    0x0256: "far stand-in of 0x0257, drawn in its box so it keeps its size at the swap (#3120)",
    0x0258: "far stand-in of 0x0259, drawn in its box so it keeps its size at the swap (#3120)",
    0x0311: "far stand-in of 0x0310, drawn in its box so it keeps its size at the swap (#3120)",
    0x0317: "far stand-in of 0x0316 with no depth, drawn in its box (#3070)",
    0x0353: "far stand-in of 0x0351, drawn in its box so it does not jump at the swap (#2358)",
    0x03A3: "far stand-in of 0x03A2 with no depth, drawn in its box (#3120)",
    0x03A4: "far stand-in of 0x03A2 with no depth, drawn in its box (#3120)",
    0x03A7: "far stand-in of 0x03A6 with no depth, drawn in its box (#3120)",
    0x03A8: "far stand-in of 0x03A6 with no depth, drawn in its box (#3120)",
    0x03AB: "far stand-in of 0x03AA with no depth, drawn in its box (#3120)",
    0x03AC: "far stand-in of 0x03AA with no depth, drawn in its box (#3120)",
    0x03AF: "far stand-in of 0x03AE with no depth, drawn in its box (#3120)",
    0x03B0: "far stand-in of 0x03AE with no depth, drawn in its box (#3120)",
    0x03B3: "far stand-in of 0x03B2 with no depth, drawn in its box (#3120)",
    0x03B4: "far stand-in of 0x03B2 with no depth, drawn in its box (#3120)",
    0x03DF: "far stand-in of 0x03E0, drawn in its box so it keeps its size at the swap (#3120)",
    0x03F2: "far stand-in of 0x03F5 with no depth, drawn with its thickness (#3136)",
    0x040C: "far stand-in of 0x040B, drawn in its box so it keeps its size at the swap (#3120)",
    0x040D: "far stand-in of 0x040B, drawn in its box so it keeps its size at the swap (#3120)",
    0x0451: "far stand-in of 0x0450, drawn in its box so it keeps its size at the swap (#3109)",
    0x0453: "far stand-in of 0x0452, drawn in its box so it keeps its size at the swap (#3109)",
    0x0578: "oil rig: a derrick 0.6 m above the platform box and a crane 1 m past it (#2338)",
    0x0579: "far stand-in of 0x0578, drawn in its box so it does not jump at the swap (#2338)",
    0x0590: "far stand-in of 0x058E, drawn in its box so it keeps its size at the swap (#3120)",
    0x0591: "far stand-in of 0x058F, drawn in its box so it keeps its size at the swap (#3120)",
    0x05A9: "far stand-in of 0x05A8, drawn in its box so it keeps its size at the swap (#3109)",
    0x05B0: "far pole row with no depth, drawn in a pole-wide box (#3133)",
    0x05B1: "far pole row with no depth, drawn in a pole-wide box (#3133)",
    0x05B2: "far pole row with no depth, drawn in a pole-wide box (#3133)",
    0x05BC: "far stand-in of 0x05BB, drawn in its box so it keeps its size at the swap (#3120)",
    0x05DA: "far stand-in of 0x05D9, drawn in its box so it keeps its size at the swap (#3109)",
    0x05E1: "far stand-in of 0x05E0, drawn in its box so it keeps its size at the swap (#3109)",
    0x0611: "far stand-in of 0x0610, drawn in its box so it keeps its size at the swap (#3120)",
    0x0614: "far stand-in of 0x0613, drawn in its box so it keeps its size at the swap (#3120)",
    0x0617: "far stand-in of 0x0616, drawn in its box so it keeps its size at the swap (#3120)",
    0x061A: "far stand-in of 0x0619, drawn in its box so it keeps its size at the swap (#3120)",
    0x061D: "far stand-in of 0x061C, drawn in its box so it keeps its size at the swap (#3120)",
    0x0620: "far stand-in of 0x061F, drawn in its box so it keeps its size at the swap (#3120)",
    0x0622: "far stand-in of 0x0621, drawn in its box so it keeps its size at the swap (#3120)",
    0x0625: "far stand-in of 0x0624, drawn in its box so it keeps its size at the swap (#3120)",
    0x0628: "far stand-in of 0x0627, drawn in its box so it keeps its size at the swap (#3120)",
    0x062B: "far stand-in of 0x062A, drawn in its box so it keeps its size at the swap (#3120)",
    0x062E: "far stand-in of 0x062D, drawn in its box so it keeps its size at the swap (#3120)",
    0x0631: "far stand-in of 0x0630, drawn in its box so it keeps its size at the swap (#3120)",
    0x0634: "far stand-in of 0x0633, drawn in its box so it keeps its size at the swap (#3120)",
    0x0637: "far stand-in of 0x0636, drawn in its box so it keeps its size at the swap (#3120)",
    0x063A: "far stand-in of 0x0639, drawn in its box so it keeps its size at the swap (#3120)",
    0x0651: "far stand-in of 0x0650 with no depth, drawn in its box (#2948)",
    0x0653: "far stand-in of 0x0652 with no depth, drawn in its box (#2948)",
    0x0655: "far stand-in of 0x0654 with no depth, drawn in its box (#2948)",
    0x0656: "far stand-in of 0x064E with no depth, drawn in its box (#2948)",
    0x0660: "far stand-in of 0x065F with no depth, drawn in its box (#3070)",
    0x0662: "far stand-in of 0x0661 with no depth, drawn in its box (#3070)",
    0x3C04: "letter absent from shapes.csv; box set by hand",
    0x3C05: "letter absent from shapes.csv; box set by hand",
    0x3C07: "letter absent from shapes.csv; box set by hand",
    0x3C08: "letter absent from shapes.csv; box set by hand",
    0x3C0A: "letter absent from shapes.csv; box set by hand",
    0x3C0F: "letter absent from shapes.csv; box set by hand",
    0x3C11: "letter absent from shapes.csv; box set by hand",
    0x3C32: "letter absent from shapes.csv; box set by hand",
    0x3C35: "letter absent from shapes.csv; box set by hand",
    0x3C41: "letter absent from shapes.csv; box set by hand",
    0x3C4E: "letter absent from shapes.csv; box set by hand",
    0x3C52: "letter absent from shapes.csv; box set by hand",
    0x3C53: "letter absent from shapes.csv; box set by hand",
    0x3C54: "letter absent from shapes.csv; box set by hand",
    0x3C55: "letter absent from shapes.csv; box set by hand",
    0x3C56: "letter absent from shapes.csv; box set by hand",
    0x3C57: "letter absent from shapes.csv; box set by hand",
    0x3C59: "letter absent from shapes.csv; box set by hand",
    0x3C5A: "letter absent from shapes.csv; box set by hand",
    0x3C61: "letter absent from shapes.csv; box set by hand",
    0x3C62: "letter absent from shapes.csv; box set by hand",
    0x3C63: "letter absent from shapes.csv; box set by hand",
    0x3C64: "letter absent from shapes.csv; box set by hand",
    0x3C65: "letter absent from shapes.csv; box set by hand",
    0x3C68: "letter absent from shapes.csv; box set by hand",
    0x3C6B: "letter absent from shapes.csv; box set by hand",
    0x3C6C: "letter absent from shapes.csv; box set by hand",
    0x3C6D: "letter absent from shapes.csv; box set by hand",
    0x3C6E: "letter absent from shapes.csv; box set by hand",
    0x3C6F: "letter absent from shapes.csv; box set by hand",
    0x3C78: "letter absent from shapes.csv; box set by hand",
    0x3C79: "letter absent from shapes.csv; box set by hand",
    0x3C7A: "letter absent from shapes.csv; box set by hand",
    0x3C7B: "letter absent from shapes.csv; box set by hand",
    0x3C7C: "letter absent from shapes.csv; box set by hand",
    0x3C7F: "letter absent from shapes.csv; box set by hand",
    0x3C83: "letter absent from shapes.csv; box set by hand",
    0x3C8F: "letter absent from shapes.csv; box set by hand",
    0x3C9D: "letter absent from shapes.csv; box set by hand",
    0x3CA7: "letter absent from shapes.csv; box set by hand",
    0x3CA9: "letter absent from shapes.csv; box set by hand",
    0x3CAF: "letter absent from shapes.csv; box set by hand",
    0x3CB3: "letter absent from shapes.csv; box set by hand",
    0x3CB4: "letter absent from shapes.csv; box set by hand",
    0x3D2D: "tiny actor sized by hand",
    0x4050: "the same oil rig as 0x0578 (#2338)",
    0x411E: "hand box kept until #2523 replaces the row",
    0x411F: "hand box kept until #2523 replaces the row",
    0x416A: "hand box kept until #2523 replaces the row",
    0x416D: "hand box kept until #2523 replaces the row",
}


def _expected_box(shape: dict[str, str]) -> tuple[list[float], list[float]] | None:
    if not shape["min_x"]:
        return None
    lo = [float(shape[k]) for k in ("min_x", "min_y", "min_z")]
    hi = [float(shape[k]) for k in ("max_x", "max_y", "max_z")]
    lift = float(shape["lift"] or 0)
    lo[1] += lift
    hi[1] += lift
    for axis in range(3):
        if hi[axis] - lo[axis] < 1e-6:
            lo[axis] -= 0.05
            hi[axis] += 0.05
    return lo, hi


def test_each_box_matches_its_shapes_row() -> None:
    shapes = open_props.read_shapes(OPEN)
    wrong, needless = [], []
    for path, row in open_props.read_rows(OPEN):
        ident = row["id"]
        if "min" not in row:
            continue  # takes its shapes.csv box when read
        expected = _expected_box(shapes[ident]) if ident in shapes else None
        matches = expected is not None and all(
            abs(row["min"][a] - expected[0][a]) <= 0.06
            and abs(row["max"][a] - expected[1][a]) <= 0.06
            for a in range(3)
        )
        if ident in BOX_EXCEPTIONS:
            if matches:
                needless.append(f"{ident:#06x}")
        elif not matches:
            wrong.append(f"{ident:#06x} in {path.name}: expected {expected}")
    assert not wrong, "box departs from shapes.csv:\n" + "\n".join(wrong)
    assert not needless, f"listed in BOX_EXCEPTIONS but matches shapes.csv: {needless}"


def test_a_flat_tile_at_ground_height_is_not_sunk_below_it() -> None:
    """A flat model stands on its box's floor, and the ground hides one over 0.1 m under it."""
    shapes = open_props.read_shapes(OPEN)
    sunk = []
    for _, row in open_props.read_rows(OPEN):
        shape = shapes.get(row["id"])
        if shape is None or not shape["min_y"] or shape["min_y"] != shape["max_y"]:
            continue
        height = float(shape["min_y"]) + float(shape["lift"] or 0)
        box = _expected_box(shape)
        assert box is not None
        floor = row["min"][1] if "min" in row else box[0][1]
        if abs(height) <= 0.1 and floor < -0.1:
            sunk.append(f"{row['id']:#06x}")
    assert not sunk, f"give these a min and max with a floor within 0.1 m of the ground: {sunk}"


def _marker_boxes(generator: str, kind: str) -> dict[int, tuple[list[float], list[float]]]:
    """Boxes of the rows the ``generator`` or the ``prod_tool`` recipe's ``kind`` draws."""
    rows = (OPEN / "packs" / "stunt-gen" / "prod_tool.toml").read_text(encoding="utf-8")
    ids = {r["id"] for r in tomllib.loads(rows)["recipe"] if r["params"]["kind"] == kind}
    ids |= {r["id"] for _, r in open_props.read_rows(OPEN) if r.get("generator") == generator}
    shapes = open_props.read_shapes(OPEN)
    boxes = {}
    for ident in ids:
        box = _expected_box(shapes[ident])
        assert box is not None, f"{ident:#06x} has no shapes.csv box"
        boxes[ident] = box
    return boxes


def test_a_plate_row_is_thin_on_one_axis() -> None:
    plates = _marker_boxes("plate:outline", "frame")
    assert plates
    for ident, (lo, hi) in plates.items():
        sizes = sorted(hi[a] - lo[a] for a in range(3))
        assert sizes[0] <= 0.1 + 1e-6 < sizes[1], f"{ident:#06x} sizes {sizes}"


# Scenery spheres lifted off the shape origin: the sphere fills its box, so it is centred on
# the box centre, not the origin. 0x0754's box is 1.96 x 1.96 x 1.98 m, so the cube check
# allows that 0.02 m rounding; it still checks the cube.
SPHERE_OFF_ORIGIN = frozenset({0x0261, 0x0754})
SPHERE_CUBE_TOLERANCE = 0.02


def test_a_sphere_row_is_a_centred_cube() -> None:
    spheres = _marker_boxes("sphere", "ball")
    assert spheres
    for ident, (lo, hi) in spheres.items():
        for a in range(3):
            if ident not in SPHERE_OFF_ORIGIN:
                assert abs(lo[a] + hi[a]) <= 0.01, f"{ident:#06x} is off centre on axis {a}"
            tol = SPHERE_CUBE_TOLERANCE if ident in SPHERE_OFF_ORIGIN else 0.01
            assert abs((hi[a] - lo[a]) - (hi[0] - lo[0])) <= tol + 1e-6, f"{ident:#06x} is no cube"


@pytest.mark.docs
def test_the_smoke_emitter_has_no_row() -> None:
    """0x3A80 draws as the smoke-column sprite (``SMOKE_SHAPES``), not a mesh."""
    assert all(row["id"] != 0x3A80 for _, row in open_props.read_rows(OPEN))
    sprites = (ROOT / "crates/stunt-core/src/world/open_model_sprites.rs").read_text(
        encoding="utf-8"
    )
    assert re.search(r"SMOKE_SHAPES: \[u16; \d+\] = \[[^\]]*0x3A80", sprites)


@pytest.mark.docs
def test_every_letters_shape_draws_a_letter() -> None:
    font = (ROOT / "crates/stunt-core/src/world/open_model_gen/letters.rs").read_text(
        encoding="utf-8"
    )
    known = set(re.findall(r'"(letter:[^"]+)",', font))
    generators = {row["id"]: row.get("generator", "") for _, row in open_props.read_rows(OPEN)}
    shapes = open_props.read_shapes(OPEN)
    missing = [
        f"{ident:#06x}"
        for ident, shape in shapes.items()
        if shape["res"] == "LETTERS" and not generators.get(ident, "").startswith("letter:")
    ]
    unknown = [
        name for name in generators.values() if name.startswith("letter:") and name not in known
    ]
    assert not missing, f"LETTERS shapes without a letter: {missing}"
    assert not unknown, f"unknown letter generators: {unknown}"


def test_animal_rows_name_an_animal_generator() -> None:
    """Each animal actor row draws an ``animal:`` generator or has a recipe row."""
    generators = {row["id"]: row.get("generator", "") for _, row in open_props.read_rows(OPEN)}
    wanted = {0x3B09, 0x3B0C, 0x3B10, 0x3B11, 0x3B12, 0x3B15, 0x3B16, 0x3B22}
    assert wanted <= generators.keys()
    recipes = _recipe_ids()
    assert all(i in recipes or generators[i].startswith("animal:") for i in wanted)


def _skipped_ids() -> list[int]:
    ids: list[int] = tomllib.loads((OPEN / "skip.toml").read_text(encoding="utf-8"))["ids"]
    return ids


def test_skipped_ids_have_no_prop_row() -> None:
    ids = _skipped_ids()
    assert len(ids) == 26, f"expected 26 skipped ids, got {len(ids)}"
    assert len(ids) == len(set(ids)), "skipped ids repeat"
    prop_ids = {
        row["id"]
        for path in FILES
        for row in tomllib.loads(path.read_text(encoding="utf-8"))["prop"]
    }
    offenders = sorted(set(ids) & prop_ids)
    assert not offenders, "skipped ids that also have a prop row:\n" + "\n".join(
        f"{ident:#06x}" for ident in offenders
    )


def test_skipped_ids_draw_no_more_than_a_line() -> None:
    """A skipped id has no box, or one with no size on two axes, so the fallback draws a line."""
    shapes = open_props.read_shapes(OPEN)
    boxed = set()
    for ident in _skipped_ids():
        shape = shapes.get(ident)
        if shape is None or not shape["min_x"]:
            continue
        sizes = sorted(float(shape[f"max_{a}"]) - float(shape[f"min_{a}"]) for a in "xyz")
        if sizes[1] > 0.0:
            boxed.add(ident)
    assert not boxed, sorted(f"{i:#06x}" for i in boxed)


def test_skipped_ids_are_sorted() -> None:
    ids = _skipped_ids()
    assert ids == sorted(ids)
