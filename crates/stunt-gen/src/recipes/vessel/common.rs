//! Shared geometry for the vessel builders.

use super::{Feature, Params};
use crate::parts::bands::{self, Patch};
use crate::parts::body::Section;
use crate::parts::paint::Paint;
use crate::prelude::*;
use crate::solid::{facing, rod, taper_box};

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

/// `solid` with a reversed-winding copy appended.
#[must_use]
pub(super) fn both_windings(solid: Solid) -> Solid {
    let mut reversed = solid.clone();
    for face in &mut reversed.faces {
        face.v.swap(1, 2);
    }
    let mut out = solid;
    out.append(reversed);
    out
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

/// A double-sided quad sail in the `x` plane.
#[must_use]
#[expect(
    clippy::too_many_arguments,
    reason = "the four sail corners are the caller's contract"
)]
pub(super) fn sail(
    b: Box3,
    x: f32,
    z_aft_bottom: f32,
    z_fore_bottom: f32,
    z_aft_top: f32,
    z_fore_top: f32,
    y_bottom: f32,
    y_top: f32,
    colour: Colour,
) -> Model {
    let quad = [
        at(b, x, y_bottom, z_aft_bottom),
        at(b, x, y_bottom, z_fore_bottom),
        at(b, x, y_top, z_fore_top),
        at(b, x, y_top, z_aft_top),
    ];
    let mut solid = facing(&quad, [1.0, 0.0, 0.0]);
    solid.append(facing(&quad, [-1.0, 0.0, 0.0]));
    single(solid, colour)
}

/// A double-sided triangular sail in the `x` plane.
#[must_use]
pub(super) fn triangle_sail(b: Box3, x: f32, corners: [[f32; 2]; 3], colour: Colour) -> Model {
    let points = corners.map(|[y, z]| at(b, x, y, z));
    let mut solid = facing(&points, [1.0, 0.0, 0.0]);
    solid.append(facing(&points, [-1.0, 0.0, 0.0]));
    single(solid, colour)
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
    let mut solid = facing(&left, [0.0, 0.0, 1.0]);
    solid.append(facing(&left, [0.0, 0.0, -1.0]));
    solid.append(facing(&right, [0.0, 0.0, 1.0]));
    solid.append(facing(&right, [0.0, 0.0, -1.0]));
    single(solid, colour)
}

/// Five thin horizontal battens across a sail.
#[must_use]
pub(super) fn battens(
    b: Box3,
    z_aft_bottom: f32,
    z_fore_bottom: f32,
    z_aft_top: f32,
    z_fore_top: f32,
    y_bottom: f32,
    y_top: f32,
) -> Model {
    let mut model = Model::new();
    for k in 0u8..5 {
        let t = f32::from(k + 1) / 6.0;
        let y = y_bottom + t * (y_top - y_bottom);
        let za = z_aft_bottom + t * (z_aft_top - z_aft_bottom);
        let zf = z_fore_bottom + t * (z_fore_top - z_fore_bottom);
        model.push(box_piece(
            b,
            0.485,
            0.515,
            y - 0.008,
            y + 0.008,
            za,
            zf,
            swatch::DARK_WOOD,
        ));
    }
    model
}

/// A two-sided flat pad with a smaller colour block at its centre.
#[must_use]
pub(super) fn marked_pad(b: Box3, colour: Colour, mark: Colour) -> Model {
    let mut pad = box_piece(b, 0.22, 0.78, 0.20, 0.23, 0.12, 0.30, colour);
    pad.push(box_piece(b, 0.42, 0.58, 0.23, 0.25, 0.19, 0.23, mark));
    pad
}
