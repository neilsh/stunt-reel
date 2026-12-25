//! Clean-room low-poly plane open models (issues #1850, #1884): a plane described by our own
//! [`PlaneSpec`] of parts in a unit box, built and fitted to a plane prop's measured box; the
//! prop and jet presets stand in for planes `planes.toml` has no row for. No game geometry.

mod build;
mod glyphs;
mod markings;
mod presets;
mod resolve;
mod spec;

pub(super) use build::{Built, push_spec as push_plane};
pub use build::{Panel, fuselage_rings, wing_panels};
pub use glyphs::{stroke_quads, text_width};
#[expect(
    unreachable_pub,
    reason = "the presets are re-exported through the private plane module"
)]
pub use presets::{jet_preset, prop_preset};
pub use resolve::{
    Placed, PlacedCanopy, PlacedDome, PlacedEngine, PlacedRider, PlacedTail, PlacedWing, place,
};
pub use spec::{
    Canopy, CanopyKind, Code, CodeError, Dome, Engine, EngineKind, EngineOn, EnginePart, Fuselage,
    Gear, Hull, Insignia, InsigniaKind, InsigniaOn, Markings, Nose, PanelLines, Pilot, PlaneSpec,
    Pose, Profile, Ramp, Rider, Tail, TailKind, Wing, WingPattern,
};

use super::open_model::{
    FLAGS_TWO_SIDED, OpenModelBox, PropOpenModel, box_faces, face_normal, push_quad, push_triangle,
};
use crate::contracts::arena_index;
use crate::contracts::shape::{GouraudPolygon, SodModelIr, SodVertex, VERTEX_FLAG_DISC};

/// Which plane model a plane prop draws as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaneKind {
    /// Straight wing, propeller at the nose.
    Prop,
    /// Swept wing, pointed nose.
    Jet,
}

impl PlaneKind {
    /// The preset plane this kind draws as.
    #[must_use]
    pub fn spec(self) -> PlaneSpec {
        match self {
            Self::Prop => prop_preset(),
            Self::Jet => jet_preset(),
        }
    }
}

/// A palette ramp a part is shaded on (`[I3]`): its first index, and the levels its faces span
/// from edge-on to facing [`LIGHT`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Paint {
    pub(super) base: u8,
    pub(super) dim: u8,
    pub(super) bright: u8,
}

/// The body: the 32-level grey ramp, levels 12 to 31.
pub(super) const BODY: Paint = Paint {
    base: 32,
    dim: 12,
    bright: 31,
};

/// The canopy: the dark end of the grey ramp.
pub(super) const GLASS: Paint = Paint {
    base: 32,
    dim: 0,
    bright: 6,
};

/// The propeller and exhaust: the upper shadow ramp, about as dark as the canopy's darkest greys.
pub(super) const DARK: Paint = Paint {
    base: 0,
    dim: 6,
    bright: 9,
};

/// One cross-section of a lofted body: unit-box `z`, centre `y`, and half-width and half-height.
pub type Ring = [f32; 4];

/// The prop plane's main wheels: unit-box centre of each, on axles along `x`.
pub const PROP_WHEELS: [[f32; 3]; 2] = [[0.36, 0.07, 0.72], [0.64, 0.07, 0.72]];

/// A wheel's radius as a share of the box's height.
pub const WHEEL_RADIUS: f32 = 0.07;

/// The main legs' `x` and foot, each centred on its wheel; the builder sets each top and `z`.
pub const PROP_LEGS: [([f32; 3], [f32; 3]); 2] = [
    ([0.35, 0.07, 0.715], [0.37, 0.30, 0.725]),
    ([0.63, 0.07, 0.715], [0.65, 0.30, 0.725]),
];

/// Rim corners of an open-model wheel disc.
const WHEEL_SEGMENTS: usize = 16;

/// The tyres: the dark end of the shadow ramp.
const TYRE: Paint = Paint {
    base: 0,
    dim: 2,
    bright: 4,
};

/// Sides of a lofted body's cross-section.
pub const RING_SIDES: usize = 8;

/// The bank operand whose word is a propeller's phase, which every prop plane's `ROTZ` reads
/// (`stuntreel sod-census --rot`).
pub const PROPELLER_OPERAND: u16 = 0x14;

/// The bank operand whose word is film variable 12, the landing gear's angle
/// (`research/playone-exe/angle-bank.md` § 5.1).
pub const GEAR_OPERAND: u16 = 0x18;

/// The negation of [`GEAR_OPERAND`], for the gear leg mirrored across the centreline
/// (`research/playone-exe/angle-bank.md` § 5.1).
pub const GEAR_MIRROR_OPERAND: u16 = 0x1A;

