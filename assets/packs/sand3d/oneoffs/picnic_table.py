"""Picnic table (prop 0x3F53), filling its box exactly.

Adapted from the sand3d program objaverse-c5f659049a4548559af2b6a75e23a858 of Sandflow's
sand3d-objaverse (CC-BY-4.0), itself from "Low Poly Picnic Table" by Kelly Liang (CC-BY-4.0);
credited in PACK.toml. Rewritten so every part derives from the box.
"""

import sand3d as s3d


def picnic_table(L: float, W: float, H: float, *, budget: int, plank: float = 0.16) -> object:
    """A picnic table filling exactly W x L x H mm (x, y, z up): top, two benches, two A-frames.

    Its boxes and prisms come to fewer triangles than any `budget`, so it spends none of it.
    """
    del budget
    t = H * plank  # plank thickness scales with height
    top_w = W * 0.52
    bench_w = (W - top_w) / 2 * 0.62
    bench_z = H * 0.42
    top = s3d.at(s3d.box("top", w=top_w, d=L * 0.94, h=t), z=H - t)
    benches = [
        s3d.at(s3d.box("bench", w=bench_w, d=L, h=t), x=sx * (W / 2 - bench_w / 2), z=bench_z - t)
        for sx in (-1, 1)
    ]
    frames = []
    for y in (-L * 0.32, L * 0.32):
        leg_t = t * 0.8
        for sx in (-1, 1):  # splayed legs from the bench ends up to under the top
            x0, x1 = sx * (W / 2 - leg_t), sx * top_w * 0.25
            outline = [
                (x0 - leg_t / 2, 0),
                (x0 + leg_t / 2, 0),
                (x1 + leg_t / 2, H - t),
                (x1 - leg_t / 2, H - t),
            ]
            leg = s3d.extrude("leg", s3d.poly(outline), h=leg_t)
            frames.append(s3d.at(leg, rx=90, y=y + leg_t / 2))
        crossbar = s3d.box("crossbar", w=W, d=leg_t, h=leg_t)
        frames.append(s3d.at(crossbar, y=y, z=bench_z - t - leg_t))
    for ob in [top, *benches]:
        s3d.material(ob, "pine", color="#9b784f")
    for ob in frames:
        s3d.material(ob, "pine", color="#7a5a3c")
    return s3d.assembly("picnic_table", top, *benches, *frames)
