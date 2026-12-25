//! Open-model island geometry: a synthetic world and the shapes that stand in for its props.

use std::collections::HashMap;

use crate::anchor::AnchorPoint;
use crate::contracts::shape::GouraudPolygon;
use crate::contracts::{
    EmissiveMaterial, JointTurn, MaterialTable, NodeKind, SCENERY_OCEAN, SCENERY_PROP,
    SCENERY_TERRAIN, ShapeExtent, SodModelIr, SodVertex, VERTEX_FLAG_NO_OUTLINE,
    VisibilityCondition, arena_index,
};
use crate::sod::snorm8;

use super::mesh::{FLAGS_UNSHADED, IDENTITY_MATRIX, UP, WORLD_EXTENT, push_mesh_node};
use super::open_hill::OpenHill;
use super::open_model_gen::generator_mesh;
use super::open_model_plane::{Built, Paint, PlaneSpec, shade_8_8};
use super::open_model_sprites::open_model_sprite_extent;
use super::stand_in::{HillModel, ShapeStandIns};
use super::{GROUND_NODE, GroundOrder, PlacementRecords, TerrainSurface, UnbakedProps, World};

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

/// The palette entries a night-lit face is painted in.
///
/// `PLAYONE` switches 213 and 214 to their night colours once the night term passes `0x2000`
/// (`research/playone-exe/palette-fade.md` § 3.1), and the modern look fades them in.
pub const NIGHT_FACE_ENTRIES: [u8; 2] = [213, 214];

/// The palette entries the stock shapes' `OP_DOT` lamps mostly use, which stay bright at night
/// (`research/playone-exe/sod-vm-lines.md`, dot colours).
pub const LAMP_ENTRIES: core::ops::RangeInclusive<u8> = 216..=223;

/// Whether a face in palette `index` is night-lit ([`NIGHT_FACE_ENTRIES`]).
#[must_use]
pub const fn is_night_face(index: u8) -> bool {
    index == NIGHT_FACE_ENTRIES[0] || index == NIGHT_FACE_ENTRIES[1]
}

/// `SodVertex::flags` bit of a two-sided polygon.
pub(super) const FLAGS_TWO_SIDED: u8 = 0x02;
/// Number of rim vertices around the open-model land disc.
const COAST_SEGMENTS: u16 = 64;
/// The 20 faces of the icosahedron, as indices into its 12 vertices.
const ICOSAHEDRON_FACES: [[usize; 3]; 20] = [
    [0, 11, 5],
    [0, 5, 1],
    [0, 1, 7],
    [0, 7, 10],
    [0, 10, 11],
    [1, 5, 9],
    [5, 11, 4],
    [11, 10, 2],
    [10, 7, 6],
    [7, 1, 8],
    [3, 9, 4],
    [3, 4, 2],
    [3, 2, 6],
    [3, 6, 8],
    [3, 8, 9],
    [4, 9, 5],
    [2, 4, 11],
    [6, 2, 10],
    [8, 6, 7],
    [9, 8, 1],
];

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
pub(super) const LOT_CLEARANCE: f32 = 6.0;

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
                        plane: None,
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
        plane: None,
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

/// What an open-model prop stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PropClass {
    /// An aircraft.
    Plane,
    /// A car.
    Car,
    /// A train.
    Train,
    /// A boat.
    Boat,
    /// A building.
    Building,
    /// A ramp.
    Ramp,
    /// A person.
    Person,
    /// Ground tile.
    Tile,
    /// Anything else.
    Other,
}

/// Palette index of `c` (`[I3]`).
#[must_use]
pub const fn class_colour(c: PropClass) -> u8 {
    match c {
        PropClass::Plane => 56,
        PropClass::Car => 26,
        PropClass::Train => 136,
        PropClass::Boat => 204,
        PropClass::Building => 24,
        PropClass::Ramp => 77,
        PropClass::Person => 202,
        PropClass::Tile => 47,
        PropClass::Other => 160,
    }
}

/// A prop's open-model box and how to draw it.
#[expect(
    clippy::struct_excessive_bools,
    reason = "the four flags describe independent open model properties"
)]
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PropOpenModel {
    /// Resource ID the shape replaces.
    pub id: u16,
    /// Minimum corner of its box.
    pub min: [f32; 3],
    /// Maximum corner of its box.
    pub max: [f32; 3],
    /// What it stands for.
    pub class: PropClass,
    /// Whether it blocks movement.
    pub solid: bool,
    /// Whether its two end faces along the longer `x` or `z` extent are left out.
    pub pass_through: bool,
    /// Whether it is one quad on the bottom face instead of a box.
    pub flat: bool,
    /// Whether it is an icosahedron at its box centre instead of a box.
    pub sprite: bool,
    /// The plane model it draws as instead of a box, if any.
    pub plane: Option<PlaneSpec>,
    /// The authored mesh it draws as instead of a box, if any; it wins over `plane`.
    pub mesh: Option<OpenModelMesh>,
    /// A model drawn beside its shape under the modern look only, fitted to the open face of its
    /// `mesh`, which it leaves unchanged; ignored on a prop without a `mesh`.
    pub dressing: Option<OpenModelMesh>,
    /// Rocks and plants scattered over the flanks of its `mesh` under the modern look only (#2178);
    /// ignored on a prop without a `mesh`.
    pub scatter: Option<Scatter>,
    /// Palette index its box, flat quad or sprite draws in instead of its class colour (`[I3]`).
    pub colour: Option<u8>,
    /// Where the eye may stand to see through the model ([`SodModelIr::hide_inside`]), if
    /// anywhere.
    pub hide_inside: Option<[[f32; 3]; 2]>,
}

/// Models scattered over the sloped faces of a prop's mesh, kept off its top and off the
/// triangles it names in [`Self::avoid`].
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Scatter {
    /// The models to pick from; a model listed twice is picked twice as often.
    pub models: Vec<OpenModelMesh>,
    /// How many points to try; one that falls in the top band or beside an avoided triangle is
    /// skipped, not redrawn.
    pub count: u32,
    /// The smallest and largest instance, as a share of the mesh's height; each is scaled so its
    /// longest side is that long.
    pub size: [f32; 2],
    /// Palette indices of mesh triangles, such as a road, that no instance may stand on or touch;
    /// an instance keeps one instance-size clear of each.
    pub avoid: Vec<u8>,
}

/// A triangle mesh a prop draws as, in its own model space (`y` up), with one palette index per
/// triangle (`[I3]`); [`open_model_shape`] turns and stretches it into the prop's box.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct OpenModelMesh {
    /// Triangles as three corners and a palette index.
    pub triangles: Vec<([[f32; 3]; 3], u8)>,
    /// Quarter turns about `+y` applied before fitting, on top of the turn that lines the
    /// mesh's longer horizontal axis up with the box's (none when it keeps its orientation).
    pub yaw_quarters: u8,
    /// Whether the mesh is built in its box's orientation, as a pack declaring
    /// `keep_orientation` builds its models, so fitting turns it by [`Self::yaw_quarters`]
    /// alone and never to line up its longer horizontal axis (ADR 0069).
    pub keep_orientation: bool,
    /// Runs of [`Self::triangles`] that turn with the angle bank, such as a rotor.
    pub joints: Vec<MeshJoint>,
    /// Triangles that also shade smoothly across their corners, as a lofted body does.
    pub smooth: Vec<SmoothTriangle>,
    /// Each triangle's corners in their own sRGB colour, in [`Self::triangles`]' order and corner
    /// order, for the modern look ([`SodVertex::true_colour`]); empty for none.
    pub corner_colours: Vec<[[u8; 3]; 3]>,
    /// Each triangle's corner normals in the mesh's space, in [`Self::triangles`]' order and
    /// corner order, that the modern look lights a corner colour by; empty to light by the facet.
    pub corner_normals: Vec<[[f32; 3]; 3]>,
    /// Always-lit lamps, each a point in the mesh's space and the palette index it glows in
    /// (usually one of [`LAMP_ENTRIES`]); each draws as an `OP_DOT` does.
    #[cfg_attr(feature = "serde", serde(default))]
    pub lamps: Vec<([f32; 3], u8)>,
    /// Whether this mesh is built in exact box metres around the local floor centre `[0, 0, 0]`,
    /// so placement turns it by `yaw_quarters` around `(0, 0)` and translates to the box's floor
    /// centre without stretching extents or auto-rotating by longest axis. An odd `yaw_quarters`
    /// swaps its local `x` and `z` extents.
    #[cfg_attr(feature = "serde", serde(default))]
    pub exact_bounds: bool,
    /// The materials [`Self::material_of`] names.
    #[cfg_attr(feature = "serde", serde(default))]
    pub materials: MaterialTable,
    /// Each triangle's slot in [`Self::materials`], in [`Self::triangles`]' order; a triangle past
    /// its end has none.
    #[cfg_attr(feature = "serde", serde(default))]
    pub material_of: Vec<u8>,
    /// How many triangles at the end of [`Self::triangles`] are decals: flat markings, each lying
    /// on a triangle before them, drawn in the ordered decal pass (`[I5]`). A joint may not hold
    /// both decals and the triangles before them.
    #[cfg_attr(feature = "serde", serde(default))]
    pub decals: usize,
    /// The triangles before the decals that a decal lies on, as indices into
    /// [`Self::triangles`], in ascending order; the classic look keeps a decal on these alone.
    #[cfg_attr(feature = "serde", serde(default))]
    pub under_decals: Vec<usize>,
}

/// A [`OpenModelMesh`] triangle drawn as a Gouraud polygon too, its corners lit by their own
/// normals on a palette ramp (`[I3]`).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SmoothTriangle {
    /// The triangle, as an index into [`OpenModelMesh::triangles`].
    pub triangle: usize,
    /// Each corner's unit normal in the mesh's space, in the triangle's corner order.
    pub normals: [[f32; 3]; 3],
    /// The palette indices the ramp runs from, edge-on to the light, to facing it.
    pub ramp: [u8; 2],
}

/// A run of a [`OpenModelMesh`]'s triangles that turns about a pivot by an angle-bank word, as a
/// game shape's `ROT*` turns a joint ([`JointTurn`]).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MeshJoint {
    /// The joint's triangles, as a range of [`OpenModelMesh::triangles`].
    pub triangles: core::ops::Range<usize>,
    /// The point it turns about, in the mesh's space.
    pub pivot: [f32; 3],
    /// The unit axis it turns about in the mesh's space, which must be `±x`, `±y` or `±z`;
    /// right-handed as [`JointTurn::axis`] is.
    pub axis: [f32; 3],
    /// The bank operand whose word turns it.
    pub operand: u16,
}

/// The shape drawing `p` in its colour, else its class colour: its sprite, plane model, flat quad or
/// box; a sprite-only stock shape (an explosion or smoke column) draws its sprite table instead.
#[must_use]
pub fn open_model_shape(p: &PropOpenModel) -> SodModelIr {
    if let Some(ir) = super::open_model_sprites::open_model_sprite_shape(p.id) {
        return ir;
    }
    let colour = p.colour.unwrap_or_else(|| class_colour(p.class));
    let mut ir = SodModelIr::new(format!("OPEN_MODEL_{:04X}", p.id));
    ir.hide_inside = p.hide_inside;
    let mut turns = Vec::new();
    let mut decals = None;
    if let Some(mesh) = &p.mesh {
        let built = push_fitted_mesh(&mut ir, p, mesh, 0);
        turns = built.turns;
        decals = Some(built.decals);
    } else if p.sprite {
        let centre = [
            p.min[0].midpoint(p.max[0]),
            p.min[1].midpoint(p.max[1]),
            p.min[2].midpoint(p.max[2]),
        ];
        let extent = [
            p.max[0] - p.min[0],
            p.max[1] - p.min[1],
            p.max[2] - p.min[2],
        ];
        let radius = extent[0].max(extent[1]).max(extent[2]) * 0.5;
        push_icosahedron(&mut ir, centre, radius, colour);
    } else if let Some(spec) = &p.plane {
        let built = super::open_model_plane::push_plane(&mut ir, p, spec);
        turns = built.turns;
        decals = Some(built.decals);
    } else if p.flat {
        push_flat_top(&mut ir, p, colour);
    } else {
        let open = p.pass_through.then(|| {
            if p.max[0] - p.min[0] >= p.max[2] - p.min[2] {
                Axis::X
            } else {
                Axis::Z
            }
        });
        let b = OpenModelBox {
            min: p.min,
            max: p.max,
            open,
            wall: 0.0,
            colour,
        };
        push_box_shape(&mut ir, &b, 0);
    }
    let vertex_count = arena_index(ir.vertices.len());
    let index_count = arena_index(ir.indices.len());
    let (decal_vertex, decal_index) = decals.unwrap_or((vertex_count, index_count));
    ir.allocate_node(
        "OPEN_MODEL",
        None,
        IDENTITY_MATRIX,
        VisibilityCondition::Always,
        NodeKind::Mesh {
            vertex_offset: 0,
            vertex_count: decal_vertex,
            index_offset: 0,
            index_count: decal_index,
            is_decal: false,
        },
    );
    if decal_index < index_count {
        // A plane's markings (#1962) or a mesh's decals, drawn after the rest in the ordered
        // decal pass (`[I5]`).
        ir.allocate_node(
            "OPEN_MODEL_DECAL",
            None,
            IDENTITY_MATRIX,
            VisibilityCondition::Always,
            NodeKind::Mesh {
                vertex_offset: decal_vertex,
                vertex_count: vertex_count.saturating_sub(decal_vertex),
                index_offset: decal_index,
                index_count: index_count.saturating_sub(decal_index),
                is_decal: true,
            },
        );
    }
    if let (Some(dress), Some(frame)) = (&p.dressing, &p.mesh) {
        push_dressing(&mut ir, p, dress, frame);
    }
    if let (Some(scatter), Some(_)) = (&p.scatter, &p.mesh) {
        push_scatter(
            &mut ir,
            p.id,
            scatter,
            0..usize::try_from(decal_vertex).unwrap_or(0),
        );
    }
    for turn in turns {
        ir.allocate_node(
            "OPEN_MODEL_PART",
            None,
            IDENTITY_MATRIX,
            VisibilityCondition::Always,
            NodeKind::ArticulatedJoint {
                joint_tag: format!("BANK_{:02X}", turn.operand),
                rest_matrix: IDENTITY_MATRIX,
                turn: Some(turn),
            },
        );
    }
    ir
}

