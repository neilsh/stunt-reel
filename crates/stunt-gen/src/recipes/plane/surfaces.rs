//! Wings, tailplane and fin as closed slabs, jet nacelles and their pylons, and the nose
//! propeller: the surfaces of today's builder, with every face on its own vertices so a
//! Gouraud look shades each face by its facing, as the classic look does.

use stunt_core::world::{
    PROPELLER_OPERAND, Panel, Placed, PlacedEngine, PlacedTail, PlacedWing, Ramp, Ring, TailKind,
    wing_panels,
};

use crate::model::{Look, Model};
use crate::prelude::*;
use crate::solid::{Caps, Face, SideShading, dot, facet};

use super::fuselage::ring_points;
use super::paint;

/// A closed slab swept from the quad `corners` by `offset`: six faces, each triangle on its
/// own vertices and marked smooth, wound outward.
#[must_use]
pub(super) fn slab(corners: [[f32; 3]; 4], offset: [f32; 3]) -> Solid {
    let mut quad = corners;
    // The base faces away from the sweep, whichever way round it was given.
    if dot(facet([quad[0], quad[1], quad[2]]), offset) > 0.0 {
        quad.reverse();
    }
    let [a, b, c, d] = quad;
    let lift = |p: [f32; 3]| [p[0] + offset[0], p[1] + offset[1], p[2] + offset[2]];
    let [ta, tb, tc, td] = [a, b, c, d].map(lift);
    let mut solid = Solid::default();
    for q in [
        [a, b, c, d],
        [td, tc, tb, ta],
        [a, ta, tb, b],
        [b, tb, tc, c],
        [c, tc, td, d],
        [d, td, ta, a],
    ] {
        for tri in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
            let n = facet(tri);
            if dot(n, n) <= 1e-12 {
                continue;
            }
            let base = u32::try_from(solid.verts.len()).unwrap_or(u32::MAX);
            solid.verts.extend(tri);
            solid.faces.push(Face {
                v: [base, base + 1, base + 2],
                smooth: true,
            });
        }
    }
    solid
}

/// A closed flat-shaded box between unit shares `lo` and `hi` of `b`, as a child model.
#[must_use]
pub(super) fn box_model(b: Box3, lo: [f32; 3], hi: [f32; 3], colour: Colour, look: Look) -> Model {
    let (p, q) = (b.point_at(lo), b.point_at(hi));
    let min = [p[0].min(q[0]), p[1].min(q[1]), p[2].min(q[2])];
    let max = [p[0].max(q[0]), p[1].max(q[1]), p[2].max(q[2])];
    let mut model = Model::new();
    if let Ok(bx) = Box3::try_new(min, max) {
        model.add(Solid::box_(bx), colour, look);
    }
    model
}

/// A panel's span share `u` at unit `x`, and its leading and trailing `z` there; `None` off
/// the panel (today's `panel_chord_at`).
#[must_use]
pub(super) fn panel_chord_at(panel: &Panel, x: f32) -> Option<(f32, f32, f32)> {
    let [inner, outer, _, _] = *panel;
    let span = outer[0] - inner[0];
    if span.abs() <= f32::EPSILON {
        return None;
    }
    let u = (x - inner[0]) / span;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let trailing_inner = panel[3][2];
    let trailing_outer = panel[2][2];
    Some((
        u,
        inner[2] + (outer[2] - inner[2]) * u,
        trailing_inner + (trailing_outer - trailing_inner) * u,
    ))
}

/// A panel's lower-face unit `y` at span share `u` and `z`, `z` clamped into its chord.
#[must_use]
pub(super) fn panel_y_at(panel: &Panel, u: f32, leading: f32, trailing: f32, z: f32) -> f32 {
    let clamped = z.clamp(trailing.min(leading), trailing.max(leading));
    let chord = leading - trailing;
    let v = if chord.abs() <= f32::EPSILON {
        0.0
    } else {
        (leading - clamped) / chord
    };
    let leading_y = panel[0][1] + (panel[1][1] - panel[0][1]) * u;
    let trailing_y = panel[3][1] + (panel[2][1] - panel[3][1]) * u;
    leading_y + (trailing_y - leading_y) * v
}

/// A panel's lower-face `y` and the `z` clamped into its chord at `(x, z)`, when `x` is on
/// the panel and `z` is at most `max_outside` past its chord.
#[must_use]
pub(super) fn panel_lower_at(
    panel: &Panel,
    x: f32,
    z: f32,
    max_outside: f32,
) -> Option<(f32, f32)> {
    let (u, leading, trailing) = panel_chord_at(panel, x)?;
    let (lo, hi) = (trailing.min(leading), trailing.max(leading));
    if (z < lo && lo - z > max_outside) || (z > hi && z - hi > max_outside) {
        return None;
    }
    let clamped = z.clamp(lo, hi);
    Some((panel_y_at(panel, u, leading, trailing, clamped), clamped))
}

