//! Wings, tailplane and fin as closed slabs, jet nacelles and their pylons, and the
//! propellers: the surfaces of today's builder, wings, fins and tailplanes flat-shaded
//! face by face so their edges read, the rest smooth.

use stunt_core::world::{
    Fuselage, Hull, PROPELLER_OPERAND, Panel, Pilot, Placed, PlacedEngine, PlacedTail, PlacedWing,
    Pose, Ramp, Ring, TailKind, wing_panels,
};

use crate::model::{Look, Model};
use crate::prelude::*;
use crate::solid::{Caps, Face, SideShading, dot, facet, unit};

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

/// Fixed light direction today's plane builder shades by: high, ahead and to the right.
const LIGHT: [f32; 3] = [0.37, 0.84, 0.40];

/// `colour` shaded for a face with unit `normal`, in one of eight steps from its dimmest
/// (edge-on to [`LIGHT`]) to itself (facing it or directly away, either side counting as
/// the front of a two-sided face), with a small lift so even black facets differ.
#[must_use]
pub(super) fn shaded(colour: Colour, normal: [f32; 3]) -> Colour {
    let n = unit(normal);
    let lit = (n[0] * LIGHT[0] + n[1] * LIGHT[1] + n[2] * LIGHT[2])
        .abs()
        .clamp(0.0, 1.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "lit times 8 rounds to 0..=8"
    )]
    let step = (lit * 8.0).round() as u8;
    shade_step(colour, step.min(8))
}

/// `colour` at shade `step` of 0..=8, as [`shaded`] quantises it.
#[must_use]
pub(super) fn shade_step(colour: Colour, step: u8) -> Colour {
    let q = f32::from(step.min(8)) / 8.0;
    let scaled = colour.scale(0.35 + 0.65 * q);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "q times 24 is at most 24"
    )]
    let lift = (q * 24.0).round() as u8;
    Colour(scaled.0.map(|c| c.max(lift)))
}

