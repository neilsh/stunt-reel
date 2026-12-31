//! The open-model island: its features, roads, districts, coast and world.

use crate::contracts::{
    NodeKind, SCENERY_OCEAN, SCENERY_PROP, SCENERY_TERRAIN, ShapeExtent, SodModelIr,
    VisibilityCondition, arena_index,
};
use crate::sod::snorm8;

use super::super::mesh::{FLAGS_UNSHADED, IDENTITY_MATRIX, UP, WORLD_EXTENT, push_mesh_node};
use super::super::{
    GROUND_NODE, GroundOrder, PlacementRecords, TerrainSurface, UnbakedProps, World,
};
use super::fit::{OpenModelMesh, face_normal, push_fitted_mesh};
use super::shape::{FLAGS_TWO_SIDED, PropClass, PropOpenModel, push_quad, push_vertex};

/// Palette index of the open-model sea (`[I3]`).
pub const SEA_COLOUR: u8 = 208;
/// Palette index of the open-model land (`[I3]`).
pub const LAND_COLOUR: u8 = 195;
/// Palette index of the open-model roads (`[I3]`).
pub const ROAD_COLOUR: u8 = 11;
/// Palette index of a flat lot or apron (`[I3]`).
pub const LOT_COLOUR: u8 = 10;
/// Palette index of the open-model runways (`[I3]`).
pub const RUNWAY_COLOUR: u8 = 9;
/// Palette index of the open-model rails (`[I3]`).
pub const RAIL_COLOUR: u8 = 7;

/// Number of rim vertices around the open-model land disc.
const COAST_SEGMENTS: u16 = 64;

/// Everything the open-model island holds.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct IslandFeatures {
    /// The island's land disc.
    pub coast: Coast,
    /// City street grids.
    pub grids: Vec<CityGrid>,
    /// Runways.
    pub runways: Vec<Runway>,
    /// Flat lots and aprons, each a strip like a runway.
    pub lots: Vec<Runway>,
    /// Rivers, moats and harbour basins inland, as polylines in the sea colour.
    pub water: Vec<Rail>,
    /// Rail lines.
    pub rails: Vec<Rail>,
    /// Roads outside the grids, as polylines in the road colour.
    pub roads: Vec<Rail>,
    /// Tunnels and buildings.
    pub boxes: Vec<OpenModelBox>,
    /// Buildings filling the blocks of `grids`, by grid index; a grid without an entry, or with
    /// no models, stays empty.
    pub districts: Vec<Option<District>>,
    /// Road pieces that grid streets and `roads` draw as (#1880); flat strips without it.
    pub road_kit: Option<RoadKit>,
}

/// Road pieces, each a unit tile whose road meets the middle of its open edges: `straight`
/// open on `+x` and `-x`, `bend` on `-x` and `+z`, `junction` on `+x`, `-x` and `+z`, and
/// `crossroad` on all four.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RoadKit {
    /// A straight run.
    pub straight: OpenModelMesh,
    /// A right-angle corner.
    pub bend: OpenModelMesh,
    /// A T-junction.
    pub junction: OpenModelMesh,
    /// A four-way crossing.
    pub crossroad: OpenModelMesh,
}

/// The buildings that fill one city grid's blocks.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct District {
    /// Models picked from by each lot's hash.
    pub models: Vec<OpenModelMesh>,
    /// Lots per block side: each block holds `lots * lots` buildings.
    pub lots: u8,
    /// Lowest and highest building height in metres.
    pub height: [f32; 2],
    /// Widest a building may be across `x` and `z`; a lot wider than this centres it.
    pub width: f32,
}

/// The island's land disc.
#[expect(
    missing_copy_implementations,
    reason = "an open-model description is cloned, not copied"
)]
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Coast {
    /// Centre in `[x, z]`.
    pub centre: [f32; 2],
    /// Radius in metres.
    pub radius: f32,
}

/// A city street grid.
///
/// Streets run along `x` at `corner.z + offset.z + k*block` and along `z` at
/// `corner.x + offset.x + k*block`, for every `k >= 0` with the line still inside
/// `corner..corner + size`; each street spans the grid's full size.
#[expect(
    missing_copy_implementations,
    reason = "an open-model description is cloned, not copied"
)]
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CityGrid {
    /// Minimum `[x, z]` corner before rotation.
    pub corner: [f32; 2],
    /// Extent `[x, z]` before rotation.
    pub size: [f32; 2],
    /// First street's `[x, z]` offset from `corner`.
    pub offset: [f32; 2],
    /// Rotation about `corner` in degrees, turning `+x` toward `-z`.
    pub heading_deg: f32,
    /// Spacing between streets.
    pub block: f32,
    /// Width of each street.
    pub road_width: f32,
}

/// A runway strip.
#[expect(
    missing_copy_implementations,
    reason = "an open-model description is cloned, not copied"
)]
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Runway {
    /// The two end points of its centre line, in `[x, z]`.
    pub ends: [[f32; 2]; 2],
    /// Width of the strip.
    pub width: f32,
}

/// A rail polyline.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Rail {
    /// The polyline's points in `[x, z]`.
    pub points: Vec<[f32; 2]>,
    /// Width of each segment's strip.
    pub width: f32,
}

/// A box standing on the island: a tunnel or building.
///
/// `open`, if set, is the axis whose two end faces are left out.
#[expect(
    missing_copy_implementations,
    reason = "an open-model description is cloned, not copied"
)]
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct OpenModelBox {
    /// Minimum corner.
    pub min: [f32; 3],
    /// Maximum corner.
    pub max: [f32; 3],
    /// Axis whose two end faces are left out, or `None` for a closed box.
    pub open: Option<Axis>,
    /// Thickness of an open box's side walls and roof, in metres, built outside `min..max`
    /// (which stays the passage); 0 draws them as single faces. Ignored for a closed box.
    pub wall: f32,
    /// Palette index of its faces (`[I3]`).
    pub colour: u8,
}

