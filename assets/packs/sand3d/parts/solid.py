"""Solids that fill a :class:`parts.box.Box` exactly: block, prism, cylinder and cone."""

import sand3d as s3d

from parts.box import Box
from parts.style import paint


def block(box: Box, *, colour: str, kind: str = "painted_metal", name: str = "block") -> object:
    """A plain box filling `box`."""
    ob = s3d.at(s3d.box(name, w=box.w, d=box.l, h=box.h), x=box.x, y=box.y, z=box.z)
    return paint(ob, colour, kind)


def prism(
    box: Box,
    outline: list[tuple[float, float]],
    *,
    along: str = "x",
    colour: str,
    kind: str = "painted_metal",
    name: str = "prism",
) -> object:
    """`outline` drawn in box fractions and pushed through `box` along `along`.

    With `along` "x" the outline is a side view, ``(u, v)`` = (0 at -Y to 1 at +Y, 0 at the
    bottom to 1 at the top); with "y" a front view, ``u`` running -X to +X. The prism fills
    `box` on each axis the outline reaches 0 and 1 on.
    """
    across, deep = (box.l, box.w) if along == "x" else (box.w, box.l)
    if along == "x":  # turned a quarter about y: the profile's x becomes -z
        points = [(-v * box.h, (u - 0.5) * across) for u, v in outline]
        turn = {"ry": 90}
    else:  # turned a quarter about x: the profile's y becomes z
        points = [((u - 0.5) * across, v * box.h) for u, v in outline]
        turn = {"rx": 90}
    ob = s3d.extrude(name, s3d.poly(points), h=deep, both=True)
    ob = s3d.at(ob, x=box.x, y=box.y, z=box.z, **turn)
    return paint(ob, colour, kind)


def cylinder_in(
    box: Box,
    *,
    axis: str = "z",
    n: int,
    colour: str,
    kind: str = "painted_metal",
    name: str = "cylinder",
) -> object:
    """A cylinder of `n` facets (a multiple of 4) along `axis` ("x" or "z"), its round section
    stretched to fill `box` on both cross axes."""
    with s3d.facets(n):
        if axis == "z":
            ob = s3d.cylinder(name, d=box.w, h=box.h)
            ob = s3d.scale(ob, (1, box.l / box.w, 1))
            ob = s3d.at(ob, x=box.x, y=box.y, z=box.z)
        else:  # turned a quarter about y: its height runs along +x
            ob = s3d.cylinder(name, d=box.h, h=box.w)
            ob = s3d.scale(ob, (1, box.l / box.h, 1))
            ob = s3d.at(ob, x=box.x - box.w / 2, y=box.y, z=box.z + box.h / 2, ry=90)
        s3d.smooth(ob)
    return paint(ob, colour, kind)


def cone_in(
    box: Box,
    *,
    n: int,
    top: float = 0.0,
    colour: str,
    kind: str = "painted_metal",
    name: str = "cone",
) -> object:
    """An upright cone of `n` facets filling `box`, its top `top` of its base across."""
    with s3d.facets(n):
        ob = s3d.cone(name, d=box.w, h=box.h, d2=box.w * top)
        ob = s3d.scale(ob, (1, box.l / box.w, 1))
        ob = s3d.at(ob, x=box.x, y=box.y, z=box.z)
        s3d.smooth(ob, 0)
    return paint(ob, colour, kind)
