//! Vehicle body lofts, a truck cab and row-box heading.

use crate::colour::Colour;
use crate::model::{Look, Model};
use crate::parts::bands::{self, Patch};
use crate::solid::{Caps, SideShading, Solid, facing, taper_sides};
use crate::space::{Box3, BoxFace, FaceFrame, Frame, Side};

/// One cross-section of a lofted vehicle body, as shares of its box.
///
/// All three widths zero make a stem from `y0` to `y1`, or a pole when `y0 == y1` (a nose).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Section {
    /// Length share: 0 is the tail (`b.min().z`), 1 the nose (`b.max().z`).
    pub at: f32,
    /// Height share of the bottom edge.
    pub y0: f32,
    /// Height share of the belt line.
    pub belt: f32,
    /// Height share of the top edge.
    pub y1: f32,
    /// Half-width share of the bottom edge, about the box centre.
    pub bottom: f32,
    /// Half-width share of the belt line, about the box centre.
    pub shoulder: f32,
    /// Half-width share of the top edge, about the box centre.
    pub top: f32,
}

/// A faceted lofted body through `sections`, both ends capped, in `colour`.
///
/// Each section becomes a convex hexagon ring about the box centre, with `y0 <= belt <= y1`; a
/// ring stays convex when its `shoulder` half-width is at least the straight line between
/// `bottom` and `top` at the belt height. Fewer than two sections, a non-finite value or a loft
/// error gives an empty model.
#[must_use]
pub fn body(b: Box3, sections: &[Section], colour: Colour) -> Model {
    let mut model = Model::new();
    if sections.len() < 2 {
        return model;
    }
    let finite = sections.iter().all(|s| {
        [s.at, s.y0, s.belt, s.y1, s.bottom, s.shoulder, s.top]
            .iter()
            .all(|v| v.is_finite())
    });
    if !finite {
        return model;
    }
    let rings: Vec<Vec<[f32; 3]>> = sections.iter().map(|s| section_ring(b, *s)).collect();
    let Ok(solid) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) else {
        return model;
    };
    model.add(solid, colour, Look::Flat);
    model
}

/// The six-corner ring of `section` in `b`.
fn section_ring(b: Box3, s: Section) -> Vec<[f32; 3]> {
    let [x0, y0, z0] = b.min();
    let [x1, _, _] = b.max();
    let [w, h, l] = b.size();
    let cx = f32::midpoint(x0, x1);
    let half = w / 2.0;
    let at = z0 + s.at * l;
    let bottom = s.y0 * h + y0;
    let belt = s.belt * h + y0;
    let top = s.y1 * h + y0;
    vec![
        [cx - s.bottom * half, bottom, at],
        [cx + s.bottom * half, bottom, at],
        [cx + s.shoulder * half, belt, at],
        [cx + s.top * half, top, at],
        [cx - s.top * half, top, at],
        [cx - s.shoulder * half, belt, at],
    ]
}

/// Clamp a windscreen share to `0.0..=0.9`, reading a non-finite share as zero.
fn clamp_screen(screen: f32) -> f32 {
    if screen.is_finite() {
        screen.clamp(0.0, 0.9)
    } else {
        0.0
    }
}

/// The sloped `+z` face of a cab in `b` whose top edge is pulled back by `screen` of its length.
fn screen_frame(b: Box3, screen: f32) -> FaceFrame {
    let [x0, y0, _] = b.min();
    let [_, _, z1] = b.max();
    let [w, h, l] = b.size();
    let s = clamp_screen(screen);
    FaceFrame {
        o: [x0, y0, z1],
        u: [w, 0.0, 0.0],
        v: [0.0, h, -s * l],
    }
}

/// A truck cab in `b` whose `+z` windscreen slopes back by `screen` of the length (clamped to
/// `0.0..=0.9`), with `paint` bodywork and `glass` panes.
#[must_use]
pub fn cab(b: Box3, screen: f32, paint: Colour, glass: Colour) -> Model {
    let mut model = Model::new();
    let s = clamp_screen(screen);
    let [x0, y0, z0] = b.min();
    let [x1, y1, z1] = b.max();
    let [w, h, l] = b.size();
    let zsplit = z1 - s * l;
    let [_, _, back, _, top, floor] = taper_sides([0.0, 0.0, 0.0, s], true);
    let place = |p: [f32; 3]| [x0 + p[0] * w, y0 + p[1] * h, z0 + p[2] * l];
    for side in [back, top, floor] {
        model.add(side.map(place), paint, Look::Flat);
    }
    let screen_face = screen_frame(b, s);
    model.push(bands::paint(
        &screen_face,
        paint,
        &[Patch::new([0.08, 0.35, 0.92, 0.9], glass)],
    ));
    let east = b.face_frame(BoxFace::E).sub([s, 0.0, 1.0, 1.0]);
    let west = b.face_frame(BoxFace::W).sub([0.0, 0.0, 1.0 - s, 1.0]);
    for (rect, x, out) in [(east, x1, [1.0, 0.0, 0.0]), (west, x0, [-1.0, 0.0, 0.0])] {
        model.push(bands::paint(
            &rect,
            paint,
            &[Patch::new([0.12, 0.45, 0.88, 0.85], glass)],
        ));
        let triangle = [[x, y1, zsplit], [x, y0, z1], [x, y0, zsplit]];
        model.add(facing(&triangle, out), paint, Look::Flat);
    }
    model
}