/// Axis along which an open [`OpenModelBox`] leaves out its two end faces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Axis {
    /// The `x` axis.
    X,
    /// The `z` axis.
    Z,
}

/// Rectangle of `width` centred on segment `a`-`b`, its corners turning from `+x` toward `+z`
/// as the ocean quad's do, so the ground pass draws it; `a == b` gives four copies of `a`.
#[must_use]
#[expect(
    clippy::float_cmp,
    reason = "the degenerate segment is exactly the same pair of points"
)]
pub fn strip_quad(a: [f32; 2], b: [f32; 2], width: f32) -> [[f32; 2]; 4] {
    if a == b {
        return [a; 4];
    }
    let d = [b[0] - a[0], b[1] - a[1]];
    let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
    let half = width * 0.5 / len;
    let perp = [-d[1] * half, d[0] * half];
    [
        [a[0] + perp[0], a[1] + perp[1]],
        [a[0] - perp[0], a[1] - perp[1]],
        [b[0] - perp[0], b[1] - perp[1]],
        [b[0] + perp[0], b[1] + perp[1]],
    ]
}

/// Centre lines of `grid`'s streets, `x`-running first, rotated by `heading_deg`
/// about `corner`, turning `+x` toward `-z`.
#[must_use]
pub fn grid_streets(grid: &CityGrid) -> Vec<([f32; 2], [f32; 2])> {
    if grid.block <= 0.0 {
        return Vec::new();
    }
    let (sin, cos) = grid.heading_deg.to_radians().sin_cos();
    let rotate = |p: [f32; 2]| {
        let dx = p[0] - grid.corner[0];
        let dz = p[1] - grid.corner[1];
        [
            grid.corner[0] + dx * cos + dz * sin,
            grid.corner[1] - dx * sin + dz * cos,
        ]
    };
    let mut streets = Vec::new();
    let min_x = grid.corner[0];
    let max_x = grid.corner[0] + grid.size[0];
    let min_z = grid.corner[1];
    let max_z = grid.corner[1] + grid.size[1];
    // Streets running along x, at increasing z.
    let mut z = grid.corner[1] + grid.offset[1];
    loop {
        if z > max_z {
            break;
        }
        if z >= min_z {
            streets.push((rotate([min_x, z]), rotate([max_x, z])));
        }
        z += grid.block;
    }
    // Streets running along z, at increasing x.
    let mut x = grid.corner[0] + grid.offset[0];
    loop {
        if x > max_x {
            break;
        }
        if x >= min_x {
            streets.push((rotate([x, min_z]), rotate([x, max_z])));
        }
        x += grid.block;
    }
    streets
}

/// Metres a district building keeps from any point a film's camera or actors pass through.
const LOT_CLEARANCE: f32 = 6.0;

/// A small integer hash of `a` and `b`, for picking a lot's model and height.
const fn lot_hash(a: u32, b: u32) -> u32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^ (h >> 12)
}

/// Fills every whole block of `grid` with `district.lots` squared buildings, kept a street's
/// half width plus 3 m from each street's centre line (more where `district.width` narrows it), each a model and height picked by the
/// lot's hash and facing the nearer street along `z`. Only an unrotated grid is filled.
#[expect(
    clippy::cast_precision_loss,
    reason = "lot and block counts are small integers"
)]
fn push_district(ir: &mut SodModelIr, grid: &CityGrid, district: &District, clear: &[[f32; 3]]) {
    let lots = u32::from(district.lots.max(1));
    if district.models.is_empty() || grid.heading_deg != 0.0 || grid.block <= 0.0 {
        return;
    }
    let margin = grid.road_width * 0.5 + 2.0;
    let lot = (grid.block - 2.0 * margin) / lots as f32;
    if lot <= 2.0 {
        return;
    }
    let start = [
        grid.corner[0] + grid.offset[0],
        grid.corner[1] + grid.offset[1],
    ];
    let end = [grid.corner[0] + grid.size[0], grid.corner[1] + grid.size[1]];
    let blocks = |span: f32| -> u32 {
        let n = ((span + 0.5) / grid.block).floor().clamp(0.0, 1024.0);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "clamped to 0..=1024 above"
        )]
        let n = n as u32;
        n
    };
    for bx in 0..blocks(end[0] - start[0]) {
        let x0 = (bx as f32).mul_add(grid.block, start[0]);
        for bz in 0..blocks(end[1] - start[1]) {
            let z0 = (bz as f32).mul_add(grid.block, start[1]);
            for i in 0..lots {
                for j in 0..lots {
                    let h = lot_hash(
                        bx.wrapping_mul(lots).wrapping_add(i),
                        bz.wrapping_mul(lots).wrapping_add(j),
                    );
                    let pick = usize::try_from(h)
                        .unwrap_or(0)
                        .checked_rem(district.models.len())
                        .unwrap_or(0);
                    let Some(model) = district.models.get(pick) else {
                        continue;
                    };
                    let t = ((h >> 8) & 0xFF) as f32 / 255.0;
                    let height =
                        (district.height[1] - district.height[0]).mul_add(t, district.height[0]);
                    let side = (lot - 2.0).min(district.width);
                    let inset = (lot - side) * 0.5;
                    let lx = (i as f32).mul_add(lot, x0 + margin + inset);
                    let lz = (j as f32).mul_add(lot, z0 + margin + inset);
                    let (min, max) = ([lx, 0.0, lz], [lx + side, height, lz + side]);
                    let blocked = clear.iter().any(|&[x, y, z]| {
                        x > min[0] - LOT_CLEARANCE
                            && x < max[0] + LOT_CLEARANCE
                            && z > min[2] - LOT_CLEARANCE
                            && z < max[2] + LOT_CLEARANCE
                            && y < max[1] + LOT_CLEARANCE
                    });
                    if blocked {
                        continue;
                    }
                    let mut mesh = model.clone();
                    // Face the nearer street along z: the low lots south, the high lots north.
                    mesh.yaw_quarters = if j.saturating_mul(2) < lots { 2 } else { 0 };
                    let p = PropOpenModel {
                        id: 0,
                        min,
                        max,
                        class: PropClass::Building,
                        solid: false,
                        pass_through: false,
                        hide_inside: None,
                        flat: false,
                        sprite: false,
                        mesh: None,
                        colour: None,
                        dressing: None,
                        scatter: None,
                    };
                    push_fitted_mesh(ir, &p, &mesh, SCENERY_PROP);
                }
            }
        }
    }
}

