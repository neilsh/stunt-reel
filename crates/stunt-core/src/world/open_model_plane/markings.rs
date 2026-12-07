//! A plane's painted markings (#1962): national insignia, fin flash and band, cheatline and
//! wingtips, appended after its parts in the ordered decal pass (`[I5]`): fuselage and fin
//! markings in the planes of the faces they paint, wing markings [`WING_LIFT`] above the wing.
//! Our own designs, after photographs of the real aircraft; no game art.

use super::build::{Panel, fin_quads, fuselage_rings, ramp, wing_panels, wing_rise};
use super::resolve::Placed;
use super::{
    CanopyKind, InsigniaKind, InsigniaOn, Markings, PropOpenModel, RING_SIDES, Ramp, Ring,
    SodModelIr, SodVertex, arena_index, shade, unit_to_box,
};
use crate::world::open_model::FLAGS_TWO_SIDED;

/// Corners of an insignia's discs.
const DISC_SIDES: usize = 16;

/// The share of a face's narrower size an insignia's radius takes.
const INSIGNIA_FILL: f32 = 0.42;

/// The share of the distance from an insignia's centre to its face's nearest edge that its
/// radius may take, so it never hangs past the face.
const EDGE_MARGIN: f32 = 0.9;

/// The span share, from root to tip of the outer panel, where a wing's insignia is centred.
const WING_INSIGNIA_AT: f32 = 0.7;

/// The span share of the outer panel where painted wingtips start.
const WINGTIP_FROM: f32 = 0.85;

/// How far wing markings stand above the wing's upper face, as a share of the wing's thickness.
/// A workaround: lying in the wing's plane, one wing's insignia lost to the wing (#1973).
const WING_LIFT: f32 = 0.5;

/// The share across a fuselage side face, from its widest edge, that cabin windows span.
const WINDOW_BAND: [f32; 2] = [0.38, 0.58];

/// The distance from one cabin window to the next, as a share of the box's length.
const WINDOW_PITCH: f32 = 0.018;

/// The share across a fuselage side face, from its widest edge, that the cheatline spans.
const CHEATLINE: [f32; 2] = [0.08, 0.32];

