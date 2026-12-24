//! A plane's painted markings (#1962, #1961): national insignia, fin flash and band, cheatline,
//! wingtips, codes, panel lines and anti-glare panels, appended after its parts in the ordered
//! decal pass (`[I5]`): each stands [`MARKING_LIFT`] off the face it paints, wing markings off the
//! wing's upper face.
//! Our own designs, after photographs of the real aircraft; no game art.

use super::build::{Panel, fin_quads, fuselage_rings, ramp, wing_panels, wing_rise};
use super::resolve::Placed;
use super::{
    CanopyKind, InsigniaKind, InsigniaOn, Markings, PropOpenModel, RING_SIDES, Ramp, Ring,
    SodModelIr, SodVertex, WingPattern, arena_index, shade, unit_to_box,
};
use crate::world::open_model::FLAGS_TWO_SIDED;

/// How far a marking stands off the face it paints, in metres: a marking lying on a face that
/// draws lost the `[I5]` depth tie with it on some planes (#1973).
const MARKING_LIFT: f32 = 0.01;

/// Corners of an insignia's discs.
const DISC_SIDES: usize = 16;

/// The share of a face's narrower size an insignia's radius takes.
const INSIGNIA_FILL: f32 = 0.42;

/// The share of the distance from an insignia's centre to its face's nearest edge that its
/// radius may take, so it never hangs past the face.
const EDGE_MARGIN: f32 = 0.9;

/// The span share of the outer panel where painted wingtips start.
const WINGTIP_FROM: f32 = 0.85;

/// The share across a fuselage side face, from its widest edge, that cabin windows span.
const WINDOW_BAND: [f32; 2] = [0.38, 0.58];

/// The distance from one cabin window to the next, as a share of the box's length.
const WINDOW_PITCH: f32 = 0.018;

/// The share across a fuselage side face, from its widest edge, that the cheatline spans.
const CHEATLINE: [f32; 2] = [0.08, 0.32];

/// A panel line's width, as a share of the fuselage's length.
const PANEL_WIDTH: f32 = 0.006;

/// Palette steps a panel line sits below the shade of the face it is on.
const PANEL_DARKER: u8 = 3;

/// The station (share of the fuselage's length) an anti-glare panel starts at when the plane
/// has no canopy.
const ANTI_GLARE_FROM: f32 = 0.75;

/// The share across a fuselage side face, from its widest edge, a code spans.
const CODE_BAND: [f32; 2] = [0.4, 0.85];

/// [`CODE_BAND`] on a plane with cabin windows: above them.
const CODE_BAND_OVER_WINDOWS: [f32; 2] = [0.62, 0.9];

/// The share of its free stretch of face a code may fill along the fuselage.
const CODE_FILL: f32 = 0.85;

/// A code's stroke width, as a share of its height.
const CODE_STROKE: f32 = 0.16;