/// The point at unit-box `u` in `p`'s box, in model metres.
#[must_use]
pub(super) fn unit_to_box(p: &PropOpenModel, u: [f32; 3]) -> [f32; 3] {
    [
        p.min[0] + u[0] * (p.max[0] - p.min[0]),
        p.min[1] + u[1] * (p.max[1] - p.min[1]),
        p.min[2] + u[2] * (p.max[2] - p.min[2]),
    ]
}

/// Appends the unit-box cuboid `(lo, hi)`, placed by `place`, lit on `paint`.
pub(super) fn push_box(
    ir: &mut SodModelIr,
    place: &impl Fn([f32; 3]) -> [f32; 3],
    (lo, hi): ([f32; 3], [f32; 3]),
    paint: Paint,
) {
    let b = OpenModelBox {
        min: place(lo),
        max: place(hi),
        open: None,
        wall: 0.0,
        colour: paint.base,
    };
    for face in box_faces(&b) {
        push_lit(ir, face, paint);
    }
}

/// Appends a closed loft through unit-box `rings` (each `[z, y, half_width, half_height]`,
/// centred on `x = 0.5`, in either order along `z`), placed by `place`: sides and the last ring's
/// cap on `paint`, the first ring's cap on `tail_cap`.
pub(super) fn push_loft(
    ir: &mut SodModelIr,
    place: &impl Fn([f32; 3]) -> [f32; 3],
    rings: &[Ring],
    paint: Paint,
    tail_cap: Paint,
) {
    // The faces below wind by the rings running tail to nose.
    let nose_first = rings
        .first()
        .zip(rings.last())
        .is_some_and(|(first, last)| first[0] > last[0]);
    let mut rings = rings.to_vec();
    let mut caps = [tail_cap, paint];
    if nose_first {
        rings.reverse();
        caps.reverse();
    }
    let ring_at = |[z, y, rx, ry]: Ring| -> [[f32; 3]; RING_SIDES] {
        core::array::from_fn(|i| {
            #[expect(clippy::cast_precision_loss, reason = "i and RING_SIDES are below 8")]
            let a = core::f32::consts::TAU * i as f32 / RING_SIDES as f32;
            place([0.5 + rx * a.cos(), y + ry * a.sin(), z])
        })
    };
    let placed: Vec<_> = rings.iter().map(|&r| ring_at(r)).collect();
    // The box's metres per unit along x and y, to turn a ring's unit half-sizes into metres.
    let origin = place([0.0; 3]);
    let scale_x = place([1.0, 0.0, 0.0])[0] - origin[0];
    let scale_y = place([0.0, 1.0, 0.0])[1] - origin[1];
    // The smooth normal at a ring's corner `i`: the ellipse's outward normal, or none on a
    // point ring.
    let smooth = |&[_, _, rx, ry]: &Ring, i: usize| -> Option<[f32; 3]> {
        let (half_x, half_y) = (rx * scale_x, ry * scale_y);
        if half_x.abs() < 1e-6 || half_y.abs() < 1e-6 {
            return None;
        }
        #[expect(clippy::cast_precision_loss, reason = "i and RING_SIDES are below 8")]
        let a = core::f32::consts::TAU * (i % RING_SIDES) as f32 / RING_SIDES as f32;
        let (x, y) = (a.cos() / half_x, a.sin() / half_y);
        let length = x.hypot(y);
        Some([x / length, y / length, 0.0])
    };
    for (segment, (back, front)) in placed.iter().zip(placed.iter().skip(1)).enumerate() {
        let (Some(back_ring), Some(front_ring)) =
            (rings.get(segment), rings.get(segment.saturating_add(1)))
        else {
            continue;
        };
        for i in 0..RING_SIDES {
            let next = i.saturating_add(1) % RING_SIDES;
            let (Some(&b0), Some(&b1), Some(&f0), Some(&f1)) =
                (back.get(i), back.get(next), front.get(i), front.get(next))
            else {
                continue;
            };
            // Start the quad at a corner whose first triangle has area, so a segment from a
            // point ring still takes its own normal.
            let point_back = b0.iter().zip(b1).all(|(a, b)| (a - b).abs() < 1e-6);
            let (quad, corners) = if point_back {
                (
                    [b1, f1, f0, b0],
                    [
                        (back_ring, next),
                        (front_ring, next),
                        (front_ring, i),
                        (back_ring, i),
                    ],
                )
            } else {
                (
                    [b0, b1, f1, f0],
                    [
                        (back_ring, i),
                        (back_ring, next),
                        (front_ring, next),
                        (front_ring, i),
                    ],
                )
            };
            let face = face_normal(quad);
            let normals = corners.map(|(ring, k)| smooth(ring, k).unwrap_or(face));
            push_smooth(ir, quad, normals, paint);
        }
    }
    let [back_paint, front_paint] = caps;
    for (cap, cap_paint, back) in [
        (placed.first(), back_paint, true),
        (placed.last(), front_paint, false),
    ] {
        let Some([hub, rest @ ..]) = cap else {
            continue;
        };
        for (&a, &b) in rest.iter().zip(rest.iter().skip(1)) {
            // The rings turn one way, so the back cap takes them the other way to face back.
            let quad = if back {
                [*hub, b, a, a]
            } else {
                [*hub, a, b, b]
            };
            push_lit(ir, quad, cap_paint);
        }
    }
}