/// Appends `spec`'s markings, fitted to `p`'s box, as flat polygons on the faces they paint.
pub(super) fn push_markings(ir: &mut SodModelIr, p: &PropOpenModel, spec: &Placed) {
    let m: &Markings = &spec.markings;
    let windows = spec
        .canopy
        .filter(|c| c.kind == CanopyKind::Windows)
        .map(|c| c.z);
    if m.is_empty() && windows.is_none() {
        return;
    }
    let place = |u: [f32; 3]| unit_to_box(p, u);
    let insignia = m.insignia.as_ref().filter(|i| !i.colours.is_empty());
    if let Some(f) = &spec.fuselage {
        let rings = fuselage_rings(f);
        // Face 0 spans 0° to 45° round the right side, face 3 135° to 180° round the left: the
        // upper half of each side, widest edge at 0° and 180°.
        for (face, widest_first) in [(0, true), (3, false)] {
            let quads = side_faces(&rings, face, &place);
            // The insignia's segment, and the span of `s` it covers there.
            let mut gap: Option<(usize, [f32; 2])> = None;
            if let Some(ins) = insignia
                && ins.on != InsigniaOn::Wings
            {
                let station = f.z[0] + (f.z[1] - f.z[0]) * ins.along.clamp(0.0, 1.0);
                let segment = rings.windows(2).position(|pair| match pair {
                    [back, front] => back[0] <= station && station <= front[0],
                    _ => false,
                });
                if let Some(k) = segment
                    && let Some(quad) = quads.get(k).copied().flatten()
                {
                    let (back, front) = (quad_z(&quad, 0.0), quad_z(&quad, 1.0));
                    let s = ((place([0.0, 0.0, station])[2] - back) / (front - back).max(1e-6))
                        .clamp(0.0, 1.0);
                    let centre = bilinear(&quad, s, 0.5);
                    let normal = outward(&quad, f.y, &place);
                    let forward = unit(sub(bilinear(&quad, 1.0, 0.5), bilinear(&quad, 0.0, 0.5)));
                    let across = length(sub(bilinear(&quad, s, 1.0), bilinear(&quad, s, 0.0)));
                    let along = length(sub(bilinear(&quad, 1.0, 0.5), bilinear(&quad, 0.0, 0.5)));
                    let radius =
                        (INSIGNIA_FILL * across.min(along)).min(EDGE_MARGIN * inset(centre, &quad));
                    let up = upward(cross(normal, forward));
                    push_insignia(
                        ir,
                        ins.kind,
                        &ins.colours,
                        centre,
                        [forward, up],
                        normal,
                        radius,
                    );
                    let half = 1.1 * radius / along.max(1e-6);
                    gap = Some((k, [s - half, s + half]));
                }
            }
            if let Some(colour) = m.cheatline {
                let [near, far] = if widest_first {
                    CHEATLINE
                } else {
                    CHEATLINE.map(|t| 1.0 - t)
                };
                for (k, quad) in quads.iter().enumerate() {
                    let Some(quad) = quad else { continue };
                    // Broken around the insignia, so the two never overlap.
                    let pieces = match gap {
                        Some((at, [from, to])) if at == k => vec![[0.0, from], [to, 1.0]],
                        _ => vec![[0.0, 1.0]],
                    };
                    for [s0, s1] in pieces {
                        let (s0, s1) = (s0.clamp(0.0, 1.0), s1.clamp(0.0, 1.0));
                        if s1 - s0 <= 1e-3 {
                            continue;
                        }
                        let corners = [(s0, near), (s0, far), (s1, far), (s1, near)]
                            .map(|(s, t)| bilinear(quad, s, t));
                        push_flat(ir, &corners, outward(quad, f.y, &place), colour);
                    }
                }
            }
            if let Some(z) = windows {
                push_windows(
                    ir,
                    &quads,
                    z.map(|u| place([0.0, 0.0, u])[2]),
                    gap,
                    widest_first,
                    f.y,
                    &place,
                    p,
                );
            }
        }
        if let Some(tail) = &spec.tail {
            let (fins, thickness) = fin_quads(p, f, tail);
            for fin in fins {
                let inner = fin.map(place);
                let outer = inner.map(|c| [c[0] + thickness, c[1], c[2]]);
                for (quad, normal) in [(inner, [-1.0, 0.0, 0.0]), (outer, [1.0, 0.0, 0.0])] {
                    // `s` runs trailing (0) to leading (1) edge, `h` root (0) to tip (1).
                    let at = |s: f32, h: f32| {
                        lerp(lerp(quad[0], quad[1], s), lerp(quad[3], quad[2], s), h)
                    };
                    let band = |ir: &mut SodModelIr, s: [f32; 2], h: [f32; 2], colour: Ramp| {
                        let corners = [(s[0], h[0]), (s[1], h[0]), (s[1], h[1]), (s[0], h[1])]
                            .map(|(s, h)| at(s, h));
                        push_flat(ir, &corners, normal, colour);
                    };
                    if let Some(colour) = m.fin_band {
                        band(ir, [0.0, 1.0], [0.75, 0.92], colour);
                    }
                    #[expect(
                        clippy::cast_precision_loss,
                        reason = "a fin flash has a handful of bands"
                    )]
                    let width = 0.6 / m.fin_flash.len().max(1) as f32;
                    for (j, &colour) in m.fin_flash.iter().enumerate() {
                        #[expect(
                            clippy::cast_precision_loss,
                            reason = "a fin flash has a handful of bands"
                        )]
                        let lead = 0.75 - width * j as f32;
                        band(ir, [lead - width, lead], [0.3, 0.7], colour);
                    }
                }
            }
        }
    }
    let rise = wing_rise(p);
    let wing_insignia = insignia.filter(|i| i.on != InsigniaOn::Fuselage);
    for wing in &spec.wings {
        for (_, outer, panel) in wing_panels(wing) {
            if !outer {
                continue;
            }
            // Only the upper face: a wing slab is thinner than the decal pass's depth bias, so
            // markings under it would show through the ones over it.
            let lower: Panel = panel.map(place);
            let upper: Panel = lower.map(|c| [c[0], c[1] + rise * (1.0 + WING_LIFT), c[2]]);
            {
                let quad = upper;
                let normal = facing(face_normal_of(&quad), [0.0, 1.0, 0.0]);
                // `s` runs root (0) to tip (1), `c` leading (0) to trailing (1) edge.
                let at =
                    |s: f32, c: f32| lerp(lerp(quad[0], quad[1], s), lerp(quad[3], quad[2], s), c);
                if let Some(colour) = m.wingtips {
                    let corners = [
                        (WINGTIP_FROM, 0.0),
                        (1.0, 0.0),
                        (1.0, 1.0),
                        (WINGTIP_FROM, 1.0),
                    ]
                    .map(|(s, c)| at(s, c));
                    push_flat(ir, &corners, normal, colour);
                }
                if let Some(ins) = wing_insignia {
                    let s = WING_INSIGNIA_AT;
                    let centre = at(s, 0.5);
                    let forward = unit(sub(at(s, 0.0), at(s, 1.0)));
                    let chord = length(sub(at(s, 0.0), at(s, 1.0)));
                    let span = length(sub(at(1.0, 0.5), at(0.0, 0.5)));
                    let radius = (INSIGNIA_FILL * chord)
                        .min((WINGTIP_FROM - s) * span)
                        .min(EDGE_MARGIN * inset(centre, &quad));
                    let side = unit(cross(normal, forward));
                    push_insignia(
                        ir,
                        ins.kind,
                        &ins.colours,
                        centre,
                        [side, forward],
                        normal,
                        radius,
                    );
                }
            }
        }
    }
}

