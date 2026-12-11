"""The box a part fills: the one geometry contract every part and template shares.

Millimetres; x across (W), y along (L), z up (H); ``x`` and ``y`` name the bottom face's
centre and ``z`` the bottom. Pure Python, so it imports no sand3d.
"""

from dataclasses import dataclass, replace


@dataclass(frozen=True)
class Box:
    """A box `w` x `l` x `h` mm whose bottom centre is at (`x`, `y`, `z`)."""

    w: float
    l: float  # noqa: E741 - the box contract's own name for the y extent
    h: float
    x: float = 0.0
    y: float = 0.0
    z: float = 0.0

    def split(self, axis: str, *fracs: float) -> list["Box"]:
        """This box cut along `axis` ("x" -X to +X, "y" -Y to +Y, "z" bottom to top) into
        boxes taking `fracs` of it in order; `fracs` sum to 1."""
        if abs(sum(fracs) - 1) > 1e-9:
            raise ValueError(f"split fractions {fracs} do not sum to 1")
        size = {"x": self.w, "y": self.l, "z": self.h}[axis]
        start = {"x": self.x - self.w / 2, "y": self.y - self.l / 2, "z": self.z}[axis]
        out = []
        for frac in fracs:
            part = size * frac
            if axis == "x":
                out.append(replace(self, w=part, x=start + part / 2))
            elif axis == "y":
                out.append(replace(self, l=part, y=start + part / 2))
            else:
                out.append(replace(self, h=part, z=start))
            start += part
        return out

    def inset(self, dx: float = 0.0, dy: float = 0.0, dz: float = 0.0) -> "Box":
        """This box shrunk by `dx` on each x side, `dy` on each y side and `dz` off its top,
        so its bottom stays on the same floor."""
        return replace(self, w=self.w - 2 * dx, l=self.l - 2 * dy, h=self.h - dz)
