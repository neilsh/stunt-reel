//! Shared geometry for the vessel builders.

use super::{Feature, Params};
use crate::parts::bands::{self, Patch};
use crate::parts::body::Section;
use crate::parts::paint::Paint;
use crate::prelude::*;
use crate::solid::{SideShading, ball, facet, facing, rod, taper_box};

/// One hull section as shares of the local box.
pub(super) const fn sec(
    at: f32,
    y0: f32,
    belt: f32,
    y1: f32,
    bottom: f32,
    shoulder: f32,
    top: f32,
) -> Section {
    Section {
        at,
        y0,
        belt,
        y1,
        bottom,
        shoulder,
        top,
    }
}

/// `hull` with its top raised to `level` where it lies lower: the flat main deck that films stand
/// props on. The sheer above `level` keeps its line.
pub(super) fn decked(hull: &[Section], level: f32) -> Vec<Section> {
    let raised = |s: Section| Section {
        y1: s.y1.max(level),
        ..s
    };
    let mut out = Vec::with_capacity(hull.len() + 2);
    for (i, &a) in hull.iter().enumerate() {
        out.push(raised(a));
        let Some(&b) = hull.get(i + 1) else { continue };
        let (from, to) = (a.y1 - level, b.y1 - level);
        // A section a hair off the level needs no ring of its own.
        if from * to < 0.0 && from.abs().min(to.abs()) > 1e-3 {
            // Where the sheer crosses the deck.
            let t = (level - a.y1) / (b.y1 - a.y1);
            let mix = |from: f32, to: f32| from + t * (to - from);
            out.push(Section {
                at: mix(a.at, b.at),
                y0: mix(a.y0, b.y0),
                belt: mix(a.belt, b.belt),
                y1: level,
                bottom: mix(a.bottom, b.bottom),
                shoulder: mix(a.shoulder, b.shoulder),
                top: mix(a.top, b.top),
            });
        }
    }
    out
}

/// The point of `b` at shares `(x, y, z)`.
pub(super) fn at(b: Box3, x: f32, y: f32, z: f32) -> [f32; 3] {
    b.point_at([x, y, z])
}

/// The sub-box of `b` between share ranges, or `None` when inverted.
pub(super) fn share_box(
    b: Box3,
    x0: f32,
    x1: f32,
    y0: f32,
    y1: f32,
    z0: f32,
    z1: f32,
) -> Option<Box3> {
    Box3::from_min_max(at(b, x0, y0, z0), at(b, x1, y1, z1)).ok()
}

/// One solid in `colour` as a model.
pub(super) fn single(solid: Solid, colour: Colour) -> Model {
    let mut model = Model::new();
    model.add(solid, colour, Look::Flat);
    model
}

/// `rings` lofted closed, or open-ended and drawn from both sides, with Gouraud shading.
#[must_use]
pub(super) fn round_piece(rings: &[Vec<[f32; 3]>], caps: Caps, colour: Colour) -> Model {
    let mut model = Model::new();
    let Ok(solid) = Solid::loft(rings, caps, SideShading::Smooth) else {
        return model;
    };
    let solid = if caps == Caps::Both {
        solid
    } else {
        solid.two_sided()
    };
    model.add(solid, colour, Look::Gouraud);
    model
}

/// A lofted piece in `colour`, faceted.
#[must_use]
pub(super) fn lofted(rings: &[Vec<[f32; 3]>], colour: Colour) -> Model {
    Solid::loft(rings, Caps::Both, SideShading::Faceted)
        .map_or_else(|_| Model::new(), |solid| single(solid, colour))
}

/// A two-sided flat polygon through share points of `b`.
#[must_use]
pub(super) fn sheet(b: Box3, corners: &[[f32; 3]], colour: Colour) -> Model {
    let points: Vec<[f32; 3]> = corners.iter().map(|&[x, y, z]| at(b, x, y, z)).collect();
    let normal = facet([
        points.first().copied().unwrap_or_default(),
        points.get(1).copied().unwrap_or_default(),
        points.get(2).copied().unwrap_or_default(),
    ]);
    single(facing(&points, normal).two_sided(), colour)
}

/// A rectangle in plan `[x0, x1, z0, z1]` with cut corners at share height `y`, pulled in by
/// the share `pull` on each side.
#[must_use]
pub(super) fn cut_ring(
    b: Box3,
    [x0, x1, z0, z1]: [f32; 4],
    y: f32,
    pull: [f32; 2],
) -> Vec<[f32; 3]> {
    const CUT: f32 = 0.26;
    let [px, pz] = [pull[0] * (x1 - x0), pull[1] * (z1 - z0)];
    let (x0, x1, z0, z1) = (x0 + px, x1 - px, z0 + pz, z1 - pz);
    let (cx, cz) = (CUT * (x1 - x0), CUT * (z1 - z0));
    [
        [x0 + cx, z0],
        [x1 - cx, z0],
        [x1, z0 + cz],
        [x1, z1 - cz],
        [x1 - cx, z1],
        [x0 + cx, z1],
        [x0, z1 - cz],
        [x0, z0 + cz],
    ]
    .map(|[x, z]| at(b, x, y, z))
    .to_vec()
}

/// A faceted ball of `radius` metres about share `(x, y, z)`, Gouraud shaded.
#[must_use]
pub(super) fn knob(b: Box3, [x, y, z]: [f32; 3], radius: f32, colour: Colour) -> Model {
    let mut model = Model::new();
    let solid = ball(BallTier::Ico)
        .scale([radius; 3])
        .translate(at(b, x, y, z));
    model.add(solid, colour, Look::Gouraud);
    model
}

