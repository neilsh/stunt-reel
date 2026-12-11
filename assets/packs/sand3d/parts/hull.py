"""Boats' parts: a hull lofted from a plan outline, a deckhouse with a window band, a battened
junk sail and a spar between two points.

Bows point to -Y: a hull's sharp end is at the box's -Y face and its transom at +Y.
A hull's bands and a spar are convex hulls of points (``s3d.hull``), so their cost is known
before they are built; a deckhouse is blocks and a junk sail prisms.
"""

import sand3d as s3d

from parts.box import Box
from parts.solid import block, prism
from parts.style import paint
from parts.window import window_band

#: Of a hull's length, where its deck reaches full beam and where its quarters start narrowing.
SHOULDER, QUARTER = 0.45, 0.8
#: Of a hull's length, how far back its sheer (a bow rising above the aft deck) runs.
SHEER_RUN = 0.5
#: A deckhouse's wall, window band and roof, of its height, bottom to top.
HOUSE = (0.45, 0.35, 0.2)
#: A junk sail's battens: how thick, of the sail's height, and how much thicker than the sail.
BATTEN, BATTEN_X = 0.025, 2.5


def half_plan(bow: float, stern: float, steps: int) -> list[tuple[float, float]]:
    """A hull's deck outline, one side: (half-beam 0-1, 0 at the bow to 1 at the transom).

    The bow runs to full beam over `bow` of the length in `steps` + 1 points, curving out as a
    parabola; the quarters narrow to `stern` of the beam at the transom.
    """
    out = [(1 - (1 - k / steps) ** 2, bow * k / steps) for k in range(steps + 1)]
    return [*out, (1.0, max(bow, QUARTER)), (stern, 1.0)]


def hull(
    box: Box,
    *,
    bands: tuple[tuple[float, str], ...],
    bow: float = SHOULDER,
    stern: float = 0.8,
    keel: float = 0.4,
    rake: float = 0.15,
    sheer: float = 0.0,
    steps: int = 3,
) -> list[object]:
    """A hull filling `box`, as one solid per band of colour.

    `bands` are (top, colour) pairs, `top` of the hull's depth from the keel, the last 1 (the
    deck). Each section is narrower toward the keel, `keel` of the beam at the bottom, and its
    stem rakes back `rake` of the length at the keel; with `sheer` the deck sinks that much of
    the depth from the bow to the aft deck.
    """
    assert bands, bands
    assert bands[-1][0] == 1, bands
    outline = half_plan(bow, stern, steps)

    def level(t: float) -> list[tuple[float, float, float]]:
        scale = keel + (1 - keel) * t
        start = rake * (1 - t)
        points = []
        for u, v in outline:
            y = start + v * (1 - start)
            depth = 1 - sheer * min(1.0, y / SHEER_RUN)
            points.extend(
                (
                    box.x + side * u * scale * box.w / 2,
                    box.y - box.l / 2 + y * box.l,
                    box.z + t * depth * box.h,
                )
                for side in ((-1, 1) if u else (1,))
            )
        return points

    parts, low = [], 0.0
    for top, colour in bands:
        ob = s3d.hull("hull", level(low) + level(top))
        s3d.smooth(ob, 30)
        parts.append(paint(ob, colour, "painted_metal"))
        low = top
    return parts


def deckhouse(box: Box, *, colour: str, glass: str, roof: str = "") -> list[object]:
    """A deckhouse filling `box`: walls, a band of windows round it and a roof of `roof`
    (its walls' colour when empty), the band's walls inset behind the glass."""
    wall, band, top = box.split("z", *HOUSE)
    t = min(box.w, box.l) * 0.03
    return [
        block(wall, colour=colour, name="wall"),
        block(band.inset(t, t), colour=colour, name="wall"),
        *window_band(band, colour=glass),
        block(top, colour=roof or colour, name="roof"),
    ]


def clip(outline: list[tuple[float, float]], lo: float, hi: float) -> list[tuple[float, float]]:
    """The part of the convex `outline` between heights `lo` and `hi` (its second item)."""
    for bound, keep in ((lo, lambda v: v >= lo), (hi, lambda v: v <= hi)):
        out = []
        for k, p in enumerate(outline):
            q = outline[k - 1]
            if keep(p[1]) != keep(q[1]):
                f = (bound - q[1]) / (p[1] - q[1])
                out.append((q[0] + f * (p[0] - q[0]), bound))
            if keep(p[1]):
                out.append(p)
        outline = out
    return outline


def junk_sail(
    box: Box, outline: list[tuple[float, float]], *, colour: str, batten: str, battens: int
) -> list[object]:
    """A junk's sail: `outline` (a side view in fractions of `box`, u -Y to +Y, v up) pushed
    through the middle of `box`'s width, and `battens` thicker strips across it."""
    w = box.w / BATTEN_X
    sail = Box(w, box.l, box.h, box.x, box.y, box.z)
    parts = [prism(sail, outline, along="x", colour=colour, kind="fabric", name="sail")]
    for k in range(1, battens + 1):
        v = k / (battens + 1)
        strip = clip(outline, v - BATTEN / 2, v + BATTEN / 2)
        if len(strip) >= 3:
            parts.append(prism(box, strip, along="x", colour=batten, kind="oak", name="batten"))
    return parts


def spar(
    a: tuple[float, float, float],
    b: tuple[float, float, float],
    *,
    thick: float,
    within: Box,
    colour: str,
) -> object:
    """A square spar `thick` mm across from `a` to `b` (mm), kept inside `within`: an oar, a
    gun's barrel, a slanted stay."""
    lo = (within.x - within.w / 2, within.y - within.l / 2, within.z)
    hi = (within.x + within.w / 2, within.y + within.l / 2, within.z + within.h)
    r = thick / 2
    corners = [
        tuple(min(hi[i], max(lo[i], p[i] + d[i])) for i in range(3))
        for p in (a, b)
        for d in ((r, r, r), (r, -r, -r), (-r, r, -r), (-r, -r, r), (0, 0, 0))
    ]
    ob = s3d.hull("spar", corners)
    s3d.smooth(ob, 0)
    return paint(ob, colour, "oak")