/// Height of a road piece's box, whose top is the asphalt: the kit's kerbs are paved over.
const ROAD_DECK: f32 = 0.04;

/// How far a road piece's asphalt sits above the flat road strip kept under it.
const ROAD_LIFT: f32 = 0.02;

/// A crossing's arms, in the order `+x`, `+z`, `-x`, `-z`.
type Arms = [bool; 4];

/// The piece of `kit` whose open edges, turned by the returned quarter turns (`+x` toward
/// `+z`), are exactly `arms`; none for a dead end or a lone point.
fn road_piece(kit: &RoadKit, arms: Arms) -> Option<(&OpenModelMesh, u8)> {
    let pieces: [(&OpenModelMesh, Arms); 4] = [
        (&kit.straight, [true, false, true, false]),
        (&kit.bend, [false, true, true, false]),
        (&kit.junction, [true, true, true, false]),
        (&kit.crossroad, [true; 4]),
    ];
    pieces.into_iter().find_map(|(mesh, open)| {
        (0..4u8).find_map(|q| {
            let mut turned = open;
            turned.rotate_right(usize::from(q));
            (turned == arms).then_some((mesh, q))
        })
    })
}

/// Appends `mesh` fitted to a `length` by `width` road box along `x`, turned `angle` radians
/// (`+x` toward `+z`) and centred on `centre`, its asphalt [`ROAD_LIFT`] above the ground.
fn push_road_tile(
    ir: &mut SodModelIr,
    mesh: &OpenModelMesh,
    centre: [f32; 2],
    angle: f32,
    [length, width]: [f32; 2],
) {
    let p = PropOpenModel {
        id: 0,
        min: [-0.5 * length, ROAD_LIFT - ROAD_DECK, -0.5 * width],
        max: [0.5 * length, ROAD_LIFT, 0.5 * width],
        class: PropClass::Other,
        solid: false,
        pass_through: false,
        hide_inside: None,
        flat: false,
        sprite: false,
        mesh: None,
        colour: None,
        dressing: None,
        scatter: None,
    };
    let mesh = OpenModelMesh {
        yaw_quarters: 0,
        ..mesh.clone()
    };
    let (vertices, gouraud) = (ir.vertices.len(), ir.gouraud.len());
    push_fitted_mesh(ir, &p, &mesh, SCENERY_PROP);
    let (sin, cos) = angle.sin_cos();
    let turn = |[x, y, z]: [f32; 3]| [x * cos - z * sin, y, x * sin + z * cos];
    for v in ir.vertices.get_mut(vertices..).into_iter().flatten() {
        let [x, y, z] = turn(v.position);
        v.position = [x + centre[0], y, z + centre[1]];
        v.normal = turn(v.normal);
        let [nx, ny, nz, w] = v.smooth_normal;
        let [nx, ny, nz] = turn([nx, ny, nz].map(|n| f32::from(n) / 127.0)).map(snorm8);
        v.smooth_normal = [nx, ny, nz, w];
    }
    for g in ir.gouraud.get_mut(gouraud..).into_iter().flatten() {
        for n in &mut g.normals {
            *n = turn(*n);
        }
    }
}

/// Appends a straight road piece along `(a, b)`, `width` across; none on a run shorter than
/// its width.
fn push_road_straight(
    ir: &mut SodModelIr,
    kit: &RoadKit,
    (a, b): ([f32; 2], [f32; 2]),
    width: f32,
) {
    let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
    let length = dx.hypot(dz);
    if length < width {
        return;
    }
    let centre = [f32::midpoint(a[0], b[0]), f32::midpoint(a[1], b[1])];
    push_road_tile(ir, &kit.straight, centre, dz.atan2(dx), [length, width]);
}

/// Appends `grid`'s streets as `kit`'s pieces: a crossing piece at each street crossing and
/// straights between, turned with the grid.
#[expect(
    clippy::float_arithmetic,
    reason = "street positions step by the block in metres"
)]
fn push_grid_roads(ir: &mut SodModelIr, grid: &CityGrid, kit: &RoadKit) {
    const EPS: f32 = 1e-3;
    if grid.block <= 0.0 || grid.road_width <= 0.0 {
        return;
    }
    let (sin, cos) = grid.heading_deg.to_radians().sin_cos();
    let world = |[x, z]: [f32; 2]| {
        let (dx, dz) = (x - grid.corner[0], z - grid.corner[1]);
        [
            grid.corner[0] + dx * cos + dz * sin,
            grid.corner[1] - dx * sin + dz * cos,
        ]
    };
    // The grid's `+x` points along `(cos, -sin)`: `-heading` in `push_road_tile`'s turn.
    let heading = -grid.heading_deg.to_radians();
    let lo = grid.corner;
    let hi = [grid.corner[0] + grid.size[0], grid.corner[1] + grid.size[1]];
    let lines = |axis: usize| -> Vec<f32> {
        let (Some(&start), Some(&min), Some(&max)) =
            (grid.offset.get(axis), lo.get(axis), hi.get(axis))
        else {
            return Vec::new();
        };
        let mut at = min + start;
        let mut out = Vec::new();
        while at <= max + EPS && out.len() < 1024 {
            if at >= min - EPS {
                out.push(at);
            }
            at += grid.block;
        }
        out
    };
    let (xs, zs) = (lines(0), lines(1));
    let w = grid.road_width;
    for &x in &xs {
        for &z in &zs {
            let arms = [
                hi[0] - x > EPS,
                hi[1] - z > EPS,
                x - lo[0] > EPS,
                z - lo[1] > EPS,
            ];
            if let Some((mesh, q)) = road_piece(kit, arms) {
                let angle = heading + f32::from(q) * core::f32::consts::FRAC_PI_2;
                push_road_tile(ir, mesh, world([x, z]), angle, [w, w]);
            }
        }
    }
    // Straights between crossings along each street, trimmed clear of the crossing pieces.
    let runs = |cross: &[f32], min: f32, max: f32| -> Vec<(f32, f32)> {
        let mut stops = vec![(min, false)];
        stops.extend(cross.iter().map(|&c| (c, true)));
        stops.push((max, false));
        stops
            .windows(2)
            .filter_map(|pair| match *pair {
                [(a, a_cross), (b, b_cross)] => {
                    let a = if a_cross { a + 0.5 * w } else { a };
                    let b = if b_cross { b - 0.5 * w } else { b };
                    (b - a > EPS).then_some((a, b))
                }
                _ => None,
            })
            .collect()
    };
    for &z in &zs {
        for (a, b) in runs(&xs, lo[0], hi[0]) {
            push_road_straight(ir, kit, (world([a, z]), world([b, z])), w);
        }
    }
    for &x in &xs {
        for (a, b) in runs(&zs, lo[1], hi[1]) {
            push_road_straight(ir, kit, (world([x, a]), world([x, b])), w);
        }
    }
}