/// Appends `spec`'s markings, fitted to `p`'s box, as flat polygons on the faces they paint.
pub(super) fn push_markings(ir: &mut SodModelIr, p: &PropOpenModel, spec: &Placed) {
    let m: &Markings = &spec.markings;
    let windows = spec
        .canopy
        .filter(|c| c.kind == CanopyKind::Windows)
        .map(|c| c.z);
    if m.is_empty() && windows.is_none() && spec.wings.iter().all(|wing| wing.pattern.is_none()) {
        return;
    }
    let place = |u: [f32; 3]| unit_to_box(p, u);
    let insignia = m.insignia.as_ref().filter(|i| !i.colours.is_empty());
    if let Some(f) = &spec.fuselage {
        let rings = fuselage_rings(f);
        // The panel lines' spans of box `z`, in metres.
        let panels: Vec<[f32; 2]> = if let Some(lines) = m.panel_lines {
            let half = 0.5 * PANEL_WIDTH * (f.z[1] - f.z[0]);
            lines
                .along()
                .iter()
                .map(|along| {
                    let z = f.z[0] + (f.z[1] - f.z[0]) * along;
                    [z - half, z + half].map(|u| place([0.0, 0.0, u])[2])
                })
                .collect()
        } else {
            Vec::new()
        };
        for face in 0..RING_SIDES {
            for quad in side_faces(&rings, face, &place).into_iter().flatten() {
                let normal = outward(&quad, f.y, &place);
                let palette_index = shade(normal, ramp(f.paint))
                    .saturating_sub(PANEL_DARKER)
                    .max(ramp(f.paint).base);
                for [s0, s1] in spans_in(&quad, &panels) {
                    let corners = [(s0, 0.0), (s0, 1.0), (s1, 1.0), (s1, 0.0)]
                        .map(|(s, t)| bilinear(&quad, s, t));
                    push_flat_index(ir, &corners, normal, palette_index);
                }
            }
        }
        if let Some(colour) = m.anti_glare {
            let from = spec
                .canopy
                .map_or(f.z[0] + ANTI_GLARE_FROM * (f.z[1] - f.z[0]), |c| c.z[1]);
            let span = [from, f.z[1]].map(|u| place([0.0, 0.0, u])[2]);
            // Faces 1 and 2 span 45° to 135°: the top of the fuselage.
            for face in [1, 2] {
                for quad in side_faces(&rings, face, &place).into_iter().flatten() {
                    let taken: Vec<_> = spans_in(&quad, &panels)
                        .into_iter()
                        .map(|s| (0, s))
                        .collect();
                    for [s0, s1] in spans_in(&quad, &[span]) {
                        for [a, b] in free(0, &taken) {
                            let (a, b) = (a.max(s0), b.min(s1));
                            if b - a <= 1e-3 {
                                continue;
                            }
                            let corners = [(a, 0.0), (a, 1.0), (b, 1.0), (b, 0.0)]
                                .map(|(s, t)| bilinear(&quad, s, t));
                            push_flat(ir, &corners, outward(&quad, f.y, &place), colour);
                        }
                    }
                }
            }
        }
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
            // Stretches the code keeps clear of: the insignia only. The code's place must not
            // move when the panel lines do.
            let code_taken: Vec<(usize, [f32; 2])> = gap.into_iter().collect();
            // Stretches the cheatline keeps clear of: the insignia and the panel lines.
            let mut taken = code_taken.clone();
            for (k, quad) in quads.iter().enumerate() {
                if let Some(quad) = quad {
                    taken.extend(spans_in(quad, &panels).into_iter().map(|span| (k, span)));
                }
            }
            if let Some(code) = &m.code {
                let band = if windows.is_some() {
                    CODE_BAND_OVER_WINDOWS
                } else {
                    CODE_BAND
                };
                let band = if widest_first {
                    band
                } else {
                    band.map(|t| 1.0 - t)
                };
                push_code(
                    ir,
                    &quads,
                    &code_taken,
                    band,
                    code.as_str(),
                    m.code_paint,
                    f.y,
                    &place,
                );
            }
            if let Some(colour) = m.cheatline {
                let [near, far] = if widest_first {
                    CHEATLINE
                } else {
                    CHEATLINE.map(|t| 1.0 - t)
                };
                for (k, quad) in quads.iter().enumerate() {
                    let Some(quad) = quad else { continue };
                    // Broken around the insignia and panel lines, so they never overlap.
                    for [s0, s1] in free(k, &taken) {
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
                    &taken,
                    widest_first,
                    f.y,
                    &place,
                    p,
                );
            }
        }
        if let Some(tail) = &spec.tail {
            let (fins, thickness) = fin_quads(p, f, tail, &spec.wings);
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
            if !outer && wing.pattern.is_none() {
                continue;
            }
            // Only the upper face: a wing slab is thinner than the decal pass's depth bias, so
            // markings under it would show through the ones over it.
            let lower: Panel = panel.map(place);
            let upper: Panel = lower.map(|c| [c[0], c[1] + rise, c[2]]);
            {
                let quad = upper;
                let normal = facing(face_normal_of(&quad), [0.0, 1.0, 0.0]);
                // `s` runs root (0) to tip (1), `c` leading (0) to trailing (1) edge.
                let at =
                    |s: f32, c: f32| lerp(lerp(quad[0], quad[1], s), lerp(quad[3], quad[2], s), c);
                if let Some(pat) = wing.pattern {
                    push_wing_pattern(ir, &at, normal, pat);
                    continue;
                }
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
                    let s = ins.span;
                    // Inboard ones stay clear of the painted wingtips' station.
                    let end = if s < WINGTIP_FROM { WINGTIP_FROM } else { 1.0 };
                    let centre = at(s, 0.5);
                    let forward = unit(sub(at(s, 0.0), at(s, 1.0)));
                    let chord = length(sub(at(s, 0.0), at(s, 1.0)));
                    let span = length(sub(at(1.0, 0.5), at(0.0, 0.5)));
                    let radius = (INSIGNIA_FILL * chord)
                        .min((end - s) * span)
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

/// Appends `pat`'s cells over one upper panel, `at` giving a point by span and chord share.
fn push_wing_pattern(
    ir: &mut SodModelIr,
    at: &impl Fn(f32, f32) -> [f32; 3],
    normal: [f32; 3],
    pat: WingPattern,
) {
    let WingPattern { colours, cells } = pat;
    let [columns, rows] = cells;
    let [first, second] = colours;
    let n = columns.max(1);
    let k = rows.max(1);
    for i in 0..n {
        for j in 0..k {
            let s0 = f32::from(i) / f32::from(n);
            let s1 = f32::from(i.saturating_add(1)) / f32::from(n);
            let c0 = f32::from(j) / f32::from(k);
            let c1 = f32::from(j.saturating_add(1)) / f32::from(k);
            let corners = [at(s0, c0), at(s1, c0), at(s1, c1), at(s0, c1)];
            let colour = if i % 2 == j % 2 { first } else { second };
            push_flat(ir, &corners, normal, colour);
        }
    }
}

/// Appends a row of cabin windows from box `z[0]` to `z[1]` (metres) along each fuselage side
/// face in `quads`, skipping each stretch in `taken` (a segment and its span of `s`).
#[expect(
    clippy::too_many_arguments,
    reason = "the side faces, their frame and the stretches taken come from push_markings"
)]
fn push_windows(
    ir: &mut SodModelIr,
    quads: &[Option<Panel>],
    z: [f32; 2],
    taken: &[(usize, [f32; 2])],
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
            if taken
                .iter()
                .any(|&(g, [from, to])| g == k && s1 > from && s0 < to)
            {
                continue;
            }
            let corners =
                [(s0, near), (s0, far), (s1, far), (s1, near)].map(|(s, t)| bilinear(quad, s, t));
            push_flat(ir, &corners, outward(quad, y, place), Ramp::Glass);
        }
    }
}

