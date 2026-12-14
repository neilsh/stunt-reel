//! Generators for the scenery families of issue #1928 step 7 beyond buildings: flat ground pieces,
//! trees and bushes, fences and walls, tunnel portals and bridges, each in a unit box.

use super::{OpenModelMesh, Paint, cuboid, gable_roof, prism, quad, tri};

#[cfg(test)]
/// The flat ground pieces' generator names: each is one-sided quads on `y = 0`, wound upward,
/// tiled without overlap so no two of its faces share a point of the plane.
pub(super) const FLAT: &[&str] = &[
    "flat:road",
    "flat:road:4m",
    "flat:highway",
    "flat:road:diag",
    "flat:road:diag2",
    "flat:road:bend",
    "flat:road:bend2",
    "flat:runways",
    "flat:coast",
    "flat:lake",
    "flat:fields",
    "flat:farm",
    "flat:patch:olive",
    "flat:patch:grass",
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
/// The solid generators: trees, bushes, fences, walls, tunnels and bridges.
pub(super) const SOLID: &[&str] = &[
    "bush:clump",
    "fence:rail",
    "fence:edge",
    "wall:brick",
    "wall:stone",
    "hedge",
    "hedge:ell",
    "arch",
    "arch:tan",
    "tunnel:mountain",
    "tunnel:mountain2",
    "tunnel:portal",
    "tunnel:hill",
    "barn:open",
    "bridge:deck",
    "bridge:arch",
    "bridge:arch:half",
    "bridge:cable",
    "bridge:cable:fall",
    "bridge:hangers",
    "bridge:hangers:up",
    "bridge:truss",
    "bridge:pier",
    "bridge:arch:foot",
    "bridge:pier:arch",
    "bridge:pier:trestle",
    "bridge:rope:planks",
    "bridge:span:brace",
    "ramp:plank:peaked",
    "ramp:thin",
    "ramp:thin:rev",
    "scenery:ramp:grey",
    "scenery:ramps:diag:cable",
    "scenery:ramps:diag:road",
    "sign:gantry:green",
    "terrain:aqueduct:trough",
    "terrain:channel:cross",
    "terrain:channel:cut",
    "terrain:embankment:river",
    "ramp",
    "ramp:road",
    "hill:peak:sand",
    "hill:peak:grass",
    "hill:peak:olive",
    "hill:corner:sand",
    "hill:corner:olive",
    "hill:notch:sand",
    "hill:pass:sand",
    "hill:shelf:sand",
    "hill:spur:sand",
    "hill:mesa:sand",
    "hill:mesa:steep",
    "hill:mesa:step",
    "hill:mesa:ramp",
    "hill:mesa:ramp2",
    "crater",
    "crater:edge",
    "crater:pool",
    "crater:dam",
    "mound:fairway",
    "hedge:maze",
    "rock:grey",
    "rock:stone",
    "cactus:green",
    "tent:camo",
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
const MARKING: Paint = flat_paint(63);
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
/// Barn walls: the red ramp's bright levels.
const BARN_RED: Paint = Paint {
    base: 16,
    dim: 6,
    bright: 13,
};

const TIMBER: Paint = Paint {
    base: 64,
    dim: 4,
    bright: 14,
};
const BRICK: Paint = Paint {
    base: 144,
    dim: 0,
    bright: 6,
};
const STONE: Paint = Paint {
    base: 0,
    dim: 5,
    bright: 13,
};
const ROCK: Paint = Paint {
    base: 64,
    dim: 2,
    bright: 12,
};
/// Hills of issue #1966: the sand, green and olive ramps, shaded.
const HILL_SAND: Paint = Paint {
    base: 80,
    dim: 2,
    bright: 12,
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
const STEEL: Paint = Paint {
    base: 32,
    dim: 4,
    bright: 18,
};
const GIRDER: Paint = Paint {
    base: 136,
    dim: 2,
    bright: 7,
};
const CABLE: Paint = Paint {
    base: 16,
    dim: 2,
    bright: 10,
};
pub(super) const ROADBED: Paint = Paint {
    base: 32,
    dim: 2,
    bright: 10,
};

/// Towel stripes (issue #2056): the red ramp, unshaded.
const TOWEL_RED: Paint = flat_paint(20);

/// The towels' yellow: the palette's bright yellow ramp, as the signs use it.
const TOWEL_YELLOW: Paint = Paint {
    base: 64,
    dim: 20,
    bright: 30,
};
/// Cloud puffs (issue #2056): the grey ramp's top, white under the island palette.
const CLOUD: Paint = Paint {
    base: 0,
    dim: 12,
    bright: 15,
};

/// The mesh of generator `name` from this module, if it is one.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    if let Some(mesh) = one_off_mesh(name) {
        return Some(mesh);
    }
    Some(match name {
        "flat:road" => flat_road(),
        "flat:road:4m" => flat_road_4m(),
        "flat:highway" => flat_highway(),
        "flat:road:diag" => flat_strip(&[[0.06, 0.06], [0.94, 0.94]], 0.16, ASPHALT),
        "flat:road:diag2" => flat_strip(&[[0.94, 0.06], [0.06, 0.94]], 0.16, ASPHALT),
        "flat:road:bend" => flat_strip(&bend(false), 0.2, ASPHALT),
        "flat:road:bend2" => flat_strip(&bend(true), 0.2, ASPHALT),
        "flat:runways" => flat_runways(),
        "flat:coast" => flat_bands(&[(0.4, WATER), (0.55, SAND), (1.0, LAWN)]),
        "flat:lake" => flat_lake(),
        "flat:fields" => flat_fields(),
        "flat:farm" => flat_farm(),
        "flat:patch:olive" => flat_octagon(SCRUB),
        "flat:patch:grass" => flat_octagon(LAWN),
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
        "bush:clump" => bush_clump(),
        "fence:rail" => fence_rail(),
        "fence:edge" => fence_edge(),
        "wall:brick" => wall(BRICK),
        "wall:stone" => wall(STONE),
        "hedge" => hedge(),
        "hedge:ell" => hedge_ell(),
        "arch" => arch(STONE),
        "arch:tan" => arch(super::WALL_TAN),
        "tunnel:mountain" => tunnel_mountain(false),
        "tunnel:mountain2" => tunnel_mountain(true),
        "tunnel:portal" => tunnel_portal(),
        "tunnel:hill" => tunnel_hill(),
        "barn:open" => barn_open(),
        "bridge:deck" => bridge_deck(),
        "bridge:arch" => bridge_arch(false),
        "bridge:arch:half" => bridge_arch(true),
        "bridge:cable" => bridge_cable(false),
        "bridge:cable:fall" => bridge_cable(true),
        "bridge:hangers" => bridge_hangers(false),
        "bridge:hangers:up" => bridge_hangers(true),
        "bridge:truss" => bridge_truss(),
        "bridge:pier" => bridge_pier(),
        "ramp" => ramp(false),
        "ramp:road" => ramp(true),
        "hill:peak:sand" => hill_peak(HILL_SAND),
        "hill:peak:grass" => hill_peak(GRASS_HILL),
        "hill:peak:olive" => hill_peak(OLIVE_HILL),
        "hill:corner:sand" => hill_corner(HILL_SAND),
        "hill:corner:olive" => hill_corner(OLIVE_HILL),
        "hill:notch:sand" => hill_notch(HILL_SAND),
        "hill:pass:sand" => mirror_x(hill_pass(HILL_SAND)),
        "hill:spur:sand" => hill_spur(HILL_SAND),
        "hill:mesa:sand" => mirror_x(mesa(HILL_SAND)),
        "hill:mesa:steep" => mirror_x(mesa_steep(HILL_SAND)),
        "hill:mesa:step" => mirror_x(mesa_step(HILL_SAND)),
        "hill:mesa:ramp" => mirror_x(mesa_ramp(HILL_SAND)),
        "hill:mesa:ramp2" => mirror_z(mirror_x(mesa_ramp(HILL_SAND))),
        "crater" => crater(Crater::Ring),
        "crater:edge" => crater(Crater::Edge),
        "crater:pool" => crater(Crater::Pool),
        "crater:dam" => crater(Crater::Dam),
        "hill:shelf:sand" => mirror_x(hill_shelf(HILL_SAND)),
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
        "rock:grey" => rock(),
        "rock:stone" => rock_in(super::WALL_GREY),
        "cactus:green" => cactus(),
        "tent:camo" => tent(),
        "blocks:stone" => blocks(STONE),
        "cloud:bank" => cloud_bank(),
        _ => return None,
    })
}

/// Appends the upward quad over `x0..x1` by `z0..z1` on `y = 0`.
fn ground(mesh: &mut OpenModelMesh, [x0, z0]: [f32; 2], [x1, z1]: [f32; 2], paint: Paint) {
    quad(
        mesh,
        [[x0, 0.0, z0], [x0, 0.0, z1], [x1, 0.0, z1], [x1, 0.0, z0]],
        paint,
    );
}

/// Appends the upward triangle `a b c` on `y = 0`, whichever way its corners run.
fn ground_tri(mesh: &mut OpenModelMesh, a: [f32; 2], b: [f32; 2], c: [f32; 2], paint: Paint) {
    let cross = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    let [a, b, c] = [a, b, c].map(|[x, z]| [x, 0.0, z]);
    // Upward means the corners run from +x toward +z seen from above, a negative cross here.
    if cross < 0.0 {
        tri(mesh, a, b, c, paint);
    } else {
        tri(mesh, a, c, b, paint);
    }
}

/// The road along `x`: two lanes either side of a dashed centre line.
fn flat_road() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    ground(&mut mesh, [0.0, 0.0], [1.0, 0.47], ASPHALT);
    ground(&mut mesh, [0.0, 0.53], [1.0, 1.0], ASPHALT);
    dashes(&mut mesh, 0.47, 0.53, 8);
    mesh
}