/// A flat-look model of `solid` with each face shaded by its facing, so a flat part's
/// edges read as today's builder shades them.
#[must_use]
pub(super) fn flat_model(solid: Solid, colour: Colour) -> Model {
    let colours = solid
        .faces
        .iter()
        .map(|&face| shaded(colour, facet(solid.corners(face))).0)
        .collect();
    let mut model = Model::new();
    model.add_painted(solid, colours, Look::Flat);
    model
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

/// One child model per panel of `wing`: a closed slab `0.02` of the box height thick,
/// flat-shaded face by face so its edges read.
#[must_use]
pub(super) fn wing_models(wing: &PlacedWing, b: Box3) -> Vec<Model> {
    let rise = 0.02 * b.height();
    wing_panels(wing)
        .into_iter()
        .map(|(_, _, corners)| {
            flat_model(
                slab(corners.map(|u| b.point_at(u)), [0.0, rise, 0.0]),
                paint(wing.paint),
            )
        })
        .collect()
}

/// Whether `tail` draws a tailplane.
#[must_use]
pub(super) fn has_tailplane(tail: &PlacedTail) -> bool {
    tail.tailplane_span > 0.0 && tail.tailplane_chord > f32::EPSILON
}

/// The upper-face `y` of the highest wing under `(x, zs)` below `below`, in unit shares.
fn wing_upper_under(wings: &[PlacedWing], x: f32, zs: [f32; 2], below: f32) -> Option<f32> {
    let mut best: Option<f32> = None;
    for wing in wings {
        for (_, _, panel) in wing_panels(wing) {
            let Some((u, leading, trailing)) = panel_chord_at(&panel, x) else {
                continue;
            };
            let (lo, hi) = (trailing.min(leading), trailing.max(leading));
            let overlap = [zs[0].max(lo), zs[1].min(hi)];
            if overlap[1] < overlap[0] {
                continue;
            }
            // A wing slab rises 0.02 of the box height above its lower face.
            let upper = panel_y_at(
                &panel,
                u,
                leading,
                trailing,
                overlap[0].midpoint(overlap[1]),
            ) + 0.02;
            if upper < below && best.is_none_or(|b| upper > b) {
                best = Some(upper);
            }
        }
    }
    best
}

/// The fins' inner faces in unit shares (root trailing, root leading, tip leading, tip
/// trailing corners): twin fins spread and leaning, a lone fin on the centreline, an
/// outboard twin fin with no tailplane dropping to the wing under it.
#[must_use]
pub(super) fn fin_quads(f: &Fuselage, tail: &PlacedTail, wings: &[PlacedWing]) -> Vec<Panel> {
    let z0 = tail.z;
    let half_span = tail.fin_spread * 0.5;
    let xs: &[f32] = match tail.kind {
        TailKind::None => &[],
        TailKind::Twin => &[0.5 - half_span, 0.5 + half_span],
        _ => &[0.5],
    };
    let no_tailplane = !has_tailplane(tail);
    xs.iter()
        .map(|&x| {
            let top = match tail.kind {
                TailKind::Twin if x < 0.5 => x - tail.fin_lean,
                TailKind::Twin => x + tail.fin_lean,
                _ => x,
            };
            let root_y = if no_tailplane && (x - 0.5).abs() > f.half_width {
                wing_upper_under(wings, x, [z0, z0 + tail.fin_chord], f.y).unwrap_or(f.y)
            } else {
                f.y
            };
            [
                [x, root_y, z0],
                [x, root_y, z0 + tail.fin_chord],
                [top, f.y + tail.fin_height, z0 + 0.35 * tail.fin_chord],
                [top, f.y + tail.fin_height, z0 + 0.05 * tail.fin_chord],
            ]
        })
        .collect()
}

/// The fin or fins and the tailplane models, as today: fin slabs off the centreline or
/// spread and leaning, and the tailplane at the fin's foot, on its top for a T-tail.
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
    let mut models = Vec::new();
    for quad in fin_quads(&f, &tail, &placed.wings) {
        // The slab is centred on its quad, so neither face lies in the quad's plane:
        // a fin at a tailplane's tip would otherwise share that plane with the
        // tailplane's tip edge face, and a centreline fin with a pylon plate there.
        let thick = 0.02 * b.width();
        models.push(flat_model(
            slab(
                quad.map(|u| {
                    let p = b.point_at(u);
                    [p[0] - 0.5 * thick, p[1], p[2]]
                }),
                [thick, 0.0, 0.0],
            ),
            paint(tail.paint),
        ));
    }
    if has_tailplane(&tail) {
        let y = match tail.kind {
            TailKind::T => f.y + tail.fin_height,
            _ => f.y,
        };
        let wing = PlacedWing {
            y,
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

/// The `z` of a cabane station at `z` under `wing`: a station through a seated pilot's
/// torso below that wing moves forward to just ahead of the torso (the torso and helmet
/// reach `0.07` of a body length ahead of the hips, and the strut is `0.005` thick in
/// `z`), never past the wing's leading edge at `wing.z`.
fn cabane_z(pilot: Option<Pilot>, wing: &PlacedWing, z: f32) -> f32 {
    let Some(pilot) = pilot.filter(|p| p.pose == Pose::Seated && p.at[1] < wing.y) else {
        return z;
    };
    let front = pilot.at[2] + 0.07 * pilot.size;
    let half_torso = 0.07 * pilot.size;
    if z < pilot.at[2] - half_torso - 0.005 || z > front + 0.005 {
        return z;
    }
    (front + 0.005 + 0.001).min(wing.z)
}

/// A pair of struts between each adjacent pair of stacked wings, as today, plus cabane
/// struts from the fuselage to any wing it clears when the plane carries struts.
#[must_use]
pub(super) fn struts_model(placed: &Placed, b: Box3) -> Model {
    let mut m = Model::new();
    for pair in placed.wings.windows(2) {
        let [first, second] = pair else { continue };
        let (lower, upper) = if first.y <= second.y {
            (first, second)
        } else {
            (second, first)
        };
        let x_reach = 0.35 * lower.span.min(upper.span);
        let z = upper.z - 0.5 * upper.chord[0];
        for side in [-1.0f32, 1.0] {
            let x = 0.5 + side * x_reach;
            m.push(box_model(
                b,
                [x - 0.005, lower.y, z - 0.005],
                [x + 0.005, upper.y, z + 0.005],
                paint(Ramp::Black),
                Look::Flat,
            ));
        }
    }
    // Cabane struts join the fuselage to a wing whose lower face clears its top, so
    // that wing does not float: from the fuselage centreline, inside it, up into the
    // wing's slab, two on each side of the centreline near the front and rear chord.
    if placed.struts
        && let Some(f) = placed.fuselage
    {
        let fuselage_top = f.y + f.half_height;
        let x_offset = 0.5 * f.half_width;
        for wing in &placed.wings {
            if wing.y <= fuselage_top {
                continue;
            }
            for side in [-1.0f32, 1.0] {
                let x = 0.5 + side * x_offset;
                for share in [0.25f32, 0.75] {
                    let z = cabane_z(placed.pilot, wing, wing.z - share * wing.chord[0]);
                    m.push(box_model(
                        b,
                        [x - 0.005, f.y, z - 0.005],
                        [x + 0.005, wing.y + 0.005, z + 0.005],
                        paint(Ramp::Black),
                        Look::Flat,
                    ));
                }
            }
        }
    }
    m
}

/// The cabin joining a lone high wing to a fuselage whose top it clears, as today;
/// `None` where the rule does not match.
#[must_use]
pub(super) fn cabin_model(placed: &Placed, f: &Fuselage, b: Box3) -> Option<Model> {
    if placed.wings.len() != 1 || placed.struts {
        return None;
    }
    let wing = placed.wings.first()?;
    if wing.y <= f.y + f.half_height {
        return None;
    }
    let lo_z = (wing.z - wing.chord[0]).max(f.z[0]);
    let hi_z = wing.z.min(f.z[1]);
    if hi_z <= lo_z {
        return None;
    }
    let half = 0.8 * f.half_width;
    Some(box_model(
        b,
        [0.5 - half, f.y, lo_z],
        [0.5 + half, wing.y + 0.005, hi_z],
        paint(f.paint),
        Look::Flat,
    ))
}

/// Whether `(x, zs)` at `axis_y` lies inside a hull section: its axis set into the hull.
#[must_use]
pub(super) fn hull_covers(hulls: &[Hull], x: f32, zs: [f32; 2], axis_y: f32) -> bool {
    let u = (x - 0.5).abs();
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    hulls.iter().any(|hull| {
        hull.stations.windows(2).any(|pair| {
            let [a, b] = pair else { return false };
            if u < a[0] || u > b[0] || b[0] <= a[0] {
                return false;
            }
            let t = (u - a[0]) / (b[0] - a[0]);
            let [_, le, te, crest, top, bottom] = core::array::from_fn(|i| {
                a.iter().zip(b).nth(i).map_or(0.0, |(&a, &b)| lerp(a, b, t))
            });
            if zs[1] < te.min(le) || zs[0] > te.max(le) {
                return false;
            }
            let z = zs[0].midpoint(zs[1]).clamp(te.min(le), te.max(le));
            let on = |ridge: f32| {
                if z >= crest {
                    if le > crest {
                        lerp(hull.edge, ridge, (le - z) / (le - crest))
                    } else {
                        ridge
                    }
                } else if crest > te {
                    lerp(ridge, hull.edge, (crest - z) / (crest - te))
                } else {
                    ridge
                }
            };
            on(bottom) <= axis_y && axis_y <= on(top)
        })
    })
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

/// Whether every corner of `corners` (unit shares) lies inside one fin quad sharing
/// their `x` band, so a stub plate through them is buried in that fin's slab.
fn stub_inside_fin(placed: &Placed, f: &Fuselage, corners: &[[f32; 3]; 4]) -> bool {
    let Some(tail) = placed.tail.filter(|t| t.kind != TailKind::None) else {
        return false;
    };
    let ex = corners[0][0];
    fin_quads(f, &tail, &placed.wings).iter().any(|quad| {
        if (ex - quad[0][0]).abs() > 0.02 {
            return false;
        }
        let poly: [[f32; 2]; 4] = quad.map(|p| [p[2], p[1]]);
        corners.iter().all(|c| {
            let p = [c[2], c[1]];
            let (mut pos, mut neg) = (false, false);
            for i in 0..4 {
                let a = poly[i];
                let b = poly[(i + 1) % 4];
                let cr = (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
                pos |= cr > 1e-9;
                neg |= cr < -1e-9;
            }
            !(pos && neg)
        })
    })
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
    // A nacelle already set into a wing, or into a hull, needs no pylon.
    let in_a_wing = placed.wings.iter().any(|wing| {
        wing_panels(wing).iter().any(|(_, _, panel)| {
            panel_chord_at(panel, ex).is_some_and(|(u, leading, trailing)| {
                let (lo, hi) = (trailing.min(leading), trailing.max(leading));
                back < hi
                    && ez > lo
                    && (panel_y_at(panel, u, leading, trailing, z0.midpoint(z1)) - ey).abs()
                        <= 0.8 * e.nacelle
            })
        })
    });
    if in_a_wing || hull_covers(&placed.hulls, ex, [back, ez], ey) {
        return None;
    }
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
    // A centreline stub lying inside a fin is buried in the fin's slab: drawing it
    // would only put its faces in the fin's planes.
    if stub_inside_fin(placed, &f, &corners) {
        return None;
    }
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

/// A propeller as a jointed child at `prop_z`, its spinner pointing `direction` along
/// `z` (`+1` forward at the nose, `-1` back for a pusher): a spinner cone and two thin
/// blades, turning on `+z` on the propeller word.
#[must_use]
pub(super) fn propeller_child(
    e: &PlacedEngine,
    b: Box3,
    aspect: f32,
    prop_z: f32,
    direction: f32,
) -> (Joint, Model) {
    let [ex, ey, _] = e.at;
    let rings: Vec<Vec<[f32; 3]>> = [
        Ring::from([prop_z, ey, e.radius * 0.3 * aspect, e.radius * 0.3]),
        Ring::from([prop_z + direction * 0.04, ey, 0.0, 0.0]),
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