/// Triangles whose outward normal's `y` is under this are too upright (a wall) to carry a scatter.
const SCATTER_MIN_NORMAL_Y: f32 = 0.2;
/// Triangles whose outward normal's `y` is at or above this are too flat to carry one.
const SCATTER_MAX_NORMAL_Y: f32 = 0.7;
/// The top share of the frame's height kept clear of a scatter, where a crest or summit road runs.
const SCATTER_CLEAR_TOP: f32 = 0.1;
/// How far a scattered model sinks into the flank, as a share of its own height.
const SCATTER_SINK: f32 = 0.2;

/// A seeded generator, so a prop scatters the same way on every render.
struct ScatterRng(u32);

impl ScatterRng {
    /// The next value in `0.0..1.0`.
    #[expect(
        clippy::cast_precision_loss,
        reason = "the top 24 bits of a u32 fit an f32 exactly"
    )]
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16_777_216.0
    }
}

/// Appends `scatter`'s models as a [`VisibilityCondition::ModernLook`] node over the flank
/// triangles among `frame`, the vertices already pushed for the prop's mesh: those whose normal's
/// `y` lies in [`SCATTER_MIN_NORMAL_Y`]..[`SCATTER_MAX_NORMAL_Y`] (a slope facing up, not a wall
/// or a flat top) and that are not among [`Scatter::avoid`]'s colours. A try is skipped when its point lies in the top
/// [`SCATTER_CLEAR_TOP`] of the mesh or within one instance's size of an avoided triangle. Each
/// model stands upright, turned at random, sunk [`SCATTER_SINK`] into the face and never below
/// its foot; the tries, picks and places follow `id`.
#[expect(
    clippy::arithmetic_side_effects,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "arena indices are u32 offsets far below u32::MAX; a pick index is a share of a short list"
)]
fn push_scatter(ir: &mut SodModelIr, id: u16, scatter: &Scatter, frame: core::ops::Range<usize>) {
    let triangles: Vec<([[f32; 3]; 3], u8, f32)> = ir
        .vertices
        .get(frame)
        .unwrap_or_default()
        .as_chunks::<3>()
        .0
        .iter()
        .map(|t| {
            (
                t.each_ref().map(|v| v.position),
                t.first().map_or(0, |v| v.palette_index),
                t.first().map_or(0.0, |v| v.normal[1]),
            )
        })
        .collect();
    let corners: Vec<[[f32; 3]; 3]> = triangles.iter().map(|(t, ..)| *t).collect();
    let (lo, hi) = bounds(corners.iter().flatten().copied());
    let kept_clear: Vec<([f32; 3], [f32; 3])> = triangles
        .iter()
        .filter(|(_, c, _)| scatter.avoid.contains(c))
        .map(|(t, ..)| bounds(t.iter().copied()))
        .collect();
    let [_, foot, _] = lo;
    let [_, roof, _] = hi;
    let height = roof - foot;
    let flank: Vec<([[f32; 3]; 3], f32)> = triangles
        .iter()
        .filter(|(_, c, _)| !scatter.avoid.contains(c))
        .filter_map(|&(t, _, ny)| {
            let [a, b, c] = t;
            let area = triangle_area(a, b, c);
            ((SCATTER_MIN_NORMAL_Y..SCATTER_MAX_NORMAL_Y).contains(&ny) && area > 1e-3)
                .then_some((t, area))
        })
        .collect();
    let total: f32 = flank.iter().map(|(_, a)| a).sum();
    if flank.is_empty() || scatter.models.is_empty() || height <= 0.0 || total <= 0.0 {
        return;
    }
    let mut rng = ScatterRng(u32::from(id).wrapping_mul(2_654_435_761) | 1);
    let vertex_offset = arena_index(ir.vertices.len());
    let index_offset = arena_index(ir.indices.len());
    for _ in 0..scatter.count {
        let mut want = rng.next() * total;
        let [pa, pb, pc] = flank
            .iter()
            .find(|(_, a)| {
                want -= a;
                want <= 0.0
            })
            .or_else(|| flank.first())
            .map_or([[0.0; 3]; 3], |(t, _)| *t);
        let (mut r1, mut r2) = (rng.next(), rng.next());
        if r1 + r2 > 1.0 {
            (r1, r2) = (1.0 - r1, 1.0 - r2);
        }
        let at = [0, 1, 2].map(|i| {
            let along = |q: [f32; 3]| q.get(i).copied().unwrap_or(0.0);
            (along(pc) - along(pa)).mul_add(r2, (along(pb) - along(pa)).mul_add(r1, along(pa)))
        });
        let model_pick = rng.next();
        let size = rng.next();
        let turn = rng.next() * core::f32::consts::TAU;
        let [ax, ay, az] = at;
        if ay > roof - SCATTER_CLEAR_TOP * height {
            continue;
        }
        let reach = size.mul_add(scatter.size[1] - scatter.size[0], scatter.size[0]) * height;
        let near_road = kept_clear.iter().any(|(klo, khi)| {
            [ax, ay, az]
                .iter()
                .zip(klo.iter().zip(khi.iter()))
                .all(|(q, (l, h))| *q >= l - reach && *q <= h + reach)
        });
        if near_road {
            continue;
        }
        let Some(model) = scatter
            .models
            .get((model_pick * scatter.models.len() as f32) as usize)
        else {
            continue;
        };
        let (mlo, mhi) = bounds(model.triangles.iter().flat_map(|(t, _)| t.iter().copied()));
        let longest = [0, 1, 2]
            .map(|i| mhi.get(i).copied().unwrap_or(0.0) - mlo.get(i).copied().unwrap_or(0.0))
            .into_iter()
            .fold(1e-6, f32::max);
        let [mx0, my0, mz0] = mlo;
        let [mx1, my1, mz1] = mhi;
        let scale =
            (size.mul_add(scatter.size[1] - scatter.size[0], scatter.size[0])) * height / longest;
        let (sin, cos) = turn.sin_cos();
        let place = |[qx, qy, qz]: [f32; 3]| {
            let x = (qx - mx0.midpoint(mx1)) * scale;
            let z = (qz - mz0.midpoint(mz1)) * scale;
            [
                x.mul_add(cos, z * sin) + ax,
                (ay + (qy - my0 - SCATTER_SINK * (my1 - my0)) * scale).max(foot),
                (-x).mul_add(sin, z * cos) + az,
            ]
        };
        let slots = ir.materials.absorb(&model.materials);
        for (index, (t, colour)) in model.triangles.iter().enumerate() {
            let [a, c, b] = t.map(place);
            let normal = triangle_normal(a, c, b);
            let start = ir.vertices.len();
            for position in [a, b, c] {
                push_vertex(ir, position, normal, *colour, 0, 0);
            }
            if let (Some(&[r0, r1, r2]), Some(pushed)) = (
                model.corner_colours.get(index),
                ir.vertices.get_mut(start..),
            ) && !is_night_face(*colour)
            {
                for (v, [r, g, b]) in pushed.iter_mut().zip([r0, r2, r1]) {
                    v.true_colour = [r, g, b, 255];
                }
            }
            for v in ir.vertices.get_mut(start..).into_iter().flatten() {
                v.set_surface(slots.slot(model.material_slot(index)));
            }
            let first = arena_index(start);
            ir.indices.extend([first, first + 1, first + 2]);
        }
        for &(at, index) in &model.lamps {
            push_lamp(ir, place(at), index, 0);
        }
    }
    let vertex_count = arena_index(ir.vertices.len()) - vertex_offset;
    if vertex_count == 0 {
        return;
    }
    ir.allocate_node(
        "OPEN_MODEL_SCATTER",
        None,
        IDENTITY_MATRIX,
        VisibilityCondition::ModernLook,
        NodeKind::Mesh {
            vertex_offset,
            vertex_count,
            index_offset,
            index_count: arena_index(ir.indices.len()) - index_offset,
            is_decal: false,
        },
    );
}

/// The area of the triangle `a`, `b`, `c`.
fn triangle_area(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> f32 {
    let [ux, uy, uz] = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let [vx, vy, vz] = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let (cx, cy, cz) = (uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx);
    0.5 * (cx * cx + cy * cy + cz * cz).sqrt()
}

/// The share of the open face's width, along the frame's `z`, a dressing spans, centred.
const DRESS_WIDTH: f32 = 0.8;
/// How far a dressing stands out of the open face, along the frame's `-x`, as a share of the
/// frame's `x` extent.
const DRESS_DEPTH: f32 = 0.25;

/// Appends `dress` as a [`VisibilityCondition::ModernLook`] node on the open face of `frame`,
/// `p`'s mesh: the face at the frame's least `x`, or with a `yaw` of two quarters the face
/// opposite it.
///
/// The dressing's front (its greatest `z`, a glTF model's facing) turns to face `-x`, its width
/// (`x`) spans [`DRESS_WIDTH`] of the face's `z` and its height the face's whole `y`, and it
/// stands [`DRESS_DEPTH`] out of the face, so a hole through it frames the bore and does not
/// stretch through the box.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "arena indices are u32 offsets into one model's vertex and index lists, far below u32::MAX"
)]
fn push_dressing(
    ir: &mut SodModelIr,
    p: &PropOpenModel,
    dress: &OpenModelMesh,
    frame: &OpenModelMesh,
) {
    let (flo, fhi) = bounds(frame.triangles.iter().flat_map(|(t, _)| t.iter().copied()));
    let (dlo, dhi) = bounds(dress.triangles.iter().flat_map(|(t, _)| t.iter().copied()));
    let unit = |q: [f32; 3], i: usize| {
        let (lo, hi) = (
            dlo.get(i).copied().unwrap_or(0.0),
            dhi.get(i).copied().unwrap_or(1.0),
        );
        (q.get(i).copied().unwrap_or(0.0) - lo) / (hi - lo).max(1e-6)
    };
    let span = [fhi[0] - flo[0], fhi[1] - flo[1], fhi[2] - flo[2]];
    // Two quarter turns put it on the opposite face, the greatest `x`, turned about the
    // frame's centre.
    let flip = dress.yaw_quarters % 4 == 2;
    let face = |q: [f32; 3]| {
        let [u, v, w] = [unit(q, 0), unit(q, 1), unit(q, 2)];
        let [x, y, z] = [
            (-w * DRESS_DEPTH).mul_add(span[0], flo[0]),
            v.mul_add(span[1], flo[1]),
            u.mul_add(DRESS_WIDTH, (1.0 - DRESS_WIDTH) * 0.5)
                .mul_add(span[2], flo[2]),
        ];
        if flip {
            [flo[0] + fhi[0] - x, y, flo[2] + fhi[2] - z]
        } else {
            [x, y, z]
        }
    };
    // The map scales `x` into the frame's `z`, `y` into its `y` and `z` into its `-x`, so a
    // normal takes the inverse of each scale before the swap; `push_framed_mesh` then applies
    // the frame's stretch and normalises.
    let extent = |i: usize| {
        (dhi.get(i).copied().unwrap_or(1.0) - dlo.get(i).copied().unwrap_or(0.0)).max(1e-6)
    };
    let scale = [
        DRESS_WIDTH * span[2] / extent(0),
        span[1] / extent(1),
        DRESS_DEPTH * span[0] / extent(2),
    ];
    let face_normal = |[x, y, z]: [f32; 3]| {
        let [x, y, z] = [x / scale[0], y / scale[1], z / scale[2]];
        if flip { [z, y, -x] } else { [-z, y, x] }
    };
    let placed = OpenModelMesh {
        triangles: dress
            .triangles
            .iter()
            .map(|(t, colour)| (t.map(face), *colour))
            .collect(),
        corner_colours: dress.corner_colours.clone(),
        corner_normals: dress
            .corner_normals
            .iter()
            .map(|n| n.map(face_normal))
            .collect(),
        lamps: dress.lamps.iter().map(|&(at, c)| (face(at), c)).collect(),
        materials: dress.materials.clone(),
        material_of: dress.material_of.clone(),
        ..OpenModelMesh::default()
    };
    debug_assert_eq!(dress.decals, 0, "the loader refuses dressing with decals");
    let vertex_offset = arena_index(ir.vertices.len());
    let index_offset = arena_index(ir.indices.len());
    push_framed_mesh(ir, p, &placed, frame, 0);
    ir.allocate_node(
        "OPEN_MODEL_DRESSING",
        None,
        IDENTITY_MATRIX,
        VisibilityCondition::ModernLook,
        NodeKind::Mesh {
            vertex_offset,
            vertex_count: arena_index(ir.vertices.len()) - vertex_offset,
            index_offset,
            index_count: arena_index(ir.indices.len()) - index_offset,
            is_decal: false,
        },
    );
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

/// Appends one quad with an explicit normal, wound as given.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "arena indices are u32 offsets into one model's vertex and index lists, far below u32::MAX"
)]
pub(super) fn push_quad(
    ir: &mut SodModelIr,
    corners: [[f32; 3]; 4],
    normal: [f32; 3],
    colour: u8,
    flags: u8,
    scenery_class: u8,
) {
    let start = arena_index(ir.vertices.len());
    for position in corners {
        push_vertex(ir, position, normal, colour, flags, scenery_class);
    }
    ir.indices
        .extend_from_slice(&[start, start + 1, start + 2, start, start + 2, start + 3]);
}

/// Appends one triangle with an explicit normal, wound as given.
pub(super) fn push_triangle(
    ir: &mut SodModelIr,
    corners: [[f32; 3]; 3],
    normal: [f32; 3],
    colour: u8,
    flags: u8,
    scenery_class: u8,
) {
    let start = arena_index(ir.vertices.len());
    for position in corners {
        push_vertex(ir, position, normal, colour, flags, scenery_class);
    }
    ir.indices.extend(start..start.saturating_add(3));
}

/// Appends one vertex with the fields an open model leaves zero.
fn push_vertex(
    ir: &mut SodModelIr,
    position: [f32; 3],
    normal: [f32; 3],
    colour: u8,
    flags: u8,
    scenery_class: u8,
) {
    ir.vertices.push(SodVertex {
        position,
        normal,
        palette_index: colour,
        flags,
        scenery_class,
        decal_tie: 0,
        list_rank: 0,
        floor_bias: 0.0,
        true_colour: [0; 4],
        smooth_normal: [0; 4],
    });
}

/// Appends a lamp at `position` in `index` as the quad an `OP_DOT` tessellates to, its corners in
/// `scenery_class`.
fn push_lamp(ir: &mut SodModelIr, position: [f32; 3], index: u8, scenery_class: u8) {
    let start = ir.vertices.len();
    crate::sod::push_dot(ir, position, index);
    for v in ir.vertices.get_mut(start..).into_iter().flatten() {
        v.scenery_class = scenery_class;
    }
}

