//! The flat plans moved from the legacy generator names (#3453): each plan's piece string,
//! painted in order onto a [`Canvas`] in the legacy grammar: rectangles with `*n+dx` repeats,
//! `~w` bands, `p` polygons, `o` octagons, `v` diamonds, `mark`/`dash`/`edge` lines, `none@` cuts
//! and the `t` numeral. Every number is in 48ths of a side, `x` first; a point is `x,z`.
//! Painting onto a canvas cuts each later piece out of the ones under it, so no two faces
//! overlap. The strings are the legacy ones except where `data/open/props/README.md` says a row
//! was placed again by eye; the side spans are the legacy ones.

use super::plans::Plan;
use crate::prelude::*;
use crate::recipe::Budget;

/// A line's half width, in shares of a side: the legacy marking's.
const LINE: f32 = 0.008;
/// The dash period and on-length of the legacy dashed line, in shares of a side along it.
const DASH_PERIOD: f32 = 0.12;
const DASH_ON: f32 = 0.06;

/// The piece string of `plan`.
fn text(plan: Plan) -> &'static str {
    match plan {
        Plan::ConcreteBays => "concrete@0-48,0-48:pale@6-18,6-42:pale@30-42,6-42",
        Plan::CutJunction => {
            "grey@0-48,0-48:none@p0,16/48,24/0,32:edge@0,2-48,2:edge@0,46-48,46:\
             mark@0,8-36,14-48,18:mark@0,40-36,34-48,30:edge@0,14-44,23:edge@0,34-44,25"
        }
        Plan::CutHexagon => {
            "grey@p0,0/48,0/48,48/30,30/36,24/42,6/24,12/18,18:\
             none@p24,3/42,3/24,9:none@p45,6/45,24/39,24"
        }
        Plan::GreyFieldLoop => {
            "grey@p0,0/48,0/48,12/43,24/39,30/29,36/19,36/10,30/5,24/0,12:\
             grey@10-19,30-48:\
             field@p10,0/38,0/39,8/36,16/30,22/24,25/18,22/12,16/9,8:\
             edge@11,30-11,48:edge@18,30-18,48:dash@14,31-14,48"
        }
        Plan::GreyFieldMirror => {
            "grey@p29,24/48,0/48,30:none@p48,18/48,30/40,26:\
             grey@p0,48/48,48/48,30/40,24/19,24/10,30/5,36:grey@10-19,0-30:\
             field@p10,48/38,48/39,44/36,39/30,36/24,34/18,36/12,39/9,44:\
             edge@11,0-11,24:edge@18,0-18,24:dash@14,0-14,24:dash@48,9-34,27:\
             edge@48,2-30,25:edge@48,17-38,29"
        }
        Plan::PairedBands => "grey@48,0-40,8-30,14-16,16-0,16~1:grey@0,48-21,48-34,46-48,40~1",
        Plan::PairedBandsTurned => "grey@0,48-4,40-12,34-24,32-48,32~1:grey@48,0-27,0-12,3-0,8~1",
        Plan::ConcreteYard => {
            "grey@0-48,0-48:concrete@18-48,0-48:grey@33-48,0-24:\
             pale@6-12,18-24:pale@6-12,30-42"
        }
        Plan::ParkPaths => {
            "grass@0-48,0-48:path@24-25,0-24:path@0-48,23-26:\
             path@p24,24/27,24/3,48/0,48:path@33-39,21-27"
        }
        Plan::DiamondYard => {
            "field@0-48,0-48:none@p0,0/3,0/0,3:clay@2-26,2-26:field@6-20,6-20:\
             clay@v13,13,2,2:white@4-6,4-6:white@19-21,3-5:white@19-21,19-21:\
             white@3-5,19-21"
        }
        Plan::PoolYard => {
            "field@0-48,0-48:pale@6-42,6-42:roof@p6,42/12,36/36,36/42,42:\
             field@9-39,9-39:red@9-10,19-24:cyan@30-36,27-36"
        }
        Plan::PondYard => {
            "field@0-48,0-48:pale@6-42,6-42:roof@p6,42/12,36/36,36/42,42:\
             red@9-10,19-24:earth@12-36,12-36:\
             khaki@p12,16/16,12/36,32/32,36:\
             water@p22,13/28,14/30,22/30,30/26,33/22,28/21,20"
        }
        Plan::PoolPondYard => {
            "field@0-48,0-48:pale@6-42,6-42:roof@p6,42/12,36/36,36/42,42:\
             field@9-39,9-39:red@9-10,19-24:water@13-16,22-25:white@10-13,22-25"
        }
        Plan::NumeralEight => "paint@t8/3/0-48,0-48",
        Plan::MarkedConcrete => {
            "concrete@0-48,0-48:mark@6,30-18,30:mark@6,27-18,27:mark@30,30-42,30:\
             mark@30,27-42,27:mark@6,9-18,9:mark@6,6-18,6:mark@6,3-18,3:\
             mark@30,9-42,9:mark@30,6-42,6:mark@30,3-42,3:mark@12,27-12,30:\
             mark@36,27-36,30"
        }
        Plan::GreySlant => "grey@p0,32/48,0/12,48/0,48",
        Plan::ApronOctagons => {
            "apron@0-24,0-48:tar@24-48,0-48:apron@o24-46,4-20:tar@o8-20,1-13:\
             tar@14,13-14,24~1:tar@2-6,10-30:tar@22-26,10-22:grass@23-25,12-20:\
             tar@2-22,32-38"
        }
        Plan::RailBed | Plan::TownGrid | Plan::FarTownGrid => "",
    }
}