/// `wings` lowest first.
#[must_use]
pub(super) fn wings_lowest_first(wings: &[PlacedWing]) -> Vec<&PlacedWing> {
    let mut sorted: Vec<&PlacedWing> = wings.iter().collect();
    sorted.sort_by(|a, b| a.y.total_cmp(&b.y));
    sorted
}

/// One child model per panel of `wing`: a closed slab `0.02` of the box height thick.
#[must_use]
pub(super) fn wing_models(wing: &PlacedWing, b: Box3) -> Vec<Model> {
    let rise = 0.02 * b.height();
    wing_panels(wing)
        .into_iter()
        .map(|(_, _, corners)| {
            let mut model = Model::new();
            model.add(
                slab(corners.map(|u| b.point_at(u)), [0.0, rise, 0.0]),
                paint(wing.paint),
                Look::Gouraud,
            );
            model
        })
        .collect()
}

/// The fin and tailplane models: a conventional fin slab and the tailplane wing, as today.
#[must_use]
pub(super) fn tail_models(placed: &Placed, b: Box3) -> Vec<Model> {
    let Some(tail) = placed.tail else {
        return Vec::new();
    };
    if tail.kind == TailKind::None {
        return Vec::new();
    }
    let Some(f) = placed.fuselage else {
        return Vec::new();
    };
    let PlacedTail {
        fin_height,
        fin_chord,
        z: z0,
        ..
    } = tail;
    let quad = [
        [0.5, f.y, z0],
        [0.5, f.y, z0 + fin_chord],
        [0.5, f.y + fin_height, z0 + 0.35 * fin_chord],
        [0.5, f.y + fin_height, z0 + 0.05 * fin_chord],
    ];
    let mut fin = Model::new();
    fin.add(
        slab(quad.map(|u| b.point_at(u)), [0.02 * b.width(), 0.0, 0.0]),
        paint(tail.paint),
        Look::Gouraud,
    );
    let mut models = vec![fin];
    if tail.tailplane_span > 0.0 && tail.tailplane_chord > f32::EPSILON {
        let wing = PlacedWing {
            y: f.y,
            z: tail.z + tail.tailplane_chord,
            span: tail.tailplane_span,
            chord: [tail.tailplane_chord, 0.6 * tail.tailplane_chord],
            sweep: 0.3 * tail.tailplane_chord,
            dihedral: 0.0,
            gull: None,
            paint: f.paint,
            pattern: None,
        };
        models.extend(wing_models(&wing, b));
    }
    models
}

/// Stations along a four-ring nacelle, back to front.
const FOUR_STATIONS: [f32; 4] = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0];

/// A nacelle loft of `radii` (shares of the engine's nacelle) from its back to its front.
/// `aspect` is the outer box's height-to-width ratio, held constant across fit passes so
/// a shrunk box cannot re-inflate the nacelle's width past it.
#[must_use]
pub(super) fn nacelle_model(e: &PlacedEngine, b: Box3, radii: [f32; 4], aspect: f32) -> Model {
    let [ex, ey, ez] = e.at;
    let back = ez - e.length;
    let rings: Vec<Vec<[f32; 3]>> = FOUR_STATIONS
        .into_iter()
        .zip(radii)
        .map(|(t, factor)| {
            let r = e.nacelle * factor;
            ring_points([back + (ez - back) * t, ey, r * aspect, r], b, ex)
        })
        .collect();
    let solid = Solid::loft(&rings, Caps::Both, SideShading::Smooth).unwrap_or_default();
    let mut model = Model::new();
    model.add(
        solid,
        e.paint.map_or_else(|| paint(Ramp::Grey), paint),
        Look::Gouraud,
    );
    model
}

/// A jet intake spike: a dark cone from just inside the nacelle front to a point ahead.
#[must_use]
pub(super) fn spike_model(e: &PlacedEngine, b: Box3, aspect: f32) -> Model {
    let [ex, ey, ez] = e.at;
    let r = e.nacelle * 0.9;
    let rings: Vec<Vec<[f32; 3]>> = [
        Ring::from([ez - 0.1 * e.spike, ey, r * aspect, r]),
        Ring::from([ez + e.spike, ey, 0.0, 0.0]),
    ]
    .into_iter()
    .map(|ring| ring_points(ring, b, ex))
    .collect();
    let solid = Solid::loft(&rings, Caps::Both, SideShading::Smooth).unwrap_or_default();
    let mut model = Model::new();
    model.add(solid, paint(Ramp::Black), Look::Gouraud);
    model
}

