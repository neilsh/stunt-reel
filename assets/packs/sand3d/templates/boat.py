"""Boats afloat: a hull and what stands on its deck, each kind a table of pieces.

The sand3d pack's boat family (rows/boat.toml; docs/howto/write-a-sand3d-family-template.md).
A row names its boat's kind and colours; the kind's table lists its pieces, each a box in
fractions of the prop's box (x -X to +X, y bow to stern, z keel to top) and a colour role the
row's colours fill. The game's boats face -Y: their bows are at the box's -Y face.
"""

from typing import Literal, get_args

import sand3d as s3d
from parts.box import Box
from parts.hull import deckhouse, junk_sail, spar
from parts.hull import hull as hull_solids
from parts.lot import KINDS, check, fraction, piece
from parts.solid import cylinder_in
from parts.style import facets_for

Kind = Literal["sloop", "ketch", "junk", "row", "tug", "river", "speed", "warship"]
#: The colour roles a piece may name; the row gives each a colour.
ROLES = ("hull", "bottom", "deck", "cabin", "glass", "trim", "sail", "mast", "dark", "stack")
#: A sail and its mast's thickness, of the box's width.
SAIL = (0.485, 0.515)
MAST = (0.48, 0.52)
#: A jib (luff from the bow up to the mast's head) and a mainsail (luff up the mast, foot
#: along the boom), as side views.
JIB = [[0, 0], [1, 0], [1, 1]]
MAIN = [[0, 0], [1, 0], [0, 1]]
#: Hull shapes: (bands of (top, role), bow, stern, keel, rake, sheer); see parts.hull.hull.
YACHT = (((0.4, "bottom"), (0.9, "hull"), (1, "deck")), 0.45, 0.6, 0.3, 0.2, 0.0)