/// The colour of legacy colour `name`, near its palette index colour.
fn colour(name: &str) -> Option<Colour> {
    Some(match name {
        // The roads and tarmac of these plans.
        "grey" => swatch::ROAD,
        "sand" => swatch::SAND,
        "field" | "grass" => swatch::GRASS,
        "water" => swatch::SEA,
        "pale" => Colour::rgb(164, 156, 156),
        "roof" => Colour::rgb(148, 140, 140),
        "red" => Colour::rgb(132, 28, 52),
        "earth" => Colour::rgb(84, 80, 48),
        "khaki" => swatch::FOLIAGE_OLIVE,
        "cyan" => swatch::WATER,
        "concrete" => super::plans::CONCRETE,
        // Warm paving, as in `plans`.
        "apron" => super::plans::PAVING_WARM,
        // The dark tarmac of the apron plan: the rail bed's ballast colour, not a road swatch.
        "tar" => super::plans::BALLAST,
        "path" => Colour::rgb(172, 180, 164),
        "clay" => swatch::ROOF_WOOD,
        "white" => swatch::WHITE,
        "paint" => Colour::rgb(184, 180, 180),
        _ => return None,
    })
}

/// Paints `plan`'s pieces in order. Painted lines lie as decals on the ground under them; a
/// plan with cuts paints them into its canvas, since a line over a cut has no ground.
pub(super) fn paint(bounds: Box3, plan: Plan) -> Model {
    let mut c = Canvas::blank(bounds);
    c.min_width(0.002);
    let mut lines = Vec::new();
    let cuts = text(plan).contains("none@");
    for piece in text(plan).split(':') {
        match piece.split_once('@') {
            Some((name @ ("mark" | "dash" | "edge"), shape)) => {
                if cuts {
                    for (ring, colour) in line_rings(bounds, name, shape) {
                        paint_metres(&mut c, &ring, Some(colour));
                    }
                } else {
                    lines.push((name, shape));
                }
            }
            _ => paint_piece(&mut c, bounds, piece),
        }
    }
    let mut m = c.into_model();
    for (name, shape) in lines {
        for (ring, colour) in line_rings(bounds, name, shape) {
            decal(&mut m, &ring, colour);
        }
    }
    m
}

/// Paints one `<name>@<shape>` piece.
fn paint_piece(c: &mut Canvas, bounds: Box3, piece: &str) {
    let Some((name, shape)) = piece.split_once('@') else {
        return;
    };
    if name == "none" {
        for outline in parts(shape).unwrap_or_default() {
            paint_outline(c, bounds, &outline, None);
        }
        return;
    }
    let Some(colour) = colour(name) else { return };
    if let Some(args) = shape.strip_prefix('t') {
        paint_eight(c, bounds, args, colour);
        return;
    }
    for outline in parts(shape).unwrap_or_default() {
        paint_outline(c, bounds, &outline, Some(colour));
    }
}

