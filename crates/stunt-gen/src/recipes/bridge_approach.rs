//! The `bridge` recipe's `approach`: one climb of a long road ramp on a two-leg pier.

use crate::parts::cable::strut;
use crate::prelude::*;
use crate::recipes::bridge::SEAT;
use crate::solid::{BottomCap, PrismSpec, SideShading, dot, facet, prism, taper_box};

/// How far one climb rises, at most: 2 m per piece.
const RISE_MAX: f32 = 2.0;
/// The road's width at most, centred in the box.
const ROAD_MAX: f32 = 8.0;
/// Edge girder width at the road's outer edges.
const GIRDER_W: f32 = 0.45;
/// White edge-line width, inside each girder.
const LINE_W: f32 = 0.18;
/// Centre strip width.
const CENTRE_W: f32 = 0.22;
/// Dashes in the centre strip.
const CENTRE_SEGMENTS: usize = 9;
/// Slab depth below the road surface.
const SLAB_DEPTH: f32 = 0.35;
/// Edge girder depth below the road surface (deeper, so the deck has a side profile).
const GIRDER_DEPTH: f32 = 0.6;
/// Seam inset between the centre strip and the deck halves (and between dashes).
const GAP: f32 = 0.001;

/// Concrete tan-pink of the edge girders, legs and footings.
const GIRDER: Colour = Colour::rgb(166, 130, 118);
/// White of the edge lines and the dashes.
const WHITE_LINE: Colour = Colour::rgb(205, 205, 195);
/// Asphalt of the lanes and the plain centre strip; gets the tarmac ground mark.
const ASPHALT: Colour = Colour::rgb(124, 124, 124);
/// Darker tan-pink of the pier head and the brace.
const HEAD_DARK: Colour = Colour::rgb(150, 108, 100);

/// The pier's distance back from the high end.
const PIER_FROM_HIGH_END: f32 = 1.2;
/// Leg centres, as shares of the box width.
const LEG_X_SHARES: [f32; 2] = [0.16, 0.84];
/// Leg foot and top radii; the top is a little below the road surface.
const LEG_FOOT_R: f32 = 0.5;
const LEG_TOP_R: f32 = 0.34;
const LEG_TOP_BELOW_ROAD: f32 = 0.15;
/// Cap beam height, length in z, and how far its underside edges pull in (trapezoid section).
const HEAD_H: f32 = 0.5;
const HEAD_LEN: f32 = 1.1;
const HEAD_CHAMFER: f32 = 0.2;
/// Footing pad size and height.
const FOOT_SIZE: f32 = 1.3;
const FOOT_H: f32 = 0.35;
/// Crossed-brace half-thickness, and its ends as shares of the pier height from the ground.
const BRACE_HALF: f32 = 0.06;
const BRACE_LO_SHARE: f32 = 0.25;
const BRACE_HI_SHARE: f32 = 0.7;
/// The pier height at which the crossed brace appears.
const BRACE_MIN_PIER_H: f32 = 3.0;

/// One triangle of the deck builder, wound toward `out`, skipped when it has no area.
fn push_tri(
    solid: &mut Solid,
    colours: &mut Vec<[u8; 3]>,
    a: [f32; 3],
    b: [f32; 3],
    c: [f32; 3],
    out: [f32; 3],
    colour: Colour,
) {
    let normal = facet([a, b, c]);
    if dot(normal, normal) <= 1e-12 {
        return;
    }
    let tri = if dot(normal, out) < 0.0 {
        [a, c, b]
    } else {
        [a, b, c]
    };
    let base = u32::try_from(solid.verts.len()).unwrap_or(u32::MAX);
    solid.verts.extend(tri);
    solid.faces.push(crate::solid::Face {
        v: [base, base + 1, base + 2],
        smooth: false,
    });
    colours.push(colour.0);
}

/// A quad `[front-left, front-right, back-right, back-left]` as two triangles.
fn push_quad(
    solid: &mut Solid,
    colours: &mut Vec<[u8; 3]>,
    q: [[f32; 3]; 4],
    out: [f32; 3],
    colour: Colour,
) {
    push_tri(solid, colours, q[0], q[1], q[2], out, colour);
    push_tri(solid, colours, q[0], q[2], q[3], out, colour);
}