/// Appends `quad` flat-shaded on `paint` as [`push_lit`] does, and as a Gouraud polygon whose
/// corners take their shades from `normals`, so a lofted body shades smoothly across its faces.
pub(super) fn push_smooth(
    ir: &mut SodModelIr,
    quad: [[f32; 3]; 4],
    normals: [[f32; 3]; 4],
    paint: Paint,
) {
    let first = arena_index(ir.vertices.len());
    let fan = arena_index(ir.indices.len());
    push_lit(ir, quad, paint);
    // Three corners where `push_lit` stored a triangle.
    let end = arena_index(ir.vertices.len());
    let normals = drawn_order(normals);
    let count = end.saturating_sub(first) as usize;
    ir.gouraud.push(GouraudPolygon {
        corners: (first..end).collect(),
        values: normals
            .iter()
            .take(count)
            .map(|&n| shade_8_8(n, paint))
            .collect(),
        normals: normals.iter().take(count).copied().collect(),
        flat: None,
        indices: fan..arena_index(ir.indices.len()),
    });
}

/// [`shade`]'s level for a unit `normal` on `paint` as an 8.8 Gouraud value, keeping the
/// fraction between levels.
#[must_use]
pub(super) fn shade_8_8(normal: [f32; 3], paint: Paint) -> u16 {
    let lit = (normal[0] * LIGHT[0] + normal[1] * LIGHT[1] + normal[2] * LIGHT[2]).abs();
    let span = f32::from(paint.bright.saturating_sub(paint.dim));
    let level = f32::from(paint.base) + f32::from(paint.dim) + span * lit.clamp(0.0, 1.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "level is a palette index below 256, so times 256 fits u16"
    )]
    let value = (level * 256.0).round().min(f32::from(u16::MAX)) as u16;
    value
}

/// Fixed light direction the plane models are shaded by: high, ahead and to the right.
pub(super) const LIGHT: [f32; 3] = [0.37, 0.84, 0.40];

/// The index on `paint`'s ramp of a face with unit `normal`: its dim level edge-on to [`LIGHT`]
/// up to its bright level facing it or directly away, either side counting as the front of a
/// two-sided face.
#[must_use]
pub(super) fn shade(normal: [f32; 3], paint: Paint) -> u8 {
    let lit = (normal[0] * LIGHT[0] + normal[1] * LIGHT[1] + normal[2] * LIGHT[2]).abs();
    let span = f32::from(paint.bright.saturating_sub(paint.dim));
    let step = (span * lit.clamp(0.0, 1.0)).round();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "step is clamped to 0..=span, below 32"
    )]
    let step = step as u8;
    paint.base.saturating_add(paint.dim).saturating_add(step)
}

/// A quad's corners reordered to wind the other way, its first triangle keeping its three
/// corners, so one with an area stays first.
fn drawn_order<T>([a, b, c, d]: [T; 4]) -> [T; 4] {
    [c, b, a, d]
}

/// Appends `quad`, given anticlockwise seen from outside, on `paint`'s ramp by its facing, which
/// the Mode 13h look draws as is; left unmarked as pre-shaded so the modern look lights it by its
/// normal too. It is stored wound clockwise, the side the pipeline draws, its normal outward.
///
/// A quad whose last corner repeats a neighbour is stored as one triangle: the outline pass draws
/// the edges of a triangle with no area unlit and from both sides (#3186).
#[expect(
    clippy::float_cmp,
    reason = "a repeated corner is the same computed value"
)]
pub(super) fn push_lit(ir: &mut SodModelIr, quad: [[f32; 3]; 4], paint: Paint) {
    let normal = face_normal(quad);
    let colour = shade(normal, paint);
    let drawn = drawn_order(quad);
    let [a, b, c, d] = drawn;
    if d == a || d == c {
        push_triangle(ir, [a, b, c], normal, colour, FLAGS_TWO_SIDED, 0);
    } else {
        push_quad(ir, drawn, normal, colour, FLAGS_TWO_SIDED, 0);
    }
}