/// Appends `code` in `colour` on the longest free stretch of the side faces `quads`, across
/// `band` (shares from corner 0 to corner 1), reading left to right seen from outside.
#[expect(
    clippy::too_many_arguments,
    reason = "the side faces, their frame and the stretches taken come from push_markings"
)]
fn push_code(
    ir: &mut SodModelIr,
    quads: &[Option<Panel>],
    taken: &[(usize, [f32; 2])],
    band: [f32; 2],
    code: &str,
    colour: Ramp,
    y: f32,
    place: &impl Fn([f32; 3]) -> [f32; 3],
) {
    // The stretch where the code is set tallest: its segment, span of `s` and height in metres.
    let mut best: Option<(usize, [f32; 2], f32)> = None;
    for (k, quad) in quads.iter().enumerate() {
        let Some(quad) = quad else { continue };
        let along = length(sub(bilinear(quad, 1.0, 0.5), bilinear(quad, 0.0, 0.5)));
        for [s0, s1] in free(k, taken) {
            let across = length(sub(bilinear(quad, s0, 1.0), bilinear(quad, s0, 0.0))).min(length(
                sub(bilinear(quad, s1, 1.0), bilinear(quad, s1, 0.0)),
            ));
            let tall = (band[1] - band[0]).abs() * across;
            let room = CODE_FILL * (s1 - s0) * along;
            let wide = super::glyphs::text_width(code, tall);
            let height = if wide > room {
                tall * room / wide
            } else {
                tall
            };
            if best.is_none_or(|(_, _, h)| height > h) {
                best = Some((k, [s0, s1], height));
            }
        }
    }
    let Some((k, [s0, s1], height)) = best else {
        return;
    };
    let Some(Some(quad)) = quads.get(k) else {
        return;
    };
    if height <= 1e-4 {
        return;
    }
    let normal = outward(quad, y, place);
    let along = length(sub(bilinear(quad, 1.0, 0.5), bilinear(quad, 0.0, 0.5)));
    let mid = s0.midpoint(s1);
    let across = length(sub(bilinear(quad, mid, 1.0), bilinear(quad, mid, 0.0)));
    let forward = unit(sub(bilinear(quad, 1.0, 0.5), bilinear(quad, 0.0, 0.5)));
    // `t` grows up the face or down it; text's up is up.
    let rise = sub(bilinear(quad, mid, 1.0), bilinear(quad, mid, 0.0));
    let up = if rise[1] >= 0.0 { 1.0 } else { -1.0 };
    let up_dir = unit(rise.map(|v| v * up));
    // Seen from outside, right is up crossed with the outward normal.
    let ahead = if dot(cross(up_dir, normal), forward) >= 0.0 {
        1.0
    } else {
        -1.0
    };
    let width = super::glyphs::text_width(code, height);
    let centre = band[0].midpoint(band[1]);
    for stroke in super::glyphs::stroke_quads(code, height, CODE_STROKE * height) {
        let corners = stroke.map(|[x, h]| {
            let s = mid + ahead * (x - 0.5 * width) / along.max(1e-6);
            let t = centre + up * (h - 0.5 * height) / across.max(1e-6);
            bilinear(quad, s.clamp(0.0, 1.0), t.clamp(0.0, 1.0))
        });
        push_flat(ir, &corners, normal, colour);
    }
}

