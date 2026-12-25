//! Generators for the scenery families of issue #1928 step 7 beyond buildings: flat ground pieces
//! and standing scenery, each in a unit box.

use super::geometry::hexahedron;
use super::{OpenModelMesh, Paint, cuboid, mark_paving, prism, quad, tri};

#[cfg(test)]
/// The flat ground pieces' generator names: each is one-sided quads on `y = 0`, wound upward,
/// tiled without overlap so no two of its faces share a point of the plane.
pub(super) const FLAT: &[&str] = &[
    "flat:coast",
    "flat:lake",
    "flat:fields",
    "flat:farm",
    "flat:patch:olive",
    "flat:triangle:grey",
    "flat:triangle:olive",
    "flat:triangle:grass",
    "flat:fill:grey",
    "flat:fill:sand",
    "flat:fill:lawn",
    "flat:fill:field",
    "flat:fill:water",
    "flat:fill:olive",
    "flat:fill:dark",
    "tile:towel:stripes",
    "tile:towel:blocks",
    "tile:towel:diag",
    "tile:towel:panel",
    "tile:towel:quarters",
    "tile:green",
    "tile:fairway",
    "tile:path:diag",
];

#[cfg(test)]
/// The solid generators: standing scenery.
pub(super) const SOLID: &[&str] = &[
    "hedge",
    "hill:peak:olive",
    "hill:corner:olive",
    "mound:fairway",
    "hedge:maze",
    "cactus:green",
];

/// One palette index on every face (`[I3]`): ground pieces are unshaded.
const fn flat_paint(index: u8) -> Paint {
    Paint {
        base: index,
        dim: 0,
        bright: 0,
    }
}

const ASPHALT: Paint = flat_paint(38);
const WATER: Paint = flat_paint(208);
const SAND: Paint = flat_paint(88);
const LAWN: Paint = flat_paint(196);
const FIELD: Paint = flat_paint(194);
const SCRUB: Paint = flat_paint(178);
const CROP: Paint = flat_paint(70);
const DARK_GREEN: Paint = flat_paint(193);

const LEAF: Paint = Paint {
    base: 168,
    dim: 2,
    bright: 14,
};

const GRASS_HILL: Paint = Paint {
    base: 192,
    dim: 1,
    bright: 7,
};
const OLIVE_HILL: Paint = Paint {
    base: 176,
    dim: 1,
    bright: 7,
};
/// Towel stripes (issue #2056): the red ramp, unshaded.
const TOWEL_RED: Paint = flat_paint(20);

/// The towels' yellow: the palette's bright yellow ramp, as the signs use it.
const TOWEL_YELLOW: Paint = Paint {
    base: 64,
    dim: 20,
    bright: 30,
};

/// The mesh of generator `name` from this module, if it is one.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    Some(match name {
        "flat:coast" => flat_bands(&[(0.4, WATER), (0.55, SAND), (1.0, LAWN)]),
        "flat:lake" => flat_lake(),
        "flat:fields" => flat_fields(),
        "flat:farm" => flat_farm(),
        "flat:patch:olive" => flat_octagon(SCRUB),
        "flat:triangle:grey" => flat_triangle(ASPHALT),
        "flat:triangle:olive" => flat_triangle(SCRUB),
        "flat:triangle:grass" => flat_triangle(LAWN),
        "flat:fill:grey" => flat_bands(&[(1.0, ASPHALT)]),
        "flat:fill:sand" => flat_bands(&[(1.0, SAND)]),
        "flat:fill:lawn" => flat_bands(&[(1.0, LAWN)]),
        "flat:fill:field" => flat_bands(&[(1.0, FIELD)]),
        "flat:fill:water" => flat_bands(&[(1.0, WATER)]),
        "flat:fill:olive" => flat_bands(&[(1.0, SCRUB)]),
        "flat:fill:dark" => flat_bands(&[(1.0, DARK_GREEN)]),
        "hedge" => hedge(),
        "hill:peak:olive" => hill_peak(OLIVE_HILL),
        "hill:corner:olive" => hill_corner(OLIVE_HILL),
        "tile:towel:stripes" => flat_stripes(TOWEL_RED, WATER),
        "tile:towel:blocks" => towel_blocks(),
        "tile:towel:diag" => flat_diag(TOWEL_YELLOW, WATER),
        "tile:towel:panel" => towel_panel(),
        "tile:towel:quarters" => flat_quarters([TOWEL_RED, TOWEL_YELLOW, WATER, DARK_GREEN]),
        "tile:green" => flat_ring(LAWN, SCRUB),
        "tile:fairway" => flat_bands(&[(0.15, SAND), (1.0, LAWN)]),
        "tile:path:diag" => mirror_x(flat_path_diag()),
        "mound:fairway" => mound(GRASS_HILL),
        "hedge:maze" => hedge_maze(),
        "cactus:green" => cactus(),
        _ => return None,
    })
}