/// Appends a row of cabin windows from box `z[0]` to `z[1]` (metres) along each fuselage side
/// face in `quads`, skipping `gap` (a segment and its span of `s`) round the insignia.
#[expect(
    clippy::too_many_arguments,
    reason = "the side faces, their frame and the insignia's gap come from push_markings"
)]
fn push_windows(
    ir: &mut SodModelIr,
    quads: &[Option<Panel>],
    z: [f32; 2],
    gap: Option<(usize, [f32; 2])>,
    widest_first: bool,
    y: f32,
    place: &impl Fn([f32; 3]) -> [f32; 3],
    p: &PropOpenModel,
) {
    let pitch = WINDOW_PITCH * (p.max[2] - p.min[2]);
    let [near, far] = if widest_first {
        WINDOW_BAND
    } else {
        WINDOW_BAND.map(|t| 1.0 - t)
    };
    if pitch <= 1e-6 {
        return;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a cabin has a few dozen windows"
    )]
    let count = ((z[1] - z[0]) / pitch).max(0.0) as u32;
    for n in 0..count {
        #[expect(clippy::cast_precision_loss, reason = "n is a few dozen")]
        let at = z[0] + pitch * n as f32;
        let window = [at, at + 0.5 * pitch];
        for (k, quad) in quads.iter().enumerate() {
            let Some(quad) = quad else { continue };
            let (back, front) = (quad_z(quad, 0.0), quad_z(quad, 1.0));
            if front - back <= 1e-6 || window[0] < back || window[1] > front {
                continue;
            }
            let [s0, s1] = window.map(|w| (w - back) / (front - back));
            if let Some((g, [from, to])) = gap
                && g == k
                && s1 > from
                && s0 < to
            {
                continue;
            }
            let corners =
                [(s0, near), (s0, far), (s1, far), (s1, near)].map(|(s, t)| bilinear(quad, s, t));
            push_flat(ir, &corners, outward(quad, y, place), Ramp::Glass);
        }
    }
}

/// The fuselage's side face `face` (corners `face` and `face + 1` round each ring) in every
/// segment, placed in metres: back corner `face`, back `face + 1`, front `face + 1`, front
/// `face`; `None` where either ring is a point.
fn side_faces(
    rings: &[Ring],
    face: usize,
    place: &impl Fn([f32; 3]) -> [f32; 3],
) -> Vec<Option<Panel>> {
    let corner = |r: &Ring, i: usize| {
        #[expect(clippy::cast_precision_loss, reason = "i and RING_SIDES are below 8")]
        let a = core::f32::consts::TAU * i as f32 / RING_SIDES as f32;
        place([0.5 + r[2] * a.cos(), r[1] + r[3] * a.sin(), r[0]])
    };
    let next = face.saturating_add(1) % RING_SIDES;
    rings
        .windows(2)
        .map(|pair| {
            let [back, front] = pair else { return None };
            (back[2] > 1e-6 && back[3] > 1e-6 && front[2] > 1e-6 && front[3] > 1e-6).then(|| {
                [
                    corner(back, face),
                    corner(back, next),
                    corner(front, next),
                    corner(front, face),
                ]
            })
        })
        .collect()
}

