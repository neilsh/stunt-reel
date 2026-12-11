"""A door: a thin slab on one face of the box it fills."""

from parts.box import Box
from parts.solid import block
from parts.window import slab


def door(box: Box, *, face: str, depth: float = 0.04, colour: str = "roof_wood") -> object:
    """A door filling `box`'s `face` ("+x", "-x", "+y" or "-y"), `depth` of the shorter side
    thick."""
    return block(slab(box, face, min(box.w, box.l) * depth), colour=colour, kind="oak", name="door")