/// Largest gap above `y = 0` that [`grounded_open_shape`] brings a wheeled actor down to close.
const MAX_GROUND_GAP: f32 = 0.6;
/// Most stretches [`grounded_open_shape`] makes to ground one model.
const GROUNDING_ROUNDS: usize = 4;
/// A grounded model's floor is this close to `y = 0`, in `[I1]` metres.
const GROUNDING_TOLERANCE: f32 = 0.005;

/// `prop`'s model for an actor posed by `poses`; a car, train or plane whose lowest point over
/// `poses` stays up to `0.6 m` above `y = 0` is brought down to touch the flat
/// open-model ground.
///
/// A car or train box's floor is stretched down; a plane's whole box is lowered, since stretching
/// a pitched plane would grow it well past the game's.
#[must_use]
pub fn grounded_open_shape(prop: &PropOpenModel, poses: &[[f32; 16]]) -> SodModelIr {
    let wheeled = matches!(
        prop.class,
        PropClass::Car | PropClass::Train | PropClass::Plane
    );
    let mut shape = open_model_shape(prop);
    if wheeled && (prop.mesh.is_some() || prop.plane.is_some()) {
        let gap = lowest_point(&shape, poses);
        if gap > 0.0 && gap <= MAX_GROUND_GAP {
            // Moving the box moves the turned floor by less than the gap, so a few rounds
            // close what one leaves.
            let mut grounded = prop.clone();
            let mut gap = gap;
            for _ in 0..GROUNDING_ROUNDS {
                grounded.min[1] -= gap;
                if prop.class == PropClass::Plane {
                    grounded.max[1] -= gap;
                }
                shape = open_model_shape(&grounded);
                gap = lowest_point(&shape, poses);
                if gap.abs() < GROUNDING_TOLERANCE {
                    break;
                }
            }
        }
    }
    shape
}

/// The lowest world `y` of `shape`'s vertices over `poses` (actor world matrices, column-major);
/// infinite with no pose or vertex.
fn lowest_point(shape: &SodModelIr, poses: &[[f32; 16]]) -> f32 {
    // Only a matrix's second row reaches `y`, and an actor standing still repeats its own.
    let mut rows: Vec<[u32; 4]> = poses
        .iter()
        .map(|m| [m[1], m[5], m[9], m[13]].map(f32::to_bits))
        .collect();
    rows.sort_unstable();
    rows.dedup();
    rows.iter()
        .flat_map(|row| {
            let [a, b, c, d] = row.map(f32::from_bits);
            shape.vertices.iter().map(move |v| {
                let [x, y, z] = v.position;
                a * x + b * y + c * z + d
            })
        })
        .fold(f32::INFINITY, f32::min)
}

/// Stand-in shapes backed by the open-model tables, hills and sprite extents.
#[derive(Clone, Debug, Default)]
pub struct OpenModelStandIns {
    /// Models for missing actor shapes; `None` leaves them undrawn, `Some(&[])` still draws
    /// a 1 m wireframe box for each missing actor shape.
    pub actors: Option<Vec<PropOpenModel>>,
    /// Models for missing placed scenery shapes when no shape source is given.
    pub scenery: Vec<PropOpenModel>,
    /// Open models of `OP_TAP` hills, drawn from `anchors` at each placement.
    pub hills: Vec<OpenHill>,
}

impl ShapeStandIns for OpenModelStandIns {
    fn actor(&self, id: u16, poses: &[[f32; 16]]) -> Option<SodModelIr> {
        let props = self.actors.as_deref()?;
        let fallback = PropOpenModel {
            id,
            min: [-0.5, 0.0, -0.5],
            max: [0.5, 1.0, 0.5],
            class: PropClass::Other,
            solid: false,
            pass_through: false,
            hide_inside: None,
            flat: false,
            sprite: false,
            plane: None,
            mesh: generator_mesh("wireframe"),
            colour: None,
            dressing: None,
            scatter: None,
        };
        let prop = props.iter().find(|p| p.id == id).unwrap_or(&fallback);
        Some(grounded_open_shape(prop, poses))
    }

    fn placed(&self, id: u16, anchors: &[AnchorPoint]) -> Option<SodModelIr> {
        if let Some(prop) = self.scenery.iter().find(|p| p.id == id) {
            return Some(open_model_shape(prop));
        }
        // A hill is placed only if it has a shared model; the world draws each placement
        // from the anchors instead (`OpenHill`).
        self.hills
            .iter()
            .find(|h| h.id == id)
            .and_then(|hill| hill.placed(anchors, [0.0; 3]))
            .map(|prop| open_model_shape(&prop))
    }

    fn hill(&self, id: u16, anchors: &[AnchorPoint], position: [f32; 3]) -> Option<HillModel> {
        self.hills.iter().find(|h| h.id == id).map(|hill| {
            hill.placed(anchors, position)
                .map_or(HillModel::Dropped, |prop| {
                    HillModel::Model(Box::new(open_model_shape(&prop)))
                })
        })
    }

    fn sprite_extent(&self, id: u16) -> Option<i32> {
        open_model_sprite_extent(id)
    }

    fn retained_bytes(&self) -> usize {
        self.hills
            .iter()
            .map(|hill| size_of_val(hill).saturating_add(size_of_val(&*hill.anchors)))
            .fold(0, usize::saturating_add)
    }
}

/// Turns `[x, y, z]` a quarter about `+y`, `+x` toward `-z`.
const fn quarter_turn([x, y, z]: [f32; 3]) -> [f32; 3] {
    [z, y, -x]
}

/// Bounds `(min, max)` of `points`.
fn bounds(points: impl Iterator<Item = [f32; 3]>) -> ([f32; 3], [f32; 3]) {
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for q in points {
        for ((l, h), v) in lo.iter_mut().zip(hi.iter_mut()).zip(q) {
            *l = l.min(v);
            *h = h.max(v);
        }
    }
    (lo, hi)
}

/// Appends `mesh` turned so its longer horizontal axis runs along the box's unless it keeps its
/// orientation (then `yaw_quarters` more) and stretched on each axis to fill `p`'s box, so it keeps the measured
/// footprint. A glTF triangle's counter-clockwise front is reversed into the open-model shapes'
/// clockwise one, and its normal points out of that front.
fn push_fitted_mesh(
    ir: &mut SodModelIr,
    p: &PropOpenModel,
    mesh: &OpenModelMesh,
    scenery_class: u8,
) -> Built {
    push_framed_mesh(ir, p, mesh, mesh, scenery_class)
}

/// Whether `frame`'s triangles before its decals are flat in `y` (a ground tile): a fit has no
/// height to stretch them by, so lamps and decals keep their height in metres above the box's
/// floor.
fn flat_in_y(frame: &OpenModelMesh) -> bool {
    let base = frame.triangles.len().saturating_sub(frame.decals);
    let ys = || {
        frame
            .triangles
            .iter()
            .take(base)
            .flat_map(|(t, _)| t.iter().map(|v| v[1]))
    };
    ys().fold(f32::NEG_INFINITY, f32::max) - ys().fold(f32::INFINITY, f32::min) <= 1e-6
}

/// How `frame` fits a box from `min` to `max`: the quarter turns applied, the offset `lo` such
/// that `(q - lo)` is the turned point relative to the box's floor corner, and the stretch on each
/// axis that fills the box. An `exact_bounds` frame keeps scale one and turns by `yaw_quarters`
/// alone about its local floor centre `[0, 0, 0]`, translating that centre to the box's floor
/// centre; an odd yaw swaps its horizontal extents in the box.
fn box_fit(frame: &OpenModelMesh, min: [f32; 3], max: [f32; 3]) -> (u8, [f32; 3], [f32; 3]) {
    if frame.exact_bounds {
        let turns = frame.yaw_quarters % 4;
        let centre = [min[0].midpoint(max[0]), min[1], min[2].midpoint(max[2])];
        let lo = [min[0] - centre[0], min[1] - centre[1], min[2] - centre[2]];
        return (turns, lo, [1.0; 3]);
    }
    let frame_corners = || frame.triangles.iter().flat_map(|(t, _)| t.iter().copied());
    let (lo, hi) = bounds(frame_corners());
    let mesh_long_x = hi[0] - lo[0] >= hi[2] - lo[2];
    let box_long_x = max[0] - min[0] >= max[2] - min[2];
    let auto_turn = !frame.keep_orientation && mesh_long_x != box_long_x;
    let turns = frame.yaw_quarters.wrapping_add(u8::from(auto_turn)) % 4;
    let turn = |mut q: [f32; 3]| {
        for _ in 0..turns {
            q = quarter_turn(q);
        }
        q
    };
    let (lo, hi) = bounds(frame_corners().map(turn));
    let scale = [0, 1, 2].map(|i| {
        let along = |v: [f32; 3]| v.get(i).copied().unwrap_or(0.0);
        (along(max) - along(min)) / (along(hi) - along(lo)).max(1e-6)
    });
    (turns, lo, scale)
}

/// `n` turned `turns` quarter turns about `+y` and stretched by the inverse of `scale`. A zero
/// `scale[1]` (a collapsed axis) leaves `y` unscaled so the result stays finite; a positive
/// scale, including on a flat prop, divides every axis.
fn scale_normal(n: [f32; 3], turns: u8, scale: [f32; 3]) -> [f32; 3] {
    let mut n = n;
    for _ in 0..turns % 4 {
        n = quarter_turn(n);
    }
    let [x, y, z] = n;
    let [sx, sy, sz] = scale;
    let y = if sy == 0.0 { y } else { y / sy };
    [x / sx, y, z / sz]
}

/// `n` scaled by [`scale_normal`] and normalised with the fused-multiply-add length that
/// [`OpenModelMesh::fitted`] has always used, so fitted compound and split outputs keep their
/// rounding.
fn fitted_normal(n: [f32; 3], turns: u8, scale: [f32; 3]) -> [f32; 3] {
    let n = scale_normal(n, turns, scale);
    let [x, y, z] = n;
    let length = z.mul_add(z, x.mul_add(x, y * y)).sqrt().max(1e-12);
    n.map(|v| v / length)
}

/// `n` scaled by [`scale_normal`] and normalised with the separate multiply-add length that
/// direct mesh emission has always used, so existing props keep their exact output.
fn emitted_normal(n: [f32; 3], turns: u8, scale: [f32; 3]) -> [f32; 3] {
    let n = scale_normal(n, turns, scale);
    let [x, y, z] = n;
    let length = (x * x + y * y + z * z).sqrt().max(1e-12);
    n.map(|v| v / length)
}

impl OpenModelMesh {
    /// The slot of triangle `index` in [`Self::materials`], 0 for none.
    #[must_use]
    pub fn material_slot(&self, index: usize) -> u8 {
        self.material_of.get(index).copied().unwrap_or(0)
    }

    /// Gives triangle `index` `material`; returns false, leaving it with none, when
    /// [`Self::materials`] is full.
    pub fn set_material(&mut self, index: usize, material: EmissiveMaterial) -> bool {
        let slot = self.materials.intern(material);
        if self.material_of.len() <= index {
            self.material_of.resize(index.saturating_add(1), 0);
        }
        if let Some(of) = self.material_of.get_mut(index) {
            *of = slot.unwrap_or(0);
        }
        slot.is_some()
    }

    /// The quarter turns [`Self::fitted`] applies to this mesh in the box from `min` to `max`.
    #[must_use]
    pub fn fit_turns(&self, min: [f32; 3], max: [f32; 3]) -> u8 {
        box_fit(self, min, max).0
    }

    /// This mesh placed in the box from `min` to `max` as a prop of that box draws it: turned so
    /// its longer horizontal axis lies along the box's unless it keeps its orientation (plus
    /// `yaw_quarters`), then stretched to fill it. An `exact_bounds` mesh is instead turned by
    /// `yaw_quarters` and translated from its local floor centre to the box's floor centre,
    /// without stretching extents. The result is a static snapshot in the box's world metres
    /// with `yaw_quarters` 0, `exact_bounds` false and no turning `joints`; a prop whose mesh
    /// fills that box draws it unchanged; [`Self::settled`] makes any snapshot that prop's mesh,
    /// unstretched.
    #[must_use]
    pub fn fitted(&self, min: [f32; 3], max: [f32; 3]) -> Self {
        let (turns, lo, scale) = box_fit(self, min, max);
        let flat = flat_in_y(self);
        let turn = |mut q: [f32; 3]| {
            for _ in 0..turns {
                q = quarter_turn(q);
            }
            q
        };
        let place = |q: [f32; 3]| {
            let [tx, ty, tz] = turn(q);
            let ([lx, ly, lz], [sx, sy, sz], [mx, my, mz]) = (lo, scale, min);
            [
                (tx - lx).mul_add(sx, mx),
                (ty - ly).mul_add(sy, my),
                (tz - lz).mul_add(sz, mz),
            ]
        };
        // What a flat mesh stands off its floor keeps its height in metres.
        let kept = |q: [f32; 3]| {
            let [x, y, z] = place(q);
            let y = if flat { q[1] - lo[1] + min[1] } else { y };
            [x, y, z]
        };
        let first_decal = self.triangles.len().saturating_sub(self.decals);
        Self {
            triangles: self
                .triangles
                .iter()
                .enumerate()
                .map(|(i, (t, c))| {
                    let t = if i < first_decal {
                        t.map(place)
                    } else {
                        t.map(kept)
                    };
                    (t, *c)
                })
                .collect(),
            yaw_quarters: 0,
            keep_orientation: false,
            joints: Vec::new(),
            smooth: self
                .smooth
                .iter()
                .map(|s| SmoothTriangle {
                    normals: s.normals.map(|n| fitted_normal(n, turns, scale)),
                    ..*s
                })
                .collect(),
            corner_colours: self.corner_colours.clone(),
            corner_normals: self
                .corner_normals
                .iter()
                .map(|n| n.map(|n| fitted_normal(n, turns, scale)))
                .collect(),
            lamps: self
                .lamps
                .iter()
                .map(|&(at, index)| (kept(at), index))
                .collect(),
            exact_bounds: false,
            materials: self.materials.clone(),
            material_of: self.material_of.clone(),
            decals: self.decals,
            under_decals: self.under_decals.clone(),
        }
    }