/// A 4 m road square (issue #2481): its centre line four thin dashes along `x`, about the
/// game's metre spacing, so squares laid end to end read as a dashed lane line, not dots.
fn flat_road_4m() -> OpenModelMesh {
    let (z0, z1) = (0.485, 0.515);
    let mut mesh = OpenModelMesh::default();
    ground(&mut mesh, [0.0, 0.0], [1.0, z0], ASPHALT);
    ground(&mut mesh, [0.0, z1], [1.0, 1.0], ASPHALT);
    let step = 0.25;
    for i in 0..4u8 {
        let x = step * f32::from(i);
        let (a, b) = (x + 0.2 * step, x + 0.8 * step);
        ground(&mut mesh, [x, z0], [a, z1], ASPHALT);
        ground(&mut mesh, [a, z0], [b, z1], MARKING);
        ground(&mut mesh, [b, z0], [x + step, z1], ASPHALT);
    }
    mesh
}

/// Appends `count` dashes along `x` between `z0` and `z1`, asphalt between them.
fn dashes(mesh: &mut OpenModelMesh, z0: f32, z1: f32, count: u8) {
    let step = 1.0 / f32::from(count);
    for i in 0..count {
        let x = step * f32::from(i);
        ground(mesh, [x, z0], [x + step * 0.5, z1], MARKING);
        ground(mesh, [x + step * 0.5, z0], [x + step, z1], ASPHALT);
    }
}

/// The dual carriageway along `x`: two dashed roadways either side of a grass median.
fn flat_highway() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    for (z0, z1) in [(0.0f32, 0.42), (0.58, 1.0)] {
        let mid = z0.midpoint(z1);
        ground(&mut mesh, [0.0, z0], [1.0, mid - 0.02], ASPHALT);
        ground(&mut mesh, [0.0, mid + 0.02], [1.0, z1], ASPHALT);
        dashes(&mut mesh, mid - 0.02, mid + 0.02, 6);
    }
    ground(&mut mesh, [0.0, 0.42], [1.0, 0.58], LAWN);
    mesh
}

/// Two parallel runways along `x`, each with a dashed centre line.
fn flat_runways() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    for (z0, z1) in [(0.0f32, 0.3), (0.55, 0.85)] {
        let mid = z0.midpoint(z1);
        ground(&mut mesh, [0.0, z0], [1.0, mid - 0.015], ASPHALT);
        ground(&mut mesh, [0.0, mid + 0.015], [1.0, z1], ASPHALT);
        dashes(&mut mesh, mid - 0.015, mid + 0.015, 10);
    }
    ground(&mut mesh, [0.0, 0.95], [1.0, 1.0], ASPHALT);
    mesh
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

/// The quarter-circle centre line of a bend from the middle of `z = 0` round to the middle of
/// `x = 1`, or of `x = 0` when `mirror`.
fn bend(mirror: bool) -> [[f32; 2]; 7] {
    let mut points = [[0.0; 2]; 7];
    for (i, point) in points.iter_mut().enumerate() {
        #[expect(clippy::cast_precision_loss, reason = "i is below 7")]
        let angle = core::f32::consts::FRAC_PI_2 * i as f32 / 6.0;
        let (sin, cos) = angle.sin_cos();
        let x = 1.0 - 0.5 * cos;
        *point = [if mirror { 1.0 - x } else { x }, 0.5 * sin];
    }
    points
}

/// A strip of `width` along `line`, one quad per segment.
fn flat_strip(line: &[[f32; 2]], width: f32, paint: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let half = width * 0.5;
    let at = |i: usize| {
        line.get(i.min(line.len().saturating_sub(1)))
            .copied()
            .unwrap_or_default()
    };
    let side = |i: usize| -> [f32; 2] {
        let (prev, next) = (at(i.saturating_sub(1)), at(i.saturating_add(1)));
        let [dx, dz] = [next[0] - prev[0], next[1] - prev[1]];
        let len = dx.hypot(dz).max(1e-6);
        [-dz / len * half, dx / len * half]
    };
    for (i, pair) in line.windows(2).enumerate() {
        let &[a, b] = pair else { continue };
        let [sa, sb] = [side(i), side(i.saturating_add(1))];
        let clamp = |[x, z]: [f32; 2]| [x.clamp(0.0, 1.0), z.clamp(0.0, 1.0)];
        let a0 = clamp([a[0] - sa[0], a[1] - sa[1]]);
        let a1 = clamp([a[0] + sa[0], a[1] + sa[1]]);
        let b0 = clamp([b[0] - sb[0], b[1] - sb[1]]);
        let b1 = clamp([b[0] + sb[0], b[1] + sb[1]]);
        ground_tri(&mut mesh, a0, b0, b1, paint);
        ground_tri(&mut mesh, a0, b1, a1, paint);
    }
    mesh
}

/// Three rounded bushes of different heights.
fn bush_clump() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    prism(&mut mesh, (0.32, 0.38), 0.32, 0.0, 1.0, 8, LEAF);
    prism(&mut mesh, (0.7, 0.32), 0.3, 0.0, 0.75, 8, LEAF);
    prism(&mut mesh, (0.62, 0.72), 0.28, 0.0, 0.6, 8, LEAF);
    mesh
}

/// The boulder's eight corners, indexed as a [`hexahedron`]'s: the low ring then the high one,
/// with fixed offsets that keep its silhouette irregular.
const BOULDER: [[f32; 3]; 8] = [
    [0.04, 0.00, 0.10],
    [0.84, 0.00, 0.00],
    [0.12, 0.66, 0.04],
    [0.78, 0.94, 0.16],
    [0.00, 0.00, 0.88],
    [0.96, 0.00, 0.78],
    [0.18, 0.72, 0.94],
    [0.90, 0.58, 0.84],
];

/// A low-poly faceted boulder on `y = 0`: an irregular eight-cornered blob about 1 m across.
pub(super) fn rock() -> OpenModelMesh {
    rock_in(ROCK)
}

/// [`rock`] in `paint`: the same faceted blob, another colour.
pub(super) fn rock_in(paint: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let [b000, b100, b010, b110, b001, b101, b011, b111] = BOULDER;
    let corner = |x: bool, y: bool, z: bool| match (x, y, z) {
        (false, false, false) => b000,
        (true, false, false) => b100,
        (false, true, false) => b010,
        (true, true, false) => b110,
        (false, false, true) => b001,
        (true, false, true) => b101,
        (false, true, true) => b011,
        (true, true, true) => b111,
    };
    hexahedron(&mut mesh, corner, paint);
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

/// The tent's wall height as a share of its total height.
const TENT_WALL: f32 = 0.62;

/// A low tan tent: a wide box body under a shallow pitched roof, in the unit box.
pub(super) fn tent() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(
        &mut mesh,
        [0.0, 0.0, 0.0],
        [1.0, TENT_WALL, 1.0],
        super::WALL_TAN,
    );
    gable_roof(
        &mut mesh,
        [0.0, TENT_WALL, 0.0],
        [1.0, 1.0, 1.0],
        super::WALL_TAN,
    );
    mesh
}

/// A post-and-rail fence along `x`: nine posts and two rails.
fn fence_rail() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    for i in 0..9u8 {
        let x = f32::from(i) / 8.0;
        let (x0, x1) = ((x - 0.01).max(0.0), (x + 0.01).min(1.0));
        cuboid(&mut mesh, [x0, 0.0, 0.0], [x1, 1.0, 1.0], TIMBER);
    }
    for (y0, y1) in [(0.4, 0.5), (0.8, 0.9)] {
        cuboid(&mut mesh, [0.0, y0, 0.3], [1.0, y1, 0.7], TIMBER);
    }
    mesh
}

/// A post-and-rail fence along the `z = 0` edge of its box, the rest of the box open.
fn fence_edge() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    for i in 0..5u8 {
        let x = f32::from(i) / 4.0;
        let (x0, x1) = ((x - 0.02).max(0.0), (x + 0.02).min(1.0));
        cuboid(&mut mesh, [x0, 0.0, 0.0], [x1, 1.0, 0.04], TIMBER);
    }
    for (y0, y1) in [(0.4, 0.5), (0.8, 0.9)] {
        cuboid(&mut mesh, [0.0, y0, 0.01], [1.0, y1, 0.03], TIMBER);
    }
    // A pin at the far corner keeps the mesh's extent the whole box, so the fit does not stretch it.
    cuboid(&mut mesh, [0.98, 0.0, 0.98], [1.0, 0.02, 1.0], TIMBER);
    mesh
}

/// A wall along `x` with a coping on top.
fn wall(paint: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.0, 0.0, 0.1], [1.0, 0.92, 0.9], paint);
    cuboid(&mut mesh, [0.0, 0.92, 0.0], [1.0, 1.0, 1.0], paint);
    mesh
}

/// A clipped hedge along `x`.
fn hedge() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], LEAF);
    mesh
}

/// A thin hedge along the `x = 0` and `z = 1` edges of its box: an L.
fn hedge_ell() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.0, 0.0, 0.0], [0.12, 1.0, 1.0], LEAF);
    cuboid(&mut mesh, [0.0, 0.0, 0.88], [1.0, 1.0, 1.0], LEAF);
    mesh
}

/// A gateway arch along `x` in `paint`: two piers and a lintel, open under the lintel.
fn arch(paint: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.0, 0.0, 0.0], [0.2, 1.0, 1.0], paint);
    cuboid(&mut mesh, [0.8, 0.0, 0.0], [1.0, 1.0, 1.0], paint);
    cuboid(&mut mesh, [0.2, 0.6, 0.0], [0.8, 1.0, 1.0], paint);
    mesh
}

/// The bore's sides, floor and top as a fraction of the mountain's width and height. The floor
/// is where the community film PART3 (issue #1948) runs its train through 0x05E2, about 10 m
/// up a 15 m mountain, centred on the shape's origin.
const BORE: (f32, f32, f32, f32) = (0.53, 0.74, 0.67, 0.87);

/// The sand peak's ridge over `x` as `(x, height)` knots, shares of the box, read from 0x05E2's
/// front view (`stuntreel shape-views`, issue #1992): a straight flank up to a short summit, a
/// shoulder over the bore's far side, and a long fall to the box's end. The shoulder stands at
/// 0.9 rather than the game's 0.84 so it roofs [`BORE`].
const MOUNTAIN_RIDGE: [(f32, f32); 5] =
    [(0.0, 0.0), (0.4, 1.0), (0.48, 1.0), (0.74, 0.9), (1.0, 0.0)];