/// Paints the outline of metre points `[x, z]` in `colour`, or cuts it out when `None`.
fn paint_metres(c: &mut Canvas, metres: &[[f32; 2]], colour: Option<Colour>) {
    let Ok(profile) = Profile::poly(metres) else {
        return;
    };
    match colour {
        Some(colour) => {
            c.paint_profile(&profile, colour);
        }
        None => {
            c.cut(&profile);
        }
    }
}

/// Paints `outline` (unit shares) in `colour`, or cuts it out when `None`.
///
/// A piece canvas fills its square, so where the box is longer in `z` than in `x` the
/// legacy fitting quarter-turned it: share `(u, v)` lands at `(v, 1 - u)` in the box.
/// That turn is applied here, so every side crossing stays where the legacy drawing
/// put it in its box.
fn paint_outline(c: &mut Canvas, bounds: Box3, outline: &[[f32; 2]], colour: Option<Colour>) {
    let metres: Vec<[f32; 2]> = outline.iter().map(|&share| metres(bounds, share)).collect();
    paint_metres(c, &metres, colour);
}

/// The quads of a `mark` (solid white), `dash` (dashed grey) or `edge` (solid yellow) line, in
/// metres.
fn line_rings(bounds: Box3, name: &str, shape: &str) -> Vec<([[f32; 2]; 4], Colour)> {
    let (colour, dashed) = match name {
        "edge" => (swatch::YELLOW, false),
        "dash" => (swatch::ROAD_DASH, true),
        _ => (swatch::WHITE, false),
    };
    let Some(line) = points(shape, '-') else {
        return Vec::new();
    };
    let mut rings = Vec::new();
    for (a, b) in line.iter().zip(line.iter().skip(1)) {
        let length = segment(*a, *b);
        if length <= 0.0 {
            continue;
        }
        let pieces: Vec<(f32, f32)> = if dashed {
            (0..64u8)
                .map(|k| {
                    let start = f32::from(k) * DASH_PERIOD;
                    (start, (start + DASH_ON).min(length))
                })
                .filter(|&(start, _)| start < length)
                .collect()
        } else {
            vec![(0.0, length)]
        };
        for (s0, s1) in pieces {
            if s1 <= s0 {
                continue;
            }
            let (p, q) = (along(*a, *b, s0 / length), along(*a, *b, s1 / length));
            let d = [q[0] - p[0], q[1] - p[1]];
            let len = d[0].hypot(d[1]).max(1e-9);
            let n = [-d[1] / len * LINE, d[0] / len * LINE];
            let ring = [
                [p[0] - n[0], p[1] - n[1]],
                [q[0] - n[0], q[1] - n[1]],
                [q[0] + n[0], q[1] + n[1]],
                [p[0] + n[0], p[1] + n[1]],
            ]
            .map(|share| metres(bounds, share));
            rings.push((ring, colour));
        }
    }
    rings
}

/// Lays the convex ring of metre points `[x, z]` on the ground.
pub(super) fn decal(m: &mut Model, ring: &[[f32; 2]], colour: Colour) {
    // `s` runs along `+z` and `t` along `+x`, so the frame faces up.
    let frame = FaceFrame {
        o: [0.0, 0.0, 0.0],
        u: [0.0, 0.0, 1.0],
        v: [1.0, 0.0, 0.0],
    };
    let ring: Vec<[f32; 2]> = ring.iter().map(|&[x, z]| [z, x]).collect();
    // The pack gates hold each row to its budget, so none is left out here.
    m.try_decal(&mut Budget(u32::MAX), &frame, 0.1, &ring, colour);
}

/// The metre point of unit share `(u, v)`, quarter-turned where the box is longer in `z`.
fn metres(bounds: Box3, [u, v]: [f32; 2]) -> [f32; 2] {
    let turn = bounds.size()[2] > bounds.size()[0];
    let (u, v) = if turn { (v, 1.0 - u) } else { (u, v) };
    super::at(bounds, u, v)
}

/// The point a share `t` from `a` to `b`, in unit shares.
fn along(a: [f32; 2], b: [f32; 2], t: f32) -> [f32; 2] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// The length of the unit segment `a..b`.
fn segment(a: [f32; 2], b: [f32; 2]) -> f32 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

