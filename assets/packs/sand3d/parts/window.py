"""Windows: thin glass slabs on a box's faces, as one band or a grid of panes."""

from parts.box import Box
from parts.solid import block

#: The faces a slab may lie on.
FACES = ("+x", "-x", "+y", "-y")


def slab(box: Box, face: str, depth: float) -> Box:
    """The `depth` mm thick slice of `box` on `face` ("+x", "-x", "+y" or "-y")."""
    sign = 1 if face[0] == "+" else -1
    if face[1] == "x":
        return Box(depth, box.l, box.h, box.x + sign * (box.w - depth) / 2, box.y, box.z)
    return Box(box.w, depth, box.h, box.x, box.y + sign * (box.l - depth) / 2, box.z)


def window_band(
    box: Box, *, faces: tuple[str, ...] = FACES, depth: float = 0.03, colour: str = "glass"
) -> list[object]:
    """One glass band over each of `faces` of `box`, `depth` of the shorter side thick; the
    walls behind stand inset by that much so the band shows."""
    t = min(box.w, box.l) * depth
    return [block(slab(box, f, t), colour=colour, kind="glass", name="window") for f in faces]


def pane_grid(
    box: Box,
    *,
    face: str,
    cols: int,
    rows: int,
    gap: float = 0.35,
    depth: float = 0.03,
    colour: str = "glass",
) -> list[object]:
    """`cols` by `rows` glass panes on `face` of `box`, `gap` of each cell left as wall
    between them; the outermost panes reach the box's edges."""
    t = min(box.w, box.l) * depth
    face_box = slab(box, face, t)
    wide = face_box.w if face[1] == "y" else face_box.l
    pane_w = wide / (cols + gap * (cols - 1))
    pane_h = box.h / (rows + gap * (rows - 1))
    panes = []
    for r in range(rows):
        z = box.z + r * pane_h * (1 + gap)
        for c in range(cols):
            u = -wide / 2 + pane_w / 2 + c * pane_w * (1 + gap)
            if face[1] == "y":
                cell = Box(pane_w, t, pane_h, face_box.x + u, face_box.y, z)
            else:
                cell = Box(t, pane_w, pane_h, face_box.x, face_box.y + u, z)
            panes.append(block(cell, colour=colour, kind="glass", name="pane"))
    return panes