/// Appends the upward quad over `x0..x1` by `z0..z1` on `y = 0`.
fn ground(mesh: &mut OpenModelMesh, [x0, z0]: [f32; 2], [x1, z1]: [f32; 2], paint: Paint) {
    let first = mesh.triangles.len();
    quad(
        mesh,
        [[x0, 0.0, z0], [x0, 0.0, z1], [x1, 0.0, z1], [x1, 0.0, z0]],
        paint,
    );
    if paint == ASPHALT {
        mark_paving(mesh, first);
    }
}

/// Appends the upward triangle `a b c` on `y = 0`, whichever way its corners run.
fn ground_tri(mesh: &mut OpenModelMesh, a: [f32; 2], b: [f32; 2], c: [f32; 2], paint: Paint) {
    let cross = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    let [a, b, c] = [a, b, c].map(|[x, z]| [x, 0.0, z]);
    // Upward means the corners run from +x toward +z seen from above, a negative cross here.
    let first = mesh.triangles.len();
    if cross < 0.0 {
        tri(mesh, a, b, c, paint);
    } else {
        tri(mesh, a, c, b, paint);
    }
    if paint == ASPHALT {
        mark_paving(mesh, first);
    }
}

/// Bands across `z`, each running to its listed `z` from the last.
fn flat_bands(bands: &[(f32, Paint)]) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let mut from = 0.0;
    for &(to, paint) in bands {
        ground(&mut mesh, [0.0, from], [1.0, to], paint);
        from = to;
    }
    mesh
}

/// The four fields of a farm in a two by two patchwork.
fn flat_fields() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    ground(&mut mesh, [0.0, 0.0], [0.5, 0.5], FIELD);
    ground(&mut mesh, [0.5, 0.0], [1.0, 0.5], CROP);
    ground(&mut mesh, [0.0, 0.5], [0.5, 1.0], SAND);
    ground(&mut mesh, [0.5, 0.5], [1.0, 1.0], LAWN);
    mesh
}

/// Shape 0x0370's five faces (#2022): a ploughed field and a grey track at +x +z, a crop
/// strip whose foot slants in, a lawn strip at -x, and grass over the rest.
fn flat_farm() -> OpenModelMesh {
    const PLOUGHED: Paint = flat_paint(72);
    const STRIP: Paint = flat_paint(74);
    const TRACK: Paint = flat_paint(14);
    const MEADOW: Paint = flat_paint(195);
    let mut mesh = OpenModelMesh::default();
    ground(&mut mesh, [0.5, 0.5], [1.0, 1.0], PLOUGHED);
    ground(&mut mesh, [0.47, 0.5], [0.5, 1.0], TRACK);
    ground(&mut mesh, [0.25, 0.5], [0.47, 1.0], STRIP);
    ground_tri(&mut mesh, [0.25, 0.25], [0.5, 0.5], [0.25, 0.5], STRIP);
    ground(&mut mesh, [0.0, 0.25], [0.25, 1.0], LAWN);
    ground(&mut mesh, [0.0, 0.0], [1.0, 0.25], MEADOW);
    ground_tri(&mut mesh, [0.25, 0.25], [1.0, 0.25], [1.0, 0.5], MEADOW);
    ground_tri(&mut mesh, [0.25, 0.25], [1.0, 0.5], [0.5, 0.5], MEADOW);
    mesh
}