/// The spans of `s` that the box-`z` spans `zs` (metres) cover in a fuselage `quad`.
fn spans_in(quad: &Panel, zs: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let (back, front) = (quad_z(quad, 0.0), quad_z(quad, 1.0));
    if front - back <= 1e-6 {
        return Vec::new();
    }
    zs.iter()
        .map(|z| z.map(|u| ((u - back) / (front - back)).clamp(0.0, 1.0)))
        .filter(|[a, b]| b - a > 1e-4)
        .collect()
}

/// The spans of `s` in segment `k` that no stretch in `taken` covers.
fn free(k: usize, taken: &[(usize, [f32; 2])]) -> Vec<[f32; 2]> {
    let mut cuts: Vec<[f32; 2]> = taken
        .iter()
        .filter(|(at, _)| *at == k)
        .map(|(_, span)| span.map(|s| s.clamp(0.0, 1.0)))
        .collect();
    cuts.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut pieces = Vec::new();
    let mut from = 0.0f32;
    for [a, b] in cuts {
        if a - from > 1e-3 {
            pieces.push([from, a]);
        }
        from = from.max(b);
    }
    if 1.0 - from > 1e-3 {
        pieces.push([from, 1.0]);
    }
    pieces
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
    push_flat_index(ir, corners, normal, shade(normal, ramp(colour)));
}

/// Appends the convex polygon `corners` flat in `palette_index`, fanned from its first corner.
fn push_flat_index(ir: &mut SodModelIr, corners: &[[f32; 3]], normal: [f32; 3], palette_index: u8) {
    let start = push_vertices_index(ir, corners, normal, palette_index);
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
    let reversed = match (ir.vertex(a), ir.vertex(b), ir.vertex(c)) {
        (Some(va), Some(vb), Some(vc)) => {
            let wound = cross(sub(vb.position, va.position), sub(vc.position, va.position));
            dot(wound, va.normal) > 0.0
        }
        _ => false,
    };
    let triangle = if reversed { [a, c, b] } else { [a, b, c] };
    ir.indices.extend_from_slice(&triangle);
}

/// Appends `corners`, moved [`MARKING_LIFT`] along `normal`, as two-sided vertices flat on
/// `colour`'s ramp; returns the first's index.
fn push_vertices(ir: &mut SodModelIr, corners: &[[f32; 3]], normal: [f32; 3], colour: Ramp) -> u32 {
    push_vertices_index(ir, corners, normal, shade(normal, ramp(colour)))
}