/// The height of the piecewise-linear ridge through `knots` at `x`.
fn ridge_height(knots: &[(f32, f32)], x: f32) -> f32 {
    knots
        .iter()
        .zip(knots.iter().skip(1))
        .find(|(_, next)| x <= next.0)
        .map_or(0.0, |(&(x0, h0), &(x1, h1))| {
            h0 + (h1 - h0) * (x - x0) / (x1 - x0)
        })
}

/// A sand mountain along [`MOUNTAIN_RIDGE`] (mirrored across `x = 0.5` when `mirror`, as 0x05E4
/// mirrors 0x05E2), with a bore through it along `z` between [`BORE`]'s sides from its floor to
/// its top.
fn tunnel_mountain(mirror: bool) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let (left, right, floor, top) = BORE;
    let height = |x: f32| ridge_height(&MOUNTAIN_RIDGE, x);
    let mut slab = |x0: f32, x1: f32, low: f32, cap: Option<f32>| {
        hexahedron(
            &mut mesh,
            |i, j, k| {
                let x = if i { x1 } else { x0 };
                let y = if j {
                    cap.unwrap_or_else(|| height(x))
                } else {
                    low.min(height(x))
                };
                [x, y, if k { 1.0 } else { 0.0 }]
            },
            HILL_SAND,
        );
    };
    for (x0, x1) in [(0.0, 0.4), (0.4, 0.48), (0.48, left), (right, 1.0)] {
        slab(x0, x1, 0.0, None);
    }
    slab(left, right, 0.0, Some(floor));
    slab(left, right, top, None);
    if mirror { mirror_x(mesh) } else { mesh }
}

/// The spur's ridge over `x` as `(x, height)` knots, and its fall across `z` as `(z, share of the
/// ridge height)` knots, read from 0x05EF's front and side views (issue #1992).
const SPUR_RIDGE: [(f32, f32); 4] = [(0.0, 0.0), (0.44, 0.83), (0.69, 1.0), (1.0, 0.0)];
const SPUR_FALL: [(f32, f32); 3] = [(0.0, 1.0), (0.53, 0.39), (1.0, 0.0)];

/// A sand spur: a ridge along `x` ([`SPUR_RIDGE`]) against `z = 0`, falling across `z` to the
/// ground at `z = 1` ([`SPUR_FALL`]), as the game's 0x05EF beside TRAINTNL's tunnel.
fn hill_spur(paint: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    for (&(x0, ridge0), &(x1, ridge1)) in SPUR_RIDGE.iter().zip(SPUR_RIDGE.iter().skip(1)) {
        for (&(z0, fall0), &(z1, fall1)) in SPUR_FALL.iter().zip(SPUR_FALL.iter().skip(1)) {
            hexahedron(
                &mut mesh,
                |i, j, k| {
                    let (x, ridge) = if i { (x1, ridge1) } else { (x0, ridge0) };
                    let (z, fall) = if k { (z1, fall1) } else { (z0, fall0) };
                    [x, if j { ridge * fall } else { 0.0 }, z]
                },
                paint,
            );
        }
    }
    mesh
}

/// The through bore of [`tunnel_hill`] across `z` and up `y`, as a fraction of the hill's depth and
/// height: in metres on 0x05E6 it matches [`tunnel_portal`]'s arch on 0x05F1/0x05F2, so the hill
/// continues the portals either side of it.
const HILL_BORE: (f32, f32, f32) = (0.3, 0.7, 1.0 / 3.0);

/// A rock hill whose ridge runs along `x` over a bore through it along `x` ([`HILL_BORE`]), for the
/// mountain between two tunnel portals (TRAINTNL's 0x05E6, issue #1948).
fn tunnel_hill() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let (near, far, top) = HILL_BORE;
    let height = |z: f32| 1.0 - 0.5 * (2.0 * z - 1.0).abs();
    let mut slab = |z0: f32, z1: f32, low: f32| {
        hexahedron(
            &mut mesh,
            |i, j, k| {
                let z = if k { z1 } else { z0 };
                [
                    if i { 1.0 } else { 0.0 },
                    if j { height(z) } else { low },
                    z,
                ]
            },
            ROCK,
        );
    };
    slab(0.0, near, 0.0);
    slab(far, 1.0, 0.0);
    slab(near, 0.5, top);
    slab(0.5, far, top);
    mesh
}

/// Height of the barn's through passage, a share of the box height.
const BARN_PASSAGE_TOP: f32 = 0.51;
/// The barn passage's side, a share of the box depth from each wall.
const BARN_PASSAGE_SIDE: f32 = 0.25;

/// A gambrel barn along `x` with a passage through it from end to end, in a unit box.
fn barn_open() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let (side, top) = (BARN_PASSAGE_SIDE, BARN_PASSAGE_TOP);
    let (eave, knee) = (0.19, 0.76);
    // Each piece is a profile in (z, y) run along x: [near-low, far-low, near-high, far-high].
    let pieces: [[[f32; 2]; 4]; 4] = [
        [[0.0, 0.0], [side, 0.0], [0.0, eave], [side, knee]],
        [
            [1.0 - side, 0.0],
            [1.0, 0.0],
            [1.0 - side, knee],
            [1.0, eave],
        ],
        [[side, top], [0.5, top], [side, knee], [0.5, 1.0]],
        [
            [0.5, top],
            [1.0 - side, top],
            [0.5, 1.0],
            [1.0 - side, knee],
        ],
    ];
    for profile in pieces {
        hexahedron(
            &mut mesh,
            |x, y, z| {
                let [lo_near, lo_far, hi_near, hi_far] = profile;
                let [pz, py] = match (y, z) {
                    (false, false) => lo_near,
                    (false, true) => lo_far,
                    (true, false) => hi_near,
                    (true, true) => hi_far,
                };
                [if x { 1.0 } else { 0.0 }, py, pz]
            },
            BARN_RED,
        );
    }
    mesh
}

/// A portal wall facing `±x`: the wall across `z` with an open arch at its foot, centred.
fn tunnel_portal() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.0, 0.0, 0.0], [1.0, 1.0, 0.3], ROCK);
    cuboid(&mut mesh, [0.0, 0.0, 0.7], [1.0, 1.0, 1.0], ROCK);
    cuboid(&mut mesh, [0.0, 0.5, 0.3], [1.0, 1.0, 0.7], ROCK);
    cuboid(&mut mesh, [0.0, 0.45, 0.28], [0.15, 0.5, 0.72], STONE);
    mesh
}

/// A deck along `x` on its own thickness, with a low parapet each side.
fn bridge_deck() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.0, 0.0, 0.0], [1.0, 0.7, 1.0], ROADBED);
    cuboid(&mut mesh, [0.0, 0.7, 0.0], [1.0, 1.0, 0.06], STEEL);
    cuboid(&mut mesh, [0.0, 0.7, 0.94], [1.0, 1.0, 1.0], STEEL);
    mesh
}

/// Appends a closed slab of `thickness` in `y` under the polyline `points` (`x`, `y`) across
/// `z0..z1`.
fn push_curve(
    mesh: &mut OpenModelMesh,
    points: &[[f32; 2]],
    thickness: f32,
    (z0, z1): (f32, f32),
    paint: Paint,
) {
    for pair in points.windows(2) {
        let &[[x0, y0], [x1, y1]] = pair else {
            continue;
        };
        hexahedron(
            mesh,
            |i, j, k| {
                let (x, y) = if i { (x1, y1) } else { (x0, y0) };
                [
                    x,
                    if j { y } else { y - thickness },
                    if k { z1 } else { z0 },
                ]
            },
            paint,
        );
    }
}

/// Appends the closed hexahedron whose corner `corner(x_high, y_high, z_high)` sits where a
/// cuboid's would, its faces wound as [`cuboid`]'s.
pub(in crate::world) fn hexahedron(
    mesh: &mut OpenModelMesh,
    corner: impl Fn(bool, bool, bool) -> [f32; 3],
    paint: Paint,
) {
    let p = |x: u8, y: u8, z: u8| corner(x == 1, y == 1, z == 1);
    for corners in [
        [p(0, 0, 0), p(0, 0, 1), p(0, 1, 1), p(0, 1, 0)],
        [p(1, 0, 0), p(1, 1, 0), p(1, 1, 1), p(1, 0, 1)],
        [p(0, 0, 0), p(1, 0, 0), p(1, 0, 1), p(0, 0, 1)],
        [p(0, 1, 0), p(0, 1, 1), p(1, 1, 1), p(1, 1, 0)],
        [p(0, 0, 0), p(0, 1, 0), p(1, 1, 0), p(1, 0, 0)],
        [p(0, 0, 1), p(1, 0, 1), p(1, 1, 1), p(0, 1, 1)],
    ] {
        quad(mesh, corners, paint);
    }
}

/// Points on an arch along `x` from `(0, low)` up to `(0.5, 1)` and back to `(1, low)`.
fn arch_points(low: f32, sag: bool) -> [[f32; 2]; 9] {
    let mut points = [[0.0; 2]; 9];
    for (i, point) in points.iter_mut().enumerate() {
        #[expect(clippy::cast_precision_loss, reason = "i is below 9")]
        let x = i as f32 / 8.0;
        let bump = 1.0 - (2.0 * x - 1.0).powi(2);
        let y = if sag {
            1.0 - (1.0 - low) * bump
        } else {
            low + (1.0 - low) * bump
        };
        *point = [x, y];
    }
    points
}

/// A steel arch over a deck along `x`, with hangers from the arch to the deck; when `half`, only
/// the arch's rising half, from the deck at `x = 0` to its crown at `x = 1`.
fn bridge_arch(half: bool) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.0, 0.0, 0.0], [1.0, 0.06, 1.0], ROADBED);
    let along = |x: f32| if half { x * 0.5 } else { x };
    let points = arch_points(0.06, false);
    let points: Vec<[f32; 2]> = if half {
        // The rising half of the full arch, stretched over the whole length.
        points.iter().take(5).map(|&[x, y]| [x * 2.0, y]).collect()
    } else {
        points.to_vec()
    };
    for (z0, z1) in [(0.0, 0.08), (0.92, 1.0)] {
        push_curve(&mut mesh, &points, 0.06, (z0, z1), GIRDER);
        for i in 1..8u8 {
            let x = f32::from(i) / 8.0;
            let top = 0.06 + 0.94 * (1.0 - (2.0 * along(x) - 1.0).powi(2)) - 0.06;
            if top > 0.08 {
                cuboid(
                    &mut mesh,
                    [x - 0.005, 0.06, z0 + 0.03],
                    [x + 0.005, top, z1 - 0.03],
                    GIRDER,
                );
            }
        }
    }
    mesh
}