/// A planar polygon fanned from its first corner.
fn push_poly(
    solid: &mut Solid,
    colours: &mut Vec<[u8; 3]>,
    ring: &[[f32; 3]],
    out: [f32; 3],
    colour: Colour,
) {
    if let Some(&first) = ring.first() {
        for w in ring.get(1..).unwrap_or_default().windows(2) {
            if let [p, q] = w {
                push_tri(solid, colours, first, *p, *q, out, colour);
            }
        }
    }
}

/// The deck end heights: `(road top, girder underside, slab underside)` at `z`.
fn end_heights(ymin: f32, top: f32) -> (f32, f32, f32) {
    (
        top,
        (top - GIRDER_DEPTH).max(ymin),
        (top - SLAB_DEPTH).max(ymin),
    )
}

/// One side of the road (girder, white line, asphalt lane) as a single closed solid whose faces
/// carry each strip's colour, so neighbouring strips share edges inside one solid.
///
/// `x` runs `[outer, girder edge, line edge, groove edge]` on this side, in metres; `dir` points
/// from the outer edge toward the centre. The `z` ends are at `z0`/`z1` with the given top
/// heights, so a collapsed low end (top on the ground) loses its degenerate faces and caps.
fn deck_half(
    x: [f32; 4],
    dir: f32,
    ymin: f32,
    z0: f32,
    top0: f32,
    z1: f32,
    top1: f32,
) -> (Solid, Vec<[u8; 3]>) {
    let [xo, xg, xw, xi] = x;
    let (_, bg0, bs0) = end_heights(ymin, top0);
    let (_, bg1, bs1) = end_heights(ymin, top1);
    // Corners at each end: top row, girder underside, slab underside (step point on the girder edge).
    let t0 = [
        [xo, top0, z0],
        [xg, top0, z0],
        [xw, top0, z0],
        [xi, top0, z0],
    ];
    let t1 = [
        [xo, top1, z1],
        [xg, top1, z1],
        [xw, top1, z1],
        [xi, top1, z1],
    ];
    let b0 = [
        [xo, bg0, z0],
        [xg, bg0, z0],
        [xg, bs0, z0],
        [xw, bs0, z0],
        [xi, bs0, z0],
    ];
    let b1 = [
        [xo, bg1, z1],
        [xg, bg1, z1],
        [xg, bs1, z1],
        [xw, bs1, z1],
        [xi, bs1, z1],
    ];
    let mut solid = Solid::default();
    let mut colours = Vec::new();
    // Top: girder, white line, asphalt.
    for (pair, colour) in t0
        .windows(2)
        .zip(t1.windows(2))
        .zip([GIRDER, WHITE_LINE, ASPHALT])
    {
        if let (&[a0, a1], &[b0, b1]) = pair {
            push_quad(
                &mut solid,
                &mut colours,
                [a0, a1, b1, b0],
                [0.0, 1.0, 0.0],
                colour,
            );
        }
    }
    // Underside: deep girder, then the slab under the line and the lane.
    push_quad(
        &mut solid,
        &mut colours,
        [b0[0], b0[1], b1[1], b1[0]],
        [0.0, -1.0, 0.0],
        GIRDER,
    );
    push_quad(
        &mut solid,
        &mut colours,
        [b0[2], b0[3], b1[3], b1[2]],
        [0.0, -1.0, 0.0],
        WHITE_LINE,
    );
    push_quad(
        &mut solid,
        &mut colours,
        [b0[3], b0[4], b1[4], b1[3]],
        [0.0, -1.0, 0.0],
        ASPHALT,
    );
    // The step between girder and slab undersides, the outer side, and the groove wall.
    push_quad(
        &mut solid,
        &mut colours,
        [b0[1], b0[2], b1[2], b1[1]],
        [dir, 0.0, 0.0],
        GIRDER,
    );
    push_quad(
        &mut solid,
        &mut colours,
        [b0[0], t0[0], t1[0], b1[0]],
        [-dir, 0.0, 0.0],
        GIRDER,
    );
    push_quad(
        &mut solid,
        &mut colours,
        [b0[4], t0[3], t1[3], b1[4]],
        [dir, 0.0, 0.0],
        ASPHALT,
    );
    // End caps at both z ends, one polygon per strip (the girder's carries its step point).
    for (t, b, out) in [(t0, b0, [0.0, 0.0, -1.0]), (t1, b1, [0.0, 0.0, 1.0])] {
        push_poly(
            &mut solid,
            &mut colours,
            &[t[0], t[1], b[2], b[1], b[0]],
            out,
            GIRDER,
        );
        push_poly(
            &mut solid,
            &mut colours,
            &[t[1], t[2], b[3], b[2]],
            out,
            WHITE_LINE,
        );
        push_poly(
            &mut solid,
            &mut colours,
            &[t[2], t[3], b[4], b[3]],
            out,
            ASPHALT,
        );
    }
    (solid, colours)
}