/// The point at `s` from back to front and `t` from corner 0 to corner 1 of a fuselage `quad`.
fn bilinear(quad: &Panel, s: f32, t: f32) -> [f32; 3] {
    lerp(lerp(quad[0], quad[1], t), lerp(quad[3], quad[2], t), s)
}

/// The distance from `point`, in `quad`'s plane, to the nearest of its edges.
fn inset(point: [f32; 3], quad: &Panel) -> f32 {
    let mut nearest = f32::INFINITY;
    for (k, &a) in quad.iter().enumerate() {
        let Some(&b) = quad.get(k.saturating_add(1).checked_rem(quad.len()).unwrap_or(0)) else {
            continue;
        };
        let edge = sub(b, a);
        let span = dot(edge, edge);
        let t = if span > 1e-12 {
            (dot(sub(point, a), edge) / span).clamp(0.0, 1.0)
        } else {
            0.0
        };
        nearest = nearest.min(length(sub(point, lerp(a, b, t))));
    }
    nearest
}

/// The `z` of a fuselage `quad`'s back (`0`) or front (`1`) edge.
fn quad_z(quad: &Panel, s: f32) -> f32 {
    bilinear(quad, s, 0.5)[2]
}

/// A fuselage `quad`'s normal, turned away from the centreline at unit height `y`.
fn outward(quad: &Panel, y: f32, place: &impl Fn([f32; 3]) -> [f32; 3]) -> [f32; 3] {
    let centre = bilinear(quad, 0.5, 0.5);
    let axis = place([0.5, y, 0.0]);
    let away = [centre[0] - axis[0], centre[1] - axis[1], 0.0];
    facing(face_normal_of(quad), away)
}

/// `normal`, or its reverse, whichever points along `toward`.
fn facing(normal: [f32; 3], toward: [f32; 3]) -> [f32; 3] {
    if dot(normal, toward) < 0.0 {
        normal.map(|v| -v)
    } else {
        normal
    }
}

/// `v`, or its reverse, whichever does not point down.
fn upward(v: [f32; 3]) -> [f32; 3] {
    unit(facing(v, [0.0, 1.0, 0.0]))
}

/// The unit normal of `quad`'s first triangle with area.
fn face_normal_of(quad: &Panel) -> [f32; 3] {
    let a = cross(sub(quad[1], quad[0]), sub(quad[2], quad[0]));
    let n = if length(a) > 1e-9 {
        a
    } else {
        cross(sub(quad[2], quad[0]), sub(quad[3], quad[0]))
    };
    unit(n)
}

