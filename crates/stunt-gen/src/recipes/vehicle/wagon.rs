//! The airship of the vehicle recipe.

use super::{Cx, round_piece};
use crate::prelude::*;

/// The envelope's `[length share, radius share]` stations from tail to nose.
const ENVELOPE: [[f32; 2]; 8] = [
    [0.0, 0.04],
    [0.06, 0.30],
    [0.20, 0.74],
    [0.33, 1.0],
    [0.66, 1.0],
    [0.84, 0.76],
    [0.95, 0.40],
    [1.0, 0.0],
];

/// A flat tail fin: `points` are shares of the local box in the plane of `axis`, `thick` shares
/// about `level` across it.
fn fin(cx: &Cx, axis: Axis, level: f32, points: &[[f32; 2]], colour: Colour) -> Model {
    let mut model = Model::new();
    let [x0, y0, z0] = cx.b.min();
    let [w, h, l] = cx.b.size();
    // A horizontal fin's outline is (x, z); an upright one's is (y, z).
    let flat = matches!(axis, Axis::Y);
    let metres: Vec<[f32; 2]> = points
        .iter()
        .map(|&[across, along]| {
            let across = if flat {
                x0 + across * w
            } else {
                y0 + across * h
            };
            [across, z0 + along * l]
        })
        .collect();
    let (mid, thick) = if flat {
        (y0 + level * h, 0.03 * h)
    } else {
        (x0 + level * w, 0.02 * w)
    };
    let Ok(profile) = Profile::poly(&metres) else {
        return model;
    };
    let range = mid - thick / 2.0..mid + thick / 2.0;
    if let Ok(solid) = Solid::extrude(&profile, axis, range, Caps::Both) {
        model.add(solid, colour, Look::Flat);
    }
    model
}

/// A white-or-grey elongated airship: a round envelope with pointed ends, three tail fins and two
/// thin rings, with nothing hung under it.
pub(super) fn airship(cx: &Cx) -> Vec<Model> {
    let paint = cx.paint;
    let sides = if cx.detail.facets <= 4 { 8 } else { 16 };
    let centre = [0.5, 0.43];
    let half = [0.40, 0.43];
    let mut pieces = vec![round_piece(cx, centre, half, &ENVELOPE, sides, paint)];
    let fin_colour = paint.darker(0.08);
    for tip in [0.0, 1.0] {
        let root = 0.5 + (tip - 0.5) * 0.30;
        pieces.push(fin(
            cx,
            Axis::Y,
            0.435,
            &[[tip, 0.0], [tip, 0.12], [root, 0.24], [root, 0.03]],
            fin_colour,
        ));
    }
    pieces.push(fin(
        cx,
        Axis::X,
        0.5,
        &[[1.0, 0.0], [1.0, 0.11], [0.62, 0.22], [0.62, 0.03]],
        fin_colour,
    ));
    for z in [0.33, 0.66] {
        pieces.push(round_piece(
            cx,
            centre,
            half.map(|r| r * 1.012),
            &[[z - 0.006, 1.0], [z + 0.006, 1.0]],
            sides,
            paint.darker(0.15),
        ));
    }
    pieces
}