/// The eight points where rays from the centre at each eighth turn leave the unit square.
fn square_rim() -> [[f32; 2]; 8] {
    [
        [1.0, 0.5],
        [1.0, 1.0],
        [0.5, 1.0],
        [0.0, 1.0],
        [0.0, 0.5],
        [0.0, 0.0],
        [0.5, 0.0],
        [1.0, 0.0],
    ]
}

/// The regular octagon's corners on the same rays as [`square_rim`], `share` of the way from the
/// centre to the square's edge midpoints.
fn octagon(share: f32) -> [[f32; 2]; 8] {
    square_rim().map(|[x, z]| {
        let (dx, dz) = (x - 0.5, z - 0.5);
        let scale = 0.5 * share / dx.hypot(dz);
        [0.5 + dx * scale, 0.5 + dz * scale]
    })
}

/// An octagonal patch in the unit square, as a fan about its centre.
fn flat_octagon(paint: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let ring = octagon(0.95);
    for (&a, &b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
        ground_tri(&mut mesh, [0.5, 0.5], a, b, paint);
    }
    mesh
}

/// A pond in a lawn: a water octagon and the lawn between it and the square's edge.
fn flat_lake() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let ring = octagon(0.7);
    let rim = square_rim();
    let next = |v: [[f32; 2]; 8]| v.into_iter().cycle().skip(1);
    for (((r, r_next), m), m_next) in ring.into_iter().zip(next(ring)).zip(rim).zip(next(rim)) {
        ground_tri(&mut mesh, [0.5, 0.5], r, r_next, WATER);
        ground_tri(&mut mesh, r, m, m_next, LAWN);
        ground_tri(&mut mesh, r, m_next, r_next, LAWN);
    }
    mesh
}

/// The half square below its diagonal from `(1, 0)` to `(0, 1)`.
fn flat_triangle(paint: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    ground_tri(&mut mesh, [0.0, 0.0], [1.0, 0.0], [0.0, 1.0], paint);
    mesh
}

/// A cactus standing for a plant about 2.5 m tall: a six-sided column and two short arms.
pub(super) fn cactus() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    prism(&mut mesh, (0.5, 0.5), 0.16, 0.0, 1.0, 6, LEAF);
    // Each arm leaves the trunk in a short box, then turns up in another.
    cuboid(&mut mesh, [0.18, 0.42, 0.42], [0.38, 0.54, 0.58], LEAF);
    cuboid(&mut mesh, [0.18, 0.42, 0.42], [0.30, 0.70, 0.58], LEAF);
    cuboid(&mut mesh, [0.62, 0.58, 0.42], [0.82, 0.70, 0.58], LEAF);
    cuboid(&mut mesh, [0.70, 0.58, 0.42], [0.82, 0.86, 0.58], LEAF);
    mesh
}

/// A clipped hedge along `x`.
fn hedge() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], LEAF);
    mesh
}

/// Appends triangle `abc` wound to face away from `inside`.
fn tri_out(mesh: &mut OpenModelMesh, [a, b, c]: [[f32; 3]; 3], inside: [f32; 3], paint: Paint) {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let out = n[0] * (a[0] - inside[0]) + n[1] * (a[1] - inside[1]) + n[2] * (a[2] - inside[2]);
    if out >= 0.0 {
        tri(mesh, a, b, c, paint);
    } else {
        tri(mesh, a, c, b, paint);
    }
}