/// Appends an insignia of `kind` and `colours` of `radius` metres about `centre`, in the plane
/// spanned by `axes` (across, then the way a star points).
///
/// Its colours never overlap, so no draw order between coplanar markings can put a smaller disc
/// under a larger one.
fn push_insignia(
    ir: &mut SodModelIr,
    kind: InsigniaKind,
    colours: &[Ramp],
    centre: [f32; 3],
    axes: [[f32; 3]; 2],
    normal: [f32; 3],
    radius: f32,
) {
    if radius <= 1e-4 || colours.is_empty() {
        return;
    }
    let at = |x: f32, y: f32| {
        [
            centre[0] + axes[0][0] * x + axes[1][0] * y,
            centre[1] + axes[0][1] * x + axes[1][1] * y,
            centre[2] + axes[0][2] * x + axes[1][2] * y,
        ]
    };
    let polar = |r: f32, a: f32| at(r * a.cos(), r * a.sin());
    #[expect(clippy::cast_precision_loss, reason = "i and DISC_SIDES are below 17")]
    let angle = |i: usize| core::f32::consts::TAU * i as f32 / DISC_SIDES as f32;
    match kind {
        InsigniaKind::Roundel => {
            #[expect(clippy::cast_precision_loss, reason = "a roundel has a few rings")]
            let rings = colours.len() as f32;
            for ((k, &colour), next) in colours.iter().enumerate().zip(1..) {
                #[expect(clippy::cast_precision_loss, reason = "a roundel has a few rings")]
                let (outer, inner) = (
                    radius * (1.0 - k as f32 / rings),
                    radius * (1.0 - next as f32 / rings),
                );
                if next == colours.len() {
                    let rim: Vec<_> = (0..DISC_SIDES).map(|i| polar(outer, angle(i))).collect();
                    push_fan(ir, centre, &rim, normal, colour, true);
                } else {
                    for (i, j) in (0..DISC_SIDES).zip(1..) {
                        let (a, b) = (angle(i), angle(j));
                        let quad = [
                            polar(inner, a),
                            polar(outer, a),
                            polar(outer, b),
                            polar(inner, b),
                        ];
                        push_flat(ir, &quad, normal, colour);
                    }
                }
            }
        }
        InsigniaKind::Star => {
            let (star, behind) = match colours {
                [only] => (*only, None),
                [back, .., star] => (*star, Some(*back)),
                [] => return,
            };
            let tip = if behind.is_some() { 0.95 } else { 1.0 } * radius;
            let point = |i: usize| {
                #[expect(clippy::cast_precision_loss, reason = "i is below 11")]
                let a = core::f32::consts::FRAC_PI_2 + core::f32::consts::TAU * i as f32 / 10.0;
                (
                    a,
                    if i.is_multiple_of(2) {
                        tip
                    } else {
                        0.382 * tip
                    },
                )
            };
            let rim: Vec<_> = (0..10)
                .map(|i| {
                    let (a, r) = point(i);
                    polar(r, a)
                })
                .collect();
            push_fan(ir, centre, &rim, normal, star, true);
            if let Some(back) = behind {
                // The disc around the star: between each pair of tips, fanned from the notch.
                for k in (0..10).step_by(2) {
                    let (from, _) = point(k);
                    let (notch_angle, notch_r) = point(k.saturating_add(1));
                    let to = from + core::f32::consts::TAU / 5.0;
                    let mut edge = vec![polar(tip, from)];
                    for j in 0..=4 {
                        #[expect(clippy::cast_precision_loss, reason = "j is below 5")]
                        let a = from + (to - from) * j as f32 / 4.0;
                        edge.push(polar(radius, a));
                    }
                    edge.push(polar(tip, to));
                    push_fan(ir, polar(notch_r, notch_angle), &edge, normal, back, false);
                }
            }
        }
        InsigniaKind::Cross => {
            let outlined = colours.len() > 1;
            let (length, half) = if outlined {
                (0.85 * radius, 0.55 * 0.3 * radius)
            } else {
                (radius, 0.3 * radius)
            };
            let outer = (radius, 0.3 * radius);
            let in_cross = |(l, h): (f32, f32), x: f32, y: f32| {
                (x.abs() <= l && y.abs() <= h) || (x.abs() <= h && y.abs() <= l)
            };
            // Cut the plane on every edge of both crosses and paint each cell by the cross it
            // lies in, so no two cells overlap.
            let mut cuts: Vec<f32> = [outer.0, outer.1, length, half]
                .into_iter()
                .flat_map(|v| [v, -v])
                .collect();
            cuts.sort_by(f32::total_cmp);
            cuts.dedup();
            let cells: Vec<[f32; 2]> = cuts
                .windows(2)
                .filter_map(|pair| match pair {
                    &[lo, hi] => Some([lo, hi]),
                    _ => None,
                })
                .collect();
            for &[x0, x1] in &cells {
                for &[y0, y1] in &cells {
                    let (cx, cy) = (x0.midpoint(x1), y0.midpoint(y1));
                    let colour = if in_cross((length, half), cx, cy) {
                        colours.last()
                    } else if outlined && in_cross(outer, cx, cy) {
                        colours.first()
                    } else {
                        None
                    };
                    if let Some(&colour) = colour {
                        let quad = [at(x0, y0), at(x1, y0), at(x1, y1), at(x0, y1)];
                        push_flat(ir, &quad, normal, colour);
                    }
                }
            }
        }
    }
}