/// One centre-strip piece between `za` and `zb`: a closed slab under the same sloped top plane,
/// its depth clamped to the ground at a collapsed end as in [`deck_half`].
fn centre_piece(
    x: [f32; 2],
    ymin: f32,
    ends: [[f32; 2]; 2],
    colour: Colour,
) -> (Solid, Vec<[u8; 3]>) {
    let [xl, xr] = x;
    let [[za, top_a], [zb, top_b]] = ends;
    let (_, _, ba) = end_heights(ymin, top_a);
    let (_, _, bb) = end_heights(ymin, top_b);
    let ta = [[xl, top_a, za], [xr, top_a, za]];
    let tb = [[xl, top_b, zb], [xr, top_b, zb]];
    let ba_pts = [[xl, ba, za], [xr, ba, za]];
    let bb_pts = [[xl, bb, zb], [xr, bb, zb]];
    let mut solid = Solid::default();
    let mut colours = Vec::new();
    push_quad(
        &mut solid,
        &mut colours,
        [ta[0], ta[1], tb[1], tb[0]],
        [0.0, 1.0, 0.0],
        colour,
    );
    push_quad(
        &mut solid,
        &mut colours,
        [ba_pts[0], ba_pts[1], bb_pts[1], bb_pts[0]],
        [0.0, -1.0, 0.0],
        colour,
    );
    push_quad(
        &mut solid,
        &mut colours,
        [ba_pts[0], ta[0], tb[0], bb_pts[0]],
        [-1.0, 0.0, 0.0],
        colour,
    );
    push_quad(
        &mut solid,
        &mut colours,
        [ba_pts[1], ta[1], tb[1], bb_pts[1]],
        [1.0, 0.0, 0.0],
        colour,
    );
    push_poly(
        &mut solid,
        &mut colours,
        &[ta[0], ta[1], ba_pts[1], ba_pts[0]],
        [0.0, 0.0, -1.0],
        colour,
    );
    push_poly(
        &mut solid,
        &mut colours,
        &[tb[0], tb[1], bb_pts[1], bb_pts[0]],
        [0.0, 0.0, 1.0],
        colour,
    );
    (solid, colours)
}

/// A painted solid as a one-solid model, for [`Model::try_add`].
fn painted(solid: Solid, colours: Vec<[u8; 3]>) -> Model {
    let mut child = Model::new();
    child.add_painted(solid, colours, Look::Flat);
    child
}