/// A mound in the unit box: from the floor's edge up a bulging ring to a peak at the top's centre,
/// for the hills films fly over the empty corners of (issue #1966).
fn hill_peak(paint: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let apex = [0.5, 1.0, 0.5];
    let inside = [0.5, 0.25, 0.5];
    let around = |k: usize, r: f32, y: f32| {
        let a = std::f32::consts::FRAC_PI_4 * k as f32;
        // The floor ring reaches the box's corners; higher rings are round.
        let (c, s) = (a.cos(), a.sin());
        let scale = if y == 0.0 {
            1.0 / c.abs().max(s.abs())
        } else {
            1.0
        };
        [0.5 + r * c * scale, y, 0.5 + r * s * scale]
    };
    let rings = [(0.5, 0.0), (0.32, 0.5)];
    for k in 0..8 {
        let (lo, lo2) = (
            around(k, rings[0].0, rings[0].1),
            around(k.wrapping_add(1), rings[0].0, rings[0].1),
        );
        let (hi, hi2) = (
            around(k, rings[1].0, rings[1].1),
            around(k.wrapping_add(1), rings[1].0, rings[1].1),
        );
        tri_out(&mut mesh, [lo, lo2, hi2], inside, paint);
        tri_out(&mut mesh, [lo, hi2, hi], inside, paint);
        tri_out(&mut mesh, [hi, hi2, apex], inside, paint);
        tri_out(
            &mut mesh,
            [lo, lo2, [0.5, 0.0, 0.5]],
            [0.5, 0.5, 0.5],
            paint,
        );
    }
    mesh
}

/// A corner slope in the unit box: a tetrahedron over the floor triangle at the low-`x`, low-`z`
/// corner, its edge up that corner (issue #1966); `yaw` turns it to the shape's corner.
fn hill_corner(paint: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let (o, x, z, top) = (
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 1.0, 0.0],
    );
    let inside = [0.2, 0.2, 0.2];
    let mid = |p: [f32; 3], q: [f32; 3]| {
        [
            p[0].midpoint(q[0]),
            p[1].midpoint(q[1]),
            p[2].midpoint(q[2]),
        ]
    };
    for [a, b, c] in [[o, x, z], [o, x, top], [o, z, top], [x, z, top]] {
        // Each face in four, so the slope shades and clips like the other hills.
        let (ab, bc, ca) = (mid(a, b), mid(b, c), mid(c, a));
        for face in [[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]] {
            tri_out(&mut mesh, face, inside, paint);
        }
    }
    mesh
}

/// Five stripes along `x`, alternating `a` and `b`: a beach towel or mat (issue #2056).
fn flat_stripes(a: Paint, b: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    for i in 0..5u8 {
        let z = f32::from(i) / 5.0;
        let paint = if i % 2 == 0 { a } else { b };
        ground(&mut mesh, [0.0, z], [1.0, z + 0.2], paint);
    }
    mesh
}

/// Tiles the unit square with cells: each rectangle `[u0, u1, v0, v1]` in `rects` (later ones on
/// top) takes its paint, and the rest of the square takes `base`. No two cells overlap.
fn flat_cells(mesh: &mut OpenModelMesh, base: Paint, rects: &[([f32; 4], Paint)]) {
    let mut us = vec![0.0, 1.0];
    let mut vs = vec![0.0, 1.0];
    for ([u0, u1, v0, v1], _) in rects {
        us.extend([*u0, *u1]);
        vs.extend([*v0, *v1]);
    }
    us.sort_by(f32::total_cmp);
    vs.sort_by(f32::total_cmp);
    us.dedup();
    vs.dedup();
    for (&u0, &u1) in us.iter().zip(us.iter().skip(1)) {
        for (&v0, &v1) in vs.iter().zip(vs.iter().skip(1)) {
            let (cu, cv) = (u0.midpoint(u1), v0.midpoint(v1));
            let paint = rects
                .iter()
                .rev()
                .find(|([a0, a1, b0, b1], _)| (*a0..*a1).contains(&cu) && (*b0..*b1).contains(&cv))
                .map_or(base, |(_, paint)| *paint);
            ground(mesh, [u0, v0], [u1, v1], paint);
        }
    }
}

/// A towel of light blue with three navy blocks down its middle.
fn towel_blocks() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let blocks = [0.1, 0.4, 0.75].map(|u| ([u, u + 0.15, 0.3, 0.7], WATER));
    flat_cells(&mut mesh, super::scenery::PERIWINKLE, &blocks);
    mesh
}

/// A towel of navy with a maroon panel in its centre.
fn towel_panel() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    flat_cells(&mut mesh, WATER, &[([0.25, 0.75, 0.25, 0.75], TOWEL_RED)]);
    mesh
}