/// The box's faces, each wound outward, less the two faces perpendicular to `open`.
///
/// An open box with a `wall` is a tube of that thickness around `min..max`, floor included,
/// with its ends framed, each face once each way round.
#[must_use]
pub fn box_faces(b: &OpenModelBox) -> Vec<[[f32; 3]; 4]> {
    if let Some(axis) = b.open
        && b.wall > 0.0
    {
        return tube_faces(b, axis);
    }
    let [min_x, min_y, min_z] = b.min;
    let [max_x, max_y, max_z] = b.max;
    let mut faces = Vec::with_capacity(6);
    if b.open != Some(Axis::X) {
        faces.push([
            [min_x, min_y, min_z],
            [min_x, min_y, max_z],
            [min_x, max_y, max_z],
            [min_x, max_y, min_z],
        ]);
        faces.push([
            [max_x, min_y, min_z],
            [max_x, max_y, min_z],
            [max_x, max_y, max_z],
            [max_x, min_y, max_z],
        ]);
    }
    faces.push([
        [min_x, min_y, min_z],
        [max_x, min_y, min_z],
        [max_x, min_y, max_z],
        [min_x, min_y, max_z],
    ]);
    faces.push([
        [min_x, max_y, min_z],
        [min_x, max_y, max_z],
        [max_x, max_y, max_z],
        [max_x, max_y, min_z],
    ]);
    if b.open != Some(Axis::Z) {
        faces.push([
            [min_x, min_y, min_z],
            [min_x, max_y, min_z],
            [max_x, max_y, min_z],
            [max_x, min_y, min_z],
        ]);
        faces.push([
            [min_x, min_y, max_z],
            [max_x, min_y, max_z],
            [max_x, max_y, max_z],
            [min_x, max_y, max_z],
        ]);
    }
    faces
}

/// [`box_faces`] of an open box with walls: inner walls, roof and floor, outer walls and
/// roof, and at each end a frame of three strips, each face once each way round.
fn tube_faces(b: &OpenModelBox, axis: Axis) -> Vec<[[f32; 3]; 4]> {
    // Work in (along, across, up) and map back to (x, y, z).
    let [min_x, y0, min_z] = b.min;
    let [max_x, y1, max_z] = b.max;
    let ((a0, a1), (c0, c1)) = match axis {
        Axis::X => ((min_x, max_x), (min_z, max_z)),
        Axis::Z => ((min_z, max_z), (min_x, max_x)),
    };
    let to_xyz = |along: f32, across: f32, up: f32| match axis {
        Axis::X => [along, up, across],
        Axis::Z => [across, up, along],
    };
    let w = b.wall;
    let quad = |q: [[f32; 3]; 4]| q.map(|[al, ac, up]| to_xyz(al, ac, up));
    let mut faces = Vec::with_capacity(14);
    // Walls at constant `across`, spanning along a0..a1.
    for (across, lo, hi) in [
        (c0, y0, y1),
        (c1, y0, y1),
        (c0 - w, y0, y1 + w),
        (c1 + w, y0, y1 + w),
    ] {
        faces.push(quad([
            [a0, across, lo],
            [a1, across, lo],
            [a1, across, hi],
            [a0, across, hi],
        ]));
    }
    // Floor, inner roof and outer roof, at constant `up`.
    for (up, lo, hi) in [(y0, c0, c1), (y1, c0, c1), (y1 + w, c0 - w, c1 + w)] {
        faces.push(quad([
            [a0, lo, up],
            [a1, lo, up],
            [a1, hi, up],
            [a0, hi, up],
        ]));
    }
    // End frames: left and right posts and the lintel, at each end.
    for along in [a0, a1] {
        for (lo_c, hi_c, lo_y, hi_y) in [
            (c0 - w, c0, y0, y1 + w),
            (c1, c1 + w, y0, y1 + w),
            (c0, c1, y1, y1 + w),
        ] {
            faces.push(quad([
                [along, lo_c, lo_y],
                [along, hi_c, lo_y],
                [along, hi_c, hi_y],
                [along, lo_c, hi_y],
            ]));
        }
    }
    // The renderer culls by winding and these faces are seen from both sides, so each goes in
    // both ways round.
    let reversed: Vec<_> = faces
        .iter()
        .map(|&[p0, p1, p2, p3]| [p0, p3, p2, p1])
        .collect();
    faces.extend(reversed);
    faces
}