/// Appends the convex polygon `corners` flat on `colour`'s ramp, fanned from its first corner.
fn push_flat(ir: &mut SodModelIr, corners: &[[f32; 3]], normal: [f32; 3], colour: Ramp) {
    let start = push_vertices(ir, corners, normal, colour);
    for i in 1..arena_index(corners.len()).saturating_sub(1) {
        push_front_facing(
            ir,
            [
                start,
                start.saturating_add(i),
                start.saturating_add(i).saturating_add(1),
            ],
        );
    }
}

/// Appends triangles from `hub` to each edge of `rim` on `colour`'s ramp, and from its last
/// corner back to its first when `closed`: a polygon that is star-shaped about `hub`.
fn push_fan(
    ir: &mut SodModelIr,
    hub: [f32; 3],
    rim: &[[f32; 3]],
    normal: [f32; 3],
    colour: Ramp,
    closed: bool,
) {
    let corners: Vec<[f32; 3]> = core::iter::once(hub).chain(rim.iter().copied()).collect();
    let start = push_vertices(ir, &corners, normal, colour);
    let n = arena_index(rim.len());
    let edges = if closed { n } else { n.saturating_sub(1) };
    for i in 0..edges {
        let a = start.saturating_add(1).saturating_add(i);
        let b = start
            .saturating_add(1)
            .saturating_add(i.saturating_add(1).checked_rem(n).unwrap_or(0));
        push_front_facing(ir, [start, a, b]);
    }
}

/// Appends `triangle` wound clockwise seen from its vertices' normal side, the winding the decal
/// pass's back-face culling keeps (`FrontFace::Cw`), so it draws seen from that side.
fn push_front_facing(ir: &mut SodModelIr, [a, b, c]: [u32; 3]) {
    let vertex = |i: u32| ir.vertices.get(i as usize);
    let reversed = match (vertex(a), vertex(b), vertex(c)) {
        (Some(va), Some(vb), Some(vc)) => {
            let wound = cross(sub(vb.position, va.position), sub(vc.position, va.position));
            dot(wound, va.normal) > 0.0
        }
        _ => false,
    };
    let triangle = if reversed { [a, c, b] } else { [a, b, c] };
    ir.indices.extend_from_slice(&triangle);
}

/// Appends `corners` as two-sided vertices flat on `colour`'s ramp; returns the first's index.
fn push_vertices(ir: &mut SodModelIr, corners: &[[f32; 3]], normal: [f32; 3], colour: Ramp) -> u32 {
    let palette_index = shade(normal, ramp(colour));
    let start = arena_index(ir.vertices.len());
    for &position in corners {
        ir.vertices.push(SodVertex {
            position,
            normal,
            palette_index,
            flags: FLAGS_TWO_SIDED,
            scenery_class: 0,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        });
    }
    start
}