    /// This mesh, lying in world metres in the box from `min` to `max` as [`Self::fitted`] leaves
    /// it, as that box's prop mesh: moved so the box's floor centre is its local origin, with
    /// `exact_bounds` set, so the prop draws it where it lies even when it does not fill the box.
    #[must_use]
    pub fn settled(mut self, min: [f32; 3], max: [f32; 3]) -> Self {
        let centre = [min[0].midpoint(max[0]), min[1], min[2].midpoint(max[2])];
        let back = |p: &mut [f32; 3]| {
            for (v, c) in p.iter_mut().zip(centre) {
                *v -= c;
            }
        };
        self.triangles
            .iter_mut()
            .flat_map(|(t, _)| t)
            .for_each(back);
        self.lamps.iter_mut().for_each(|(at, _)| back(at));
        self.exact_bounds = true;
        self
    }
}

/// [`push_fitted_mesh`] for `mesh` placed as `frame` is: `frame`'s bounds and yaw fit it into
/// `p`'s box, so `mesh` may reach past them.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "arena indices are u32 offsets into one model's vertex and index lists, far below u32::MAX"
)]
fn push_framed_mesh(
    ir: &mut SodModelIr,
    p: &PropOpenModel,
    mesh: &OpenModelMesh,
    frame: &OpenModelMesh,
    scenery_class: u8,
) -> Built {
    let base = arena_index(ir.vertices.len());
    let (turns, lo, [sx, sy, sz]) = box_fit(frame, p.min, p.max);
    let flat = flat_in_y(frame);
    let turn = |mut q: [f32; 3]| {
        for _ in 0..turns {
            q = quarter_turn(q);
        }
        q
    };
    let place = |q: [f32; 3]| {
        let [x, y, z] = turn(q);
        [
            (x - lo[0]).mul_add(sx, p.min[0]),
            (y - lo[1]).mul_add(sy, p.min[1]),
            (z - lo[2]).mul_add(sz, p.min[2]),
        ]
    };
    // What a flat frame stands off its floor keeps its height in metres.
    let kept = |q: [f32; 3]| {
        let [x, y, z] = place(q);
        let y = if flat { q[1] - lo[1] + p.min[1] } else { y };
        [x, y, z]
    };
    let slots = ir.materials.absorb(&mesh.materials);
    let mut smooth = mesh.smooth.iter().peekable();
    let first_decal = mesh.triangles.len().saturating_sub(mesh.decals);
    let push_lamps = |ir: &mut SodModelIr| {
        for &(at, index) in &mesh.lamps {
            push_lamp(ir, kept(at), index, scenery_class);
        }
    };
    // Lamps go before the decals, so that they stay in the body's pass.
    let mut decals = None;
    let mut lamp_vertices = 0;
    for (index, (tri, colour)) in mesh.triangles.iter().enumerate() {
        if index == first_decal {
            let before = arena_index(ir.vertices.len());
            push_lamps(ir);
            lamp_vertices = arena_index(ir.vertices.len()) - before;
            decals = Some((
                arena_index(ir.vertices.len()),
                arena_index(ir.indices.len()),
            ));
        }
        let tie = u8::from(index >= first_decal || mesh.under_decals.binary_search(&index).is_ok());
        let [a, c, b] = if index < first_decal {
            tri.map(place)
        } else {
            tri.map(kept)
        };
        let normal = triangle_normal(a, c, b);
        let start = arena_index(ir.vertices.len());
        let slot = usize::from(mesh.material_slot(index));
        let flags = match mesh.materials.slots().nth(slot) {
            Some(material) if material.crisp => VERTEX_FLAG_NO_OUTLINE,
            _ => 0,
        };
        for position in [a, b, c] {
            push_vertex(ir, position, normal, *colour, flags, scenery_class);
        }
        // The corners went in reversed, as `[0, 2, 1]`.
        let pushed = ir.vertices.len().saturating_sub(3)..;
        if let Some(pushed) = ir.vertices.get_mut(pushed) {
            if let Some(&[r0, r1, r2]) = mesh.corner_colours.get(index)
                && !is_night_face(*colour)
            {
                for (v, [r, g, b]) in pushed.iter_mut().zip([r0, r2, r1]) {
                    v.true_colour = [r, g, b, 255];
                }
            }
            if let Some(&[n0, n1, n2]) = mesh.corner_normals.get(index) {
                for (v, n) in pushed.iter_mut().zip([n0, n2, n1]) {
                    let [x, y, z] = emitted_normal(n, turns, [sx, sy, sz]).map(snorm8);
                    v.smooth_normal = [x, y, z, 0];
                }
            }
            for v in pushed {
                v.decal_tie = tie;
                v.set_surface(slots.slot(mesh.material_slot(index)));
            }
        }
        let fan = arena_index(ir.indices.len());
        ir.indices.extend_from_slice(&[start, start + 1, start + 2]);
        let Some(s) = smooth.next_if(|s| s.triangle == index) else {
            continue;
        };
        let [na, nc, nb] = s.normals.map(|n| emitted_normal(n, turns, [sx, sy, sz]));
        let normals = vec![na, nb, nc];
        let paint = Paint {
            base: s.ramp[0],
            dim: 0,
            bright: s.ramp[1].saturating_sub(s.ramp[0]),
        };
        ir.gouraud.push(GouraudPolygon {
            corners: (start..start + 3).collect(),
            values: normals.iter().map(|&n| shade_8_8(n, paint)).collect(),
            normals,
            flat: None,
            indices: fan..fan + 3,
        });
    }
    let decals = decals.unwrap_or_else(|| {
        push_lamps(ir);
        (
            arena_index(ir.vertices.len()),
            arena_index(ir.indices.len()),
        )
    });
    // The stretch is positive on each axis, so an axis-aligned turn axis keeps its direction.
    let turns = mesh
        .joints
        .iter()
        .map(|joint| {
            // The lamps' vertices lie between the base triangles' and the decals'.
            let past_lamps = if joint.triangles.start >= first_decal {
                lamp_vertices
            } else {
                0
            };
            JointTurn {
                operand: joint.operand,
                pivot: place(joint.pivot),
                axis: turn(joint.axis),
                vertex_offset: base + 3 * arena_index(joint.triangles.start) + past_lamps,
                vertex_count: 3 * arena_index(joint.triangles.len()),
            }
        })
        .collect();
    Built { turns, decals }
}

/// The quad on `p`'s bottom face, wound upward.
fn push_flat_top(ir: &mut SodModelIr, p: &PropOpenModel, colour: u8) {
    let [min_x, min_y, min_z] = p.min;
    let [max_x, _, max_z] = p.max;
    push_quad(
        ir,
        [
            [min_x, min_y, min_z],
            [min_x, min_y, max_z],
            [max_x, min_y, max_z],
            [max_x, min_y, min_z],
        ],
        UP,
        colour,
        FLAGS_TWO_SIDED,
        0,
    );
}

/// Appends an icosahedron of `radius` about `centre`, three vertices per face.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "arena indices are u32 offsets into one model's vertex and index lists, far below u32::MAX"
)]
fn push_icosahedron(ir: &mut SodModelIr, centre: [f32; 3], radius: f32, colour: u8) {
    let phi = 1.0f32.midpoint(5.0f32.sqrt());
    let unit = [
        [0.0, 1.0, phi],
        [0.0, 1.0, -phi],
        [0.0, -1.0, phi],
        [0.0, -1.0, -phi],
        [1.0, phi, 0.0],
        [1.0, -phi, 0.0],
        [-1.0, phi, 0.0],
        [-1.0, -phi, 0.0],
        [phi, 0.0, 1.0],
        [phi, 0.0, -1.0],
        [-phi, 0.0, 1.0],
        [-phi, 0.0, -1.0],
    ];
    let scale = radius / (1.0 + phi * phi).sqrt();
    for face in ICOSAHEDRON_FACES {
        let (Some(&va), Some(&vb), Some(&vc)) =
            (unit.get(face[0]), unit.get(face[1]), unit.get(face[2]))
        else {
            continue;
        };
        let place = |v: [f32; 3]| {
            [
                centre[0] + v[0] * scale,
                centre[1] + v[1] * scale,
                centre[2] + v[2] * scale,
            ]
        };
        let a = place(va);
        let mut b = place(vb);
        let mut c = place(vc);
        let mut normal = triangle_normal(a, b, c);
        let centroid = [
            (a[0] + b[0] + c[0]) / 3.0,
            (a[1] + b[1] + c[1]) / 3.0,
            (a[2] + b[2] + c[2]) / 3.0,
        ];
        let outward = normal[0] * (centroid[0] - centre[0])
            + normal[1] * (centroid[1] - centre[1])
            + normal[2] * (centroid[2] - centre[2]);
        if outward < 0.0 {
            std::mem::swap(&mut b, &mut c);
            normal = [-normal[0], -normal[1], -normal[2]];
        }
        let start = arena_index(ir.vertices.len());
        for position in [a, b, c] {
            push_vertex(ir, position, normal, colour, FLAGS_TWO_SIDED, 0);
        }
        ir.indices.extend_from_slice(&[start, start + 1, start + 2]);
    }
}

/// The outward unit normal of the first three corners of `face`.
pub(super) fn face_normal(face: [[f32; 3]; 4]) -> [f32; 3] {
    triangle_normal(face[0], face[1], face[2])
}

/// The unit normal of triangle `a`-`b`-`c`, or `UP` when it has no area.
fn triangle_normal(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if len > 0.0 {
        [n[0] / len, n[1] / len, n[2] / len]
    } else {
        UP
    }
}

/// What [`crease_normals`] knows of one triangle.
struct TriInfo {
    /// Each corner's weld id.
    ids: [usize; 3],
    /// The face's unit normal; `None` for a face with no area.
    facing: Option<[f32; 3]>,
    /// The angle at each corner; `None` where an edge there has no length.
    angles: [Option<f32>; 3],
}