/// `pieces` as one model, so a budget takes all of them or none.
#[must_use]
pub(super) fn together(pieces: impl IntoIterator<Item = Model>) -> Model {
    pieces.into_iter().fold(Model::new(), |mut model, piece| {
        model.push(piece);
        model
    })
}

/// A plain box in the share sub-box of `b`.
#[must_use]
#[expect(
    clippy::too_many_arguments,
    reason = "the six share bounds are the caller's contract"
)]
pub(super) fn box_piece(
    b: Box3,
    x0: f32,
    x1: f32,
    y0: f32,
    y1: f32,
    z0: f32,
    z1: f32,
    colour: Colour,
) -> Model {
    share_box(b, x0, x1, y0, y1, z0, z1).map_or_else(Model::new, |solid_box| {
        single(Solid::box_(solid_box), colour)
    })
}

/// A tapered box, with top insets `-x`, `+x`, `-z`, `+z`.
#[must_use]
#[expect(
    clippy::too_many_arguments,
    reason = "the six share bounds are the caller's contract"
)]
pub(super) fn taper_piece(
    b: Box3,
    x0: f32,
    x1: f32,
    y0: f32,
    y1: f32,
    z0: f32,
    z1: f32,
    insets: [f32; 4],
    colour: Colour,
) -> Model {
    share_box(b, x0, x1, y0, y1, z0, z1).map_or_else(Model::new, |solid_box| {
        single(taper_box(insets, true).fit_box(solid_box), colour)
    })
}

/// The requested paint or `fallback` when the row has no trim.
pub(super) fn trim_colour(p: &Params, fallback: Colour) -> Colour {
    p.trim.map_or(fallback, Paint::colour)
}

/// Whether the row names `feature`.
pub(super) fn has(p: &Params, feature: Feature) -> bool {
    p.features.contains(&feature)
}

/// Rods joining each pair in `ends`, of `radius`, in `colour`.
#[must_use]
pub(super) fn rods_piece(ends: &[([f32; 3], [f32; 3])], radius: f32, colour: Colour) -> Model {
    let mut model = Model::new();
    for &(a, b) in ends {
        let solid = rod(a, b, radius, 6);
        if solid.tris() > 0 {
            model.add(solid, colour, Look::Flat);
        }
    }
    model
}

/// A four-sided box with painted vertical faces and a plain top.
#[must_use]
pub(super) fn painted_box(b: Box3, bounds: [f32; 6], base: Colour, patches: &[Patch]) -> Model {
    let [x0, x1, y0, y1, z0, z1] = bounds;
    let Some(piece) = share_box(b, x0, x1, y0, y1, z0, z1) else {
        return Model::new();
    };
    let mut model = Model::new();
    for face in [BoxFace::N, BoxFace::S, BoxFace::E, BoxFace::W] {
        model.push(bands::paint(&piece.face_frame(face), base, patches));
    }
    let top = [
        at(b, x0, y1, z0),
        at(b, x1, y1, z0),
        at(b, x1, y1, z1),
        at(b, x0, y1, z1),
    ];
    model.add(facing(&top, [0.0, 1.0, 0.0]), base, Look::Flat);
    model
}

/// A double-sided triangular sail in the `x` plane.
#[must_use]
pub(super) fn triangle_sail(b: Box3, x: f32, corners: [[f32; 2]; 3], colour: Colour) -> Model {
    let points = corners.map(|[y, z]| at(b, x, y, z));
    single(facing(&points, [1.0, 0.0, 0.0]).two_sided(), colour)
}

/// A double-sided transverse sail with a straight head and a bowed, notched foot.
#[must_use]
#[expect(
    clippy::too_many_arguments,
    reason = "the sail's position, outline, billow and paint are the caller's contract"
)]
pub(super) fn transverse_sail(
    b: Box3,
    z: f32,
    y_bottom: f32,
    y_top: f32,
    bottom_half_width: f32,
    top_half_width: f32,
    notch: f32,
    billow: f32,
    colour: Colour,
) -> Model {
    let center_z = z + billow;
    let left = [
        at(b, 0.5 - bottom_half_width, y_bottom, z),
        at(b, 0.5 - top_half_width, y_top, z),
        at(b, 0.5, y_top, z),
        at(b, 0.5, y_bottom + notch, center_z),
    ];
    let right = [
        at(b, 0.5, y_bottom + notch, center_z),
        at(b, 0.5, y_top, z),
        at(b, 0.5 + top_half_width, y_top, z),
        at(b, 0.5 + bottom_half_width, y_bottom, z),
    ];
    let mut solid = facing(&left, [0.0, 0.0, 1.0]).two_sided();
    solid.append(facing(&right, [0.0, 0.0, 1.0]).two_sided());
    single(solid, colour)
}

/// The frame of a sloped face of `b`, from the share points of a corner and of the ends of its
/// `u` and `v` edges; it faces the way `u` cross `v` does.
#[must_use]
pub(super) fn face_frame(b: Box3, o: [f32; 3], u_end: [f32; 3], v_end: [f32; 3]) -> FaceFrame {
    let [x, y, z] = o;
    let corner = at(b, x, y, z);
    let edge = |[x, y, z]: [f32; 3]| {
        let [ex, ey, ez] = at(b, x, y, z);
        let [ox, oy, oz] = corner;
        [ex - ox, ey - oy, ez - oz]
    };
    FaceFrame {
        o: corner,
        u: edge(u_end),
        v: edge(v_end),
    }
}