fn lerp(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn length(a: [f32; 3]) -> f32 {
    dot(a, a).sqrt()
}

fn unit(a: [f32; 3]) -> [f32; 3] {
    let l = length(a);
    if l > 1e-12 { a.map(|v| v / l) } else { a }
}

#[cfg(test)]
mod tests {
    use super::super::{Insignia, prop_preset};
    use super::*;
    use crate::contracts::shape::NodeKind;
    use crate::world::{PropClass, open_model_shape};

    fn prop(markings: Markings) -> PropOpenModel {
        let mut plane = prop_preset();
        plane.markings = markings;
        PropOpenModel {
            id: 1,
            min: [-2.0, 0.0, -3.0],
            max: [2.0, 1.5, 3.0],
            class: PropClass::Plane,
            solid: false,
            pass_through: false,
            flat: false,
            sprite: false,
            plane: Some(plane),
            mesh: None,
            colour: None,
        }
    }

    fn every_marking() -> Markings {
        Markings {
            insignia: Some(Insignia {
                colours: vec![Ramp::Blue, Ramp::White, Ramp::Red],
                ..Insignia::default()
            }),
            fin_flash: vec![Ramp::Red, Ramp::White, Ramp::Blue],
            fin_band: Some(Ramp::Yellow),
            cheatline: Some(Ramp::Blue),
            wingtips: Some(Ramp::Red),
        }
    }

    /// The `(vertex_offset, index_offset, index_count, is_decal)` of each mesh node.
    fn meshes(ir: &SodModelIr) -> Vec<(u32, u32, u32, bool)> {
        ir.nodes
            .iter()
            .filter_map(|n| match n.kind {
                NodeKind::Mesh {
                    vertex_offset,
                    index_offset,
                    index_count,
                    is_decal,
                    ..
                } => Some((vertex_offset, index_offset, index_count, is_decal)),
                _ => None,
            })
            .collect()
    }

    fn triangle(ir: &SodModelIr, at: &[u32]) -> [[f32; 3]; 3] {
        core::array::from_fn(|k| ir.vertices[at[k] as usize].position)
    }

    #[test]
    fn a_windows_canopy_alone_paints_windows_on_the_fuselage() {
        let mut p = prop(Markings::default());
        if let Some(canopy) = p.plane.as_mut().and_then(|plane| plane.canopy.as_mut()) {
            canopy.kind = CanopyKind::Windows;
        }
        let ir = open_model_shape(&p);
        let nodes = meshes(&ir);
        let [(_, _, base_count, false), (_, decal_at, decal_count, true)] = nodes[..] else {
            panic!("expected a base node then a decal node: {nodes:?}");
        };
        assert!(decal_count > 0, "no windows");
        let base: Vec<[[f32; 3]; 3]> = ir.indices[..base_count as usize]
            .as_chunks::<3>()
            .0
            .iter()
            .map(|t| triangle(&ir, t))
            .collect();
        for t in ir.indices[decal_at as usize..].as_chunks::<3>().0 {
            let window = triangle(&ir, t);
            let on_face = base.iter().any(|b| {
                let n = unit(cross(sub(b[1], b[0]), sub(b[2], b[0])));
                length(n) > 0.5 && window.iter().all(|&v| dot(sub(v, b[0]), n).abs() < 1e-4)
            });
            assert!(on_face, "{window:?} lies on no fuselage face");
        }
    }

    #[test]
    fn a_plane_without_markings_has_no_decal_node() {
        let ir = open_model_shape(&prop(Markings::default()));
        assert!(meshes(&ir).iter().all(|m| !m.3));
    }

    #[test]
    fn every_marking_lies_on_a_part_face() {
        let ir = open_model_shape(&prop(every_marking()));
        let nodes = meshes(&ir);
        let [(_, _, base_count, false), (_, decal_at, decal_count, true)] = nodes[..] else {
            panic!("expected a base node then a decal node: {nodes:?}");
        };
        assert_eq!(decal_at, base_count, "the decals follow the parts");
        assert!(decal_count >= 3 * 40, "only {decal_count} decal indices");
        let base: Vec<[[f32; 3]; 3]> = ir.indices[..base_count as usize]
            .as_chunks::<3>()
            .0
            .iter()
            .map(|t| triangle(&ir, t))
            .collect();
        // Wing markings stand `WING_LIFT` of the wing's thickness above it; the rest lie in
        // their face's plane.
        let lift = WING_LIFT * wing_rise(&prop(Markings::default())) + 1e-4;
        let mut lifted = 0;
        for t in ir.indices[decal_at as usize..].as_chunks::<3>().0 {
            let decal = triangle(&ir, t);
            let offset = |b: &[[f32; 3]; 3]| {
                let n = unit(cross(sub(b[1], b[0]), sub(b[2], b[0])));
                let d: Vec<f32> = decal.iter().map(|&v| dot(sub(v, b[0]), n)).collect();
                let parallel =
                    length(n) > 0.5 && (d[0] - d[1]).abs() < 1e-4 && (d[0] - d[2]).abs() < 1e-4;
                parallel.then(|| d[0].abs())
            };
            let nearest = base.iter().filter_map(offset).fold(f32::INFINITY, f32::min);
            assert!(nearest < lift, "{decal:?} lies on no part face");
            if nearest > 1e-4 {
                lifted += 1;
            }
        }
        assert!(lifted > 0, "the wing markings stand off the wing");
    }
}