/// Whether `p` lies on `grid`'s area, before its rotation is applied to `p`.
fn on_grid(grid: &CityGrid, p: [f32; 2]) -> bool {
    let (sin, cos) = grid.heading_deg.to_radians().sin_cos();
    let dx = p[0] - grid.corner[0];
    let dz = p[1] - grid.corner[1];
    // Undo the grid's turn (see `grid_streets`).
    let (x, z) = (dx * cos - dz * sin, dx * sin + dz * cos);
    (0.0..=grid.size[0]).contains(&x) && (0.0..=grid.size[1]).contains(&z)
}

/// Drops every free road segment with both ends on a city grid, splitting a road there.
///
/// The grid's own streets pave a town; the game's short street pieces laid over them crossed
/// its lots in every direction (issue #2022).
pub fn drop_town_roads(f: &mut IslandFeatures) {
    let grids = &f.grids;
    let on_any = |a: [f32; 2], b: [f32; 2]| grids.iter().any(|g| on_grid(g, a) && on_grid(g, b));
    let mut kept = Vec::new();
    for road in &f.roads {
        let mut run: Vec<[f32; 2]> = Vec::new();
        for pair in road.points.windows(2) {
            if let &[a, b] = pair {
                if on_any(a, b) {
                    if run.len() >= 2 {
                        kept.push(Rail {
                            points: std::mem::take(&mut run),
                            width: road.width,
                        });
                    }
                    run.clear();
                } else {
                    if run.is_empty() {
                        run.push(a);
                    }
                    run.push(b);
                }
            }
        }
        if run.len() >= 2 {
            kept.push(Rail {
                points: run,
                width: road.width,
            });
        }
    }
    f.roads = kept;
}

/// The open-model island as one `WORLD` model: box faces and district buildings on
/// `WORLD_BASE`, ground nodes below.
///
/// A district lot holding any of the `clear` points (with a
/// 6 m margin, below its building's height plus that margin) stays empty.
#[must_use]
pub fn build_open_model_world(f: &IslandFeatures, clear: &[[f32; 3]]) -> World {
    let mut ir = SodModelIr::new("WORLD");
    for b in &f.boxes {
        push_box_shape(&mut ir, b, SCENERY_PROP);
    }
    for (grid, district) in f.grids.iter().zip(&f.districts) {
        if let Some(district) = district {
            push_district(&mut ir, grid, district, clear);
        }
    }
    if let Some(kit) = &f.road_kit {
        for grid in &f.grids {
            push_grid_roads(&mut ir, grid, kit);
        }
        for road in &f.roads {
            for pair in road.points.windows(2) {
                if let &[a, b] = pair {
                    push_road_straight(&mut ir, kit, (a, b), road.width);
                }
            }
        }
    }
    let base_vertices = arena_index(ir.vertices.len());
    let base_indices = arena_index(ir.indices.len());
    let root_base = ir.allocate_node(
        "WORLD_BASE",
        None,
        IDENTITY_MATRIX,
        VisibilityCondition::Always,
        NodeKind::Mesh {
            vertex_offset: 0,
            vertex_count: base_vertices,
            index_offset: 0,
            index_count: base_indices,
            is_decal: false,
        },
    );
    let always = VisibilityCondition::Always;
    push_mesh_node(&mut ir, GROUND_NODE, root_base, always, false, |ir| {
        push_ground_quad(ir, world_quad(), -1.0, SEA_COLOUR, SCENERY_OCEAN);
    });
    push_mesh_node(&mut ir, GROUND_NODE, root_base, always, false, |ir| {
        push_coast(ir, &f.coast);
    });
    push_mesh_node(&mut ir, GROUND_NODE, root_base, always, false, |ir| {
        for water in &f.water {
            for pair in water.points.windows(2) {
                if let &[a, b] = pair {
                    push_ground_quad(
                        ir,
                        strip_quad(a, b, water.width),
                        0.0,
                        SEA_COLOUR,
                        SCENERY_TERRAIN,
                    );
                }
            }
        }
    });
    push_mesh_node(&mut ir, GROUND_NODE, root_base, always, false, |ir| {
        for lot in &f.lots {
            let [a, b] = lot.ends;
            push_ground_quad(
                ir,
                strip_quad(a, b, lot.width),
                0.0,
                LOT_COLOUR,
                SCENERY_TERRAIN,
            );
        }
    });
    push_mesh_node(&mut ir, GROUND_NODE, root_base, always, false, |ir| {
        for grid in &f.grids {
            for (a, b) in grid_streets(grid) {
                push_ground_quad(
                    ir,
                    strip_quad(a, b, grid.road_width),
                    0.0,
                    ROAD_COLOUR,
                    SCENERY_TERRAIN,
                );
            }
        }
    });
    push_mesh_node(&mut ir, GROUND_NODE, root_base, always, false, |ir| {
        for road in &f.roads {
            for pair in road.points.windows(2) {
                if let &[a, b] = pair {
                    push_ground_quad(
                        ir,
                        strip_quad(a, b, road.width),
                        0.0,
                        ROAD_COLOUR,
                        SCENERY_TERRAIN,
                    );
                }
            }
        }
    });
    push_mesh_node(&mut ir, GROUND_NODE, root_base, always, false, |ir| {
        for runway in &f.runways {
            let [a, b] = runway.ends;
            push_ground_quad(
                ir,
                strip_quad(a, b, runway.width),
                0.0,
                RUNWAY_COLOUR,
                SCENERY_TERRAIN,
            );
        }
    });
    push_mesh_node(&mut ir, GROUND_NODE, root_base, always, false, |ir| {
        for rail in &f.rails {
            for pair in rail.points.windows(2) {
                if let &[a, b] = pair {
                    push_ground_quad(
                        ir,
                        strip_quad(a, b, rail.width),
                        0.0,
                        RAIL_COLOUR,
                        SCENERY_TERRAIN,
                    );
                }
            }
        }
    });
    let bounds = ir.extent().unwrap_or(ShapeExtent {
        min: [0.0; 3],
        max: [0.0; 3],
        radius: 0.0,
    });
    World {
        face_replays: crate::world::WorldFaceReplays::default(),
        ir,
        terrain_patches: 0,
        props_placed: 0,
        bounds,
        scenery_stop: None,
        terrain: TerrainSurface::default(),
        tap_failures: Vec::new(),
        view_facing: Vec::new(),
        gate_nodes: Vec::new(),
        prop_runs: Vec::new(),
        placements: PlacementRecords::default(),
        unbaked: UnbakedProps::default(),
        terrain_runs: Vec::new(),
        ground_order: GroundOrder::default(),
    }
}