/// Appends `corners` as a closed slab swept by `offset`, so it fills from every side as a box
/// does; a lone quad drew only its outline from below.
pub(super) fn push_slab(
    ir: &mut SodModelIr,
    corners: [[f32; 3]; 4],
    offset: [f32; 3],
    paint: Paint,
) {
    let lift = |c: [f32; 3]| [c[0] + offset[0], c[1] + offset[1], c[2] + offset[2]];
    let mut corners = corners;
    // The base faces away from the sweep, whichever way round it was given.
    let normal = face_normal(corners);
    if normal[0] * offset[0] + normal[1] * offset[1] + normal[2] * offset[2] > 0.0 {
        corners.reverse();
    }
    let [a, b, c, d] = corners;
    let top = corners.map(lift);
    let [ta, tb, tc, td] = top;
    for quad in [
        corners,
        [td, tc, tb, ta],
        [a, ta, tb, b],
        [b, tb, tc, c],
        [c, tc, td, d],
        [d, td, ta, a],
    ] {
        push_lit(ir, quad, paint);
    }
}

/// Appends an `OP_PERFDISK`-style disc of `radius` metres about `centre`, upright and facing
/// along `x`, wound both ways: a [`VERTEX_FLAG_DISC`] fan whose corners' normals point to the
/// centre, so the renderer draws it as a disc as it does a game wheel.
pub(super) fn push_wheel(ir: &mut SodModelIr, centre: [f32; 3], radius: f32) {
    let colour = shade([1.0, 0.0, 0.0], TYRE);
    let rim: [[f32; 3]; WHEEL_SEGMENTS] = core::array::from_fn(|i| {
        #[expect(
            clippy::cast_precision_loss,
            reason = "i and WHEEL_SEGMENTS are below 16"
        )]
        let a = core::f32::consts::TAU * i as f32 / WHEEL_SEGMENTS as f32;
        [
            centre[0],
            centre[1] + radius * a.sin(),
            centre[2] + radius * a.cos(),
        ]
    });
    for reversed in [false, true] {
        let start = arena_index(ir.vertices.len());
        let corners: Vec<[f32; 3]> = if reversed {
            rim.iter().rev().copied().collect()
        } else {
            rim.to_vec()
        };
        for position in corners {
            ir.vertices.push(SodVertex {
                position,
                normal: [
                    centre[0] - position[0],
                    centre[1] - position[1],
                    centre[2] - position[2],
                ],
                palette_index: colour,
                flags: VERTEX_FLAG_DISC,
                scenery_class: 0,
                decal_tie: 0,
                list_rank: 0,
                floor_bias: 0.0,
                true_colour: [0; 4],
                smooth_normal: [0; 4],
            });
        }
        for i in 1..arena_index(WHEEL_SEGMENTS).saturating_sub(1) {
            ir.indices.extend_from_slice(&[
                start,
                start.saturating_add(i),
                start.saturating_add(i).saturating_add(1),
            ]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lofted_body_is_gouraud_shaded_on_its_ramp() {
        let mut ir = SodModelIr::new("loft");
        let rings: [Ring; 3] = [
            [0.0, 0.5, 0.0, 0.0],
            [0.5, 0.5, 0.2, 0.3],
            [1.0, 0.5, 0.0, 0.0],
        ];
        push_loft(&mut ir, &|u| u, &rings, BODY, DARK);
        assert_eq!(
            ir.gouraud.len(),
            2 * RING_SIDES,
            "one polygon per side quad"
        );
        let lowest = u16::from(BODY.base + BODY.dim) << 8;
        let highest = u16::from(BODY.base + BODY.bright) << 8;
        for polygon in &ir.gouraud {
            // A segment that ends in a point is one triangle, so none has a zero-area half.
            assert_eq!(polygon.corners.len(), 3);
            assert_eq!(polygon.indices.len(), 3);
            for &value in &polygon.values {
                assert!((lowest..=highest).contains(&value), "{value:#x}");
            }
        }
        let values: std::collections::BTreeSet<_> = ir
            .gouraud
            .iter()
            .flat_map(|p| p.values.iter().copied())
            .collect();
        assert!(
            values.len() > 2,
            "corners shade differently around the body"
        );
    }

    #[test]
    fn a_face_toward_the_light_is_brighter_than_one_edge_on() {
        assert_eq!(shade([0.84, -0.37, 0.0], BODY), 44, "edge-on");
        assert_eq!(shade(LIGHT, BODY), 63);
        assert_eq!(
            shade(LIGHT.map(|v| -v), BODY),
            63,
            "the back of a two-sided face"
        );
        let fin = Paint {
            base: 16,
            dim: 7,
            bright: 13,
        };
        assert_eq!(shade(LIGHT, fin), 29, "the fin's brightest red");
    }
}