/// Alternating diagonal bands of `a` and `b` across the square: eight strips of `x - z`, each a
/// quarter of the span `-1..1`, clipped to the square.
fn flat_diag(a: Paint, b: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let square = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    for k in 0..8u8 {
        let lo = -1.0 + 0.25 * f32::from(k);
        let hi = lo + 0.25;
        let paint = if k % 2 == 0 { a } else { b };
        let low = clip_convex(&square, |[u, v]| u - v - lo);
        let band = clip_convex(&low, |[u, v]| hi - (u - v));
        if let Some((&first, rest)) = band.split_first() {
            for (&a, &b) in rest.iter().zip(rest.iter().skip(1)) {
                // Clipping can repeat a corner, which leaves a fan triangle with no area.
                let cross =
                    (a[0] - first[0]) * (b[1] - first[1]) - (a[1] - first[1]) * (b[0] - first[0]);
                if cross.abs() > 1e-9 {
                    ground_tri(&mut mesh, first, a, b, paint);
                }
            }
        }
    }
    mesh
}

/// The convex polygon `poly` cut to where `side` is not negative (Sutherland-Hodgman).
fn clip_convex(poly: &[[f32; 2]], side: impl Fn([f32; 2]) -> f32) -> Vec<[f32; 2]> {
    let mut out = Vec::new();
    for (&p, &q) in poly.iter().zip(poly.iter().cycle().skip(1)) {
        let (sp, sq) = (side(p), side(q));
        if sp >= 0.0 {
            out.push(p);
        }
        if (sp >= 0.0) != (sq >= 0.0) {
            let t = sp / (sp - sq);
            out.push([p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]);
        }
    }
    out
}

/// Four triangles meeting at the square's centre, one per edge: south, east, north, west.
fn flat_quarters(paints: [Paint; 4]) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let c = [0.5, 0.5];
    let [south, east, north, west] = paints;
    ground_tri(&mut mesh, c, [0.0, 0.0], [1.0, 0.0], south);
    ground_tri(&mut mesh, c, [1.0, 0.0], [1.0, 1.0], east);
    ground_tri(&mut mesh, c, [1.0, 1.0], [0.0, 1.0], north);
    ground_tri(&mut mesh, c, [0.0, 1.0], [0.0, 0.0], west);
    mesh
}

/// An octagon of `inner` framed by `outer` out to the square's edge: a putting green.
fn flat_ring(inner: Paint, outer: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let ring = octagon(0.75);
    let rim = square_rim();
    let next = |v: [[f32; 2]; 8]| v.into_iter().cycle().skip(1);
    for (((r, r_next), m), m_next) in ring.into_iter().zip(next(ring)).zip(rim).zip(next(rim)) {
        ground_tri(&mut mesh, [0.5, 0.5], r, r_next, inner);
        ground_tri(&mut mesh, r, m, m_next, outer);
        ground_tri(&mut mesh, r, m_next, r_next, outer);
    }
    mesh
}

/// Half-width, along `x`, of the sand path [`flat_path_diag`] runs corner to corner.
const PATH_HALF: f32 = 0.12;

/// Lawn crossed by a sand path from `(0, 0)` to `(1, 1)`.
fn flat_path_diag() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let w = PATH_HALF;
    ground_tri(&mut mesh, [w, 0.0], [1.0, 0.0], [1.0, 1.0 - w], LAWN);
    ground_tri(&mut mesh, [0.0, w], [1.0 - w, 1.0], [0.0, 1.0], LAWN);
    let path = [
        [w, 0.0],
        [1.0, 1.0 - w],
        [1.0, 1.0],
        [1.0 - w, 1.0],
        [0.0, w],
    ];
    for (&a, &b) in path.iter().zip(path.iter().skip(1)) {
        ground_tri(&mut mesh, [0.0, 0.0], a, b, SAND);
    }
    mesh
}

/// A low grassy hump over the whole box, its top a third of the footprint: a raised fairway.
fn mound(paint: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    hexahedron(
        &mut mesh,
        |i, j, k| {
            let lo = if j { 0.33 } else { 0.0 };
            let hi = if j { 0.67 } else { 1.0 };
            [
                if i { hi } else { lo },
                if j { 1.0 } else { 0.0 },
                if k { hi } else { lo },
            ]
        },
        paint,
    );
    mesh
}