/// A jet nacelle's pylon: up to a wing above it, as today's under-wing case, else a stub to
/// the fuselage centreline.
#[must_use]
pub(super) fn pylon_model(e: &PlacedEngine, placed: &Placed, b: Box3) -> Option<Model> {
    let length = if e.length > f32::EPSILON {
        e.length
    } else {
        2.0 * e.nacelle.max(e.radius)
    };
    if length <= f32::EPSILON {
        return None;
    }
    let [ex, ey, ez] = e.at;
    let back = ez - length;
    let (z0, z1) = (back + 0.25 * length, back + 0.75 * length);
    let thickness = 0.006 * b.width();
    let grey = paint(Ramp::Grey);
    for wing in wings_lowest_first(&placed.wings) {
        for (_, _, panel) in wing_panels(wing) {
            let Some((u, leading, trailing)) = panel_chord_at(&panel, ex) else {
                continue;
            };
            let (lo, hi) = (trailing.min(leading), trailing.max(leading));
            let mid = z0.midpoint(z1).clamp(lo, hi);
            if panel_y_at(&panel, u, leading, trailing, mid) <= ey {
                continue;
            }
            let mut top = [z0.clamp(lo, hi), z1.clamp(lo, hi)];
            if top[1] - top[0] < 0.5 * (z1 - z0) {
                let want = (z1 - z0).min(hi - lo);
                top = if mid <= lo + f32::EPSILON {
                    [lo, lo + want]
                } else if mid >= hi - f32::EPSILON {
                    [hi - want, hi]
                } else {
                    [mid - 0.5 * want, mid + 0.5 * want]
                };
            }
            let corners = [
                [ex, ey, z0],
                [ex, ey, z1],
                [
                    ex,
                    panel_y_at(&panel, u, leading, trailing, top[1]) + 0.005,
                    top[1],
                ],
                [
                    ex,
                    panel_y_at(&panel, u, leading, trailing, top[0]) + 0.005,
                    top[0],
                ],
            ];
            let mut model = Model::new();
            model.add(
                slab(corners.map(|u| b.point_at(u)), [thickness, 0.0, 0.0]),
                grey,
                Look::Gouraud,
            );
            return Some(model);
        }
    }
    let f = placed.fuselage?;
    let corners = [[ex, ey, z0], [ex, ey, z1], [0.5, f.y, z1], [0.5, f.y, z0]];
    let dx = (0.5 - ex) * b.width();
    let dy = (f.y - ey) * b.height();
    let span = dx.hypot(dy);
    if span <= f32::EPSILON {
        return None;
    }
    let offset = [-dy / span * thickness, dx / span * thickness, 0.0];
    let mut model = Model::new();
    model.add(
        slab(corners.map(|u| b.point_at(u)), offset),
        grey,
        Look::Gouraud,
    );
    Some(model)
}

/// The nose propeller as a jointed child: a spinner cone and two thin blades, turning on
/// `+z` on the propeller word.
#[must_use]
pub(super) fn propeller_child(e: &PlacedEngine, b: Box3, aspect: f32) -> (Joint, Model) {
    let [ex, ey, prop_z] = e.at;
    let rings: Vec<Vec<[f32; 3]>> = [
        Ring::from([prop_z, ey, e.radius * 0.3 * aspect, e.radius * 0.3]),
        Ring::from([prop_z + 0.04, ey, 0.0, 0.0]),
    ]
    .into_iter()
    .map(|ring| ring_points(ring, b, ex))
    .collect();
    let dark = paint(Ramp::Black);
    let mut child = Model::new();
    child.add(
        Solid::loft(&rings, Caps::Both, SideShading::Smooth).unwrap_or_default(),
        dark,
        Look::Gouraud,
    );
    let half_thickness = 0.0025;
    let half_width = 0.005;
    let half_x = e.radius * aspect;
    child.push(box_model(
        b,
        [ex - half_width, ey - e.radius, prop_z - half_thickness],
        [ex + half_width, ey + e.radius, prop_z + half_thickness],
        dark,
        Look::Flat,
    ));
    child.push(box_model(
        b,
        [ex - half_x, ey - half_width, prop_z - half_thickness],
        [ex + half_x, ey + half_width, prop_z + half_thickness],
        dark,
        Look::Flat,
    ));
    (
        Joint {
            pivot: b.point_at([ex, ey, prop_z]),
            axis: [0.0, 0.0, 1.0],
            operand: PROPELLER_OPERAND,
        },
        child,
    )
}