/// The local box size `[width, height, length]`, nose `+z`, and yaw frame that turns a vehicle
/// built in it to face the row's `front` side.
///
/// `None` chooses the longer horizontal side, nose `+z` when `size[2] >= size[0]` else `+x`.
#[must_use]
pub fn heading(size: [f32; 3], front: Option<Side>) -> ([f32; 3], Frame) {
    let [sx, sy, sz] = size;
    let side = match front {
        Some(side) => side,
        None if sz >= sx => Side::N,
        None => Side::E,
    };
    let (width, length) = match side {
        Side::N | Side::S => (sx, sz),
        Side::E | Side::W => (sz, sx),
    };
    let deg = match side {
        Side::N => 0.0,
        Side::E => 90.0,
        Side::S => 180.0,
        Side::W => -90.0,
    };
    ([width, sy, length], Frame::yaw_deg(deg))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parts::assert_closed;

    const PAINT: Colour = Colour([200, 80, 75]);
    const GLASS: Colour = Colour([90, 160, 220]);

    fn all_inside(model: &Model, b: Box3) -> bool {
        let Some(bounds) = model.bounds() else {
            return false;
        };
        bounds
            .min()
            .iter()
            .zip(bounds.max())
            .zip(b.min().iter().zip(b.max()))
            .all(|((&lo, hi), (&b_lo, b_hi))| lo >= b_lo - 1e-4 && hi <= b_hi + 1e-4)
    }

    fn near(a: [f32; 3], b: [f32; 3]) -> bool {
        a.iter().zip(b).all(|(&x, y)| (x - y).abs() < 1e-5)
    }

    fn section(at: f32, bottom: f32, shoulder: f32, top: f32) -> Section {
        Section {
            at,
            y0: 135.0 / 1000.0,
            belt: 550.0 / 1000.0,
            y1: 900.0 / 1000.0,
            bottom,
            shoulder,
            top,
        }
    }

    #[test]
    fn a_section_loft_body_is_closed_inside_its_box() {
        let b = Box3::from_size([2.4, 1.5, 4.5]).expect("a valid box");
        let sections = [
            section(0.0, 0.35, 0.35, 0.25),
            section(0.08, 0.55, 0.55, 0.4),
            section(1.0, 0.45, 0.45, 0.3),
        ];
        let model = body(b, &sections, PAINT);
        assert_closed(&model);
        assert!(model.tris() > 0);
        assert!(all_inside(&model, b), "body inside its box");
        assert_eq!(body(b, &sections[..1], PAINT).tris(), 0, "one section");
    }

    #[test]
    fn a_hull_v_and_a_pole_nose_body_are_closed() {
        let b = Box3::from_size([2.4, 1.5, 4.5]).expect("a valid box");
        let hull = [
            Section {
                at: 0.05,
                y0: 0.05,
                belt: 0.4,
                y1: 0.8,
                bottom: 0.1,
                shoulder: 1.0,
                top: 0.8,
            },
            Section {
                at: 0.95,
                y0: 0.05,
                belt: 0.4,
                y1: 0.8,
                bottom: 0.1,
                shoulder: 1.0,
                top: 0.8,
            },
        ];
        let hull_model = body(b, &hull, PAINT);
        assert_closed(&hull_model);
        let nose = Section {
            at: 1.0,
            y0: 0.55,
            belt: 0.55,
            y1: 0.55,
            bottom: 0.0,
            shoulder: 0.0,
            top: 0.0,
        };
        let pole_sections = [
            Section {
                at: 0.0,
                y0: 0.1,
                belt: 0.55,
                y1: 0.9,
                bottom: 0.5,
                shoulder: 0.5,
                top: 0.35,
            },
            Section {
                at: 0.75,
                y0: 0.15,
                belt: 0.55,
                y1: 0.85,
                bottom: 0.45,
                shoulder: 0.45,
                top: 0.3,
            },
            nose,
        ];
        let pole_model = body(b, &pole_sections, PAINT);
        assert_closed(&pole_model);
        assert!(pole_model.tris() > 0);
    }

    #[test]
    fn heading_round_trips_all_fronts_and_both_long_axes() {
        let size = [4.07, 2.0, 7.23];
        for side in [Side::N, Side::S, Side::E, Side::W] {
            let (local, frame) = heading(size, Some(side));
            let (want_w, want_l) = match side {
                Side::N | Side::S => (size[0], size[2]),
                Side::E | Side::W => (size[2], size[0]),
            };
            assert!((local[0] - want_w).abs() < 1e-5, "{side:?} width");
            assert!((local[1] - size[1]).abs() < 1e-5, "{side:?} height");
            assert!((local[2] - want_l).abs() < 1e-5, "{side:?} length");
            let nose = frame.apply_vec([0.0, 0.0, 1.0]);
            assert!(near(nose, side.dir()), "{side:?} nose {nose:?}");
        }
        let (z_long, z_frame) = heading([4.0, 2.55, 7.07], None);
        assert_eq!(z_long, [4.0, 2.55, 7.07]);
        assert!(
            near(z_frame.apply_vec([0.0, 0.0, 1.0]), [0.0, 0.0, 1.0]),
            "z-long nose"
        );
        let (x_long, x_frame) = heading([7.07, 2.55, 4.0], None);
        assert_eq!(x_long, [4.0, 2.55, 7.07]);
        assert!(
            near(x_frame.apply_vec([0.0, 0.0, 1.0]), [1.0, 0.0, 0.0]),
            "x-long nose"
        );
    }

    #[test]
    fn a_cab_windscreen_slopes_out_and_up_inside_the_box() {
        let b = Box3::from_size([2.4, 2.0, 3.2]).expect("a valid box");
        let frame = screen_frame(b, 0.4);
        let normal = frame.normal();
        assert!(normal[2] > 0.0 && normal[1] > 0.0, "normal {normal:?}");
        let model = cab(b, 0.4, PAINT, GLASS);
        assert!(model.tris() > 0);
        assert!(all_inside(&model, b));
    }
}