#: Each kind's pieces: [what, x0, x1, y0, y1, z0, z1, role, *extra]. `what` is hull (extra: a
#: hull shape), house (extra: the glass's and roof's roles), junk (extra: a side view and its
#: battens), spar (extra: its two ends in fractions of the piece's box and its thickness, of
#: the box's width), wheel (a paddle wheel turning about x) or a lot kind (parts.lot).
PIECES: dict[str, list[list]] = {
    "sloop": [
        ["hull", 0, 1, 0, 1, 0, 0.11, "", YACHT],
        ["house", 0.3, 0.7, 0.36, 0.58, 0.11, 0.17, "cabin", "glass", "cabin"],
        ["block", 0.32, 0.68, 0.66, 0.84, 0.1, 0.125, "dark"],
        ["block", *MAST, 0.44, 0.47, 0.11, 1, "mast"],
        ["side_x", *SAIL, 0.03, 0.44, 0.13, 0.95, "sail", JIB],
        ["side_x", *SAIL, 0.47, 0.95, 0.16, 1, "sail", MAIN],
        ["block", *MAST, 0.47, 0.95, 0.14, 0.16, "mast"],
    ],
    "ketch": [
        ["hull", 0, 1, 0, 1, 0, 0.12, "", YACHT],
        ["house", 0.3, 0.7, 0.4, 0.58, 0.12, 0.18, "cabin", "glass", "cabin"],
        ["block", 0.33, 0.67, 0.62, 0.8, 0.11, 0.135, "dark"],
        ["block", *MAST, 0.32, 0.35, 0.12, 1, "mast"],
        ["side_x", *SAIL, 0, 0.32, 0.14, 0.78, "sail", JIB],
        ["side_x", *SAIL, 0.35, 0.72, 0.2, 1, "sail", MAIN],
        ["block", *MAST, 0.35, 0.72, 0.18, 0.2, "mast"],
        ["block", *MAST, 0.84, 0.87, 0.12, 0.58, "mast"],
        ["side_x", *SAIL, 0.87, 1, 0.16, 0.56, "sail", MAIN],
    ],
    "junk": [
        ["hull", 0, 1, 0, 1, 0, 0.13, "", (YACHT[0], 0.3, 0.85, 0.5, 0.1, 0.0)],
        ["block", 0.1, 0.9, 0.8, 1, 0.1, 0.2, "hull"],
        ["block", 0.12, 0.88, 0.82, 0.98, 0.2, 0.21, "deck"],
        ["house", 0.2, 0.8, 0.6, 0.78, 0.13, 0.2, "cabin", "dark", "deck"],
        ["block", *MAST, 0.13, 0.16, 0.13, 0.86, "mast"],
        ["block", *MAST, 0.5, 0.53, 0.13, 1, "mast"],
        [
            "junk",
            0.47,
            0.53,
            0,
            0.38,
            0.25,
            0.86,
            "sail",
            [[0, 0], [1, 0], [0.82, 0.62], [0.74, 0.92], [0.55, 1], [0.29, 0.71], [0, 0.41]],
            4,
        ],
        [
            "junk",
            0.47,
            0.53,
            0.5,
            1,
            0.25,
            1,
            "sail",
            [[0, 0], [1, 0], [1, 0.67], [0.74, 0.84], [0.38, 1], [0, 0.33]],
            5,
        ],
    ],
    "row": [
        [
            "hull",
            0.29,
            0.71,
            0,
            1,
            0.1,
            0.7,
            "",
            (((0.35, "bottom"), (0.85, "hull"), (1, "deck")), 0.4, 0.75, 0.45, 0.15, 0.0),
        ],
        ["block", 0.31, 0.69, 0.3, 0.36, 0.7, 0.76, "trim"],
        ["block", 0.31, 0.69, 0.55, 0.61, 0.7, 0.76, "trim"],
        ["block", 0.34, 0.66, 0.82, 0.87, 0.7, 0.76, "trim"],
        ["spar", 0, 1, 0, 1, 0, 1, "mast", [[0.04, 0.62, 0.03], [0.45, 0.52, 1]], 0.02],
        ["spar", 0, 1, 0, 1, 0, 1, "mast", [[0.96, 0.62, 0.03], [0.55, 0.52, 1]], 0.02],
        ["block", 0, 0.08, 0.56, 0.68, 0, 0.06, "mast"],
        ["block", 0.92, 1, 0.56, 0.68, 0, 0.06, "mast"],
    ],
    "tug": [
        [
            "hull",
            0.03,
            0.97,
            0,
            1,
            0,
            0.57,
            "",
            (((0.3, "bottom"), (0.9, "hull"), (1, "deck")), 0.4, 0.7, 0.55, 0.1, 0.26),
        ],
        ["block", 0, 0.03, 0.3, 0.38, 0.22, 0.36, "dark"],
        ["block", 0.97, 1, 0.3, 0.38, 0.22, 0.36, "dark"],
        ["block", 0, 0.03, 0.55, 0.63, 0.2, 0.34, "dark"],
        ["block", 0.97, 1, 0.55, 0.63, 0.2, 0.34, "dark"],
        ["house", 0.25, 0.75, 0.3, 0.69, 0.42, 0.66, "cabin", "glass", "cabin"],
        ["house", 0.3, 0.7, 0.25, 0.45, 0.66, 0.86, "cabin", "glass", "dark"],
        ["round", 0.4, 0.6, 0.5, 0.62, 0.66, 0.86, "stack"],
        ["round", 0.4, 0.6, 0.5, 0.62, 0.86, 0.93, "trim"],
        ["round", 0.4, 0.6, 0.5, 0.62, 0.93, 1, "dark"],
        ["block", 0.49, 0.51, 0.33, 0.35, 0.86, 0.98, "dark"],
        ["block", 0.45, 0.55, 0.84, 0.89, 0.4, 0.5, "dark"],
    ],
    "river": [
        [
            "hull",
            0,
            1,
            0,
            0.92,
            0,
            0.2,
            "",
            (((0.3, "bottom"), (0.85, "hull"), (1, "deck")), 0.35, 0.9, 0.7, 0.05, 0.0),
        ],
        ["wheel", 0.15, 0.85, 0.9, 1, 0.03, 0.4, "trim"],
        ["house", 0.03, 0.97, 0.15, 0.9, 0.2, 0.44, "cabin", "trim", "cabin"],
        ["block", 0, 1, 0.12, 0.92, 0.44, 0.47, "deck"],
        ["house", 0.12, 0.88, 0.25, 0.82, 0.47, 0.66, "cabin", "glass", "deck"],
        ["house", 0.3, 0.7, 0.28, 0.45, 0.66, 0.84, "cabin", "glass", "trim"],
        ["round", 0.2, 0.3, 0.7, 0.78, 0.66, 0.88, "dark"],
        ["round", 0.7, 0.8, 0.7, 0.78, 0.66, 0.88, "dark"],
        ["round", 0.2, 0.3, 0.7, 0.78, 0.88, 0.92, "stack"],
        ["round", 0.7, 0.8, 0.7, 0.78, 0.88, 0.92, "stack"],
        ["block", 0.49, 0.51, 0.06, 0.08, 0.2, 1, "mast"],
    ],
    "speed": [
        [
            "hull",
            0,
            1,
            0,
            1,
            0,
            0.75,
            "",
            (
                ((0.3, "bottom"), (0.45, "trim"), (0.92, "hull"), (1, "deck")),
                0.5,
                0.85,
                0.35,
                0.3,
                0.3,
            ),
        ],
        ["shed_+y", 0.06, 0.94, 0.38, 0.46, 0.55, 1, "glass"],
        ["block", 0.1, 0.9, 0.44, 0.5, 0.5, 0.66, "deck"],
        ["block", 0.15, 0.45, 0.55, 0.65, 0.5, 0.72, "dark"],
        ["block", 0.55, 0.85, 0.55, 0.65, 0.5, 0.72, "dark"],
        ["block", 0.12, 0.88, 0.78, 0.86, 0.5, 0.66, "dark"],
        ["block", 0.4, 0.6, 0.94, 1, 0.15, 0.8, "dark"],
    ],
    "warship": [
        [
            "hull",
            0,
            1,
            0,
            1,
            0,
            0.56,
            "",
            (((0.35, "bottom"), (0.93, "hull"), (1, "deck")), 0.45, 0.8, 0.5, 0.2, 0.1),
        ],
        ["round", 0.35, 0.65, 0.15, 0.27, 0.55, 0.66, "cabin"],
        ["spar", 0, 1, 0, 1, 0, 1, "dark", [[0.5, 0.17, 0.61], [0.5, 0.04, 0.63]], 0.04],
        ["round", 0.35, 0.65, 0.76, 0.88, 0.55, 0.66, "cabin"],
        ["spar", 0, 1, 0, 1, 0, 1, "dark", [[0.5, 0.86, 0.61], [0.5, 0.97, 0.63]], 0.04],
        ["house", 0.2, 0.8, 0.32, 0.5, 0.55, 0.78, "cabin", "glass", "dark"],
        ["house", 0.25, 0.75, 0.5, 0.72, 0.55, 0.7, "cabin", "glass", "cabin"],
        ["block", 0.1, 0.24, 0.55, 0.68, 0.57, 0.64, "trim"],
        ["block", 0.76, 0.9, 0.55, 0.68, 0.57, 0.64, "trim"],
        ["round", 0.38, 0.62, 0.52, 0.64, 0.7, 0.86, "cabin"],
        ["round", 0.38, 0.62, 0.52, 0.64, 0.86, 0.9, "dark"],
        ["block", 0.48, 0.52, 0.42, 0.45, 0.78, 1, "dark"],
        ["block", 0.3, 0.7, 0.42, 0.45, 0.92, 0.94, "dark"],
    ],
}
assert set(PIECES) == set(get_args(Kind))