/// Appends `corners`, moved [`MARKING_LIFT`] along `normal`, as two-sided vertices of
/// `palette_index`; returns the first's index.
fn push_vertices_index(
    ir: &mut SodModelIr,
    corners: &[[f32; 3]],
    normal: [f32; 3],
    palette_index: u8,
) -> u32 {
    let start = arena_index(ir.vertices.len());
    for &on_face in corners {
        let position = [
            on_face[0] + normal[0] * MARKING_LIFT,
            on_face[1] + normal[1] * MARKING_LIFT,
            on_face[2] + normal[2] * MARKING_LIFT,
        ];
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
    use super::super::{Code, Insignia, PanelLines, prop_preset};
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
            hide_inside: None,
            flat: false,
            sprite: false,
            plane: Some(plane),
            mesh: None,
            colour: None,
            dressing: None,
            scatter: None,
        }
    }

    /// `prop(Markings::default())` with `pattern` on its first wing.
    fn patterned(pattern: WingPattern) -> PropOpenModel {
        let mut p = prop(Markings::default());
        if let Some(wing) = p.plane.as_mut().and_then(|plane| plane.wings.first_mut()) {
            wing.pattern = Some(pattern);
        }
        p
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
            code: Some(Code::try_from("AB-12").unwrap()),
            code_paint: Ramp::Yellow,
            panel_lines: Some(PanelLines::Jet),
            anti_glare: Some(Ramp::Black),
        }
    }

    /// The positions of the decal vertices whose palette index lies on `colour`'s ramp.
    fn painted(ir: &SodModelIr, colour: Ramp) -> Vec<[f32; 3]> {
        let paint = ramp(colour);
        let from = paint.base.saturating_add(paint.dim);
        let to = paint.base.saturating_add(paint.bright);
        let decal_from = meshes(ir)
            .iter()
            .find(|m| m.3)
            .map_or(usize::MAX, |m| m.0 as usize);
        ir.vertices
            .iter()
            .skip(decal_from)
            .filter(|v| (from..=to).contains(&v.palette_index))
            .map(|v| v.position)
            .collect()
    }

    #[test]
    fn a_code_is_painted_on_both_fuselage_sides() {
        let ir = open_model_shape(&prop(every_marking()));
        let code = painted(&ir, Ramp::Yellow);
        assert!(code.iter().any(|v| v[0] > 0.0), "no code on the right");
        assert!(code.iter().any(|v| v[0] < 0.0), "no code on the left");
    }

    #[test]
    fn a_code_never_overlaps_the_insignia() {
        let markings = Markings {
            insignia: Some(Insignia {
                colours: vec![Ramp::Red],
                on: InsigniaOn::Fuselage,
                ..Insignia::default()
            }),
            code: Some(Code::try_from("WXYZ88").unwrap()),
            code_paint: Ramp::Yellow,
            ..Markings::default()
        };
        let ir = open_model_shape(&prop(markings));
        let code = painted(&ir, Ramp::Yellow);
        assert!(!code.is_empty(), "no code");
        for side in [1.0f32, -1.0] {
            let disc: Vec<_> = painted(&ir, Ramp::Red)
                .into_iter()
                .filter(|v| v[0] * side > 0.0)
                .collect();
            assert!(!disc.is_empty(), "no insignia on side {side}");
            #[expect(clippy::cast_precision_loss, reason = "a disc has a few dozen corners")]
            let n = disc.len() as f32;
            let centre = disc.iter().fold([0.0; 3], |a, v| {
                [a[0] + v[0] / n, a[1] + v[1] / n, a[2] + v[2] / n]
            });
            let radius = disc
                .iter()
                .map(|&v| length(sub(v, centre)))
                .fold(0.0, f32::max);
            for &v in code.iter().filter(|v| v[0] * side > 0.0) {
                assert!(
                    length(sub(v, centre)) > radius,
                    "code corner {v:?} inside the insignia at {centre:?}"
                );
            }
        }
    }

    #[test]
    fn a_code_reads_nose_right_on_the_left_side() {
        // Seen from -x, the side view, the nose is on the right: the code's first character
        // lies aft of its last.
        let markings = Markings {
            code: Some(Code::try_from("I-----").unwrap()),
            code_paint: Ramp::Yellow,
            ..Markings::default()
        };
        let ir = open_model_shape(&prop(markings));
        let left: Vec<_> = painted(&ir, Ramp::Yellow)
            .into_iter()
            .filter(|v| v[0] < 0.0)
            .collect();
        // The 'I' is the only stroke reaching the code's top.
        let top = left.iter().map(|v| v[1]).fold(f32::NEG_INFINITY, f32::max);
        let tall: Vec<_> = left.iter().filter(|v| v[1] > top - 1e-3).collect();
        let mean_z = left.iter().map(|v| v[2]).sum::<f32>() / left.len() as f32;
        assert!(
            tall.iter().all(|v| v[2] < mean_z),
            "the code reads backwards"
        );
    }

    #[test]
    fn a_code_stands_upright() {
        // A 'T': its top bar spans further along the fuselage than its foot.
        let markings = Markings {
            code: Some(Code::try_from("T").unwrap()),
            code_paint: Ramp::Yellow,
            ..Markings::default()
        };
        let ir = open_model_shape(&prop(markings));
        for side in [1.0f32, -1.0] {
            let v: Vec<_> = painted(&ir, Ramp::Yellow)
                .into_iter()
                .filter(|v| v[0] * side > 0.0)
                .collect();
            let top = v.iter().map(|v| v[1]).fold(f32::NEG_INFINITY, f32::max);
            let foot = v.iter().map(|v| v[1]).fold(f32::INFINITY, f32::min);
            let spread = |y: f32| {
                let z: Vec<f32> = v
                    .iter()
                    .filter(|v| (v[1] - y).abs() < 1e-3)
                    .map(|v| v[2])
                    .collect();
                z.iter().copied().fold(f32::NEG_INFINITY, f32::max)
                    - z.iter().copied().fold(f32::INFINITY, f32::min)
            };
            assert!(
                spread(top) > 2.0 * spread(foot),
                "the code stands upside down on side {side}"
            );
        }
    }

    #[test]
    fn panel_lines_paint_only_when_set() {
        let ir = |panel_lines| {
            open_model_shape(&prop(Markings {
                panel_lines,
                ..Markings::default()
            }))
        };
        let decals = |panel_lines| {
            meshes(&ir(panel_lines))
                .iter()
                .filter(|m| m.3)
                .map(|m| m.2)
                .sum::<u32>()
        };
        // The rings' places along the box, in thousandths: each family spaces them its own way.
        let places = |lines| {
            let mut z: Vec<u32> = ir(Some(lines))
                .vertices
                .iter()
                .map(|v| (v.position[2] * 1000.0).round().to_bits())
                .collect();
            z.sort_unstable();
            z.dedup();
            z
        };
        assert!(decals(Some(PanelLines::Jet)) > 0, "no panel lines");
        assert_ne!(
            places(PanelLines::Jet),
            places(PanelLines::Prop),
            "families share one pattern"
        );
        assert_eq!(decals(None), 0, "unasked panel lines");
    }

    #[test]
    fn an_anti_glare_panel_paints_only_when_set() {
        let ir = open_model_shape(&prop(Markings {
            anti_glare: Some(Ramp::Black),
            ..Markings::default()
        }));
        assert!(!painted(&ir, Ramp::Black).is_empty(), "no anti-glare panel");
        let ir = open_model_shape(&prop(Markings {
            cheatline: Some(Ramp::Blue),
            ..Markings::default()
        }));
        assert!(
            painted(&ir, Ramp::Black).is_empty(),
            "an unasked anti-glare panel"
        );
    }

    #[test]
    fn a_checkered_wing_paints_both_colours() {
        let ir = open_model_shape(&patterned(WingPattern {
            colours: [Ramp::Black, Ramp::Yellow],
            cells: [2, 2],
        }));
        let black = painted(&ir, Ramp::Black);
        let yellow = painted(&ir, Ramp::Yellow);
        assert!(!black.is_empty(), "no black cells");
        assert!(!yellow.is_empty(), "no yellow cells");
        // Two halves, four cells each, four corners a cell.
        assert_eq!(
            black.len() + yellow.len(),
            32,
            "wrong number of cell corners"
        );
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
                // The face's `n` points inward, so outside it is negative.
                length(n) > 0.5
                    && window
                        .iter()
                        .all(|&v| (dot(sub(v, b[0]), n) + MARKING_LIFT).abs() < 1e-4)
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
        for t in ir.indices[decal_at as usize..].as_chunks::<3>().0 {
            let decal = triangle(&ir, t);
            let offset = |b: &[[f32; 3]; 3]| {
                let n = unit(cross(sub(b[1], b[0]), sub(b[2], b[0])));
                let d: Vec<f32> = decal.iter().map(|&v| dot(sub(v, b[0]), n)).collect();
                let parallel =
                    length(n) > 0.5 && (d[0] - d[1]).abs() < 1e-4 && (d[0] - d[2]).abs() < 1e-4;
                // The face's `n` points inward, so outside it is negative.
                parallel.then(|| (d[0] + MARKING_LIFT).abs())
            };
            let nearest = base.iter().filter_map(offset).fold(f32::INFINITY, f32::min);
            assert!(nearest < 1e-4, "{decal:?} lies on no part face");
        }
    }
}