/// The world-spanning corners of the open-model ocean quad.
fn world_quad() -> [[f32; 2]; 4] {
    let e = WORLD_EXTENT;
    [[-e, -e], [e, -e], [e, e], [-e, e]]
}

/// Appends a flat, unshaded quad at height `y`.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "arena indices are u32 offsets into one model's vertex and index lists, far below u32::MAX"
)]
fn push_ground_quad(
    ir: &mut SodModelIr,
    corners: [[f32; 2]; 4],
    y: f32,
    colour: u8,
    scenery_class: u8,
) {
    let start = arena_index(ir.vertices.len());
    for [x, z] in corners {
        push_vertex(ir, [x, y, z], UP, colour, FLAGS_UNSHADED, scenery_class);
    }
    ir.indices
        .extend_from_slice(&[start, start + 1, start + 2, start, start + 2, start + 3]);
}

/// Appends the land disc as an upward fan.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "arena indices and the rim's bounded coordinates are far from overflow"
)]
fn push_coast(ir: &mut SodModelIr, coast: &Coast) {
    let start = arena_index(ir.vertices.len());
    push_vertex(
        ir,
        [coast.centre[0], 0.0, coast.centre[1]],
        UP,
        LAND_COLOUR,
        FLAGS_UNSHADED,
        SCENERY_TERRAIN,
    );
    for i in 0..COAST_SEGMENTS {
        let angle = std::f32::consts::TAU * f32::from(i) / f32::from(COAST_SEGMENTS);
        let (sin, cos) = angle.sin_cos();
        push_vertex(
            ir,
            [
                coast.centre[0] + coast.radius * cos,
                0.0,
                coast.centre[1] + coast.radius * sin,
            ],
            UP,
            LAND_COLOUR,
            FLAGS_UNSHADED,
            SCENERY_TERRAIN,
        );
    }
    for i in 0..COAST_SEGMENTS {
        let next = (i + 1) % COAST_SEGMENTS;
        ir.indices.extend_from_slice(&[
            start,
            start + 1 + u32::from(i),
            start + 1 + u32::from(next),
        ]);
    }
}