/// Each triangle's corner normals in `mesh`'s space, for [`OpenModelMesh::corner_normals`]: the
/// angle-weighted mean of the faces meeting at that corner's position that lie within `crease_deg`
/// of this triangle's face, so an edge sharper than the crease stays hard. A triangle in
/// [`OpenModelMesh::smooth`] keeps its authored normals; one in a turning [`MeshJoint`] gets zero
/// normals, which light by the facet, as its corner normals would not turn with it.
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    clippy::as_conversions,
    reason = "positions are a unit-box mesh's, far inside i64 once scaled by 1e4"
)]
pub(super) fn crease_normals(mesh: &OpenModelMesh, crease_deg: f32) -> Vec<[[f32; 3]; 3]> {
    let unit = |n: [f32; 3]| {
        let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        (len > 0.0).then(|| n.map(|v| v / len))
    };
    let count = mesh.triangles.len();
    let mut turning = vec![false; count];
    for joint in &mesh.joints {
        let end = joint.triangles.end.min(count);
        for t in turning
            .get_mut(joint.triangles.start..end)
            .into_iter()
            .flatten()
        {
            *t = true;
        }
    }
    let mut smooth: Vec<Option<[[f32; 3]; 3]>> = vec![None; count];
    for s in &mesh.smooth {
        if let Some(slot @ None) = smooth.get_mut(s.triangle) {
            *slot = Some(s.normals);
        }
    }
    // Corners weld by position rounded to 0.1 mm: each corner's weld id, and each weld's
    // triangles once each, in index order, which fixes the order the sums below add in.
    let mut welds: HashMap<[i64; 3], usize> = HashMap::with_capacity(count.saturating_mul(3));
    let mut at: Vec<Vec<usize>> = Vec::new();
    let mut infos: Vec<TriInfo> = Vec::with_capacity(count);
    for (index, (t, _)) in mesh.triangles.iter().enumerate() {
        let corner_ids = t.map(|q| {
            let next = at.len();
            let id = *welds
                .entry(q.map(|v| (v * 1e4).round() as i64))
                .or_insert(next);
            if id == next {
                at.push(Vec::new());
            }
            if let Some(list) = at.get_mut(id)
                && list.last() != Some(&index)
            {
                list.push(index);
            }
            id
        });
        let [a, b, c] = *t;
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let facing = unit([
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ]);
        // Each corner's angle, so a face split into triangles counts the same at each of its
        // corners.
        let angles = [0, 1, 2].map(|k| {
            let [p, a, b] = match k {
                0 => [t[0], t[1], t[2]],
                1 => [t[1], t[2], t[0]],
                _ => [t[2], t[0], t[1]],
            };
            let u = unit([a[0] - p[0], a[1] - p[1], a[2] - p[2]])?;
            let v = unit([b[0] - p[0], b[1] - p[1], b[2] - p[2]])?;
            Some(
                (u[0] * v[0] + u[1] * v[1] + u[2] * v[2])
                    .clamp(-1.0, 1.0)
                    .acos(),
            )
        });
        infos.push(TriInfo {
            ids: corner_ids,
            facing,
            angles,
        });
    }
    let cos_crease = crease_deg.to_radians().cos();
    (0..count)
        .map(|index| {
            if let Some(Some(normals)) = smooth.get(index) {
                return *normals;
            }
            let Some(info) = infos.get(index) else {
                return [[0.0; 3]; 3];
            };
            let turns = turning.get(index).copied().unwrap_or(false);
            let Some(own) = info.facing.filter(|_| !turns) else {
                return [[0.0; 3]; 3];
            };
            info.ids.map(|weld| {
                let mut sum = [0.0f32; 3];
                for &other in at.get(weld).into_iter().flatten() {
                    if turning.get(other).copied().unwrap_or(true) {
                        continue;
                    }
                    let Some(near) = infos.get(other) else {
                        continue;
                    };
                    let Some(n) = near.facing else { continue };
                    if n[0] * own[0] + n[1] * own[1] + n[2] * own[2] < cos_crease {
                        continue;
                    }
                    // The angle at `other`'s first corner on this weld.
                    let angle = near
                        .ids
                        .iter()
                        .position(|&w| w == weld)
                        .and_then(|k| near.angles.get(k).copied().flatten());
                    let Some(angle) = angle else { continue };
                    for (s, v) in sum.iter_mut().zip(n) {
                        *s = v.mul_add(angle, *s);
                    }
                }
                unit(sum).unwrap_or(own)
            })
        })
        .collect()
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
    fn a_crisp_material_marks_its_face_for_no_outline() {
        let mut mesh = OpenModelMesh {
            triangles: vec![
                ([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], 15),
                ([[0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [0.0, 1.0, 1.0]], 15),
            ],
            ..OpenModelMesh::default()
        };
        let crisp = EmissiveMaterial {
            crisp: true,
            ..EmissiveMaterial::default()
        };
        assert!(mesh.set_material(1, crisp));
        let p = PropOpenModel {
            id: 7,
            min: [0.0; 3],
            max: [1.0; 3],
            class: PropClass::Building,
            solid: false,
            pass_through: false,
            hide_inside: None,
            flat: false,
            sprite: false,
            plane: None,
            mesh: Some(mesh),
            colour: None,
            dressing: None,
            scatter: None,
        };
        let flags: Vec<u8> = open_model_shape(&p)
            .vertices
            .iter()
            .map(|v| v.flags & VERTEX_FLAG_NO_OUTLINE)
            .collect();
        let n = VERTEX_FLAG_NO_OUTLINE;
        assert_eq!(flags, [0, 0, 0, n, n, n]);
    }

    /// A prop plane's spinner and blades turn on the propeller word about the box's nose axis,
    /// and a mesh's main and tail rotor joints keep their axes and pivots inside the box.
    #[test]
    fn prop_planes_and_jointed_meshes_turn_their_rotors_on_word_0x14() {
        use crate::world::{MeshJoint, PROPELLER_OPERAND, PlaneKind};
        let prop = |plane, mesh| PropOpenModel {
            id: 7,
            min: [-4.4, -0.2, -5.8],
            max: [4.4, 2.5, 6.9],
            class: PropClass::Plane,
            solid: false,
            pass_through: false,
            hide_inside: None,
            flat: false,
            sprite: false,
            plane,
            mesh,
            colour: None,
            dressing: None,
            scatter: None,
        };
        let inside =
            |p: &PropOpenModel, q: [f32; 3]| (0..3).all(|i| p.min[i] <= q[i] && q[i] <= p.max[i]);
        let plane = prop(Some(PlaneKind::Prop.spec()), None);
        let ir = open_model_shape(&plane);
        let turns: Vec<_> = ir
            .joint_turns()
            .filter(|turn| turn.operand == PROPELLER_OPERAND)
            .copied()
            .collect();
        let [spin] = turns.as_slice() else {
            panic!("one propeller, got {turns:?}");
        };
        assert_eq!(spin.operand, PROPELLER_OPERAND);
        assert_eq!(spin.axis, [0.0, 0.0, 1.0]);
        assert!(inside(&plane, spin.pivot));
        assert!(spin.vertex_count > 0);
        assert!(
            (spin.vertex_offset + spin.vertex_count) as usize <= ir.vertices.len(),
            "the propeller's run lies in the model"
        );
        let jet = open_model_shape(&prop(Some(PlaneKind::Jet.spec()), None));
        let jet_turns: Vec<_> = jet
            .joint_turns()
            .filter(|turn| turn.operand == PROPELLER_OPERAND)
            .collect();
        assert!(
            jet_turns.is_empty(),
            "the jet preset has no propeller, got {jet_turns:?}"
        );

        // Longer in `z`, as the box is, so the fit gives it no quarter turn.
        let blade = [[0.2, 0.0, 0.0], [0.8, 0.0, 0.0], [0.5, 1.0, 1.0]];
        let joint = |triangles, pivot, axis| MeshJoint {
            triangles,
            pivot,
            axis,
            operand: PROPELLER_OPERAND,
        };
        let heli = prop(
            None,
            Some(OpenModelMesh {
                triangles: vec![(blade, 7), (blade, 7)],
                joints: vec![
                    joint(0..1, [0.5, 0.94, 0.6], [0.0, -1.0, 0.0]),
                    joint(1..2, [0.56, 0.58, 0.05], [1.0, 0.0, 0.0]),
                ],
                ..OpenModelMesh::default()
            }),
        );
        let ir = open_model_shape(&heli);
        let turns: Vec<_> = ir.joint_turns().copied().collect();
        let [main, tail] = turns.as_slice() else {
            panic!("two rotors, got {turns:?}");
        };
        assert_eq!(main.axis, [0.0, -1.0, 0.0]);
        assert_eq!(tail.axis, [1.0, 0.0, 0.0]);
        for t in [main, tail] {
            assert_eq!(t.operand, PROPELLER_OPERAND);
            assert!(inside(&heli, t.pivot), "{t:?}");
            assert!(
                (t.vertex_offset + t.vertex_count) as usize <= ir.vertices.len(),
                "{t:?}"
            );
        }
        assert!(main.pivot[1] > tail.pivot[1], "the main rotor sits on top");
        assert!(
            main.pivot[2] > tail.pivot[2],
            "the tail rotor is at the back"
        );
    }

    /// A mesh's corner colours and normals reach its vertices in the reversed corner order the
    /// triangle goes in, the normals still unit length (#1950).
    #[test]
    fn corner_colours_and_normals_follow_their_corners() {
        let mesh = OpenModelMesh {
            triangles: vec![([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 1.0]], 7)],
            corner_colours: vec![[[255, 0, 0], [0, 255, 0], [0, 0, 255]]],
            corner_normals: vec![[[0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]]],
            ..OpenModelMesh::default()
        };
        let p = PropOpenModel {
            mesh: Some(mesh),
            colour: None,
            id: 1,
            min: [0.0, 0.0, 0.0],
            max: [2.0, 2.0, 1.0],
            class: PropClass::Building,
            solid: true,
            pass_through: false,
            hide_inside: None,
            flat: false,
            sprite: false,
            plane: None,
            dressing: None,
            scatter: None,
        };
        let ir = open_model_shape(&p);
        let colours: Vec<[u8; 4]> = ir.vertices.iter().map(|v| v.true_colour).collect();
        assert_eq!(
            colours,
            [[255, 0, 0, 255], [0, 0, 255, 255], [0, 255, 0, 255]]
        );
        for v in &ir.vertices {
            assert_eq!(v.palette_index, 7, "the classic index stays");
            let n = v.smooth_normal.map(|c| f32::from(c) / 127.0);
            let length = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            assert!((length - 1.0).abs() < 0.02, "{n:?}");
        }
    }

    /// A dressing draws in its own modern-look node, in front of the frame's least-`x` face
    /// and inside the middle of its width, and leaves the frame's node as it was (#1965).
    #[test]
    fn a_dressing_stands_on_the_open_face_in_a_modern_look_node() {
        let cube = |colour| OpenModelMesh {
            triangles: vec![
                ([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 1.0]], colour),
                ([[1.0, 1.0, 1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 1.0]], colour),
            ],
            ..OpenModelMesh::default()
        };
        let p = |dressing| PropOpenModel {
            mesh: Some(cube(7)),
            colour: None,
            id: 0x05F1,
            min: [0.0, 0.0, 0.0],
            max: [4.0, 2.0, 1.0],
            class: PropClass::Building,
            solid: true,
            pass_through: false,
            hide_inside: None,
            flat: false,
            sprite: false,
            plane: None,
            dressing,
            scatter: None,
        };
        let bare = open_model_shape(&p(None));
        let dressed = open_model_shape(&p(Some(cube(9))));
        let node = dressed
            .nodes
            .iter()
            .find(|n| n.name == "OPEN_MODEL_DRESSING")
            .expect("a dressing node");
        assert_eq!(node.visibility, VisibilityCondition::ModernLook);
        assert_eq!(dressed.nodes.first(), bare.nodes.first());
        let NodeKind::Mesh {
            vertex_offset,
            vertex_count,
            ..
        } = node.kind
        else {
            panic!("a mesh node");
        };
        let start = usize::try_from(vertex_offset).expect("fits");
        let end = start + usize::try_from(vertex_count).expect("fits");
        let placed = dressed.vertices.get(start..end).expect("its vertices");
        assert_eq!(placed.len(), 6);
        for v in placed {
            let [x, y, z] = v.position;
            assert!((-1.0..=0.0).contains(&x), "out of the face: {x}");
            assert!((0.0..=2.0).contains(&y), "{y}");
            assert!(
                (0.1 - 1e-6..=0.9 + 1e-6).contains(&z),
                "inside the width: {z}"
            );
            assert_eq!(v.palette_index, 9);
        }
    }

    /// A dressing's corner normals stay square to its faces after the face fit's uneven
    /// stretch, on either face (#1965).
    #[test]
    fn a_dressing_keeps_its_normals_square_to_its_faces() {
        // A slanted triangle in a thin, wide model, its corner normals its own facet normal.
        let tri = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.17], [0.0, 1.0, 0.0]];
        let e1 = [1.0, 0.0, 0.17];
        let e2 = [0.0, 1.0, 0.0];
        let n = [
            e1[1] * e2[2] - e1[2] * e2[1],
            e1[2] * e2[0] - e1[0] * e2[2],
            e1[0] * e2[1] - e1[1] * e2[0],
        ];
        for yaw_quarters in [0, 2] {
            let dress = OpenModelMesh {
                triangles: vec![(tri, 9)],
                corner_normals: vec![[n; 3]],
                yaw_quarters,
                ..OpenModelMesh::default()
            };
            let frame = OpenModelMesh {
                triangles: vec![([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 1.0]], 7)],
                ..OpenModelMesh::default()
            };
            let ir = open_model_shape(&PropOpenModel {
                mesh: Some(frame),
                colour: None,
                id: 0x05F1,
                min: [0.0, 0.0, 0.0],
                max: [4.0, 12.0, 12.0],
                class: PropClass::Building,
                solid: true,
                pass_through: false,
                hide_inside: None,
                flat: false,
                sprite: false,
                plane: None,
                dressing: Some(dress),
                scatter: None,
            });
            for v in ir.vertices.iter().filter(|v| v.palette_index == 9) {
                let smooth = v.smooth_normal.map(|c| f32::from(c) / 127.0);
                let facet = v.normal;
                let dot: f32 = (0..3).map(|i| smooth[i] * facet[i]).sum();
                assert!(dot > 0.99, "yaw {yaw_quarters}: {smooth:?} vs {facet:?}");
            }
        }
    }

    /// A scatter stands on a mesh's slopes under the modern look only, off its top, and the same
    /// way on every build (#2178).
    #[test]
    fn a_scatter_stands_on_the_flanks_in_a_modern_look_node() {
        // A frustum 10 wide at the foot and 4 at the top, 8 high; its four slopes are 8 triangles.
        let (b0, b1, t0, t1) = (0.0, 10.0, 3.0, 7.0);
        let foot = [[b0, 0.0, b0], [b1, 0.0, b0], [b1, 0.0, b1], [b0, 0.0, b1]];
        let top = [[t0, 8.0, t0], [t1, 8.0, t0], [t1, 8.0, t1], [t0, 8.0, t1]];
        let mut triangles: Vec<([[f32; 3]; 3], u8)> = vec![
            (([top[0], top[1], top[2]]), 7),
            ([top[0], top[2], top[3]], 7),
        ];
        for i in 0..4 {
            let j = (i + 1) % 4;
            triangles.push(([foot[i], top[j], foot[j]], 7));
            triangles.push(([foot[i], top[i], top[j]], 7));
        }
        // A road up the flank facing +z, as the mesa generators lay theirs below the crest.
        let seam = |y: f32| 10.0 - (10.0 - 7.0) * y / 8.0;
        let (road_lo, road_hi) = ([0.0, 3.0, seam(4.0)], [10.0, 4.0, seam(3.0)]);
        triangles.push((
            [
                [0.0, 3.0, seam(3.0)],
                [10.0, 3.0, seam(3.0)],
                [10.0, 4.0, seam(4.0)],
            ],
            38,
        ));
        triangles.push((
            [
                [0.0, 3.0, seam(3.0)],
                [10.0, 4.0, seam(4.0)],
                [0.0, 4.0, seam(4.0)],
            ],
            38,
        ));
        let rock = OpenModelMesh {
            triangles: vec![
                ([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], 9),
                ([[1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]], 9),
            ],
            ..OpenModelMesh::default()
        };
        let build = |scatter| {
            open_model_shape(&PropOpenModel {
                mesh: Some(OpenModelMesh {
                    triangles: triangles.clone(),
                    ..OpenModelMesh::default()
                }),
                colour: None,
                id: 0x05E9,
                min: [0.0, 0.0, 0.0],
                max: [10.0, 8.0, 10.0],
                class: PropClass::Other,
                solid: true,
                pass_through: false,
                hide_inside: None,
                flat: false,
                sprite: false,
                plane: None,
                dressing: None,
                scatter,
            })
        };
        let scatter = || Scatter {
            models: vec![rock.clone()],
            count: 200,
            size: [0.1, 0.2],
            avoid: vec![38],
        };
        let ir = build(Some(scatter()));
        let node = ir
            .nodes
            .iter()
            .find(|n| n.name == "OPEN_MODEL_SCATTER")
            .expect("a scatter node");
        assert_eq!(node.visibility, VisibilityCondition::ModernLook);
        let NodeKind::Mesh {
            vertex_offset,
            vertex_count,
            ..
        } = node.kind
        else {
            panic!("a mesh node");
        };
        assert!(vertex_count > 0 && vertex_count % 6 == 0, "{vertex_count}");
        let start = usize::try_from(vertex_offset).expect("fits");
        let end = start + usize::try_from(vertex_count).expect("fits");
        let placed = ir.vertices.get(start..end).expect("its vertices");
        for v in placed {
            let y = v.position[1];
            assert!(
                (0.0..=8.0 * 1.2).contains(&y),
                "a scattered corner at y {y} lies off the flank"
            );
        }
        let inside =
            |v: &SodVertex| (0..3).all(|i| (road_lo[i]..=road_hi[i]).contains(&v.position[i]));
        // Strictly inside the road's box: its faces are the slab's own corners and edges.
        assert!(!placed.iter().any(inside), "no stone stands on the road");
        let unavoided = build(Some(Scatter {
            avoid: Vec::new(),
            ..scatter()
        }));
        assert!(
            unavoided.vertices.iter().skip(start).any(inside),
            "without `avoid` stones do land on the road, so the check bites"
        );
        assert_eq!(build(Some(scatter())), ir, "the layout is seeded by the id");
        assert!(
            !build(None)
                .nodes
                .iter()
                .any(|n| n.name == "OPEN_MODEL_SCATTER"),
            "no scatter, no node"
        );
    }

    /// A dressing with two quarter turns stands on the frame's greatest-`x` face instead (#1965).
    #[test]
    fn a_half_turned_dressing_stands_on_the_opposite_face() {
        let cube = |colour, yaw_quarters| OpenModelMesh {
            triangles: vec![
                ([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 1.0]], colour),
                ([[1.0, 1.0, 1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 1.0]], colour),
            ],
            yaw_quarters,
            ..OpenModelMesh::default()
        };
        let dressed = open_model_shape(&PropOpenModel {
            mesh: Some(cube(7, 0)),
            colour: None,
            id: 0x05F2,
            min: [0.0, 0.0, 0.0],
            max: [4.0, 2.0, 1.0],
            class: PropClass::Building,
            solid: true,
            pass_through: false,
            hide_inside: None,
            flat: false,
            sprite: false,
            plane: None,
            dressing: Some(cube(9, 2)),
            scatter: None,
        });
        let placed: Vec<_> = dressed
            .vertices
            .iter()
            .filter(|v| v.palette_index == 9)
            .collect();
        assert_eq!(placed.len(), 6);
        for v in placed {
            assert!((4.0..=5.0).contains(&v.position[0]), "{:?}", v.position);
        }
    }

    /// A mesh twice as long in `z` as in `x`, kept in its orientation or not.
    fn z_long(keep_orientation: bool) -> OpenModelMesh {
        OpenModelMesh {
            triangles: vec![([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 2.0]], 7)],
            keep_orientation,
            ..OpenModelMesh::default()
        }
    }

    /// `fit_turns` is the turns `fitted` applies: a `z`-long mesh turns a quarter in an `x`-long
    /// box, plus its `yaw_quarters`, and nothing when it keeps its orientation (#2511).
    #[test]
    fn fit_turns_matches_the_turns_fitted_applies() {
        let (min, max) = ([0.0; 3], [4.0, 1.0, 1.0]);
        assert_eq!(z_long(false).fit_turns(min, max), 1);
        assert_eq!(z_long(true).fit_turns(min, max), 0);
        let yawed = OpenModelMesh {
            yaw_quarters: 3,
            ..z_long(false)
        };
        assert_eq!(yawed.fit_turns(min, max), 0);
    }

    /// A square box turns a `z`-long mesh a quarter unless it keeps its orientation (D1, #2406).
    #[test]
    fn a_kept_orientation_mesh_is_not_turned_in_a_square_box() {
        let (min, max) = ([0.0; 3], [2.0, 1.0, 2.0]);
        assert_eq!(box_fit(&z_long(false), min, max).0, 1);
        assert_eq!(box_fit(&z_long(true), min, max).0, 0);
    }

    /// An `x`-long box turns a `z`-long mesh a quarter unless it keeps its orientation, which
    /// then stretches to fill it; only its own `yaw_quarters` turn it.
    #[test]
    fn a_kept_orientation_mesh_is_not_turned_in_a_crosswise_box() {
        let (min, max) = ([0.0; 3], [4.0, 1.0, 1.0]);
        assert_eq!(box_fit(&z_long(false), min, max).0, 1);
        let (turns, _, scale) = box_fit(&z_long(true), min, max);
        assert_eq!(turns, 0);
        assert!(
            (scale[0] - 4.0).abs() < 1e-6 && (scale[2] - 0.5).abs() < 1e-6,
            "{scale:?}"
        );
        let half = OpenModelMesh {
            yaw_quarters: 2,
            ..z_long(true)
        };
        assert_eq!(box_fit(&half, min, max).0, 2);
    }

    /// Corner normals reach the vertices without corner colours, which stay unset (#1994).
    #[test]
    fn corner_normals_need_no_corner_colours() {
        let mesh = OpenModelMesh {
            triangles: vec![([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 1.0]], 7)],
            corner_normals: vec![[[0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]]],
            ..OpenModelMesh::default()
        };
        let p = PropOpenModel {
            mesh: Some(mesh),
            colour: None,
            id: 1,
            min: [0.0, 0.0, 0.0],
            max: [2.0, 2.0, 1.0],
            class: PropClass::Building,
            solid: true,
            pass_through: false,
            hide_inside: None,
            flat: false,
            sprite: false,
            plane: None,
            dressing: None,
            scatter: None,
        };
        for v in &open_model_shape(&p).vertices {
            assert_eq!(v.true_colour, [0; 4]);
            assert_ne!(v.smooth_normal, [0; 4]);
        }
    }

    fn quad(mesh: &mut OpenModelMesh, q: [[f32; 3]; 4]) {
        mesh.triangles.push(([q[0], q[1], q[2]], 1));
        mesh.triangles.push(([q[0], q[2], q[3]], 1));
    }

    /// A cube's corners keep their own face's normal: its edges are sharper than the crease.
    #[test]
    fn crease_normals_keep_a_cube_hard() {
        let mut mesh = OpenModelMesh::default();
        let c = |x: f32, y: f32, z: f32| [x, y, z];
        quad(
            &mut mesh,
            [c(0., 1., 0.), c(0., 1., 1.), c(1., 1., 1.), c(1., 1., 0.)],
        );
        quad(
            &mut mesh,
            [c(0., 0., 0.), c(1., 0., 0.), c(1., 0., 1.), c(0., 0., 1.)],
        );
        quad(
            &mut mesh,
            [c(0., 0., 0.), c(0., 1., 0.), c(1., 1., 0.), c(1., 0., 0.)],
        );
        quad(
            &mut mesh,
            [c(0., 0., 1.), c(1., 0., 1.), c(1., 1., 1.), c(0., 1., 1.)],
        );
        quad(
            &mut mesh,
            [c(0., 0., 0.), c(0., 0., 1.), c(0., 1., 1.), c(0., 1., 0.)],
        );
        quad(
            &mut mesh,
            [c(1., 0., 0.), c(1., 1., 0.), c(1., 1., 1.), c(1., 0., 1.)],
        );
        let normals = crease_normals(&mesh, 40.0);
        assert_eq!(normals.len(), mesh.triangles.len());
        for ((t, _), corners) in mesh.triangles.iter().zip(&normals) {
            let face = triangle_normal(t[0], t[1], t[2]);
            for n in corners {
                for k in 0..3 {
                    assert!((n[k] - face[k]).abs() < 1e-5, "{n:?} vs {face:?}");
                }
            }
        }
    }

    /// A 12-sided cylinder's side corners lean radially, averaged with their neighbours.
    #[test]
    fn crease_normals_round_a_cylinder() {
        let mut mesh = OpenModelMesh::default();
        let at = |i: usize, y: f32| {
            let a = core::f32::consts::TAU * (i % 12) as f32 / 12.0;
            [a.cos(), y, a.sin()]
        };
        for i in 0..12 {
            quad(
                &mut mesh,
                [at(i, 0.0), at(i, 1.0), at(i + 1, 1.0), at(i + 1, 0.0)],
            );
        }
        for ((t, _), corners) in mesh.triangles.iter().zip(crease_normals(&mesh, 40.0)) {
            for (q, n) in t.iter().zip(corners) {
                let length = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
                assert!((length - 1.0).abs() < 1e-4);
                assert!(n[1].abs() < 1e-4, "{n:?}");
                let radial = (n[0] * q[0] + n[2] * q[2]).abs();
                assert!(radial > 0.999, "{n:?} at {q:?}");
            }
        }
    }

    #[test]
    fn open_model_shape_geometry_follows_the_flags() {
        let boxed = PropOpenModel {
            mesh: None,
            colour: None,
            id: 1,
            min: [-1.0, -2.0, -3.0],
            max: [1.0, 2.0, 3.0],
            class: PropClass::Building,
            solid: true,
            pass_through: false,
            hide_inside: None,
            flat: false,
            sprite: false,
            plane: None,
            dressing: None,
            scatter: None,
        };
        assert_eq!(open_model_shape(&boxed).indices.len(), 36, "six box faces");
        let mut open = boxed;
        open.pass_through = true;
        assert_eq!(
            open_model_shape(&open).indices.len(),
            24,
            "four faces with the two z ends open"
        );
        let mut flat = open;
        flat.flat = true;
        assert_eq!(
            open_model_shape(&flat).indices.len(),
            6,
            "flat wins over pass-through"
        );
        let mut sprite = flat;
        sprite.sprite = true;
        assert_eq!(
            open_model_shape(&sprite).indices.len(),
            60,
            "sprite wins over the rest"
        );
    }

    #[test]
    fn class_colours_are_distinct() {
        let classes = [
            PropClass::Plane,
            PropClass::Car,
            PropClass::Train,
            PropClass::Boat,
            PropClass::Building,
            PropClass::Ramp,
            PropClass::Person,
            PropClass::Tile,
            PropClass::Other,
        ];
        let colours = classes.map(class_colour);
        assert_eq!(colours, [56, 26, 136, 204, 24, 77, 202, 47, 160]);
        let mut sorted = colours.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(
            sorted.len(),
            classes.len(),
            "every class has its own colour"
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

    /// A lamp moves with the box the mesh is fitted into, and keeps its palette index.
    #[test]
    fn fitted_moves_a_lamp_with_the_box() {
        let mesh = OpenModelMesh {
            triangles: vec![([[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 1.0, 1.0]], 40)],
            keep_orientation: true,
            lamps: vec![([1.0, 1.0, 0.5], 218)],
            ..OpenModelMesh::default()
        };
        let fitted = mesh.fitted([10.0, 0.0, 10.0], [14.0, 2.0, 12.0]);
        let [(at, index)] = fitted.lamps.as_slice() else {
            panic!("one lamp, got {:?}", fitted.lamps);
        };
        for (got, want) in at.iter().zip([12.0, 2.0, 11.0]) {
            assert!((*got - want).abs() < 1e-5, "{at:?}");
        }
        assert_eq!(*index, 218);
    }

    /// A lamp on a mesh flat in `y` (a ground tile) keeps its height in metres when fitted, so it
    /// stands above the ground plane instead of being flattened onto it.
    #[test]
    fn a_flat_mesh_keeps_its_lamps_height_in_metres() {
        let mesh = OpenModelMesh {
            triangles: vec![([[0.0, 0.0, 0.0], [1.0, 0.0, 1.0], [1.0, 0.0, 0.0]], 40)],
            keep_orientation: true,
            lamps: vec![([0.5, 0.3, 0.5], 219)],
            ..OpenModelMesh::default()
        };
        let fitted = mesh.fitted([0.0, 2.0, 0.0], [64.0, 2.0, 84.0]);
        let [([x, y, z], _)] = fitted.lamps.as_slice() else {
            panic!("one lamp, got {:?}", fitted.lamps);
        };
        assert!((y - 2.3).abs() < 1e-5, "{y}");
        assert!(
            (x - 32.0).abs() < 1e-4 && (z - 42.0).abs() < 1e-4,
            "{x} {z}"
        );
        let ir = open_model_shape(&PropOpenModel {
            mesh: Some(mesh),
            colour: None,
            id: 1,
            min: [0.0, 0.0, 0.0],
            max: [64.0, 0.0, 84.0],
            class: PropClass::Building,
            solid: false,
            pass_through: false,
            hide_inside: None,
            flat: true,
            sprite: false,
            plane: None,
            dressing: None,
            scatter: None,
        });
        let top = ir
            .vertices
            .iter()
            .map(|v| v.position[1])
            .fold(f32::MIN, f32::max);
        assert!((top - 0.3).abs() < 1e-5, "{top}");
    }

    /// A decal on a flat mesh stands off it by the same metres when fitted, and leaves it flat,
    /// so its lamps keep their height.
    #[test]
    fn a_flat_mesh_keeps_its_decals_height_in_metres() {
        let floor = [[0.0, 0.0, 0.0], [1.0, 0.0, 1.0], [1.0, 0.0, 0.0]];
        let mesh = OpenModelMesh {
            triangles: vec![(floor, 40), (floor.map(|[x, _, z]| [x, 0.001, z]), 41)],
            decals: 1,
            under_decals: vec![0],
            keep_orientation: true,
            lamps: vec![([0.5, 0.3, 0.5], 219)],
            ..OpenModelMesh::default()
        };
        let (min, max) = ([0.0, 2.0, 0.0], [64.0, 2.0, 84.0]);
        let drawn = open_model_shape(&prop_with(mesh.clone(), min, max, true));
        let fitted = mesh.fitted(min, max);
        for (index, lift) in [(40, 0.0), (41, 0.001), (219, 0.3)] {
            let y = drawn
                .vertices
                .iter()
                .find(|v| v.palette_index == index)
                .map(|v| v.position[1])
                .expect("drawn");
            assert!((y - 2.0 - lift).abs() < 1e-5, "{index}: {y}");
        }
        assert!((fitted.triangles[1].0[0][1] - 2.001).abs() < 1e-5);
        assert!((fitted.lamps[0].0[1] - 2.3).abs() < 1e-5);
    }

    fn prop_with(mesh: OpenModelMesh, min: [f32; 3], max: [f32; 3], flat: bool) -> PropOpenModel {
        PropOpenModel {
            mesh: Some(mesh),
            colour: None,
            id: 1,
            min,
            max,
            class: PropClass::Building,
            solid: false,
            pass_through: false,
            hide_inside: None,
            flat,
            sprite: false,
            plane: None,
            dressing: None,
            scatter: None,
        }
    }

    fn close3(a: [f32; 3], b: [f32; 3]) -> bool {
        a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-4)
    }

    /// An asymmetric partial exact-bounds mesh keeps its local shape, translates its floor
    /// centre to a non-centred box's floor centre, and lands the same through both placement
    /// paths.
    #[test]
    fn exact_bounds_keeps_its_local_shape_at_the_box_floor_centre() {
        let mesh = OpenModelMesh {
            triangles: vec![([[0.2, 0.1, -0.4], [1.2, 0.1, -0.4], [0.2, 0.9, 0.6]], 40)],
            smooth: vec![SmoothTriangle {
                triangle: 0,
                normals: [[0.0, 1.0, 0.0]; 3],
                ramp: [1, 2],
            }],
            corner_colours: vec![[[10, 20, 30]; 3]],
            corner_normals: vec![[[0.0, 1.0, 0.0]; 3]],
            exact_bounds: true,
            ..OpenModelMesh::default()
        };
        let (min, max) = ([10.0, 4.0, -3.0], [14.0, 8.0, 1.0]);
        let expected = [[12.2, 4.1, -1.4], [13.2, 4.1, -1.4], [12.2, 4.9, -0.4]];
        let fitted = mesh.fitted(min, max);
        assert!(!fitted.exact_bounds);
        assert!(fitted.joints.is_empty());
        for (corner, want) in fitted.triangles[0].0.iter().zip(expected) {
            assert!(close3(*corner, want), "{corner:?} != {want:?}");
        }
        let shape = open_model_shape(&prop_with(mesh, min, max, false));
        for want in expected {
            assert!(
                shape.vertices.iter().any(|v| close3(v.position, want)),
                "missing {want:?} in {:?}",
                shape
                    .vertices
                    .iter()
                    .map(|v| v.position)
                    .collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn a_settled_snapshot_draws_where_it_lay() {
        let mesh = OpenModelMesh {
            triangles: vec![([[-1.0, 0.0, -2.0], [1.0, 0.0, -2.0], [-1.0, 0.5, 1.0]], 7)],
            lamps: vec![([0.5, 0.25, 1.0], 219)],
            yaw_quarters: 1,
            exact_bounds: true,
            ..OpenModelMesh::default()
        };
        let (min, max) = ([10.0, 2.0, -4.0], [18.0, 6.0, 4.0]);
        let once = mesh.fitted(min, max);
        assert_eq!(once.clone().settled(min, max).fitted(min, max), once);
    }

    /// An odd exact-bounds yaw swaps the mesh's horizontal extents around its floor centre.
    #[test]
    fn exact_bounds_odd_yaw_swaps_horizontal_extents() {
        let mesh = OpenModelMesh {
            triangles: vec![([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 2.0]], 7)],
            yaw_quarters: 1,
            exact_bounds: true,
            ..OpenModelMesh::default()
        };
        let fitted = mesh.fitted([-2.0, 1.0, -1.0], [2.0, 3.0, 1.0]);
        let expected = [[0.0, 1.0, 0.0], [0.0, 1.0, -1.0], [2.0, 2.0, 0.0]];
        for (corner, want) in fitted.triangles[0].0.iter().zip(expected) {
            assert!(close3(*corner, want), "{corner:?} != {want:?}");
        }
        let (lo, hi) = bounds(fitted.triangles.iter().flat_map(|(t, _)| t.iter().copied()));
        // Local width 1 and depth 2 became world width 2 and depth 1.
        assert!((hi[0] - lo[0] - 2.0).abs() < 1e-5, "{lo:?}..{hi:?}");
        assert!((hi[2] - lo[2] - 1.0).abs() < 1e-5, "{lo:?}..{hi:?}");
    }

    /// Both normalisers stay finite on a collapsed flat `y`, divide every axis on a positive `y`
    /// scale, and do not erase a valid small positive `x`/`z` scale.
    #[test]
    fn normalisers_handle_collapsed_y_and_small_positive_scales() {
        for use_fitted in [true, false] {
            let normalise = |n: [f32; 3], turns: u8, scale: [f32; 3]| {
                if use_fitted {
                    fitted_normal(n, turns, scale)
                } else {
                    emitted_normal(n, turns, scale)
                }
            };
            assert_eq!(
                normalise([0.0, 1.0, 0.0], 0, [1.0, 0.0, 1.0]),
                [0.0, 1.0, 0.0]
            );
            let tilted = normalise([0.0, 1.0, 1.0], 0, [1.0, 0.0, 1.0]);
            assert!(tilted.iter().all(|v| v.is_finite()), "{tilted:?}");
            assert!(
                (tilted[1] - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6,
                "{tilted:?}"
            );
            let scaled = normalise([1.0, 1.0, 0.0], 0, [1.0, 0.5, 1.0]);
            let want = [1.0 / 5.0f32.sqrt(), 2.0 / 5.0f32.sqrt(), 0.0];
            assert!(close3(scaled, want), "{scaled:?}");
            let small = normalise([1.0, 1.0, 0.0], 0, [1e-8, 1.0, 1.0]);
            assert!(small.iter().all(|v| v.is_finite()), "{small:?}");
            assert!(small[0] > 0.999 && small[1].abs() < 1e-3, "{small:?}");
        }
    }

    /// `.fitted()` keeps its fused-multiply-add normal rounding and direct emission keeps its
    /// separate multiply-add rounding, on a vector where the two differ by one bit.
    #[test]
    fn normal_rounding_stays_with_its_caller() {
        let normal = [1.214_589_8, 0.941_142_6, 1.060_991_4];
        let fused = [0.650_464_4, 0.504_021_8, 0.568_205_95];
        let plain = [0.650_464_5, 0.504_021_9, 0.568_205_95];
        assert_eq!(fitted_normal(normal, 0, [1.0; 3]), fused);
        assert_eq!(emitted_normal(normal, 0, [1.0; 3]), plain);
        assert_ne!(fused, plain, "the fixture separates the two roundings");

        let mesh = OpenModelMesh {
            triangles: vec![([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 1.0]], 40)],
            corner_normals: vec![[normal; 3]],
            smooth: vec![SmoothTriangle {
                triangle: 0,
                normals: [normal; 3],
                ramp: [1, 2],
            }],
            keep_orientation: true,
            ..OpenModelMesh::default()
        };
        let (min, max) = ([0.0; 3], [1.0; 3]);
        let fitted = mesh.fitted(min, max);
        assert_eq!(fitted.corner_normals[0], [fused; 3]);
        assert_eq!(fitted.smooth[0].normals, [fused; 3]);
        let shape = open_model_shape(&prop_with(mesh, min, max, false));
        let gouraud = shape.gouraud.first().expect("a smooth polygon");
        assert_eq!(gouraud.normals, [plain; 3]);
    }

    /// A positive-height flat prop scales a tilted corner normal by the inverse of its Y scale
    /// through both `.fitted()` and `open_model_shape`, not only the first.
    #[test]
    fn a_flat_prop_stretches_tilted_normals_the_same_through_both_paths() {
        let mesh = OpenModelMesh {
            triangles: vec![([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 2.0, 1.0]], 40)],
            corner_normals: vec![[[1.0, 1.0, 0.0]; 3]],
            smooth: vec![SmoothTriangle {
                triangle: 0,
                normals: [[1.0, 1.0, 0.0]; 3],
                ramp: [1, 2],
            }],
            ..OpenModelMesh::default()
        };
        let (min, max) = ([0.0, 0.0, 0.0], [1.0, 1.0, 1.0]);
        let want = emitted_normal([1.0, 1.0, 0.0], 0, [1.0, 0.5, 1.0]);
        let fitted = mesh.fitted(min, max);
        let corner = fitted.corner_normals[0][0];
        assert!(close3(corner, want), "{corner:?} != {want:?}");
        let smooth = fitted.smooth[0].normals[0];
        assert!(close3(smooth, want), "{smooth:?} != {want:?}");
        let shape = open_model_shape(&prop_with(mesh, min, max, true));
        let v = shape.vertices.first().expect("a vertex");
        let packed = want.map(snorm8);
        assert_eq!(v.smooth_normal, [packed[0], packed[1], packed[2], 0]);
        let gouraud = shape.gouraud.first().expect("a smooth polygon");
        assert!(
            gouraud.normals.iter().all(|&n| close3(n, want)),
            "{:?} != {want:?}",
            gouraud.normals
        );
    }

    /// Flat meshes with authored corner normals stay finite when fitted or shaped, even when
    /// the box has no height to scale.
    #[test]
    fn flat_meshes_keep_finite_corner_normals() {
        let mesh = OpenModelMesh {
            triangles: vec![([[0.0, 0.0, 0.0], [1.0, 0.0, 1.0], [1.0, 0.0, 0.0]], 40)],
            corner_normals: vec![[[0.0, 1.0, 0.0]; 3]],
            ..OpenModelMesh::default()
        };
        let fitted = mesh.fitted([0.0, 0.0, 0.0], [4.0, 0.0, 3.0]);
        for n in fitted.corner_normals.iter().flatten() {
            assert!(n.iter().all(|v| v.is_finite()), "{n:?}");
            assert!((n[1] - 1.0).abs() < 1e-4, "{n:?}");
        }
        let shape = open_model_shape(&prop_with(mesh, [0.0, 0.0, 0.0], [4.0, 0.0, 3.0], true));
        for v in &shape.vertices {
            assert_ne!(v.smooth_normal, [0; 4], "{:?}", v.position);
            let n = v.smooth_normal.map(|c| f32::from(c) / 127.0);
            let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            assert!((len - 1.0).abs() < 0.02, "{n:?}");
        }
    }

    /// A flat tile's lamp stands above the ground plane after placement, so the ground pass
    /// keeps it off the ground.
    #[test]
    fn a_flat_lamp_stays_off_the_ground_plane() {
        let mesh = OpenModelMesh {
            triangles: vec![([[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 0.0, 2.0]], 40)],
            lamps: vec![([1.0, 0.3, 1.0], 219)],
            exact_bounds: true,
            ..OpenModelMesh::default()
        };
        let floor = 2.0;
        let shape = open_model_shape(&prop_with(
            mesh,
            [-1.0, floor, -1.0],
            [1.0, floor, 1.0],
            true,
        ));
        let ys: Vec<f32> = shape
            .vertices
            .iter()
            .filter(|v| v.palette_index == 219)
            .map(|v| v.position[1] - floor)
            .collect();
        assert!(!ys.is_empty(), "the lamp draws");
        assert!(ys.iter().all(|y| (y - 0.3).abs() < 1e-5), "{ys:?}");
        assert!(
            !crate::world::terrain::lies_on_ground_plane(ys.iter().copied()),
            "a flat lamp must stay off the ground plane: {ys:?}"
        );
    }

    /// A jointed exact-bounds mesh places rigidly and a jointed mesh in a uniformly scaled box
    /// scales uniformly; posing turns the joint about its placed pivot and rotates both normals.
    #[test]
    fn jointed_meshes_place_rigidly_and_at_uniform_scale() {
        let mesh = |exact_bounds: bool| OpenModelMesh {
            triangles: vec![
                ([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], 40),
                ([[0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [0.0, 1.0, 1.0]], 40),
                ([[0.5, 0.5, 0.0], [1.0, 0.5, 0.0], [0.5, 1.0, 0.0]], 40),
            ],
            joints: vec![MeshJoint {
                triangles: 2..3,
                pivot: [0.5, 0.5, 0.0],
                axis: [0.0, 0.0, 1.0],
                operand: 0x14,
            }],
            corner_normals: vec![[[1.0, 0.0, 0.0]; 3]; 3],
            exact_bounds,
            keep_orientation: true,
            ..OpenModelMesh::default()
        };
        let check = |p: PropOpenModel, want_pivot: [f32; 3], want_radius: f32| {
            let ir = open_model_shape(&p);
            let turns: Vec<_> = ir.joint_turns().copied().collect();
            let [turn] = turns.as_slice() else {
                panic!("one turn, got {turns:?}");
            };
            assert!(close3(turn.pivot, want_pivot), "{:?}", turn.pivot);
            let start = turn.vertex_offset as usize;
            let end = start + turn.vertex_count as usize;
            let before: Vec<_> = ir
                .vertices
                .get(start..end)
                .expect("joint vertices")
                .to_vec();
            let radius = |v: &SodVertex| {
                let d = [0, 1, 2].map(|i| v.position[i] - turn.pivot[i]);
                (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
            };
            assert!(
                before
                    .iter()
                    .any(|v| (radius(v) - want_radius).abs() < 1e-4),
                "joint radius {:?}",
                before.iter().map(radius).collect::<Vec<_>>()
            );
            let posed =
                crate::sod::pose_joints(&ir, crate::sod::AngleBank::REST.with(0x14, 0x4000))
                    .expect("posed");
            for (a, b) in before.iter().zip(&posed.vertices[start..end]) {
                assert!((radius(a) - radius(b)).abs() < 1e-4, "rigid radius");
                let n = a.smooth_normal.map(|c| f32::from(c) / 127.0);
                let m = b.smooth_normal.map(|c| f32::from(c) / 127.0);
                assert!(n[0] > 0.99 && m[1] > 0.99, "{n:?} -> {m:?}");
            }
            assert!(
                before
                    .iter()
                    .zip(&posed.vertices[start..end])
                    .any(|(a, b)| !close3(a.position, b.position)),
                "the joint turned"
            );
        };
        check(
            prop_with(mesh(true), [10.0, 4.0, -3.0], [14.0, 8.0, 1.0], false),
            [12.5, 4.5, -1.0],
            0.5,
        );
        check(
            prop_with(mesh(false), [10.0, 4.0, -3.0], [12.0, 6.0, -1.0], false),
            [11.0, 5.0, -3.0],
            1.0,
        );
    }

    /// A prop drawing `mesh` in the box from the origin to `max`.
    fn material_prop(mesh: OpenModelMesh, max: [f32; 3]) -> PropOpenModel {
        PropOpenModel {
            mesh: Some(mesh),
            colour: None,
            id: 0x05F1,
            min: [0.0; 3],
            max,
            class: PropClass::Building,
            solid: true,
            pass_through: false,
            hide_inside: None,
            flat: false,
            sprite: false,
            plane: None,
            dressing: None,
            scatter: None,
        }
    }

    /// Two upward-facing slopes, the first in palette `colour` with no material, the second in `colour + 1`
    /// glowing in `glow`.
    fn half_lit(colour: u8, glow: EmissiveMaterial) -> OpenModelMesh {
        let mut mesh = OpenModelMesh {
            triangles: vec![
                ([[0.0, 0.0, 0.0], [0.0, 1.0, 1.0], [1.0, 0.0, 0.0]], colour),
                (
                    [[1.0, 1.0, 1.0], [1.0, 0.0, 1.0], [0.0, 1.0, 0.0]],
                    colour.saturating_add(1),
                ),
            ],
            ..OpenModelMesh::default()
        };
        assert!(mesh.set_material(1, glow));
        mesh
    }

    /// A fitted mesh, its dressing and its scatter each keep their glowing triangles' materials
    /// in the shape, and their plain ones keep none (#2500).
    #[test]
    fn every_placing_path_keeps_each_triangles_material() {
        let [red, green, blue] =
            [[200, 0, 0], [0, 200, 0], [0, 0, 200]].map(EmissiveMaterial::night);
        let shape = open_model_shape(&PropOpenModel {
            dressing: Some(half_lit(20, green)),
            scatter: Some(Scatter {
                models: vec![half_lit(30, blue)],
                count: 40,
                size: [0.1, 0.2],
                avoid: Vec::new(),
            }),
            ..material_prop(
                half_lit(10, red).fitted([0.0; 3], [4.0, 6.0, 5.0]),
                [4.0, 6.0, 5.0],
            )
        });
        for (palette, want) in [
            (10, EmissiveMaterial::default()),
            (11, red),
            (20, EmissiveMaterial::default()),
            (21, green),
            (30, EmissiveMaterial::default()),
            (31, blue),
        ] {
            let mut drawn = 0;
            for v in shape.vertices.iter().filter(|v| v.palette_index == palette) {
                let slot = usize::from(v.surface());
                assert_eq!(shape.materials.slots().nth(slot), Some(&want), "{palette}");
                drawn += 1;
            }
            assert!(drawn > 0, "nothing in palette {palette}");
        }
    }

    /// A mesh's materials survive JSON, and a mesh saved before they existed loads with none.
    #[cfg(feature = "serde")]
    #[test]
    fn materials_roundtrip_and_default_to_none() {
        let mesh = half_lit(
            7,
            EmissiveMaterial {
                activation: crate::contracts::Activation::Always,
                window: crate::contracts::WindowMode::Glass,
                ..EmissiveMaterial::night([1, 2, 3])
            },
        );
        let json = serde_json::to_string(&mesh).expect("serialize");
        let back: OpenModelMesh = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, mesh);
        let mut value = serde_json::to_value(&mesh).expect("to value");
        let fields = value.as_object_mut().expect("object");
        fields.remove("materials").expect("written");
        fields.remove("material_of").expect("written");
        let legacy: OpenModelMesh = serde_json::from_value(value).expect("legacy loads");
        assert!(legacy.materials.is_empty());
        assert_eq!([0, 1].map(|i| legacy.material_slot(i)), [0, 0]);
    }

    /// A mesh's lamps survive JSON, and a mesh saved before they existed loads with none.
    #[cfg(feature = "serde")]
    #[test]
    fn lamps_roundtrip_and_default_to_none() {
        let mesh = OpenModelMesh {
            triangles: vec![([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 1.0]], 7)],
            lamps: vec![([1.0, 2.0, 3.0], 218)],
            ..OpenModelMesh::default()
        };
        let json = serde_json::to_string(&mesh).expect("serialize");
        let back: OpenModelMesh = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, mesh);
        let mut value = serde_json::to_value(&mesh).expect("to value");
        value.as_object_mut().expect("object").remove("lamps");
        let legacy: OpenModelMesh = serde_json::from_value(value).expect("legacy loads");
        assert!(legacy.lamps.is_empty(), "no lamps key, no lamps");
    }

    /// `exact_bounds` round-trips through JSON, and a mesh saved before the field existed loads
    /// with it false.
    #[cfg(feature = "serde")]
    #[test]
    fn exact_bounds_roundtrips_and_defaults_to_false() {
        let mesh = OpenModelMesh {
            triangles: vec![([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 1.0]], 7)],
            exact_bounds: true,
            ..OpenModelMesh::default()
        };
        let json = serde_json::to_string(&mesh).expect("serialize");
        let back: OpenModelMesh = serde_json::from_str(&json).expect("deserialize");
        assert!(back.exact_bounds);
        assert_eq!(back, mesh);
        let mut value = serde_json::to_value(&mesh).expect("to value");
        value
            .as_object_mut()
            .expect("object")
            .remove("exact_bounds");
        let legacy: OpenModelMesh = serde_json::from_value(value).expect("legacy loads");
        assert!(!legacy.exact_bounds);
    }

    /// A night face keeps no true colour, while an ordinary face keeps its own.
    #[test]
    fn a_night_face_keeps_no_true_colour() {
        let mesh = OpenModelMesh {
            triangles: vec![
                ([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 1.0]], 40),
                ([[1.0, 1.0, 1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 1.0]], 213),
            ],
            corner_colours: vec![
                [[10, 20, 30], [40, 50, 60], [70, 80, 90]],
                [[90, 80, 70], [60, 50, 40], [30, 20, 10]],
            ],
            ..OpenModelMesh::default()
        };
        let p = PropOpenModel {
            mesh: Some(mesh),
            colour: None,
            id: 1,
            min: [0.0, 0.0, 0.0],
            max: [2.0, 2.0, 1.0],
            class: PropClass::Building,
            solid: true,
            pass_through: false,
            hide_inside: None,
            flat: false,
            sprite: false,
            plane: None,
            dressing: None,
            scatter: None,
        };
        let ir = open_model_shape(&p);
        let lit: Vec<_> = ir
            .vertices
            .iter()
            .filter(|v| v.palette_index == 40)
            .collect();
        assert_eq!(lit.len(), 3);
        assert!(
            lit.iter().all(|v| v.true_colour != [0; 4]),
            "a day face keeps its true colour"
        );
        let night: Vec<_> = ir
            .vertices
            .iter()
            .filter(|v| v.palette_index == 213)
            .collect();
        assert_eq!(night.len(), 3);
        assert!(
            night.iter().all(|v| v.true_colour == [0; 4]),
            "a night face keeps no true colour"
        );
    }

    /// The quad an `OP_DOT` at `at` in `index` decodes to, as the game's shapes draw a lamp.
    fn decoded_dot(at: [i16; 3], index: u8) -> Vec<SodVertex> {
        use crate::sod::{
            DecodeMode, OP_DOT, OP_ID, OP_LINECOL, OP_RETURN, OP_VECTORS, decode_sod,
        };
        let [x, y, z] = at.map(i16::cast_unsigned);
        let words = [
            OP_ID,
            100,
            0,
            0,
            0,
            OP_VECTORS,
            1,
            x,
            y,
            z,
            0,
            OP_LINECOL,
            u16::from(index),
            OP_DOT,
            0,
            OP_RETURN,
        ];
        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        decode_sod(&bytes, "DOT", None, DecodeMode::Strict)
            .expect("the dot decodes")
            .vertices
    }

    /// A mesh's lamp draws as the quad a decoded `OP_DOT` does, at its fitted place, in every
    /// placing path: as a prop's mesh, through [`OpenModelMesh::fitted`], turned by
    /// `yaw_quarters`, and on a mesh's flanks as a scatter's model.
    #[test]
    fn a_lamp_draws_as_an_op_dot_does() {
        let dot = decoded_dot([0, 0, 0], 218);
        assert_eq!(dot.len(), 4, "a dot is a four-corner quad");
        let shape_of = |v: &SodVertex| (v.flags, v.normal, v.palette_index);
        let lamp_corners = |ir: &SodModelIr| -> Vec<SodVertex> {
            ir.vertices
                .iter()
                .filter(|v| v.flags & crate::contracts::VERTEX_FLAG_LINE != 0)
                .copied()
                .collect()
        };
        let mesh = OpenModelMesh {
            triangles: vec![
                ([[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [0.0, 2.0, 0.0]], 40),
                ([[0.0, 0.0, 1.0], [4.0, 0.0, 1.0], [0.0, 2.0, 1.0]], 40),
            ],
            lamps: vec![([2.0, 2.0, 0.5], 218)],
            ..OpenModelMesh::default()
        };
        let prop = |mesh: OpenModelMesh| PropOpenModel {
            id: 1,
            min: [10.0, 0.0, 20.0],
            max: [18.0, 4.0, 22.0],
            class: PropClass::Building,
            solid: true,
            pass_through: false,
            hide_inside: None,
            flat: false,
            sprite: false,
            plane: None,
            mesh: Some(mesh),
            colour: None,
            dressing: None,
            scatter: None,
        };
        for (what, mesh, at) in [
            ("as built", mesh.clone(), [14.0, 4.0, 21.0]),
            (
                "fitted",
                mesh.fitted([10.0, 0.0, 20.0], [18.0, 4.0, 22.0]),
                [14.0, 4.0, 21.0],
            ),
            (
                "turned",
                OpenModelMesh {
                    yaw_quarters: 2,
                    ..mesh.clone()
                },
                [14.0, 4.0, 21.0],
            ),
        ] {
            let corners = lamp_corners(&open_model_shape(&prop(mesh)));
            assert_eq!(
                corners.iter().map(shape_of).collect::<Vec<_>>(),
                dot.iter().map(shape_of).collect::<Vec<_>>(),
                "{what}: the lamp's corners are a dot's"
            );
            for v in &corners {
                for (got, want) in v.position.iter().zip(at) {
                    assert!((got - want).abs() < 1e-4, "{what}: {:?}", v.position);
                }
            }
        }
        // A scatter model's lamp rides on each instance.
        // A frustum's four slopes, as `a_scatter_stands_on_the_flanks_in_a_modern_look_node`'s.
        let foot = [
            [0.0, 0.0, 0.0],
            [10.0, 0.0, 0.0],
            [10.0, 0.0, 10.0],
            [0.0, 0.0, 10.0],
        ];
        let top = [
            [3.0, 5.0, 3.0],
            [7.0, 5.0, 3.0],
            [7.0, 5.0, 7.0],
            [3.0, 5.0, 7.0],
        ];
        let mut triangles = vec![
            ([top[0], top[1], top[2]], 40),
            ([top[0], top[2], top[3]], 40),
        ];
        for (i, j) in [(0, 1), (1, 2), (2, 3), (3, 0)] {
            triangles.push(([foot[i], top[j], foot[j]], 40));
            triangles.push(([foot[i], top[i], top[j]], 40));
        }
        let hill = OpenModelMesh {
            triangles,
            ..OpenModelMesh::default()
        };
        let p = PropOpenModel {
            min: [0.0; 3],
            max: [10.0, 5.0, 10.0],
            scatter: Some(Scatter {
                models: vec![mesh],
                count: 40,
                size: [0.1, 0.2],
                avoid: Vec::new(),
            }),
            ..prop(hill)
        };
        let corners = lamp_corners(&open_model_shape(&p));
        assert!(!corners.is_empty(), "a scattered model's lamp draws");
        assert_eq!(corners.len() % 4, 0);
        for quad in corners.chunks(4) {
            assert_eq!(
                quad.iter().map(shape_of).collect::<Vec<_>>(),
                dot.iter().map(shape_of).collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn night_face_indices_are_213_and_214() {
        assert!(is_night_face(213));
        assert!(is_night_face(214));
        assert!(!is_night_face(212));
        assert!(!is_night_face(215));
    }

    /// A pose's turn counts: a model pitched nose-up about its origin reaches lower than its
    /// unturned floor, at its tail.
    #[test]
    fn the_lowest_point_turns_each_vertex_by_its_pose() {
        let vertex = |position: [f32; 3]| SodVertex {
            position,
            normal: [0.0, 1.0, 0.0],
            palette_index: 7,
            flags: 0,
            scenery_class: 0,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        };
        let mut shape = SodModelIr::new("PLANE");
        shape.vertices = vec![vertex([0.0, 0.0, 1.0]), vertex([0.0, 0.0, -1.0])];
        let mut level = [0.0; 16];
        for i in [0, 5, 10, 15] {
            level[i] = 1.0;
        }
        level[13] = 0.5;
        assert!((lowest_point(&shape, &[level]) - 0.5).abs() < 1e-6);
        // Nose up 30 degrees about x: y' = y cos - z sin, so the tail (-z) falls by 0.5.
        let (sin, cos) = 30.0f32.to_radians().sin_cos();
        let mut pitched = level;
        pitched[6] = sin;
        pitched[9] = -sin;
        pitched[5] = cos;
        pitched[10] = cos;
        let low = lowest_point(&shape, &[pitched]);
        assert!(low.abs() < 1e-5, "the tail reaches the ground: {low}");
        assert_eq!(lowest_point(&shape, &[]), f32::INFINITY);
        // Repeated poses, and two sharing a second row, fold to the same as each in turn.
        let mut moved = level;
        moved[12] = 7.0;
        moved[13] = 2.0;
        let mut shifted = pitched;
        shifted[12] = 3.0;
        let poses = [moved, level, moved, pitched, shifted, level];
        let each = poses
            .iter()
            .map(|pose| lowest_point(&shape, std::slice::from_ref(pose)))
            .fold(f32::INFINITY, f32::min);
        assert_eq!(lowest_point(&shape, &poses).to_bits(), each.to_bits());
    }

    /// A floor square under a decal strip, a floor square turning about `+z` with a decal of
    /// its own, a floor square with none, and a lamp.
    fn decalled_mesh() -> OpenModelMesh {
        let square = |x: f32, y: f32, colour: u8| {
            let [a, b, c, d] = [
                [x, y, 0.0],
                [x, y, 1.0],
                [x + 1.0, y, 1.0],
                [x + 1.0, y, 0.0],
            ];
            [([a, b, c], colour), ([a, c, d], colour)]
        };
        OpenModelMesh {
            // Base: the floor under a decal, the turning floor, a bare floor; then the decals.
            triangles: [
                square(0.0, 0.0, 10),
                square(1.0, 0.0, 11),
                square(2.0, 1.0, 12),
                square(0.0, 0.0, 20),
                square(1.0, 0.0, 21),
            ]
            .concat(),
            decals: 4,
            under_decals: vec![0, 1, 2, 3],
            joints: [2..4, 8..10]
                .map(|triangles| MeshJoint {
                    triangles,
                    pivot: [1.0, 0.0, 0.0],
                    axis: [0.0, 0.0, 1.0],
                    operand: 0x14,
                })
                .to_vec(),
            lamps: vec![([2.5, 1.0, 0.5], 219)],
            keep_orientation: true,
            ..OpenModelMesh::default()
        }
    }

    /// The palette indices `ir`'s nodes draw, those in decal nodes or those not.
    fn drawn(ir: &SodModelIr, decals: bool) -> std::collections::BTreeSet<u8> {
        ir.meshes()
            .filter(|m| m.is_decal() == decals)
            .flat_map(|m| m.indices.iter())
            .filter_map(|&i| ir.vertex(i).map(|v| v.palette_index))
            .collect()
    }

    /// A mesh's decals draw in the decal pass, after its lamps, which stay with the body; a
    /// decal in a joint turns with the part it marks, and only a decal and what lies under one
    /// are in a decal tie.
    #[test]
    fn a_meshs_decals_draw_in_the_decal_pass() {
        let ir = open_model_shape(&prop_with(
            decalled_mesh(),
            [0.0, 0.0, 0.0],
            [3.0, 1.0, 1.0],
            false,
        ));
        assert_eq!(drawn(&ir, true), [20, 21].into());
        assert_eq!(drawn(&ir, false), [10, 11, 12, 219].into());
        let ties: std::collections::BTreeSet<(u8, u8)> = ir
            .vertices
            .iter()
            .map(|v| (v.palette_index, v.decal_tie))
            .collect();
        assert_eq!(
            ties,
            [(10, 1), (11, 1), (12, 0), (20, 1), (21, 1), (219, 0)].into()
        );

        for word in [0x2000, 0x4000] {
            let posed = crate::sod::pose_joints(&ir, crate::sod::AngleBank::REST.with(0x14, word))
                .expect("posed");
            let moved: std::collections::BTreeSet<u8> = ir
                .vertices
                .iter()
                .zip(&posed.vertices)
                .filter(|(a, b)| !close3(a.position, b.position))
                .map(|(a, _)| a.palette_index)
                .collect();
            assert_eq!(moved, [11, 21].into(), "{word:#x}");
        }
    }

    /// Fitting a mesh into a box keeps which of its triangles are decals and what lies under
    /// them.
    #[test]
    fn fitted_keeps_a_meshs_decals() {
        let fitted = decalled_mesh().fitted([0.0; 3], [6.0, 2.0, 2.0]);
        assert_eq!(fitted.decals, 4);
        assert_eq!(fitted.under_decals, [0, 1, 2, 3]);
    }
}