def boat(
    L: float,
    W: float,
    H: float,
    *,
    budget: int,
    seed: int = 0,
    kind: Kind = "sloop",
    hull: str = "white",
    bottom: str = "red",
    deck: str = "roof_wood",
    cabin: str = "white",
    glass: str = "glass",
    trim: str = "red",
    sail: str = "white",
    mast: str = "trunk",
    dark: str = "black",
    stack: str = "grey",
) -> object:
    """A boat of `kind` filling W x L x H mm, its bow at -Y.

    Params, each read from the shape's sheet; colours are swatch names or #rrggbb:
        kind: sloop (one mast, a jib and a mainsail), ketch (a mainmast and a short mizzen
            aft), junk (two masts with battened sails, a raised stern), row (an open rowboat
            with its oars out; its box is wider than its hull), tug (a sheered hull, a
            two-storey deckhouse, a banded funnel, fenders), river (a riverboat: tiered decks,
            two tall stacks, a paddle wheel astern), speed (a low runabout: windshield, seats,
            outboard) or warship
            (gun turrets fore and aft, a bridge, a funnel and a mast).
        hull: the hull's sides. bottom: its lowest band, at the waterline.
        deck: the deck (a rowboat's inside). cabin: deckhouses (a warship's turrets).
        glass: windows (a speedboat's windshield). trim: a stripe, a roof, the funnel's band,
            a paddle wheel, a riverboat's lower windows, a rowboat's seats.
        sail: the sails. mast: masts, booms, oars and poles.
        dark: fittings: seats, fenders, funnel tops, gun barrels.
        stack: a tug's funnel, a riverboat's stack tops.
    """
    del seed  # every boat is drawn from its row alone
    assert kind in PIECES, kind
    colours = dict(
        zip(ROLES, (hull, bottom, deck, cabin, glass, trim, sail, mast, dark, stack), strict=True)
    )
    box = Box(W, L, H)
    n = max(8, facets_for(budget))
    steps = 3 if budget >= 300 else 2
    parts = []
    for what, x0, x1, y0, y1, z0, z1, role, *extra in PIECES[kind]:
        where = fraction(box, x0, x1, y0, y1, z0, z1)
        if what == "hull":
            bands, bow, stern, keel, rake, sheer = extra[0]
            parts += hull_solids(
                where,
                bands=tuple((top, colours[r]) for top, r in bands),
                bow=bow,
                stern=stern,
                keel=keel,
                rake=rake,
                sheer=sheer,
                steps=steps,
            )
        elif what == "house":
            glass_role, roof_role = extra
            parts += deckhouse(
                where, colour=colours[role], glass=colours[glass_role], roof=colours[roof_role]
            )
        elif what == "junk":
            outline, battens = extra
            points = [(float(u), float(v)) for u, v in outline]
            parts += junk_sail(
                where, points, colour=colours[role], batten=colours["mast"], battens=battens
            )
        elif what == "spar":
            ends, thick = extra
            a, b = (at(where, *p) for p in ends)
            parts.append(spar(a, b, thick=thick * W, within=box, colour=colours[role]))
        elif what == "wheel":
            parts.append(cylinder_in(where, axis="x", n=n, colour=colours[role], name="wheel"))
        else:
            check(what, (x0, x1, y0, y1, z0, z1), KINDS, extra)
            parts.append(piece(what, where, colours[role], n, *extra))
    return s3d.assembly("boat", *parts)


def at(box: Box, u: float, v: float, w: float) -> tuple[float, float, float]:
    """The point `u`, `v`, `w` of the way across, along and up `box`, in mm."""
    return (box.x + (u - 0.5) * box.w, box.y + (v - 0.5) * box.l, box.z + w * box.h)
