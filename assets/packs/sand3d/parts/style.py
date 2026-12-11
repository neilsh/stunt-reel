"""Colours, materials and facet counts the pack's parts share.

Every swatch is a colour the island palette holds closely (``sand3d_gates.rs`` measures each
baked colour against ``PALETTE_BAR``); the palette has no true yellow, so none is offered.
"""

import sand3d as s3d

#: Named colours a part or a row may give in place of ``#rrggbb``.
SWATCHES = {
    "glass": "#3a3d42",
    "tyre": "#1e1a1a",
    "chrome": "#aaaaaa",
    "light": "#e6e6e6",
    "white": "#f2f2f2",
    "black": "#222222",
    "grey": "#999999",
    "red": "#c02020",
    "ochre": "#b89a62",
    "trunk": "#4f4037",
    "foliage": "#4c6a1e",
    "foliage_dark": "#4f6a52",
    "foliage_olive": "#5a6a3a",
    "roof_brown": "#7a3a1e",
    "roof_wood": "#7a5a3c",
    "wall": "#d8d2c4",
    "concrete": "#999999",
}

#: Budgets below which a round part takes 4 and then 8 facets; above both it takes 12.
FACET_TIERS = ((300, 4), (1000, 8))


def colour_of(colour: str) -> str:
    """`colour` as ``#rrggbb``: a swatch name, or already a hex colour."""
    return SWATCHES.get(colour, colour)


def paint(ob: object, colour: str, kind: str = "painted_metal") -> object:
    """`ob` dressed once as `kind` in `colour` (a swatch name or ``#rrggbb``); returns `ob`."""
    s3d.material(ob, kind, color=colour_of(colour))
    return ob


def facets_for(budget: int) -> int:
    """Facets per turn of a round part for a model of `budget` triangles: 4, 8 or 12, each a
    multiple of 4, so a round part touches its box on both cross axes."""
    for below, n in FACET_TIERS:
        if budget < below:
            return n
    return 12


def mix(seed: int, k: int) -> int:
    """A well-spread 32-bit integer from `seed` and `k`, for repeatable variation (no random)."""
    h = (seed * 0x9E3779B1 + k * 0x85EBCA77) & 0xFFFFFFFF
    h ^= h >> 15
    h = (h * 0x2C1B3C6D) & 0xFFFFFFFF
    return h ^ (h >> 12)