/// Half a main cable's sag along `x`, from a tower top at `x = 0` down to mid-span at `x = 1`;
/// when `fall`, mirrored so the tower top is at `x = 1`.
fn bridge_cable(fall: bool) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let points: Vec<[f32; 2]> = arch_points(0.04, true)
        .iter()
        .take(5)
        .map(|&[x, y]| {
            if fall {
                [1.0 - x * 2.0, y]
            } else {
                [x * 2.0, y]
            }
        })
        .collect();
    push_curve(&mut mesh, &points, 0.04, (0.0, 1.0), STEEL);
    mesh
}

/// A sloping cable along `x` from `y = 1` at `x = 0` down to `y = 0.3` (rising instead when `up`),
/// with hangers to `y = 0`.
fn bridge_hangers(up: bool) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let cable = |x: f32| if up { 0.3 + 0.7 * x } else { 1.0 - 0.7 * x };
    push_curve(
        &mut mesh,
        &[[0.0, cable(0.0)], [1.0, cable(1.0)]],
        0.04,
        (0.0, 1.0),
        CABLE,
    );
    for i in 0..=6u8 {
        let x = f32::from(i) / 6.0;
        let (x0, x1) = ((x - 0.006).max(0.0), (x + 0.006).min(1.0));
        cuboid(&mut mesh, [x0, 0.0, 0.3], [x1, cable(x) - 0.04, 0.7], CABLE);
    }
    mesh
}

/// A truss along `x`: a deck, top chords and diagonals in a box frame.
fn bridge_truss() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.0, 0.0, 0.0], [1.0, 0.25, 1.0], ROADBED);
    for (z0, z1) in [(0.0, 0.05), (0.95, 1.0)] {
        cuboid(&mut mesh, [0.0, 0.92, z0], [1.0, 1.0, z1], GIRDER);
        for i in 0..=8u8 {
            let x = f32::from(i) / 8.0;
            let (x0, x1) = ((x - 0.008).max(0.0), (x + 0.008).min(1.0));
            cuboid(&mut mesh, [x0, 0.25, z0], [x1, 0.92, z1], GIRDER);
        }
    }
    mesh
}

/// One pier: a column with a wider head.
fn bridge_pier() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.2, 0.0, 0.2], [0.8, 0.9, 0.8], STONE);
    cuboid(&mut mesh, [0.0, 0.9, 0.0], [1.0, 1.0, 1.0], STONE);
    mesh
}

/// An earth ramp along `x` from the ground at `x = 0` to full height at `x = 1`, its top the
/// middle of its width; with `road`, a roadbed strip paved along its top.
fn ramp(road: bool) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let top = if road { 0.97 } else { 1.0 };
    hexahedron(
        &mut mesh,
        |i, j, k| {
            let x = if i { 1.0 } else { 0.0 };
            match (j, k) {
                (false, false) => [x, 0.0, 0.0],
                (false, true) => [x, 0.0, 1.0],
                (true, false) => [x, if i { top } else { 0.02 }, 0.3],
                (true, true) => [x, if i { top } else { 0.02 }, 0.7],
            }
        },
        LEAF,
    );
    if road {
        hexahedron(
            &mut mesh,
            |i, j, k| {
                let x = if i { 1.0 } else { 0.0 };
                let y = match (i, j) {
                    (false, false) => 0.0,
                    (false, true) => 0.03,
                    (true, false) => 0.96,
                    (true, true) => 1.0,
                };
                [x, y, if k { 0.68 } else { 0.32 }]
            },
            ROADBED,
        );
    }
    mesh
}

/// The diagonal crossing family of issue #2330: which span joins the corner ramps.
#[derive(Clone, Copy)]
enum Diag {
    /// A road slab with centre stripe and kerbs along the anti-diagonal, joining
    /// the corner earth onramps (`0x044C`–`0x044E`).
    Road,
    /// One thin cable along the anti-diagonal.
    Cable,
}

