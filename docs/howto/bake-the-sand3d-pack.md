# Bake the sand3d pack

Bake the [sand3d](https://github.com/Sandflow-ai/sand3d) pack's programs in `assets/packs/sand3d/` to one GLB per prop, with `mise run bake-sand3d` ([`bake_sand3d.py`](../../python/scripts/bake_sand3d.py)).
The pack's rules (box, program hash, GLB checks, credits) are in [`sand3d_pack.py`](../../python/stunt_reel/sand3d_pack.py), and [ADR 0069](../adr/0069-open-models-draw-from-an-ordered-list-of-shape-packs.md) orders it after `stunt-gen`, ahead of the other packs; its geometry gates are in [`sand3d_gates.rs`](../../crates/stunt-scene/src/packs/sand3d_gates.rs).
The bake commands in step 2 were run on 2026-12-11 in a cloud session (Ubuntu 24.04, no GPU); no system library had to be added.
Step 1's `bake_env.py` setup was added for #2606 and has not been run end to end.

## 1. Set up `BAKE_PYTHON`

The bake runs [`tools/bake-sand3d/bake.py`](../../tools/bake-sand3d/bake.py) under a Python 3.13 with the `bpy` 5.3.1 wheel and sand3d 1.7.0, the versions `PACK.toml` pins.
[`bake_env.py`](../../python/scripts/bake_env.py) creates `build/bpy-venv` on first use, reads the pins and each wheel's SHA-256 from `assets/packs/sand3d/PACK.toml`'s `[tool_sha256]` table, downloads both wheels and checks their digests before uv installs anything.
A digest that differs from the recorded one exits naming the package and its expected and actual SHA-256, leaving the virtualenv as it was.
It shares `bake_env.py`'s bpy bootstrap with [`letter_glbs.py`](../../python/scripts/letter_glbs.py), so both read the same recorded bpy hash.

```bash
uv run python python/scripts/bake_env.py
export BAKE_PYTHON=$PWD/build/bpy-venv/bin/python
```

- `--no-deps`: `bake_env.py` installs sand3d 1.7.0 with `--no-deps`; sand3d asks for `bpy>=5.2,<5.3`, which uv cannot satisfy beside the 5.3.1 wheel, and sand3d runs on 5.3.1, as the trial did, and needs nothing else.
- Run the `uv` commands outside the checkout (or with `--no-config`) when the repository's `uv` pin is newer than the installed `uv`.
- CI never bakes: every test reads the committed files, so `mise run check` passes with `BAKE_PYTHON` unset.

## 2. Bake

```bash
mise run bake-sand3d                        # every stale row
mise run bake-sand3d -- --only 0x3F53       # one row or several, comma-separated
mise run bake-sand3d -- --family car        # rows whose program is templates/car.py
mise run bake-sand3d -- --force             # rebake rows whose program hash is unchanged
mise run bake-sand3d -- --verify            # bake the picked rows into build/scratch, print same or DIFFERS per row
mise run bake-sand3d -- --credits           # only rewrite assets/packs/CREDITS.md's block
```

Each program is called as `entry(L=, W=, H=, budget=, **params)`: `budget` is the most triangles its model may hold, `sand3d_pack.budget` of the prop's `tris` and `near` in `data/open/shapes.csv` (ten times `tris` clamped to 200-2,000, cut to `max(60, 100000 // near)` for a shape with near island placements, never below `tris`), so a row with no `tris` cannot bake.
A row is stale when its program hash differs from `HASHES.tsv`'s: the hash covers the program, each pack module it imports, its entry, parameters and yaw, the prop's box, its budget, the tool pins and `BAKE_FORMAT`, which is raised whenever the bake writes different bytes.
Each bake also rewrites `HASHES.tsv`, `data/open/packs/sand3d.toml` and the credits.
A one-off row is a `[[row]]` in `rows.toml`; a row adapted from a dataset program also gets a `[credits.<id>]` table in `PACK.toml`, read from the source page and the dataset card.
A family's rows are in `rows/<family>.toml`, one template drawing them all: [Write a sand3d family template](write-a-sand3d-family-template.md).

## 3. Gotchas

- **Box and axes**: a program's `entry(L=, W=, H=)` fills exactly W (x) by L (y) by H (z up) millimetres, bottom at z = 0; W is the prop's x extent, L its z and H its y, from its row's `min`/`max` or else `shapes.csv`.
  The bake measures the GLB's own vertices in their node transforms, not Blender's object bounds, and fails a model off its box by more than 0.1 % or off the ground by more than 0.5 mm.
- **Units**: `sand3d.export` already wraps the scene in a 0.001 scale, so the GLB is in metres; the bake adds a 0.001 wrapper only to a GLB whose vertices still span the box in millimetres.
- **sRGB**: Blender writes `baseColorFactor` linear; the loader reads sRGB, so the bake re-encodes each colour and rounds it to 1/255.
- **Orientation**: the pack's table declares `keep_orientation`, so the loader never turns a sand3d model to line its longer axis up with the box's (ADR 0069); a program builds its model in its box's orientation, and a row's `yaw` (0 or 2) is the only turn.
  sand3d's +Y becomes the GLB's -z, the game's -z: a vehicle the game draws facing +z (the car sheet's front views show its road vehicles do, as its [aircraft](../../research/parity/aircraft/hero-aircraft-orientation.md) do) is built facing -Y.
- **Yellow**: the raw `MODE_13H_PALETTE` entries below 200 hold no saturated yellow, so the trial's yellows (`#f0b818`, `#c8a030`) snapped far off; recolour a yellow part in the program.
  The sand3d palette gate measures each model colour's distance to those raw entries against `PALETTE_BAR`, not to the island anchors in `data/open/palette.toml`.
- **`HASHES.tsv`** has a third column, the program hash, which the other packs' two-column files lack.
- **Python 3.13**: the programs and `bake.py` run on the wheel's Python, so they use no `lazy` import and never import `stunt_reel`; `pyproject.toml` lints them as 3.13.

## 4. Reproducibility

Two `--verify` runs of `0x3F53` on 2026-12-11 reproduced the committed GLB byte for byte.
The bake runs with `PYTHONHASHSEED=0`, a `HOME` emptied before each row and Blender's factory settings, so names and order repeat; float bits from another `bpy` build or CPU may still differ.
That is why staleness compares program hashes, and `HASHES.tsv`'s SHA-256 pins only the committed file.