/// Hedge walls of a garden maze: an outer ring open at `-z`, an inner ring open at `+z`, a
/// centre block.
fn hedge_maze() -> OpenModelMesh {
    const T: f32 = 0.1;
    let mut mesh = OpenModelMesh::default();
    let mut wall = |x0: f32, z0: f32, x1: f32, z1: f32| {
        cuboid(&mut mesh, [x0, 0.0, z0], [x1, 1.0, z1], LEAF);
    };
    wall(0.0, 0.0, T, 1.0);
    wall(1.0 - T, 0.0, 1.0, 1.0);
    wall(T, 1.0 - T, 1.0 - T, 1.0);
    wall(T, 0.0, 0.4, T);
    wall(0.6, 0.0, 1.0 - T, T);
    wall(0.25, 0.25, 0.25 + T, 0.75);
    wall(0.75 - T, 0.25, 0.75, 0.75);
    wall(0.25 + T, 0.25, 0.75 - T, 0.25 + T);
    wall(0.45, 0.45, 0.55, 0.55);
    mesh
}

/// `mesh` reflected across `x = 0.5`, its triangles rewound so their fronts still face out: the
/// hill builders below read their shares off `shape-views`, whose top and front views show `+x`
/// on the left.
fn mirror_x(mut mesh: OpenModelMesh) -> OpenModelMesh {
    for (tri, _) in &mut mesh.triangles {
        let [a, b, c] = tri.map(|[x, y, z]| [1.0 - x, y, z]);
        *tri = [a, c, b];
    }
    mesh
}

// The sand mesas take their shares off `shape-views`' top view (`x` across the page, `+z` up)
// and side view (`z` across, `+z` right); each is mirrored in `x` by its caller.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_has_a_mesh_and_ground_pieces_lie_flat() {
        for &name in FLAT.iter().chain(SOLID) {
            let mesh = mesh(name).expect(name);
            assert!(!mesh.triangles.is_empty(), "{name}");
        }
        for &name in FLAT {
            for (corners, _) in &mesh(name).expect(name).triangles {
                assert!(corners.iter().all(|c| c[1] == 0.0), "{name} lies on y = 0");
            }
        }
    }

    #[test]
    fn towels_cover_the_square_once() {
        for name in [
            "tile:towel:stripes",
            "tile:towel:blocks",
            "tile:towel:diag",
            "tile:towel:panel",
            "tile:towel:quarters",
        ] {
            let area: f32 = mesh(name)
                .expect(name)
                .triangles
                .iter()
                .map(|([a, b, c], _)| {
                    let (u, v) = ([b[0] - a[0], b[2] - a[2]], [c[0] - a[0], c[2] - a[2]]);
                    0.5 * (u[0] * v[1] - u[1] * v[0]).abs()
                })
                .sum();
            assert!((area - 1.0).abs() < 1e-4, "{name} covers {area}");
        }
    }

    #[test]
    fn ground_pieces_face_up() {
        for &name in FLAT {
            for ([a, b, c], _) in &mesh(name).expect(name).triangles {
                let (u, v) = ([b[0] - a[0], b[2] - a[2]], [c[0] - a[0], c[2] - a[2]]);
                // The normal's y is u.z * v.x - u.x * v.z, as tri computes it.
                assert!(
                    u[1] * v[0] - u[0] * v[1] > 0.0,
                    "{name}: {a:?} {b:?} {c:?} faces up"
                );
            }
        }
    }

    #[test]
    fn the_mound_peaks_inside_its_box() {
        let mesh = mesh("mound:fairway").expect("mound:fairway");
        for (corners, _) in &mesh.triangles {
            for c in corners {
                assert!(c.iter().all(|v| (0.0..=1.0).contains(v)), "{c:?}");
                if c[1] > 1.0 - 1e-6 {
                    assert!((0.3..=0.7).contains(&c[0]) && (0.3..=0.7).contains(&c[2]));
                }
            }
        }
    }
}
