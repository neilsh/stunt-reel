"""Roofs filling a :class:`parts.box.Box`: gable, hip, pyramid and a flat roof with a parapet."""

import sand3d as s3d

from parts.box import Box
from parts.solid import block, prism
from parts.style import paint


def gable(box: Box, *, ridge: str = "y", colour: str) -> object:
    """A pitched roof filling `box`, its ridge along `ridge` ("x" or "y") at the top centre."""
    outline = [(0, 0), (1, 0), (0.5, 1)]
    return prism(box, outline, along=ridge, colour=colour, kind="ceramic", name="gable")


def hip(box: Box, *, ridge: float = 0.4, colour: str) -> object:
    """A hipped roof filling `box`: four slopes up to a ridge along the longer of x and y,
    `ridge` of that side long (0 makes a pyramid)."""
    x0, x1 = box.x - box.w / 2, box.x + box.w / 2
    y0, y1 = box.y - box.l / 2, box.y + box.l / 2
    top = box.z + box.h
    if box.l >= box.w:
        half = box.l * ridge / 2
        peak = [(box.x, box.y - half, top), (box.x, box.y + half, top)]
    else:
        half = box.w * ridge / 2
        peak = [(box.x - half, box.y, top), (box.x + half, box.y, top)]
    base = [(x, y, box.z) for x in (x0, x1) for y in (y0, y1)]
    if half == 0:
        peak = peak[:1]
    return paint(s3d.hull("hip", base + peak), colour, "ceramic")


def pyramid(box: Box, *, colour: str) -> object:
    """A four-sided pyramid roof filling `box`, its point at the top centre."""
    return hip(box, ridge=0, colour=colour)


def flat_parapet(box: Box, *, rim: float = 0.08, colour: str) -> list[object]:
    """A flat roof filling `box`: a slab half its height and a parapet wall round its edge,
    `rim` of the shorter side thick."""
    slab, wall = box.split("z", 0.5, 0.5)
    t = min(box.w, box.l) * rim
    sides = [
        Box(box.w, t, wall.h, box.x, box.y + sign * (box.l - t) / 2, wall.z) for sign in (-1, 1)
    ] + [
        Box(t, box.l - 2 * t, wall.h, box.x + sign * (box.w - t) / 2, box.y, wall.z)
        for sign in (-1, 1)
    ]
    return [block(slab, colour=colour, kind="concrete", name="roof")] + [
        block(side, colour=colour, kind="concrete", name="parapet") for side in sides
    ]