/// Appends a box's faces, each with its outward normal and wound clockwise seen from outside, the
/// side the pipeline draws.
pub(super) fn push_box_shape(ir: &mut SodModelIr, b: &OpenModelBox, scenery_class: u8) {
    for face in box_faces(b) {
        let normal = face_normal(face);
        let [p0, p1, p2, p3] = face;
        let drawn = [p0, p3, p2, p1];
        push_quad(ir, drawn, normal, b.colour, FLAGS_TWO_SIDED, scenery_class);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_streets_follow_the_block_and_offset() {
        let grid = CityGrid {
            corner: [0.0, 0.0],
            size: [128.0, 128.0],
            offset: [0.0, 0.0],
            heading_deg: 0.0,
            block: 64.0,
            road_width: 8.0,
        };
        assert_eq!(
            grid_streets(&grid),
            [
                ([0.0, 0.0], [128.0, 0.0]),
                ([0.0, 64.0], [128.0, 64.0]),
                ([0.0, 128.0], [128.0, 128.0]),
                ([0.0, 0.0], [0.0, 128.0]),
                ([64.0, 0.0], [64.0, 128.0]),
                ([128.0, 0.0], [128.0, 128.0]),
            ],
            "three x-running streets come first, then three z-running"
        );
        let grid = CityGrid {
            offset: [31.0, 31.0],
            ..grid
        };
        assert_eq!(
            grid_streets(&grid),
            [
                ([0.0, 31.0], [128.0, 31.0]),
                ([0.0, 95.0], [128.0, 95.0]),
                ([31.0, 0.0], [31.0, 128.0]),
                ([95.0, 0.0], [95.0, 128.0]),
            ],
            "two streets on each axis"
        );
    }

    /// A kit whose pieces are one flat triangle each, told apart by colour.
    fn colour_kit() -> RoadKit {
        let piece = |colour: u8| OpenModelMesh {
            triangles: vec![(
                [[-0.5, 0.0, -0.5], [0.5, 0.02, -0.5], [0.5, 0.0, 0.5]],
                colour,
            )],
            ..OpenModelMesh::default()
        };
        RoadKit {
            straight: piece(1),
            bend: piece(2),
            junction: piece(3),
            crossroad: piece(4),
        }
    }

    #[test]
    fn a_two_by_two_grid_lays_bends_junctions_a_crossroad_and_straights() {
        let grid = CityGrid {
            corner: [0.0, 0.0],
            size: [128.0, 128.0],
            offset: [0.0, 0.0],
            heading_deg: 0.0,
            block: 64.0,
            road_width: 8.0,
        };
        let mut ir = SodModelIr::new("roads");
        push_grid_roads(&mut ir, &grid, &colour_kit());
        let count = |colour: u8| {
            ir.vertices
                .iter()
                .filter(|v| v.palette_index == colour)
                .count()
                / 3
        };
        assert_eq!([1, 2, 3, 4].map(count), [12, 4, 4, 1]);
        assert!(
            ir.vertices
                .iter()
                .all(|v| (-4.01..=132.01).contains(&v.position[0])
                    && (-4.01..=132.01).contains(&v.position[2])),
            "every piece lies on the grid's streets"
        );
    }

    /// A turned grid lays the same pieces as an unturned one, turned with it: pins the sign of
    /// the heading the crossing pieces take.
    #[test]
    fn a_turned_grid_turns_every_piece_with_it() {
        let grid = CityGrid {
            corner: [0.0, 0.0],
            size: [128.0, 64.0],
            offset: [0.0, 0.0],
            heading_deg: 0.0,
            block: 64.0,
            road_width: 8.0,
        };
        #[expect(
            clippy::cast_possible_truncation,
            reason = "positions within a few hundred metres, in centimetres"
        )]
        let corners = |heading_deg: f32| {
            let mut ir = SodModelIr::new("roads");
            push_grid_roads(
                &mut ir,
                &CityGrid {
                    heading_deg,
                    ..grid
                },
                &colour_kit(),
            );
            let mut out: Vec<[i32; 3]> = ir
                .vertices
                .iter()
                .map(|v| v.position.map(|c| (c * 100.0).round() as i32))
                .collect();
            out.sort_unstable();
            out
        };
        // Heading 90 turns `+x` toward `-z`: `(x, z)` goes to `(z, -x)` about the corner.
        let mut expected: Vec<[i32; 3]> = corners(0.0)
            .into_iter()
            .map(|[x, y, z]| [z, y, -x])
            .collect();
        expected.sort_unstable();
        let turned = corners(90.0);
        assert_eq!(turned.len(), expected.len());
        for (a, b) in turned.iter().zip(&expected) {
            assert!(
                a.iter().zip(b).all(|(p, q)| (p - q).abs() <= 1),
                "{a:?} vs {b:?}"
            );
        }
    }

    #[test]
    fn a_free_road_piece_runs_along_its_segment() {
        let mut ir = SodModelIr::new("road");
        push_road_straight(&mut ir, &colour_kit(), ([0.0, 0.0], [0.0, 20.0]), 4.0);
        assert!(
            ir.vertices
                .iter()
                .all(|v| v.position[0].abs() <= 2.01 && (-0.01..=20.01).contains(&v.position[2])),
            "a segment along +z lays its piece along it"
        );
        // The piece's `+x`, `-z` corner turns a quarter toward `+z`: to `(2, 20)`, not `(-2, 0)`.
        assert!(
            ir.vertices
                .iter()
                .any(|v| (v.position[0] - 2.0).abs() < 0.01 && (v.position[2] - 20.0).abs() < 0.01),
            "the piece turns +x toward +z"
        );
    }

    #[test]
    fn a_road_piece_turns_its_open_edges_onto_the_arms() {
        let kit = colour_kit();
        let (mesh, q) = road_piece(&kit, [true, false, false, true]).expect("a bend");
        assert_eq!(
            (mesh.triangles[0].1, q),
            (2, 2),
            "-x,+z turned a half turn is +x,-z"
        );
        let (mesh, q) = road_piece(&kit, [false, true, false, true]).expect("a straight");
        assert_eq!((mesh.triangles[0].1, q), (1, 1));
        assert!(road_piece(&kit, [true, false, false, false]).is_none());
    }

    #[test]
    fn a_free_road_lays_a_straight_along_each_long_enough_segment() {
        let mut ir = SodModelIr::new("road");
        let kit = colour_kit();
        for (a, b) in [([0.0, 0.0], [30.0, 40.0]), ([30.0, 40.0], [32.0, 40.0])] {
            push_road_straight(&mut ir, &kit, (a, b), 6.0);
        }
        assert_eq!(
            ir.vertices.len(),
            3,
            "the 2 m segment is shorter than the road is wide"
        );
        let centre = ir.vertices.iter().fold([0.0f32; 2], |c, v| {
            [c[0] + v.position[0] / 3.0, c[1] + v.position[2] / 3.0]
        });
        // The triangle's own centroid sits off the tile's centre; it still lies near (15, 20).
        assert!(
            (centre[0] - 15.0).hypot(centre[1] - 20.0) < 12.0,
            "{centre:?}"
        );
    }

    #[test]
    fn strip_quad_is_centred_and_winds_up() {
        let quad = strip_quad([0.0, 0.0], [10.0, 0.0], 2.0);
        assert_eq!(
            quad,
            [[0.0, 1.0], [0.0, -1.0], [10.0, -1.0], [10.0, 1.0]],
            "the rectangle runs width 2 about the segment"
        );
        assert_eq!(strip_quad([1.0, 2.0], [1.0, 2.0], 3.0), [[1.0, 2.0]; 4]);
        let first = [quad[1][0] - quad[0][0], quad[1][1] - quad[0][1]];
        let second = [quad[2][0] - quad[0][0], quad[2][1] - quad[0][1]];
        let area = first[0] * second[1] - first[1] * second[0];
        assert!(
            area > 0.0,
            "the corners turn as the ocean quad's, from +x toward +z"
        );
    }

    #[test]
    fn box_faces_leave_out_the_open_axis() {
        let closed = OpenModelBox {
            min: [-1.0, -1.0, -1.0],
            max: [1.0, 1.0, 1.0],
            open: None,
            wall: 0.0,
            colour: LAND_COLOUR,
        };
        assert_eq!(box_faces(&closed).len(), 6, "a closed box has six faces");
        let open = OpenModelBox {
            open: Some(Axis::X),
            ..closed
        };
        let faces = box_faces(&open);
        assert_eq!(faces.len(), 4, "a tunnel keeps its four other faces");
        for face in &faces {
            let all_min_x = face.iter().all(|p| p[0] <= open.min[0]);
            let all_max_x = face.iter().all(|p| p[0] >= open.max[0]);
            assert!(
                !(all_min_x || all_max_x),
                "no kept face lies wholly at an open end"
            );
        }
        let walled = OpenModelBox { wall: 0.5, ..open };
        let faces = box_faces(&walled);
        assert_eq!(
            faces.len(),
            26,
            "inner 4, outer 3, two end frames of 3, each both ways round"
        );
        let reach = |axis: usize| {
            faces
                .iter()
                .flatten()
                .map(|p| p[axis])
                .fold(f32::NEG_INFINITY, f32::max)
        };
        assert!((reach(1) - 1.5).abs() < 1e-6, "the roof is a wall thick");
        assert!((reach(2) - 1.5).abs() < 1e-6, "the sides are a wall thick");
        assert!((reach(0) - 1.0).abs() < 1e-6, "the length is the passage's");
    }

    #[test]
    fn build_open_model_world_has_a_base_and_ground() {
        let features = IslandFeatures {
            coast: Coast {
                centre: [12.0, -7.0],
                radius: 80.0,
            },
            grids: vec![CityGrid {
                corner: [-30.0, -30.0],
                size: [60.0, 60.0],
                offset: [4.0, 4.0],
                heading_deg: 15.0,
                block: 20.0,
                road_width: 4.0,
            }],
            runways: vec![Runway {
                ends: [[-50.0, 10.0], [50.0, 10.0]],
                width: 6.0,
            }],
            lots: Vec::new(),
            water: Vec::new(),
            districts: Vec::new(),
            road_kit: None,
            roads: Vec::new(),
            rails: vec![Rail {
                points: vec![[0.0, 0.0], [20.0, 20.0], [40.0, 0.0]],
                width: 1.0,
            }],
            boxes: vec![OpenModelBox {
                min: [-5.0, 0.0, -5.0],
                max: [5.0, 6.0, 5.0],
                open: Some(Axis::X),
                wall: 1.0,
                colour: LAND_COLOUR,
            }],
        };
        let world = build_open_model_world(&features, &[]);
        assert_eq!(world.ir.name, "WORLD");
        let root = world
            .ir
            .nodes
            .iter()
            .find(|node| node.name == "WORLD_BASE")
            .expect("WORLD_BASE root");
        assert_eq!(root.parent, None, "WORLD_BASE is a root node");
        assert!(
            world
                .ir
                .nodes
                .iter()
                .any(|node| node.name == GROUND_NODE && node.parent == Some(root.id)),
            "a ground node hangs under WORLD_BASE"
        );
        assert!(
            world.bounds.max[0] >= features.coast.centre[0] + features.coast.radius - 1.0,
            "the ocean reaches past the coast"
        );
        assert!(!world.ir.vertices.is_empty(), "the world has geometry");
    }

    #[test]
    fn a_road_drops_its_segments_on_a_town_grid_and_keeps_the_rest() {
        let mut features = IslandFeatures {
            coast: Coast {
                centre: [0.0, 0.0],
                radius: 1000.0,
            },
            grids: vec![CityGrid {
                corner: [0.0, 0.0],
                size: [100.0, 100.0],
                offset: [0.0, 0.0],
                heading_deg: 0.0,
                block: 50.0,
                road_width: 8.0,
            }],
            runways: Vec::new(),
            lots: Vec::new(),
            water: Vec::new(),
            rails: Vec::new(),
            roads: vec![
                Rail {
                    points: vec![[-50.0, 10.0], [10.0, 10.0], [20.0, 30.0], [150.0, 30.0]],
                    width: 8.0,
                },
                Rail {
                    points: vec![[10.0, 10.0], [40.0, 60.0]],
                    width: 8.0,
                },
            ],
            boxes: Vec::new(),
            districts: Vec::new(),
            road_kit: None,
        };
        drop_town_roads(&mut features);
        let kept: Vec<_> = features.roads.iter().map(|r| r.points.clone()).collect();
        assert_eq!(
            kept,
            [
                vec![[-50.0, 10.0], [10.0, 10.0]],
                vec![[20.0, 30.0], [150.0, 30.0]],
            ],
            "the segment inside the grid goes, the road splits around it, and the road wholly \
             inside the grid goes"
        );
    }

    #[test]
    fn a_lot_is_drawn_across_its_strip() {
        let features = IslandFeatures {
            coast: Coast {
                centre: [12.0, -7.0],
                radius: 80.0,
            },
            grids: Vec::new(),
            runways: Vec::new(),
            lots: vec![Runway {
                ends: [[0.0, 0.0], [100.0, 0.0]],
                width: 20.0,
            }],
            water: Vec::new(),
            rails: Vec::new(),
            roads: Vec::new(),
            boxes: Vec::new(),
            districts: Vec::new(),
            road_kit: None,
        };
        let world = build_open_model_world(&features, &[]);
        assert!(
            world
                .ir
                .vertices
                .iter()
                .any(|v| v.palette_index == LOT_COLOUR),
            "the lot is drawn in the lot colour"
        );
        assert!(
            world.bounds.min[0] <= 0.0 && world.bounds.max[0] >= 100.0,
            "the world's bounds span the lot's x extent"
        );
    }

    #[test]
    fn a_district_fills_its_lots_and_leaves_a_clear_point_s_lot_empty() {
        let grid = CityGrid {
            corner: [0.0, 0.0],
            size: [64.0, 64.0],
            offset: [0.0, 0.0],
            heading_deg: 0.0,
            block: 64.0,
            road_width: 8.0,
        };
        let tri = ([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 1.0]], 7);
        let district = District {
            models: vec![OpenModelMesh {
                triangles: vec![tri],
                ..OpenModelMesh::default()
            }],
            lots: 2,
            height: [5.0, 5.0],
            width: 100.0,
        };
        let count = |clear: &[[f32; 3]]| {
            let mut ir = SodModelIr::new("T");
            push_district(&mut ir, &grid, &district, clear);
            ir.indices.len() / 3
        };
        assert_eq!(count(&[]), 4, "one triangle per lot, four lots");
        assert_eq!(
            count(&[[15.0, 1.0, 15.0]]),
            3,
            "a point in a lot empties it"
        );
        assert_eq!(
            count(&[[15.0, 40.0, 15.0]]),
            4,
            "a point high above leaves it"
        );
    }
}