/// One piece of a one-off crossing, terrain or ramp shape (issue #2330), built in the
/// unit box span along `x`, height `y`, across `z` inset so the mesh keeps a strict
/// long `x` side for the loader's box fit (`docs/open-models/orientation.md`).
enum Piece {
    /// A polygon in the span plane `(x, y)` extruded across `z0..z1`.
    Profile(&'static [[f32; 2]], f32, f32, Paint),
    /// A polygon in the across plane `(z, y)` extruded along `x0..x1`: a channel section.
    Across(&'static [[f32; 2]], f32, f32, Paint),
    /// A closed slab following the polyline in the span plane, `thick` below it.
    Curve(&'static [[f32; 2]], f32, f32, f32, Paint),
    /// One member between two span-plane points, `thick` below the chord.
    Beam([f32; 2], [f32; 2], f32, f32, f32, Paint),
    /// Planks along the polyline, each shrunk toward its middle, `thick` below it.
    Planks(&'static [[f32; 2]], f32, f32, f32, Paint),
    /// Vertical supports at the given span positions, from `y0` to `y1`.
    Legs(&'static [f32], f32, f32, f32, f32, Paint),
    /// A flat water slab at height `y` over `x0..x1`, `z0..z1`.
    Water(f32, f32, f32, f32, f32, Paint),
    /// An axis-aligned block.
    Block([f32; 3], [f32; 3], Paint),
    /// Earth ramps and a span in the anti-diagonal plan frame (square boxes only).
    Diag(Diag),
}

/// The one-off shapes of issue #2330 and their pieces, in the unit box.
const ONE_OFFS: &[(&str, &[Piece])] = &[
    (
        "terrain:channel:cut",
        &[
            Piece::Profile(
                &[
                    [0.0, 0.0],
                    [1.0, 0.0],
                    [1.0, 1.0],
                    [0.82, 1.0],
                    [0.62, 0.32],
                    [0.38, 0.32],
                    [0.18, 1.0],
                    [0.0, 1.0],
                ],
                0.02,
                0.98,
                GRASS_HILL,
            ),
            Piece::Water(0.34, 0.36, 0.64, 0.02, 0.98, WATER),
        ],
    ),
    (
        "terrain:channel:cross",
        &[
            Piece::Profile(
                &[
                    [0.0, 0.0],
                    [1.0, 0.0],
                    [1.0, 1.0],
                    [0.82, 1.0],
                    [0.62, 0.32],
                    [0.38, 0.32],
                    [0.18, 1.0],
                    [0.0, 1.0],
                ],
                0.02,
                0.98,
                GRASS_HILL,
            ),
            Piece::Water(0.34, 0.36, 0.64, 0.02, 0.98, WATER),
            Piece::Beam([0.0, 0.92], [1.0, 0.92], 0.38, 0.62, 0.08, ROADBED),
            Piece::Legs(&[0.44, 0.56], 0.3, 0.84, 0.42, 0.58, STONE),
        ],
    ),
    (
        "terrain:embankment:river",
        &[
            Piece::Profile(
                &[[0.0, 0.0], [0.34, 0.0], [0.42, 0.68], [0.0, 0.68]],
                0.02,
                0.98,
                GRASS_HILL,
            ),
            Piece::Profile(
                &[[0.66, 0.0], [1.0, 0.0], [1.0, 0.68], [0.58, 0.68]],
                0.02,
                0.98,
                GRASS_HILL,
            ),
            Piece::Beam([0.3, 0.76], [0.7, 0.76], 0.36, 0.64, 0.08, ROADBED),
            Piece::Legs(&[0.43, 0.57], 0.1, 0.68, 0.38, 0.62, TIMBER),
            Piece::Water(0.16, 0.34, 0.66, 0.02, 0.98, WATER),
        ],
    ),
    ("scenery:ramps:diag:road", &[Piece::Diag(Diag::Road)]),
    ("scenery:ramps:diag:cable", &[Piece::Diag(Diag::Cable)]),
    (
        "bridge:span:brace",
        &[
            Piece::Beam([0.0, 0.86], [1.0, 0.86], 0.02, 0.98, 0.08, ROADBED),
            Piece::Profile(
                &[[0.02, 0.78], [0.34, 0.78], [0.16, 0.12]],
                0.02,
                0.98,
                OLIVE_HILL,
            ),
            Piece::Profile(
                &[[0.66, 0.78], [0.98, 0.78], [0.84, 0.12]],
                0.02,
                0.98,
                OLIVE_HILL,
            ),
            Piece::Legs(&[0.16, 0.84], 0.0, 0.78, 0.3, 0.7, STONE),
        ],
    ),
    (
        "scenery:ramp:grey",
        &[
            Piece::Profile(
                &[[0.0, 1.0], [1.0, 0.45], [1.0, 0.35], [0.0, 0.9]],
                0.02,
                0.98,
                ROADBED,
            ),
            Piece::Block([0.065, 0.0, 0.06], [0.135, 0.92, 0.24], STONE),
            Piece::Block([0.065, 0.0, 0.76], [0.135, 0.92, 0.94], STONE),
        ],
    ),
    (
        "ramp:thin",
        &[Piece::Profile(
            &[[0.0, 0.98], [1.0, 0.1], [1.0, 0.02], [0.0, 0.9]],
            0.02,
            0.98,
            ROADBED,
        )],
    ),
    (
        "ramp:thin:rev",
        &[Piece::Profile(
            &[[0.0, 0.1], [1.0, 0.98], [1.0, 0.9], [0.0, 0.02]],
            0.02,
            0.98,
            ROADBED,
        )],
    ),
    (
        "bridge:pier:arch",
        &[
            Piece::Beam([0.0, 1.0], [1.0, 1.0], 0.05, 0.95, 0.1, super::WALL_TAN),
            Piece::Block([0.0, 0.8, 0.05], [0.08, 0.92, 0.95], super::WALL_TAN),
            Piece::Block([0.92, 0.8, 0.05], [1.0, 0.92, 0.95], super::WALL_TAN),
            Piece::Legs(&[0.14, 0.86], 0.0, 0.9, 0.05, 0.95, super::WALL_TAN),
            Piece::Block([0.07, 0.0, 0.05], [0.21, 0.12, 0.95], super::WALL_TAN),
            Piece::Block([0.79, 0.0, 0.05], [0.93, 0.12, 0.95], super::WALL_TAN),
            Piece::Curve(
                &[
                    [0.0, 0.35],
                    [0.125, 0.45],
                    [0.25, 0.55],
                    [0.375, 0.62],
                    [0.5, 0.65],
                    [0.625, 0.62],
                    [0.75, 0.55],
                    [0.875, 0.45],
                    [1.0, 0.35],
                ],
                0.12,
                0.36,
                0.64,
                super::WALL_TAN,
            ),
        ],
    ),
    (
        "bridge:pier:trestle",
        &[
            Piece::Beam([0.0, 1.0], [1.0, 1.0], 0.05, 0.95, 0.12, super::WALL_TAN),
            Piece::Legs(&[0.14, 0.86], 0.0, 0.88, 0.05, 0.95, super::WALL_TAN),
        ],
    ),
    (
        "sign:gantry:green",
        &[
            Piece::Block([0.0, 0.0, 0.02], [0.16, 1.0, 0.98], STONE),
            Piece::Block([0.84, 0.0, 0.02], [1.0, 1.0, 0.98], STONE),
            Piece::Block([0.18, 0.6, 0.42], [0.82, 0.94, 0.58], LEAF),
        ],
    ),
    (
        "bridge:arch:foot",
        &[Piece::Profile(
            &[
                [0.0, 0.36],
                [0.125, 0.56],
                [0.25, 0.73],
                [0.375, 0.86],
                [0.5, 0.91],
                [0.625, 0.86],
                [0.75, 0.73],
                [0.875, 0.56],
                [1.0, 0.36],
                [1.0, 0.2],
                [0.875, 0.4],
                [0.75, 0.57],
                [0.625, 0.7],
                [0.5, 0.75],
                [0.375, 0.7],
                [0.25, 0.57],
                [0.125, 0.4],
                [0.0, 0.2],
            ],
            0.02,
            0.98,
            OLIVE_HILL,
        )],
    ),
    (
        "bridge:rope:planks",
        &[
            Piece::Curve(
                &[
                    [0.0, 0.95],
                    [0.125, 0.72],
                    [0.25, 0.56],
                    [0.375, 0.45],
                    [0.5, 0.41],
                    [0.625, 0.45],
                    [0.75, 0.56],
                    [0.875, 0.72],
                    [1.0, 0.95],
                ],
                0.04,
                0.02,
                0.98,
                TIMBER,
            ),
            Piece::Planks(
                &[
                    [0.0, 0.95],
                    [0.125, 0.72],
                    [0.25, 0.56],
                    [0.375, 0.45],
                    [0.5, 0.41],
                    [0.625, 0.45],
                    [0.75, 0.56],
                    [0.875, 0.72],
                    [1.0, 0.95],
                ],
                0.03,
                0.15,
                0.85,
                TIMBER,
            ),
            Piece::Legs(&[0.05, 0.95], 0.35, 1.0, 0.4, 0.6, TIMBER),
        ],
    ),
    (
        "terrain:aqueduct:trough",
        &[
            Piece::Across(
                &[
                    [0.02, 0.5],
                    [0.02, 0.88],
                    [0.2, 0.88],
                    [0.34, 0.52],
                    [0.66, 0.52],
                    [0.8, 0.88],
                    [0.98, 0.88],
                    [0.98, 0.5],
                    [0.64, 0.5],
                    [0.64, 0.18],
                    [0.36, 0.18],
                    [0.36, 0.5],
                ],
                0.0,
                1.0,
                OLIVE_HILL,
            ),
            Piece::Water(0.54, 0.0, 1.0, 0.36, 0.64, WATER),
        ],
    ),
    (
        "ramp:plank:peaked",
        &[
            Piece::Profile(
                &[
                    [0.0, 0.2],
                    [0.5, 0.95],
                    [1.0, 0.2],
                    [1.0, 0.08],
                    [0.5, 0.75],
                    [0.0, 0.08],
                ],
                0.02,
                0.98,
                TIMBER,
            ),
            Piece::Planks(
                &[[0.0, 0.26], [0.5, 1.0], [1.0, 0.26]],
                0.04,
                0.05,
                0.95,
                TIMBER,
            ),
        ],
    ),
];

/// The mesh of one-off generator `name` (issue #2330), if it is one.
fn one_off_mesh(name: &str) -> Option<OpenModelMesh> {
    let (_, pieces) = ONE_OFFS.iter().find(|(n, _)| *n == name)?;
    let mut mesh = OpenModelMesh::default();
    for piece in *pieces {
        apply_piece(&mut mesh, piece);
    }
    Some(mesh)
}

/// Appends one one-off `piece` to `mesh` in unit-box coordinates.
fn apply_piece(mesh: &mut OpenModelMesh, piece: &Piece) {
    match *piece {
        Piece::Profile(points, z0, z1, paint) => {
            super::scenery_ship::prism(
                mesh,
                points,
                |[x, y], end| [x, y, if end { z1 } else { z0 }],
                paint,
            );
        }
        Piece::Across(points, x0, x1, paint) => {
            super::scenery_ship::prism(
                mesh,
                points,
                |[z, y], end| [if end { x1 } else { x0 }, y, z],
                paint,
            );
        }
        Piece::Curve(points, thick, z0, z1, paint) => {
            push_curve(mesh, points, thick, (z0, z1), paint);
        }
        Piece::Beam(a, b, z0, z1, thick, paint) => {
            hexahedron(
                mesh,
                |i, j, k| {
                    let [x, y] = if i { b } else { a };
                    [x, if j { y } else { y - thick }, if k { z1 } else { z0 }]
                },
                paint,
            );
        }
        Piece::Planks(points, thick, z0, z1, paint) => {
            for pair in points.windows(2) {
                let &[[ax, ay], [bx, by]] = pair else {
                    continue;
                };
                let a = [ax + (bx - ax) * 0.12, ay + (by - ay) * 0.12];
                let b = [bx - (bx - ax) * 0.12, by - (by - ay) * 0.12];
                hexahedron(
                    mesh,
                    |i, j, k| {
                        let [x, y] = if i { b } else { a };
                        [x, if j { y } else { y - thick }, if k { z1 } else { z0 }]
                    },
                    paint,
                );
            }
        }
        Piece::Legs(xs, y0, y1, z0, z1, paint) => {
            for &x in xs {
                cuboid(mesh, [x - 0.035, y0, z0], [x + 0.035, y1, z1], paint);
            }
        }
        Piece::Water(y, x0, x1, z0, z1, paint) => {
            cuboid(mesh, [x0, y - 0.03, z0], [x1, y, z1], paint);
        }
        Piece::Block(lo, hi, paint) => cuboid(mesh, lo, hi, paint),
        Piece::Diag(kind) => diag_span(mesh, kind),
    }
}

/// A point of the anti-diagonal frame: along `u` from `(x=1, z=0)` to `(x=0, z=1)`,
/// across `v` perpendicular to it, as `(x, z)` clamped into the unit box (the corner
/// ramps fill their corners, so their outer points land on the box edges).
fn diag_point(u: f32, v: f32) -> [f32; 2] {
    [(1.0 - u + v).clamp(0.0, 1.0), (u + v).clamp(0.0, 1.0)]
}

/// Appends the block spanning `u`, `y` and `v` ranges in the anti-diagonal frame.
fn diag_box(mesh: &mut OpenModelMesh, u: (f32, f32), y: (f32, f32), v: (f32, f32), paint: Paint) {
    hexahedron(
        mesh,
        |i, j, k| {
            let along = if i { u.1 } else { u.0 };
            let across = if j { v.1 } else { v.0 };
            let [x, z] = diag_point(along, across);
            [x, if k { y.1 } else { y.0 }, z]
        },
        paint,
    );
}

/// Half-width across the anti-diagonal at `u` for the bottom-left hill (`0..0.33`)
/// and the top-right hill (`0.45..1.0`), leaving the NW–SE highway corridor at `u = 0.33..0.45`
/// empty between them as the game shapes show in plan.
fn diag_halfwidth(u: f32) -> f32 {
    if u <= 0.33 {
        // Fills the bottom-left `(1, 0)` corner out to the corridor edge at `u = 0.33`.
        0.02 + 0.31 * (u / 0.33)
    } else if u <= 0.75 {
        // Broad plateau/ridge from the corridor (`u = 0.45`) to the peak (`u = 0.75`).
        0.26 + 0.04 * ((u - 0.45) / 0.30)
    } else {
        // Tapers down the outer slope to the top-right `(0, 1)` corner (`u = 1.0`).
        0.30 - 0.28 * ((u - 0.75) / 0.25)
    }
}

/// The hill profile along the anti-diagonal (`u = 0` at `(1, 0)` to `u = 1` at `(0, 1)`):
/// peaks at `u = 0` and `u = 0.75`, sloping down to the corridor (`u = 0.33..0.45`) and
/// the far corner (`u = 1.0`), matching the game shapes' side and front silhouettes.
fn diag_profile(u: f32) -> f32 {
    if u <= 0.33 {
        0.95 - 0.91 * (u / 0.33)
    } else if u <= 0.75 {
        0.04 + 0.91 * ((u - 0.45).max(0.0) / 0.30)
    } else {
        0.95 - 0.91 * ((u - 0.75) / 0.25)
    }
}

/// Appends one hill of the diagonal family over `u0..u1` as a height field: the hill
/// profile along the diagonal with gentle lateral falloff across the top-right flanks,
/// closed by a skirt to `y = 0` and a bottom fan.
#[expect(clippy::cast_precision_loss, reason = "grid indices are at most 14")]
fn diag_hill(mesh: &mut OpenModelMesh, u0: f32, u1: f32, side_falloff: f32) {
    const NU: usize = 14;
    const NV: usize = 10;
    let point = |i: usize, j: usize| -> [f32; 3] {
        let u = u0 + (u1 - u0) * (i as f32 / NU as f32);
        let vn = j as f32 / NV as f32 * 2.0 - 1.0;
        let [x, z] = diag_point(u, vn * diag_halfwidth(u));
        [x, diag_profile(u) * (1.0 - side_falloff * vn.abs()), z]
    };
    for (i, i1) in (0..NU).zip(1..=NU) {
        for (j, j1) in (0..NV).zip(1..=NV) {
            quad(
                mesh,
                [point(i, j), point(i1, j), point(i1, j1), point(i, j1)],
                LEAF,
            );
        }
    }
    let mut boundary: Vec<[f32; 3]> = Vec::new();
    for j in 0..=NV {
        boundary.push(point(0, j));
    }
    for i in 1..=NU {
        boundary.push(point(i, NV));
    }
    for j in (0..NV).rev() {
        boundary.push(point(NU, j));
    }
    for i in (0..NU).rev() {
        boundary.push(point(i, 0));
    }
    let [cx, cz] = diag_point(f32::midpoint(u0, u1), 0.0);
    let centre = [cx, 0.0, cz];
    for pair in boundary.windows(2) {
        if let [a, b] = *pair {
            let (bot_a, bot_b) = ([a[0], 0.0, a[2]], [b[0], 0.0, b[2]]);
            quad(mesh, [a, b, bot_b, bot_a], LEAF);
            tri(mesh, centre, bot_a, bot_b, LEAF);
        }
    }
}

/// Appends the two hills of the diagonal family, leaving the NW–SE highway corridor
/// (`u = 0.33..0.45`) empty between them.
fn diag_ground(mesh: &mut OpenModelMesh) {
    diag_hill(mesh, 0.0, 0.33, 0.0);
    diag_hill(mesh, 0.45, 1.0, 0.25);
}

/// Appends a sloped road arm along `x` or `z` from `([x0, y0, z0])` to `([x1, y1, z1])`,
/// resting on the hillside without projecting into the open corridor.
fn diag_arm_x(mesh: &mut OpenModelMesh, x: (f32, f32), y: (f32, f32), z: (f32, f32), thick: f32) {
    hexahedron(
        mesh,
        |i, j, k| {
            let yy = if i { y.1 } else { y.0 };
            [
                if i { x.1 } else { x.0 },
                if k { yy } else { (yy - thick).max(0.0) },
                if j { z.1 } else { z.0 },
            ]
        },
        ROADBED,
    );
}

fn diag_arm_z(mesh: &mut OpenModelMesh, x: (f32, f32), y: (f32, f32), z: (f32, f32), thick: f32) {
    hexahedron(
        mesh,
        |i, j, k| {
            let yy = if j { y.1 } else { y.0 };
            [
                if i { x.1 } else { x.0 },
                if k { yy } else { (yy - thick).max(0.0) },
                if j { z.1 } else { z.0 },
            ]
        },
        ROADBED,
    );
}

/// Appends the two hills and the span joining their peaks for one diagonal `kind`:
/// the raised road with corner onramps and a corridor pier, or one thin cable.
fn diag_span(mesh: &mut OpenModelMesh, kind: Diag) {
    diag_ground(mesh);
    match kind {
        Diag::Road => {
            // Raised diagonal road spanning from the bottom-left peak (`u = 0.02`) across the
            // open corridor (`u = 0.33..0.45`) to the top-right ridge (`u = 0.75`).
            diag_box(mesh, (0.02, 0.75), (0.93, 0.98), (-0.032, 0.032), ROADBED);
            for step in 0..8 {
                #[expect(clippy::cast_precision_loss, reason = "dash index is below 8")]
                let dash = 0.06 + step as f32 * 0.095;
                diag_box(
                    mesh,
                    (dash - 0.022, dash + 0.022),
                    (0.98, 1.0),
                    (-0.006, 0.006),
                    MARKING,
                );
            }
            for side in [(-0.032, -0.026), (0.026, 0.032)] {
                diag_box(mesh, (0.02, 0.75), (0.98, 1.0), side, STONE);
            }
            // Single pier in the middle of the open corridor (`u = 0.39`).
            diag_box(mesh, (0.37, 0.41), (0.0, 0.93), (-0.03, 0.03), STONE);
            // Corner abutment post at `(1, 0)` and sloped hillside arms along both edges.
            cuboid(mesh, [0.95, 0.0, 0.0], [1.0, 0.98, 0.05], STONE);
            diag_arm_x(mesh, (0.95, 0.35), (0.97, 0.08), (0.0, 0.05), 0.06);
            diag_arm_z(mesh, (0.95, 1.0), (0.97, 0.08), (0.05, 0.65), 0.06);
            // Top-right ridge hub and sloped onramp arms descending to the corridor edges.
            cuboid(mesh, [0.22, 0.85, 0.72], [0.28, 0.99, 0.78], STONE);
            diag_arm_x(mesh, (0.28, 0.82), (0.97, 0.14), (0.72, 0.78), 0.06);
            diag_arm_z(mesh, (0.22, 0.28), (0.14, 0.97), (0.18, 0.72), 0.06);
        }
        Diag::Cable => diag_box(mesh, (0.02, 0.75), (0.97, 1.0), (-0.008, 0.008), GIRDER),
    }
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

/// The crater floor's height, as a share of the box (issue #2117).
const CRATER_FLOOR: f32 = 0.45;
/// Where [`Crater::Edge`]'s massif starts to rise from the floor, as a share of the tile's `x` (issue #2218).
const CRATER_MASSIF_FOOT: f32 = 0.125;
/// Where [`Crater::Edge`]'s massif reaches full height.
const CRATER_MASSIF_TOP: f32 = 0.6;
/// The crater floor: dark shaded earth under the sand rim.
const CRATER_EARTH: Paint = Paint {
    base: 64,
    dim: 1,
    bright: 6,
};

/// Which piece of a rocky crater [`crater`] draws.
#[derive(Clone, Copy)]
enum Crater {
    /// A whole crater: a sand rim round a dark floor with a pool in its middle.
    Ring,
    /// One side of a crater: a massif over the high-`x` side, the floor and a small pool toward `x = 0`.
    Edge,
    /// The middle of a crater: a broad pool, low sand rocks at the two low-`z` corners.
    Pool,
    /// [`Crater::Pool`] held by a concrete dam across the gap between its rocks.
    Dam,
}

/// A rocky crater with a blue pool, the game's reservoir, as a height field over the unit square, wound upward
/// (issue #2117); the game splits big craters into [`Crater::Edge`] and [`Crater::Pool`] tiles.
fn crater(kind: Crater) -> OpenModelMesh {
    const N: usize = 16;
    let profile = |d: f32| {
        if d < 0.62 {
            CRATER_FLOOR
        } else if d < 0.8 {
            CRATER_FLOOR + (1.0 - CRATER_FLOOR) * (d - 0.62) / 0.18
        } else {
            (1.0 - d) / 0.2
        }
    };
    let height = |x: f32, z: f32| match kind {
        Crater::Ring => {
            let (dx, dz) = (2.0 * x - 1.0, 2.0 * z - 1.0);
            let wobble = 1.0 + 0.07 * (3.0 * dz.atan2(dx)).sin();
            profile((dx.abs().max(dz.abs()) * wobble).min(1.0))
        }
        // The massif: full height over the high-`x` side, falling in a long slope to the floor by `x = 0.125`, so a camera
        // beside the game's mountain face faces ours too (issue #2218).
        Crater::Edge => {
            let ramp = ((x - CRATER_MASSIF_FOOT) / (CRATER_MASSIF_TOP - CRATER_MASSIF_FOOT))
                .clamp(0.0, 1.0);
            let ridge = 1.0 + 0.04 * (9.0 * z).sin();
            (CRATER_FLOOR + (ridge - CRATER_FLOOR) * ramp).min(1.0)
        }
        Crater::Pool | Crater::Dam => {
            let corner = x.min(1.0 - x).hypot(z) / 0.32;
            if corner < 1.0 {
                CRATER_FLOOR + 0.3 * (1.0 - corner)
            } else {
                CRATER_FLOOR
            }
        }
    };
    let pool = |x: f32, z: f32| match kind {
        Crater::Ring => (x - 0.5).hypot((z - 0.5) * 1.3) < 0.24,
        Crater::Edge => x < 0.1 && (z - 0.45).abs() < 0.08 + 0.15 * (0.1 - x),
        Crater::Pool => (x - 0.5).hypot((z - 0.6) * 0.8) < 0.45,
        Crater::Dam => z > 0.24 && (x - 0.5).hypot((z - 0.6) * 0.8) < 0.45,
    };
    // The field stands on a skirt 0.05 tall, so its walls and floor close the mesh.
    let lift = |y: f32| 0.05 + 0.95 * y;
    let grid: Vec<f32> = (0..=N)
        .map(|i| f32::from(u8::try_from(i).unwrap_or(0)) / 16.0)
        .collect();
    let at = |x: f32, z: f32| [x, lift(height(x, z)), z];
    let mut mesh = OpenModelMesh::default();
    let centre = [0.5, 0.02, 0.5];
    for (x0, x1) in grid.iter().zip(grid.iter().skip(1)) {
        for (z0, z1) in grid.iter().zip(grid.iter().skip(1)) {
            let (p00, p10) = (at(*x0, *z0), at(*x1, *z0));
            let (p01, p11) = (at(*x0, *z1), at(*x1, *z1));
            for face in [[p00, p10, p11], [p00, p11, p01]] {
                let [[ax, ay, az], [bx, by, bz], [qx, qy, qz]] = face;
                let [cx, cy, cz] = [
                    (ax + bx + qx) / 3.0,
                    (ay + by + qy) / 3.0,
                    (az + bz + qz) / 3.0,
                ];
                let low = cy <= lift(CRATER_FLOOR) + 1e-4;
                let paint = if low && pool(cx, cz) {
                    WATER
                } else if low {
                    CRATER_EARTH
                } else {
                    HILL_SAND
                };
                tri_out(&mut mesh, face, [cx, cy - 1.0, cz], paint);
                let floor = face.map(|[x, _, z]| [x, 0.0, z]);
                tri_out(&mut mesh, floor, [cx, 1.0, cz], CRATER_EARTH);
            }
        }
    }
    if matches!(kind, Crater::Dam) {
        cuboid(
            &mut mesh,
            [0.26, 0.0, 0.16],
            [0.74, lift(CRATER_FLOOR) + 0.1, 0.24],
            STONE,
        );
    }
    // The skirt: each border step of the field down to the floor.
    for (t0, t1) in grid.iter().zip(grid.iter().skip(1)) {
        for (a, b) in [
            ([*t0, 0.0], [*t1, 0.0]),
            ([*t0, 1.0], [*t1, 1.0]),
            ([0.0, *t0], [0.0, *t1]),
            ([1.0, *t0], [1.0, *t1]),
        ] {
            let (ta, tb) = (at(a[0], a[1]), at(b[0], b[1]));
            let (fa, fb) = ([a[0], 0.0, a[1]], [b[0], 0.0, b[1]]);
            tri_out(&mut mesh, [fa, fb, tb], centre, HILL_SAND);
            tri_out(&mut mesh, [fa, tb, ta], centre, HILL_SAND);
        }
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

/// The notch of [`hill_notch`] across `x` and its floor up `y`, as shares of the box.
const HILL_NOTCH: (f32, f32, f32) = (0.4, 0.6, 0.7);

/// A ridge along `x` whose sides fall to the box's `x` ends, cut by a notch along `z`
/// ([`HILL_NOTCH`]) that a road runs through (issue #1966).
fn hill_notch(paint: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let (left, right, floor) = HILL_NOTCH;
    let height = |x: f32| (0.3 + 0.7 * (1.0 - (2.0 * x - 1.0).abs()) * 2.0).min(1.0);
    let mut slab = |x0: f32, x1: f32, cap: Option<f32>| {
        hexahedron(
            &mut mesh,
            |i, j, k| {
                let x = if i { x1 } else { x0 };
                let y = if j {
                    cap.unwrap_or_else(|| height(x))
                } else {
                    0.0
                };
                [x, y, if k { 1.0 } else { 0.0 }]
            },
            paint,
        );
    };
    slab(0.0, 0.2, None);
    slab(0.2, left, None);
    slab(left, right, Some(floor));
    slab(right, 0.8, None);
    slab(0.8, 1.0, None);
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

/// A three by four grid of small blocks across the box floor.
fn blocks(paint: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    for i in 0..3u8 {
        for k in 0..4u8 {
            let x = f32::from(i) * 0.4;
            let z = f32::from(k) * 0.3;
            cuboid(&mut mesh, [x, 0.0, z], [x + 0.2, 1.0, z + 0.1], paint);
        }
    }
    mesh
}

/// Puffs of a cloud bank (issue #2056) as `(x0, x1, y0, y1)` in the unit box, each full depth.
const CLOUD_PUFFS: [(f32, f32, f32, f32); 5] = [
    (0.0, 0.26, 0.35, 0.6),
    (0.18, 0.46, 0.25, 0.8),
    (0.38, 0.66, 0.2, 1.0),
    (0.58, 0.84, 0.3, 0.75),
    (0.76, 1.0, 0.4, 0.62),
];

/// A cloud bank across `x`: overlapping white puffs, tallest in the middle.
fn cloud_bank() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    for (x0, x1, y0, y1) in CLOUD_PUFFS {
        // Each puff narrows toward its top, so its sides catch the light.
        let inset = (x1 - x0) * 0.15;
        hexahedron(
            &mut mesh,
            |i, j, k| {
                let x = match (i, j) {
                    (false, false) => x0,
                    (true, false) => x1,
                    (false, true) => x0 + inset,
                    (true, true) => x1 - inset,
                };
                [x, if j { y1 } else { y0 }, if k { 1.0 } else { 0.0 }]
            },
            CLOUD,
        );
    }
    mesh
}

/// Appends a slab along `x` from `x0` to `x1` whose height and depth (centred on `z = 0.5`) run
/// linearly from `(h0, w0)` to `(h1, w1)`, so its sides and top are sloped facets.
fn tapered_slab(
    mesh: &mut OpenModelMesh,
    [x0, x1]: [f32; 2],
    [h0, h1]: [f32; 2],
    [w0, w1]: [f32; 2],
    paint: Paint,
) {
    hexahedron(
        mesh,
        |i, j, k| {
            let (h, w) = if i { (h1, w1) } else { (h0, w0) };
            let z = if k { 0.5 + w / 2.0 } else { 0.5 - w / 2.0 };
            [if i { x1 } else { x0 }, if j { h } else { 0.0 }, z]
        },
        paint,
    );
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

/// Appends a thin road slab across the box's depth over `x0..x1`, its top just above `y`.
fn road_slab(mesh: &mut OpenModelMesh, [x0, x1]: [f32; 2], y: f32) {
    hexahedron(
        mesh,
        |i, j, k| {
            [
                if i { x1 } else { x0 },
                if j { y + 0.01 } else { y - 0.02 },
                if k { 1.0 } else { 0.0 },
            ]
        },
        ASPHALT,
    );
}

/// A ridge along `x` with a notch a road runs through along `z` (issue #1981, as the game's
/// 0x05E8 in front of LOCATION's viaduct): the ends taper to points in plan and height, each
/// side climbs straight to a horn at the notch's edge, and the notch's floor ([`HILL_PASS`])
/// is road.
fn hill_pass(paint: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let (left, right, floor) = HILL_PASS;
    let side = |x: f32, top: f32, foot: f32| top * (x - foot) / (top - foot);
    tapered_slab(
        &mut mesh,
        [0.0, 0.27],
        [0.0, side(0.27, left, 0.0)],
        [0.0, 1.0],
        paint,
    );
    tapered_slab(
        &mut mesh,
        [0.27, left],
        [side(0.27, left, 0.0), 1.0],
        [1.0, 1.0],
        paint,
    );
    tapered_slab(&mut mesh, [left, right], [floor, floor], [1.0, 1.0], paint);
    let fall = |x: f32| (1.0 - x) / (1.0 - right);
    tapered_slab(&mut mesh, [right, 0.8], [1.0, fall(0.8)], [1.0, 1.0], paint);
    tapered_slab(&mut mesh, [0.8, 1.0], [fall(0.8), 0.0], [1.0, 0.0], paint);
    road_slab(&mut mesh, [left, right], floor);
    mesh
}

/// The notch of [`hill_pass`] across `x` and its floor up `y`, as shares of the box, read from
/// the game shape's front and top views (`stuntreel shape-views`).
const HILL_PASS: (f32, f32, f32) = (0.4, 0.66, 0.75);

/// A peak with a road ledge on its low-`x` flank (issue #1981, as the game's 0x05DE beside
/// LOCATION's viaduct): a sloped frustum from a footprint over the high-`x` part of the box to a
/// summit against `z = 1`, a road shelf at half height across the box's depth, and a ramp from
/// the box's low-`x` end down to the ground.
fn hill_shelf(paint: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    hexahedron(
        &mut mesh,
        |i, j, k| match (j, i, k) {
            (false, false, false) => [0.39, 0.0, 0.0],
            (false, false, true) => [0.39, 0.0, 1.0],
            (false, true, false) => [1.0, 0.0, 0.0],
            (false, true, true) => [1.0, 0.0, 1.0],
            (true, false, false) => [0.54, 1.0, 0.5],
            (true, false, true) => [0.54, 1.0, 1.0],
            (true, true, false) => [0.73, 1.0, 0.5],
            (true, true, true) => [0.73, 1.0, 1.0],
        },
        paint,
    );
    road_slab(&mut mesh, [0.31, 0.47], 0.49);
    hexahedron(
        &mut mesh,
        |i, j, k| {
            let x: f32 = if i { 0.31 } else { 0.0 };
            let top = 0.5 * x / 0.31;
            let y = if j { top + 0.02 } else { (top - 0.04).max(0.0) };
            [x, y, if k { 0.7 } else { 0.3 }]
        },
        paint,
    );
    mesh
}

/// `mesh` reflected across `z = 0.5`, its triangles rewound so their fronts still face out.
fn mirror_z(mut mesh: OpenModelMesh) -> OpenModelMesh {
    for (tri, _) in &mut mesh.triangles {
        let [a, b, c] = tri.map(|[x, y, z]| [x, y, 1.0 - z]);
        *tri = [a, c, b];
    }
    mesh
}

/// Appends the quad `[bottom-left, bottom-right, top-right, top-left]` of `(x, y)` points (a
/// triangle repeats a point) extruded across `z0..z1`.
fn extrude_z(mesh: &mut OpenModelMesh, quad: [[f32; 2]; 4], [z0, z1]: [f32; 2], paint: Paint) {
    hexahedron(
        mesh,
        |i, j, k| {
            let [bl, br, tr, tl] = quad;
            let [x, y] = match (i, j) {
                (false, false) => bl,
                (true, false) => br,
                (true, true) => tr,
                (false, true) => tl,
            };
            [x, y, if k { z1 } else { z0 }]
        },
        paint,
    );
}

/// Appends a thin road across `z0..z1` lying on the face from `(x0, y0)` to `(x1, y1)`.
fn road_on(mesh: &mut OpenModelMesh, [x0, y0]: [f32; 2], [x1, y1]: [f32; 2], z: [f32; 2]) {
    let lift = 0.015;
    extrude_z(
        mesh,
        [
            [x0, y0 - lift],
            [x1, y1 - lift],
            [x1, y1 + lift],
            [x0, y0 + lift],
        ],
        z,
        ASPHALT,
    );
}

// The sand mesas take their shares off `shape-views`' top view (`x` across the page, `+z` up)
// and side view (`z` across, `+z` right); each is mirrored in `x` by its caller.

/// A flat-topped ridge across the box's depth carrying a road (0x05E9).
fn mesa(paint: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    extrude_z(
        &mut mesh,
        [[0.0, 0.0], [1.0, 0.0], [0.83, 1.0], [0.5, 1.0]],
        [0.0, 1.0],
        paint,
    );
    road_on(&mut mesh, [0.5, 1.0], [0.83, 1.0], [0.0, 1.0]);
    mesh
}

/// A steep peak with a shoulder on one flank and a road up it (0x05DF).
fn mesa_steep(paint: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    extrude_z(
        &mut mesh,
        [[0.0, 0.0], [0.5, 0.0], [0.5, 0.5], [0.12, 0.5]],
        [0.0, 1.0],
        paint,
    );
    extrude_z(
        &mut mesh,
        [[0.12, 0.5], [0.5, 0.5], [0.5, 1.0], [0.5, 1.0]],
        [0.0, 1.0],
        paint,
    );
    extrude_z(
        &mut mesh,
        [[0.5, 0.0], [1.0, 0.0], [0.5, 1.0], [0.5, 1.0]],
        [0.0, 1.0],
        paint,
    );
    road_on(&mut mesh, [0.25, 0.67], [0.42, 0.9], [0.0, 1.0]);
    mesh
}

/// A peak over the low-`z` part of the box beside a half-height plateau across its depth that
/// carries a road (0x05DD).
fn mesa_step(paint: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    extrude_z(
        &mut mesh,
        [[0.0, 0.0], [0.67, 0.0], [0.67, 0.5], [0.17, 0.5]],
        [0.0, 1.0],
        paint,
    );
    extrude_z(
        &mut mesh,
        [[0.33, 0.0], [1.0, 0.0], [0.67, 1.0], [0.67, 1.0]],
        [0.0, 0.67],
        paint,
    );
    road_on(&mut mesh, [0.18, 0.5], [0.52, 0.5], [0.0, 1.0]);
    mesh
}

/// A ramp falling along `z` from a summit ridge, before it a low block whose top carries a road
/// (0x05DB; 0x05DC is its mirror in `z`).
fn mesa_ramp(paint: Paint) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    hexahedron(
        &mut mesh,
        |i, j, k| match (i, j, k) {
            (false, false, false) => [0.0, 0.0, 0.4],
            (true, false, false) => [0.75, 0.0, 0.4],
            (false, true, false) => [0.38, 1.0, 0.4],
            (true, true, false) => [0.62, 1.0, 0.4],
            (false, _, true) => [0.25, 0.0, 1.0],
            (true, _, true) => [1.0, 0.0, 1.0],
        },
        paint,
    );
    extrude_z(
        &mut mesh,
        [[0.0, 0.0], [0.75, 0.0], [0.75, 0.65], [0.0, 0.65]],
        [0.2, 0.4],
        paint,
    );
    extrude_z(
        &mut mesh,
        [[0.25, 0.0], [0.75, 0.0], [0.75, 0.65], [0.25, 0.65]],
        [0.0, 0.2],
        paint,
    );
    extrude_z(
        &mut mesh,
        [[0.38, 0.65], [0.62, 0.65], [0.62, 0.85], [0.38, 0.85]],
        [0.2, 0.4],
        paint,
    );
    road_on(&mut mesh, [0.38, 0.65], [0.62, 0.65], [0.0, 0.2]);
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hanger_cables_slope_down_or_up_along_x() {
        let top_at = |up: bool, x: f32| {
            bridge_hangers(up)
                .triangles
                .iter()
                .flat_map(|(corners, _)| corners.iter())
                .filter(|c| (c[0] - x).abs() < 1e-6)
                .map(|c| c[1])
                .fold(0.0f32, f32::max)
        };
        assert!(top_at(false, 0.0) > top_at(false, 1.0));
        assert!(top_at(true, 0.0) < top_at(true, 1.0));
    }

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
    fn one_offs_are_listed_and_keep_a_strict_long_axis() {
        for &(name, _) in ONE_OFFS {
            assert!(super::super::GENERATORS.contains(&name), "{name} is listed");
            let built = one_off_mesh(name).expect(name);
            assert!(!built.triangles.is_empty(), "{name}");
            if name.contains(":diag:") {
                continue;
            }
            let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
            for &[x, y, z] in built.triangles.iter().flat_map(|(t, _)| t.iter()) {
                lo = [lo[0].min(x), lo[1].min(y), lo[2].min(z)];
                hi = [hi[0].max(x), hi[1].max(y), hi[2].max(z)];
            }
            assert!(
                hi[0] - lo[0] > hi[2] - lo[2],
                "{name} ties its horizontal sides: {} x {}",
                hi[0] - lo[0],
                hi[2] - lo[2]
            );
        }
        assert!(one_off_mesh("bridge:piers").is_none());
    }

    #[test]
    fn every_crater_piece_but_the_ring_paints_water_earth_and_sand() {
        for name in ["crater:edge", "crater:pool", "crater:dam"] {
            let mesh = mesh(name).expect(name);
            for paint in [WATER, CRATER_EARTH, HILL_SAND] {
                assert!(
                    mesh.triangles.iter().any(|(_, p)| (paint.base + paint.dim
                        ..=paint.base + paint.bright)
                        .contains(p)),
                    "{name} draws paint {}",
                    paint.base
                );
            }
        }
    }

    #[test]
    fn the_hill_notch_is_open_along_its_length() {
        let (left, right, floor) = HILL_NOTCH;
        let (x, y) = (left.midpoint(right), floor.midpoint(1.0));
        for ([a, b, c], _) in &mesh("hill:notch:sand").expect("notch").triangles {
            // Seen along z, no face may cover the notch's centre.
            let d = |p: &[f32; 3], q: &[f32; 3]| {
                (q[0] - p[0]) * (y - p[1]) - (q[1] - p[1]) * (x - p[0])
            };
            let (s0, s1, s2) = (d(a, b), d(b, c), d(c, a));
            let inside = (s0 > 0.0 && s1 > 0.0 && s2 > 0.0) || (s0 < 0.0 && s1 < 0.0 && s2 < 0.0);
            assert!(!inside, "{a:?} {b:?} {c:?} blocks the notch");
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
    fn the_sand_peaks_summit_where_the_game_shapes_do() {
        let summit = |mesh: OpenModelMesh| {
            let tops: Vec<f32> = mesh
                .triangles
                .iter()
                .flat_map(|(corners, _)| corners.iter())
                .filter(|c| c[1] >= 1.0 - 1e-6)
                .map(|c| c[0])
                .collect();
            assert!(!tops.is_empty());
            tops
        };
        for x in summit(mesh("tunnel:mountain").unwrap()) {
            assert!((0.4..=0.48).contains(&x), "summit at x = {x}");
        }
        for x in summit(mesh("tunnel:mountain2").unwrap()) {
            assert!((0.52..=0.6).contains(&x), "mirrored summit at x = {x}");
        }
        for x in summit(mesh("hill:spur:sand").unwrap()) {
            assert!((x - 0.69).abs() < 1e-6, "spur summit at x = {x}");
        }
    }

    #[test]
    fn the_mountain_bore_is_open_through_its_length() {
        for name in ["tunnel:mountain", "tunnel:mountain2"] {
            let mesh = mesh(name).expect(name);
            let (left, right, floor, top) = BORE;
            let (left, right) = if name.ends_with('2') {
                (1.0 - right, 1.0 - left)
            } else {
                (left, right)
            };
            // A face that crosses the bore's cross-section, seen along z, would block it.
            for (x, y) in [(0.25, 0.2), (0.5, 0.1), (0.75, 0.35), (0.5, 0.3)] {
                let p = [left + (right - left) * x, floor + (top - floor) * y];
                for ([a, b, c], _) in &mesh.triangles {
                    let cross = |u: &[f32; 3], v: &[f32; 3]| {
                        (v[0] - u[0]) * (p[1] - u[1]) - (v[1] - u[1]) * (p[0] - u[0])
                    };
                    let (d0, d1, d2) = (cross(a, b), cross(b, c), cross(c, a));
                    let inside = (d0 > 1e-6 && d1 > 1e-6 && d2 > 1e-6)
                        || (d0 < -1e-6 && d1 < -1e-6 && d2 < -1e-6);
                    assert!(
                        !inside,
                        "{name}: {a:?} {b:?} {c:?} blocks the bore at {p:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_hill_bore_is_open_along_its_length() {
        let mesh = mesh("tunnel:hill").expect("tunnel:hill");
        let (near, far, top) = HILL_BORE;
        // A face that covers a point of the bore, seen along x, would block it.
        for (z, y) in [(0.25, 0.1), (0.5, 0.5), (0.75, 0.9), (0.5, 0.95)] {
            let p = [near + (far - near) * z, top * y];
            for ([a, b, c], _) in &mesh.triangles {
                let cross = |u: &[f32; 3], v: &[f32; 3]| {
                    (v[2] - u[2]) * (p[1] - u[1]) - (v[1] - u[1]) * (p[0] - u[2])
                };
                let (d0, d1, d2) = (cross(a, b), cross(b, c), cross(c, a));
                let inside = (d0 > 1e-6 && d1 > 1e-6 && d2 > 1e-6)
                    || (d0 < -1e-6 && d1 < -1e-6 && d2 < -1e-6);
                assert!(!inside, "{a:?} {b:?} {c:?} blocks the bore at {p:?}");
            }
        }
    }

    #[test]
    fn the_barn_passage_is_open_end_to_end() {
        let mesh = mesh("barn:open").expect("barn:open");
        // A face that covers a point of the passage, seen along x, would block it.
        for (z, y) in [(0.3, 0.05), (0.5, 0.25), (0.7, 0.45), (0.5, 0.48)] {
            let p = [
                BARN_PASSAGE_SIDE + (1.0 - 2.0 * BARN_PASSAGE_SIDE) * z,
                BARN_PASSAGE_TOP * y,
            ];
            for ([a, b, c], _) in &mesh.triangles {
                let cross = |u: &[f32; 3], v: &[f32; 3]| {
                    (v[2] - u[2]) * (p[1] - u[1]) - (v[1] - u[1]) * (p[0] - u[2])
                };
                let (d0, d1, d2) = (cross(a, b), cross(b, c), cross(c, a));
                let inside = (d0 > 1e-6 && d1 > 1e-6 && d2 > 1e-6)
                    || (d0 < -1e-6 && d1 < -1e-6 && d2 < -1e-6);
                assert!(!inside, "{a:?} {b:?} {c:?} blocks the passage at {p:?}");
            }
        }
    }

    #[test]
    fn the_cloud_bank_fills_its_box() {
        let mesh = mesh("cloud:bank").expect("cloud:bank");
        let corners: Vec<[f32; 3]> = mesh.triangles.iter().flat_map(|(c, _)| *c).collect();
        assert!(corners.iter().flatten().all(|v| (0.0..=1.0).contains(v)));
        let span = |axis: usize| {
            let (lo, hi) = corners.iter().fold((1.0f32, 0.0f32), |(lo, hi), c| {
                (lo.min(c[axis]), hi.max(c[axis]))
            });
            hi - lo
        };
        assert!(
            span(0) >= 0.9 && span(2) >= 0.9,
            "x {} z {}",
            span(0),
            span(2)
        );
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
