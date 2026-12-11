"""Drafts data/open/packs/parts.toml's tree rows from the sand3d tree rows (#2449).

Each sand3d row lists the game shape's measured pieces; a parts row says only what the tree is:
its species (the row comment's kind), its leaf and bark colours, its bare trunk's share of the
height and how many lobes, tiers or fronds it has. The Rust template decides the rest.

Run from the repository root: ``uv run python work/2026-12/2449_rust-parts-spike/draft_rows.py``.
"""

from __future__ import annotations

import re
import tomllib
from pathlib import Path

ROWS = Path("assets/packs/sand3d/rows/tree.toml")
OUT = Path("data/open/packs/parts.toml")
#: Most lobes a row asks for, by species: the template spends the budget on finer balls past it.
CAP = {"round": 12, "poplar": 6, "clump": 6, "pine": 6, "palm": 10}
HEADER = """\
# The parts pack's table (ADR 0069, #2449): each row names a built-in stunt-gen template and says
# what the model is; the template builds it at load time at the prop's box and shapes.csv budget.
# Drafted from assets/packs/sand3d/rows/tree.toml by work/2026-12/2449_rust-parts-spike/draft_rows.py.

# Each model is built in its box's orientation: only a row's yaw turns it.
[pack]
keep_orientation = true
"""


def rgb(colour: str) -> tuple[int, int, int]:
    return (int(colour[1:3], 16), int(colour[3:5], 16), int(colour[5:7], 16))


def luma(colour: str) -> float:
    r, g, b = rgb(colour)
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def brown(colour: str) -> bool:
    """A bark colour: red at least green, or grey (the game's trunk grey-brown)."""
    r, g, b = rgb(colour)
    return r >= g - 4 or (abs(r - g) < 20 and abs(g - b) < 20)


def corners(piece: list) -> list[list[float]]:
    if piece[0] == "ball":
        x0, x1, y0, y1, z0, z1 = piece[1:7]
        return [[x0, y0, z0], [x1, y1, z1]]
    return piece[2]


def colour(piece: list) -> str:
    return piece[7] if piece[0] == "ball" else piece[1]


def draft(kind: str, pieces: list, note: str) -> dict[str, object]:
    # A far clump whose balls float on a trunk (#2406) is a small round tree, not bushes.
    if kind == "clump" and "trunk stands its floating crown" in note:
        kind = "round"
    bark = [p for p in pieces if p[0] != "ball" and brown(colour(p))]
    # A wide brown solid on the floor is a planter, not the trunk.
    pots = [
        p
        for p in bark
        if min(c[2] for c in corners(p)) == 0
        and max(c[0] for c in corners(p)) - min(c[0] for c in corners(p)) > 0.3
    ]
    bark = [p for p in bark if p not in pots]
    leaves = [p for p in pieces if p not in bark and p not in pots]
    tones = sorted((colour(p) for p in leaves), key=luma)
    leaf = tones[min(len(tones) - 1, (3 * len(tones)) // 4)]
    # A light olive snaps to a vivid grass green once the template shades it (#2406), so the
    # lightest rows start a little darker.
    if luma(leaf) > 120:
        leaf = "#" + "".join(f"{round(c * 0.88):02x}" for c in rgb(leaf))
    params: dict[str, object] = {"species": kind, "leaf": leaf}
    if pots:
        params["pot"] = colour(pots[0])
    if bark:
        # The commonest bark colour, the lighter on a tie: the trunk, not a pot or a rim.
        names = [colour(p) for p in bark]
        params["bark"] = max(set(names), key=lambda c: (names.count(c), luma(c)))
    low = min(c[2] for p in leaves for c in corners(p))
    if kind == "palm":
        top = max((c[2] for p in bark for c in corners(p)), default=0.78)
        params["trunk"] = round(min(max(top, 0.5), 0.85), 2)
    elif kind != "clump":
        params["trunk"] = round(min(low, 0.8), 2)
    balls = sum(p[0] == "ball" for p in leaves) + sum(p[0] == "crown" for p in leaves)
    # A crown the sand3d row drew as one hull for its budget still has the game's ball count.
    if m := re.search(r"(\d+) balls drawn as one crown", note):
        balls = int(m.group(1))
    lobes = {
        "pine": sum(p[0] == "solid" for p in leaves),
        "palm": sum(p[0] == "leaf" for p in leaves),
    }.get(kind, balls)
    params["lobes"] = max(1, min(lobes, CAP[kind]))
    return params


def toml_value(v: object) -> str:
    if isinstance(v, str):
        return f'"{v}"'
    return str(v)


def main() -> None:
    text = ROWS.read_text(encoding="utf-8")
    rows = {r["id"]: r for r in tomllib.loads(text)["row"]}
    kinds = {
        int(i, 16): (k, note)
        for k, note, i in re.findall(
            r"^# (\w+):([^\n]*)\n\[\[row\]\]\nid = (0x[0-9A-F]+)", text, re.M
        )
    }
    out = [HEADER]
    for prop_id, row in rows.items():
        kind, note = kinds[prop_id]
        params = draft(kind, row["params"]["pieces"], note)
        body = ", ".join(f"{k} = {toml_value(v)}" for k, v in params.items())
        out.append(
            f'\n[[template]]\nid = 0x{prop_id:04X}\ntemplate = "tree"\n'
            f"seed = {row['params']['seed']}\nparams = {{ {body} }}\n"
        )
    OUT.write_text("".join(out), encoding="utf-8")
    print(f"wrote {len(rows)} rows to {OUT}")


if __name__ == "__main__":
    main()
