"""Trees' parts: a ball of leaves filling a :class:`parts.box.Box`, a solid through given
corners (a trunk, a pine's tier, a branch) and a thin leaf through three or four corners.

Each is a convex hull of points (``s3d.hull``), so its cost is known before it is built.
"""

import math

import sand3d as s3d

from parts.box import Box
from parts.style import paint

#: The golden ratio, which places an icosahedron's corners.
PHI = (1 + 5**0.5) / 2
#: Triangles a ball costs at each level of detail: a square ring between two poles, an
#: icosahedron, and an icosahedron with each face cut in four.
BALL_TRIS = (16, 20, 80)
#: The cheapest ball's ring height above and below its middle, of its half height.
RING = 0.4
#: The angle up to which a ball or crown shades smooth: all of it, so a faceted ball still
#: lights like a round bush.
SMOOTH = 180
#: A leaf's thickness, of the prop's shortest side: enough for its hull to hold a volume.
LEAF = 0.01


def ball_points(tris: int) -> list[tuple[float, float, float]]:
    """The corners of a ball of `tris` triangles (one of :data:`BALL_TRIS`), centred
    on the origin and as wide each way as it is the other."""
    if tris == BALL_TRIS[0]:  # a square ring between two poles: a hexagon from the side
        ring = [(c, d, z) for z in (-RING, RING) for c, d in ((1, 0), (0, 1), (-1, 0), (0, -1))]
        return [(0, 0, -1), (0, 0, 1), *ring]
    ico = [
        p
        for a, b in ((1, PHI), (-1, PHI), (1, -PHI), (-1, -PHI))
        for p in ((0, a, b), (a, b, 0), (b, 0, a))
    ]
    if tris == BALL_TRIS[2]:  # each edge's middle (edges are the pairs 2 apart)
        ico += [
            tuple((p[i] + q[i]) / 2 for i in range(3))
            for k, p in enumerate(ico)
            for q in ico[k + 1 :]
            if abs(sum((p[i] - q[i]) ** 2 for i in range(3)) - 4) < 1e-9
        ]
    return [tuple(c / math.sqrt(sum(x * x for x in p)) for c in p) for p in ico]


def ball(box: Box, *, tris: int, colour: str) -> object:
    """A ball of leaves of `tris` triangles (one of :data:`BALL_TRIS`) stretched to fill `box`."""
    assert tris in BALL_TRIS, tris
    points = ball_points(tris)
    half = [max(abs(p[i]) for p in points) for i in range(3)]
    size = (box.w, box.l, box.h)
    corners = [
        (
            box.x + p[0] / half[0] * size[0] / 2,
            box.y + p[1] / half[1] * size[1] / 2,
            box.z + (p[2] / half[2] + 1) * size[2] / 2,
        )
        for p in points
    ]
    ob = s3d.hull("ball", corners)
    s3d.smooth(ob, SMOOTH)
    return paint(ob, colour, "plastic")


def solid(
    corners: list[tuple[float, float, float]], *, colour: str, smooth: bool = False
) -> object:
    """The convex solid through `corners` (mm): a trunk, a pine's tier, a branch; shaded
    smooth for a crown, else flat."""
    ob = s3d.hull("solid", corners)
    s3d.smooth(ob, SMOOTH if smooth else 0)
    return paint(ob, colour, "plastic")


def leaf(
    corners: list[tuple[float, float, float]],
    *,
    inward: tuple[float, float, float],
    thick: float,
    colour: str,
) -> object:
    """A leaf through three or four flat `corners` (mm), `thick` mm deep on the side facing
    `inward`, so it stays inside the box that point is in."""
    a, b, c = corners[:3]
    u = [b[i] - a[i] for i in range(3)]
    v = [c[i] - a[i] for i in range(3)]
    n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]
    size = math.sqrt(sum(x * x for x in n)) or 1.0
    mid = [sum(p[i] for p in corners) / len(corners) for i in range(3)]
    if sum(n[i] * (inward[i] - mid[i]) for i in range(3)) < 0:
        size = -size
    back = tuple(mid[i] + n[i] / size * thick for i in range(3))
    ob = s3d.hull("leaf", [*corners, back])
    s3d.smooth(ob, 0)
    return paint(ob, colour, "plastic")