/// The polygons of `shape`, any form but a line or text, in unit shares.
fn parts(shape: &str) -> Option<Vec<Vec<[f32; 2]>>> {
    if let Some(args) = shape.strip_prefix('o') {
        let [[x0, z0], [x1, z1]] = rect(args)?;
        let cut = 0.3 * (x1 - x0).min(z1 - z0);
        return Some(vec![vec![
            [x0 + cut, z0],
            [x1 - cut, z0],
            [x1, z0 + cut],
            [x1, z1 - cut],
            [x1 - cut, z1],
            [x0 + cut, z1],
            [x0, z1 - cut],
            [x0, z0 + cut],
        ]]);
    }
    if let Some(args) = shape.strip_prefix('v') {
        let [x, z, rx, rz] = numbers::<4>(args)?;
        return Some(vec![vec![
            [x - rx, z],
            [x, z - rz],
            [x + rx, z],
            [x, z + rz],
        ]]);
    }
    if let Some(args) = shape.strip_prefix('p') {
        let corners = points(args, '/')?;
        return (corners.len() >= 3).then_some(vec![corners]);
    }
    if let Some((line, width)) = shape.split_once('~') {
        let line = points(line, '-')?;
        let half = 0.5 * fraction(width)?;
        if half <= 0.0 {
            return None;
        }
        let (left, right) = (offset(&line, half), offset(&line, -half));
        return Some(
            left.windows(2)
                .zip(right.windows(2))
                .filter_map(|(l, r)| match (l, r) {
                    ([l0, l1], [r0, r1]) => Some(vec![*l0, *l1, *r1, *r0]),
                    _ => None,
                })
                .collect(),
        );
    }
    let (shape, count, step) = match shape.split_once('*') {
        Some((shape, repeat)) => {
            let (count, step) = repeat.split_once('+')?;
            (shape, count.parse::<u8>().ok()?, fraction(step)?)
        }
        None => (shape, 1, 0.0),
    };
    let [[x0, z0], [x1, z1]] = rect(shape)?;
    (count > 0).then(|| {
        (0..count)
            .map(|k| {
                let dx = f32::from(k) * step;
                vec![[x0 + dx, z0], [x1 + dx, z0], [x1 + dx, z1], [x0 + dx, z1]]
            })
            .collect()
    })
}

/// `line` moved `d` to its left, mitred at each joint, in unit shares.
fn offset(line: &[[f32; 2]], d: f32) -> Vec<[f32; 2]> {
    let normal = |a: [f32; 2], b: [f32; 2]| {
        let [dx, dz] = [b[0] - a[0], b[1] - a[1]];
        let length = dx.hypot(dz).max(1e-9);
        [-dz / length, dx / length]
    };
    line.iter()
        .enumerate()
        .map(|(i, &p)| {
            let before = i.checked_sub(1).and_then(|j| line.get(j)).copied();
            let after = line.get(i.wrapping_add(1)).copied();
            let n = match (before, after) {
                (Some(a), Some(b)) => {
                    let (n1, n2) = (normal(a, p), normal(p, b));
                    let mitre = [n1[0] + n2[0], n1[1] + n2[1]];
                    let along = (mitre[0] * n1[0] + mitre[1] * n1[1]).max(0.2);
                    [mitre[0] / along, mitre[1] / along]
                }
                (Some(a), None) => normal(a, p),
                (None, Some(b)) => normal(p, b),
                (None, None) => [0.0, 0.0],
            };
            [p[0] + n[0] * d, p[1] + n[1] * d]
        })
        .collect()
}
/// Our own `8` for the `t8` text piece: two octagonal rings side by side along `x`, as the
/// piece's turn lays the glyph's upright along `x`, each ring an octagon with its middle cut
/// out. No glyph data is copied.
fn paint_eight(c: &mut Canvas, bounds: Box3, args: &str, colour: Colour) {
    // `<lines>/<turn>/<rect>`; only the numeral and its full-tile rect are used here.
    let Some((_, rest)) = args.split_once('/') else {
        return;
    };
    let Some((_, area)) = rest.split_once('/') else {
        return;
    };
    let Some([[x0, z0], [x1, z1]]) = rect(area) else {
        return;
    };
    let (w, h) = (x1 - x0, z1 - z0);
    for centre_u in [0.22 / 0.86, 0.64 / 0.86] {
        let centre = [x0 + centre_u * w, z0 + 0.5 * h];
        // The legacy drawing, stretched over the whole tile as the legacy fitting did.
        let (hx, hz) = (0.22 / 0.86 * w, 0.5 * h);
        paint_outline(c, bounds, &octagon(centre, hx, hz), Some(colour));
        let hole = octagon(centre, hx * 0.52, hz * 0.52);
        paint_outline(c, bounds, &hole, None);
    }
}