/// Adds the approach ramp piece.
pub(super) fn approach(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [xmin, ymin, zmin] = bounds.min();
    let [xmax, ymax, zmax] = bounds.max();
    let width = bounds.width();
    let height = bounds.height();
    let length = bounds.length();
    let cx = bounds.center()[0];

    // The road surface: straight from `ymax - rise` at the low end to `ymax` at the high end.
    let rise = RISE_MAX.min(height);
    let top_low = ymax - rise;
    let top_at = |z: f32| {
        if length > 0.0 {
            top_low + rise * (z - zmin) / length
        } else {
            ymax
        }
    };

    // Strip widths across the road, shrunk proportionally only on a narrower-than-real box.
    let road_w = ROAD_MAX.min(width);
    let girder_w = GIRDER_W.min(road_w * 0.25);
    let line_w = LINE_W.min(road_w * 0.1);
    let centre_w = CENTRE_W.min(road_w * 0.12);
    let rx0 = cx - road_w / 2.0;
    let rx1 = cx + road_w / 2.0;
    let groove_l = cx - centre_w / 2.0;
    let groove_r = cx + centre_w / 2.0;
    let half_gap = GAP.min(centre_w * 0.25);

    // The road halves first: girders, white lines and lanes spanning zmin..zmax.
    let left = deck_half(
        [rx0, rx0 + girder_w, rx0 + girder_w + line_w, groove_l],
        1.0,
        ymin,
        zmin,
        top_low,
        zmax,
        ymax,
    );
    let right = deck_half(
        [rx1, rx1 - girder_w, rx1 - girder_w - line_w, groove_r],
        -1.0,
        ymin,
        zmin,
        top_low,
        zmax,
        ymax,
    );
    m.try_add(budget, painted(left.0, left.1));
    m.try_add(budget, painted(right.0, right.1));

    // The pier pieces are built now so their cost can decide the centre strip's form.
    let pier_z = (zmax - PIER_FROM_HIGH_END).clamp(zmin, zmax);
    let leg_top = top_at(pier_z) - LEG_TOP_BELOW_ROAD;
    let leg_h = leg_top - ymin;
    let leg_xs = LEG_X_SHARES.map(|s| xmin + width * s);
    let mut legs: Vec<Solid> = Vec::new();
    if leg_h > 0.05 {
        for leg_x in leg_xs {
            legs.push(
                prism(PrismSpec {
                    sides: 8,
                    top_radius: LEG_TOP_R / LEG_FOOT_R,
                    phase_radians: 0.0,
                    side_shading: SideShading::Faceted,
                    bottom_cap: BottomCap::Capped,
                })
                .scale([LEG_FOOT_R, leg_h, LEG_FOOT_R])
                .translate([leg_x, ymin, pier_z]),
            );
        }
    }

    // The pier head: a trapezoid-section beam across the full width under the deck at the pier.
    // Its top meets the slab underside at the beam's high end, clamped above the ground.
    let head_top = top_at((pier_z + HEAD_LEN / 2.0).min(zmax)) - SLAB_DEPTH;
    let head_h = HEAD_H.min(head_top - ymin);
    let mut head: Option<Solid> = None;
    if head_h > 0.05 && xmax > xmin {
        let head_bot = head_top - head_h;
        let za = pier_z - HEAD_LEN / 2.0;
        let zb = pier_z + HEAD_LEN / 2.0;
        let chamfer = HEAD_CHAMFER.min(HEAD_LEN * 0.4);
        // Where the girders reach the box's sides, the head's darker ends stand behind them.
        let inset = if road_w < width { 0.0 } else { SEAT };
        if let Ok(profile) = Profile::poly(&[
            [head_top, zb],
            [head_top, za],
            [head_bot, za + chamfer],
            [head_bot, zb - chamfer],
        ]) && let Ok(solid) =
            Solid::extrude(&profile, Axis::X, xmin + inset..xmax - inset, Caps::Both)
        {
            head = Some(solid);
        }
    }

    // Footing pads under the legs, kept inside the box.
    let foot_h = FOOT_H.min(height);
    let mut footings: Vec<Solid> = Vec::new();
    if foot_h > 0.0 {
        for &leg_x in &leg_xs {
            let fx = leg_x.clamp(xmin + FOOT_SIZE / 2.0, xmax - FOOT_SIZE / 2.0);
            let fz = pier_z.clamp(zmin + FOOT_SIZE / 2.0, zmax - FOOT_SIZE / 2.0);
            if let Ok(foot) = Box3::try_new(
                [fx - FOOT_SIZE / 2.0, ymin, fz - FOOT_SIZE / 2.0],
                [fx + FOOT_SIZE / 2.0, ymin + foot_h, fz + FOOT_SIZE / 2.0],
            ) {
                // `clamp` above already keeps these inside; a box narrower than a pad is skipped.
                footings.push(taper_box([0.15; 4], true).fit_box(foot));
            }
        }
    }

    // The crossed brace between the legs, in the pier plane, on a taller pier.
    let mut braces: Vec<Model> = Vec::new();
    if leg_h >= BRACE_MIN_PIER_H {
        let y_lo = ymin + leg_h * BRACE_LO_SHARE;
        let y_hi = ymin + leg_h * BRACE_HI_SHARE;
        braces.push(strut(
            [leg_xs[0], y_lo, pier_z],
            [leg_xs[1], y_hi, pier_z],
            BRACE_HALF,
            HEAD_DARK,
        ));
        braces.push(strut(
            [leg_xs[0], y_hi, pier_z],
            [leg_xs[1], y_lo, pier_z],
            BRACE_HALF,
            HEAD_DARK,
        ));
    }

    // The centre strip: dashed when the budget also covers everything after it, else one plain
    // asphalt slab, so the road never has a gap in the middle.
    let centre_xl = groove_l + half_gap;
    let centre_xr = groove_r - half_gap;
    let mut dashed: Vec<(Solid, Vec<[u8; 3]>)> = Vec::new();
    for k in 0..CENTRE_SEGMENTS {
        let za = zmin + length * (k as f32) / (CENTRE_SEGMENTS as f32);
        let zb = zmin + length * ((k + 1) as f32) / (CENTRE_SEGMENTS as f32);
        let seg_a = if k == 0 { za } else { za + GAP };
        let seg_b = if k + 1 == CENTRE_SEGMENTS {
            zb
        } else {
            zb - GAP
        };
        // Segments alternate white and asphalt, starting and ending with asphalt.
        let colour = if k % 2 == 1 { WHITE_LINE } else { ASPHALT };
        dashed.push(centre_piece(
            [centre_xl, centre_xr],
            ymin,
            [[seg_a, top_at(seg_a)], [seg_b, top_at(seg_b)]],
            colour,
        ));
    }
    let plain = centre_piece(
        [centre_xl, centre_xr],
        ymin,
        [[zmin, top_low], [zmax, ymax]],
        ASPHALT,
    );
    let later_tris: u32 = legs.iter().map(Solid::tris).sum::<u32>()
        + head.as_ref().map_or(0, Solid::tris)
        + footings.iter().map(Solid::tris).sum::<u32>()
        + braces.iter().map(Model::tris).sum::<u32>();
    let dashed_tris: u32 = dashed.iter().map(|(s, _)| s.tris()).sum();
    if budget.left() >= dashed_tris.saturating_add(later_tris) {
        for (solid, colours) in dashed {
            m.try_add(budget, painted(solid, colours));
        }
    } else {
        m.try_add(budget, painted(plain.0, plain.1));
    }

    // A leg first, then the head, so a 120-triangle budget already reaches every face of the
    // box (the leg its floor, the head its sides, the road the rest).
    if let Some((leg, rest)) = legs.split_first() {
        m.try_add_solid(budget, leg.clone(), GIRDER, Look::Flat);
        if let Some(head) = head.take() {
            m.try_add_solid(budget, head, HEAD_DARK, Look::Flat);
        }
        for leg in rest {
            m.try_add_solid(budget, leg.clone(), GIRDER, Look::Flat);
        }
    } else if let Some(head) = head.take() {
        m.try_add_solid(budget, head, HEAD_DARK, Look::Flat);
    }
    for foot in footings {
        m.try_add_solid(budget, foot, GIRDER, Look::Flat);
    }
    for brace in braces {
        m.try_add(budget, brace);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use stunt_core::world::OpenModelMesh;

    fn build(min: [f32; 3], max: [f32; 3]) -> (Box3, Model) {
        let bounds = Box3::try_new(min, max).expect("a test box");
        let mut m = Model::new();
        let mut budget = Budget(2000);
        approach(bounds, &mut budget, &mut m);
        (bounds, m)
    }

    fn finished(bounds: Box3, m: Model) -> OpenModelMesh {
        m.finish(bounds.size())
    }

    fn corners(mesh: &OpenModelMesh) -> impl Iterator<Item = [f32; 3]> + '_ {
        mesh.triangles.iter().flat_map(|(c, _)| c.iter().copied())
    }

    fn assert_closed(mesh: &OpenModelMesh) {
        let bits = |p: [f32; 3]| p.map(|v| if v.abs() > 0.0 { v.to_bits() } else { 0 });
        let mut counts: BTreeMap<([u32; 3], [u32; 3]), u32> = BTreeMap::new();
        for (tri, _) in &mesh.triangles {
            let v = tri.map(bits);
            for edge in [(v[0], v[1]), (v[1], v[2]), (v[2], v[0])] {
                *counts.entry(edge).or_insert(0) += 1;
            }
        }
        assert!(
            counts.values().all(|&n| n == 1),
            "every directed edge exactly once: mesh is closed and has no doubled edge"
        );
        assert!(
            counts.keys().all(|&(a, b)| counts.contains_key(&(b, a))),
            "every directed edge has its opposite"
        );
    }

    #[test]
    fn the_road_climbs_two_metres_to_the_top() {
        let (bounds, m) = build([-4.0, 0.0, -15.0], [4.0, 6.0, 15.0]);
        let mesh = finished(bounds, m);
        let at_low: Vec<f32> = corners(&mesh)
            .filter(|p| (p[2] + 15.0).abs() < 1e-3)
            .map(|p| p[1])
            .collect();
        let at_high: Vec<f32> = corners(&mesh)
            .filter(|p| (p[2] - 15.0).abs() < 1e-3)
            .map(|p| p[1])
            .collect();
        assert!(
            at_low.iter().any(|y| (y - 4.0).abs() < 1e-3),
            "top at the low end is ymax - 2: {at_low:?}"
        );
        assert!(
            at_high.iter().any(|y| (y - 6.0).abs() < 1e-3),
            "top at the high end is ymax: {at_high:?}"
        );
        assert!(
            at_low.iter().all(|y| *y <= 4.0 + 1e-3),
            "nothing pokes above the low road end: {at_low:?}"
        );
    }

    #[test]
    fn the_pier_stands_on_the_ground_at_the_high_end() {
        let (bounds, m) = build([-4.0, 0.0, -15.0], [4.0, 6.0, 15.0]);
        let mesh = finished(bounds, m);
        let grounded: Vec<[f32; 3]> = corners(&mesh).filter(|p| p[1].abs() < 1e-3).collect();
        assert!(
            grounded.iter().any(|p| p[2] > 0.0),
            "ground vertices past the middle exist: {grounded:?}"
        );
        assert!(
            grounded.iter().all(|p| p[2] > 0.0),
            "no ground vertex before the middle: {grounded:?}"
        );
    }

    #[test]
    fn the_low_piece_starts_on_the_ground() {
        let (bounds, m) = build([-4.0, 0.0, -15.0], [4.0, 2.0, 15.0]);
        assert_eq!(m.bounds(), Some(bounds), "the model fills its box");
        let mesh = finished(bounds, m);
        assert_closed(&mesh);
        assert!(
            corners(&mesh).all(|p| p[1] >= -1e-4),
            "no vertex below ymin"
        );
        assert!(
            corners(&mesh).any(|p| p[1].abs() < 1e-3),
            "the low end rests on the ground"
        );
    }

    #[test]
    fn a_wider_box_keeps_an_eight_metre_road() {
        let (bounds, m) = build([-4.5, 0.0, -15.0], [4.5, 8.0, 15.0]);
        let mesh = finished(bounds, m);
        let head_side = mesh.triangles.iter().any(|(tri, _)| {
            tri.iter().any(|p| (p[0] - 4.5).abs() < 1e-3)
                && tri.iter().any(|p| (p[0] + 4.5).abs() < 1e-3)
        }) || corners(&mesh).any(|p| (p[0].abs() - 4.5).abs() < 1e-3);
        assert!(head_side, "the cap beam reaches both box sides");
        let mut asphalt_seen = false;
        for (i, (tri, _)) in mesh.triangles.iter().enumerate() {
            let asphalt = mesh
                .corner_colours
                .get(i)
                .is_some_and(|cs| cs.iter().all(|c| *c == ASPHALT.0));
            if asphalt {
                asphalt_seen = true;
                assert!(
                    tri.iter().all(|p| p[0].abs() <= 4.0 + 1e-3),
                    "asphalt stays within the 8 m road: {tri:?}"
                );
            }
        }
        assert!(asphalt_seen, "asphalt faces are present");
    }
}
