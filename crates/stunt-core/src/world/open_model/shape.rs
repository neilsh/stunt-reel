//! The shapes that stand in for an island's props: their types, dressing and grounding.

use crate::anchor::AnchorPoint;
use crate::contracts::{NodeKind, SodModelIr, SodVertex, VisibilityCondition, arena_index};

use super::super::mesh::{IDENTITY_MATRIX, UP};
use super::super::open_hill::OpenHill;
use super::super::open_model_gen::generator_mesh;
use super::super::open_model_sprites::{open_model_sprite_extent, open_model_sprite_shape};
use super::super::stand_in::{HillModel, ShapeStandIns};
use super::fit::{OpenModelMesh, bounds, push_fitted_mesh, push_framed_mesh, triangle_normal};
use super::island::{Axis, OpenModelBox, push_box_shape};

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
    /// The authored mesh it draws as instead of a box, if any.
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

/// The shape drawing `p` in its colour, else its class colour: its mesh, sprite, flat quad or
/// box; a sprite-only stock shape (an explosion or smoke column) draws its sprite table instead.
#[must_use]
pub fn open_model_shape(p: &PropOpenModel) -> SodModelIr {
    if let Some(ir) = open_model_sprite_shape(p.id) {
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
        // A mesh's decals, drawn after the rest in the ordered decal pass (`[I5]`).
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

/// Appends one vertex with the fields an open model leaves zero.
pub(super) fn push_vertex(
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
pub(super) fn push_lamp(ir: &mut SodModelIr, position: [f32; 3], index: u8, scenery_class: u8) {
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
    if wheeled && prop.mesh.is_some() {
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

#[cfg(test)]
mod tests {
    use super::super::test_helpers::*;
    use super::*;
    use crate::contracts::{EmissiveMaterial, VERTEX_FLAG_NO_OUTLINE};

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

    /// A mesh's main and tail rotor joints keep their axes and pivots inside the box.
    #[test]
    fn jointed_meshes_turn_their_rotors_on_word_0x14() {
        use crate::world::{MeshJoint, PROPELLER_OPERAND};
        let prop = |mesh| PropOpenModel {
            id: 7,
            min: [-4.4, -0.2, -5.8],
            max: [4.4, 2.5, 6.9],
            class: PropClass::Plane,
            solid: false,
            pass_through: false,
            hide_inside: None,
            flat: false,
            sprite: false,
            mesh,
            colour: None,
            dressing: None,
            scatter: None,
        };
        let inside =
            |p: &PropOpenModel, q: [f32; 3]| (0..3).all(|i| p.min[i] <= q[i] && q[i] <= p.max[i]);

        // Longer in `z`, as the box is, so the fit gives it no quarter turn.
        let blade = [[0.2, 0.0, 0.0], [0.8, 0.0, 0.0], [0.5, 1.0, 1.0]];
        let joint = |triangles, pivot, axis| MeshJoint {
            triangles,
            pivot,
            axis,
            operand: PROPELLER_OPERAND,
        };
        let heli = prop(Some(OpenModelMesh {
            triangles: vec![(blade, 7), (blade, 7)],
            joints: vec![
                joint(0..1, [0.5, 0.94, 0.6], [0.0, -1.0, 0.0]),
                joint(1..2, [0.56, 0.58, 0.05], [1.0, 0.0, 0.0]),
            ],
            ..OpenModelMesh::default()
        }));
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
            dressing: None,
            scatter: None,
        };
        for v in &open_model_shape(&p).vertices {
            assert_eq!(v.true_colour, [0; 4]);
            assert_ne!(v.smooth_normal, [0; 4]);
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
            dressing: None,
            scatter: None,
        }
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
}