/// An octagon about `centre` with half extents `hx`, `hz`, its corners cut 0.3 of its
/// shorter side, in unit shares.
fn octagon(centre: [f32; 2], hx: f32, hz: f32) -> Vec<[f32; 2]> {
    let cut = 0.3 * (2.0 * hx).min(2.0 * hz);
    let [cx, cz] = centre;
    vec![
        [cx - hx + cut, cz - hz],
        [cx + hx - cut, cz - hz],
        [cx + hx, cz - hz + cut],
        [cx + hx, cz + hz - cut],
        [cx + hx - cut, cz + hz],
        [cx - hx + cut, cz + hz],
        [cx - hx, cz + hz - cut],
        [cx - hx, cz - hz + cut],
    ]
}

/// Two or more points `x,z` joined by `separator`, no two in a row the same.
fn points(text: &str, separator: char) -> Option<Vec<[f32; 2]>> {
    let line = text
        .split(separator)
        .map(numbers::<2>)
        .collect::<Option<Vec<_>>>()?;
    let distinct = line.windows(2).all(|pair| match pair {
        [a, b] => segment(*a, *b) > 0.0,
        _ => false,
    });
    (line.len() >= 2 && distinct).then_some(line)
}

/// `x0-x1,z0-z1` as its low and high corners, in shares of a side.
fn rect(text: &str) -> Option<[[f32; 2]; 2]> {
    let (xs, zs) = text.split_once(',')?;
    let (x0, x1) = xs.split_once('-')?;
    let (z0, z1) = zs.split_once('-')?;
    let [x0, x1, z0, z1] = [fraction(x0)?, fraction(x1)?, fraction(z0)?, fraction(z1)?];
    (x0 < x1 && z0 < z1).then_some([[x0, z0], [x1, z1]])
}

/// `N` comma-separated numbers in 48ths, as shares of a side.
fn numbers<const N: usize>(text: &str) -> Option<[f32; N]> {
    let mut out = [0.0; N];
    let mut parts = text.split(',');
    for slot in &mut out {
        *slot = fraction(parts.next()?)?;
    }
    parts.next().is_none().then_some(out)
}

/// A whole number of 48ths, from 0 to 48, as a share of a side.
fn fraction(text: &str) -> Option<f32> {
    let value: u8 = text.parse().ok()?;
    (value <= 48).then(|| f32::from(value) / 48.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A piece the grammar cannot read is dropped without a word, so read every one here.
    #[test]
    fn every_piece_of_every_plan_parses() {
        for plan in [
            Plan::ConcreteBays,
            Plan::CutJunction,
            Plan::CutHexagon,
            Plan::GreyFieldLoop,
            Plan::GreyFieldMirror,
            Plan::PairedBands,
            Plan::PairedBandsTurned,
            Plan::ConcreteYard,
            Plan::ParkPaths,
            Plan::DiamondYard,
            Plan::PoolYard,
            Plan::PondYard,
            Plan::PoolPondYard,
            Plan::NumeralEight,
            Plan::MarkedConcrete,
            Plan::GreySlant,
            Plan::ApronOctagons,
        ] {
            for piece in text(plan).split(':') {
                let (name, shape) = piece.split_once('@').expect(piece);
                let known = name == "none" || colour(name).is_some();
                let read = match name {
                    "mark" | "dash" | "edge" => points(shape, '-').is_some(),
                    _ if shape.starts_with('t') => true,
                    _ => parts(shape).is_some_and(|p| !p.is_empty()),
                };
                let line = matches!(name, "mark" | "dash" | "edge");
                assert!((known || line) && read, "{plan:?}: {piece}");
            }
        }
    }
}
