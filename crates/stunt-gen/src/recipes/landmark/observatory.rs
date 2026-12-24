//! The observatory landmark.

#![expect(
    clippy::indexing_slicing,
    reason = "loop indices into the dome grids and fixed small arrays"
)]

use core::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::prelude::*;
use crate::solid::{BottomCap, Face, PrismSpec, SideShading, dot, facet, prism, rod, unit};

use super::{add, add_box};

/// The dome's silver-white, a step under [`swatch::WHITE`] so it does not glare at night.
pub(super) const DOME: Colour = Colour::rgb(200, 206, 216);

/// A flat face pushed onto `faces`/`colours`, wound as given.
fn tri(
    faces: &mut Vec<Face>,
    colours: &mut Vec<[u8; 3]>,
    v: [u32; 3],
    colour: [u8; 3],
    smooth: bool,
) {
    faces.push(Face { v, smooth });
    colours.push(colour);
}

/// A 12-sided prism centred in `b`, radius share `r`, from height share `y0` to `y1`.
fn prism12(b: Box3, y0: f32, y1: f32, r: f32, bottom: BottomCap) -> Solid {
    let spec = PrismSpec {
        sides: 12,
        top_radius: 1.0,
        phase_radians: 0.0,
        side_shading: SideShading::Faceted,
        bottom_cap: bottom,
    };
    let foot = b.point_at([0.5, y0, 0.5]);
    prism(spec)
        .scale([r * b.width(), (y1 - y0) * b.height(), r * b.length()])
        .translate(foot)
}

/// A point on the (possibly stretched) dome at longitude `theta` from `+z` toward `+x` and
/// latitude `phi` from the base, `hscale` of the horizontal radius and `yscale` of the rise.
#[expect(clippy::too_many_arguments, reason = "one dome placement per call")]
fn dome_point(
    b: Box3,
    centre_y: f32,
    top_y: f32,
    radius: f32,
    theta: f32,
    phi: f32,
    hscale: f32,
    yscale: f32,
) -> [f32; 3] {
    let (sint, cost) = theta.sin_cos();
    let (sinp, cosp) = phi.sin_cos();
    let hr = radius * cosp * hscale;
    b.point_at([
        0.5 + hr * sint,
        centre_y + (top_y - centre_y) * sinp * yscale,
        0.5 + hr * cost,
    ])
}

/// A quad in perimeter order, wound so a triangle faces along `dir`.
fn quad_out(
    verts: &[[f32; 3]],
    faces: &mut Vec<Face>,
    colours: &mut Vec<[u8; 3]>,
    q: [u32; 4],
    dir: [f32; 3],
    colour: [u8; 3],
) {
    let at = |i: u32| {
        verts
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .copied()
            .unwrap_or_default()
    };
    let [a, b, c, d] = q;
    if dot(facet([at(a), at(b), at(c)]), dir) < 0.0 {
        tri(faces, colours, [a, d, c], colour, false);
        tri(faces, colours, [a, c, b], colour, false);
    } else {
        tri(faces, colours, [a, b, c], colour, false);
        tri(faces, colours, [a, c, d], colour, false);
    }
}

/// A hemisphere dome with a recessed open slit centred on `+z`, base at `centre_y` share and apex
/// at `top_y` share, as one closed painted solid; coarse (10x3, 1-wide slit) below a 700 budget.
#[expect(clippy::cast_precision_loss, reason = "a few dozen dome points")]
pub(super) fn slit_dome(
    b: Box3,
    centre_y: f32,
    top_y: f32,
    radius: f32,
    budget: &mut Budget,
    m: &mut Model,
) {
    let coarse = budget.0 < 700;
    let (n, bands, slit_w): (usize, usize, usize) = if coarse { (10, 3, 1) } else { (20, 6, 2) };
    let step = TAU / n as f32;
    let theta = |k: usize| -> f32 {
        #[expect(clippy::cast_precision_loss, reason = "a few dozen dome points")]
        let kf = k as f32;
        if slit_w % 2 == 0 {
            kf * step
        } else {
            (kf + 0.5) * step
        }
    };
    // Slit segments in increasing-theta order across the front.
    let slit_segs: Vec<(usize, usize)> = if slit_w % 2 == 0 {
        vec![(n - 1, 0), (0, 1)]
    } else {
        vec![(n - 1, 0)]
    };
    let is_slit_start = |k: usize| slit_segs.iter().any(|&(a, _)| a == k);
    let in_slit = |k: usize| slit_segs.iter().any(|&(x, y)| x == k || y == k);

    let mut verts: Vec<[f32; 3]> = Vec::new();
    let add_vert = |p: [f32; 3], verts: &mut Vec<[f32; 3]>| {
        let i = u32::try_from(verts.len()).unwrap_or(u32::MAX);
        verts.push(p);
        i
    };
    // Outer rings; the centre column of a 2-wide slit keeps only its base corner (for the sill).
    let mut outer: Vec<Vec<Option<u32>>> = vec![vec![None; n]; bands];
    for (j, ring) in outer.iter_mut().enumerate() {
        #[expect(clippy::cast_precision_loss, reason = "a few dozen dome points")]
        let phi = j as f32 / bands as f32 * FRAC_PI_2;
        for (k, slot) in ring.iter_mut().enumerate() {
            if slit_w % 2 == 0 && k == 0 && j > 0 {
                continue;
            }
            let p = dome_point(b, centre_y, top_y, radius, theta(k), phi, 1.0, 1.0);
            *slot = Some(add_vert(p, &mut verts));
        }
    }
    let mut rec: Vec<Vec<Option<u32>>> = vec![vec![None; n]; bands];
    for (j, ring) in rec.iter_mut().enumerate() {
        #[expect(clippy::cast_precision_loss, reason = "a few dozen dome points")]
        let phi = j as f32 / bands as f32 * FRAC_PI_2;
        for (k, slot) in ring.iter_mut().enumerate() {
            if !in_slit(k) {
                continue;
            }
            let p = dome_point(b, centre_y, top_y, radius, theta(k), phi, 0.86, 1.0);
            *slot = Some(add_vert(p, &mut verts));
        }
    }
    let apex = add_vert(b.point_at([0.5, top_y, 0.5]), &mut verts);
    let base_c = add_vert(b.point_at([0.5, centre_y, 0.5]), &mut verts);
    let at = |grid: &Vec<Vec<Option<u32>>>, j: usize, k: usize| -> u32 {
        grid.get(j)
            .and_then(|r| r.get(k))
            .copied()
            .flatten()
            .unwrap_or(apex)
    };

    let white = DOME.0;
    let glass = swatch::GLASS.0;
    let grey = swatch::GREY.0;
    let mut faces: Vec<Face> = Vec::new();
    let mut colours: Vec<[u8; 3]> = Vec::new();

    // Outer surface over the non-slit segments, plus its fans to the apex.
    for k in 0..n {
        if is_slit_start(k) {
            continue;
        }
        let k1 = (k + 1) % n;
        for j in 0..bands - 1 {
            let (a, bb, c, d) = (
                at(&outer, j, k),
                at(&outer, j, k1),
                at(&outer, j + 1, k1),
                at(&outer, j + 1, k),
            );
            tri(&mut faces, &mut colours, [a, bb, c], white, true);
            tri(&mut faces, &mut colours, [a, c, d], white, true);
        }
        tri(
            &mut faces,
            &mut colours,
            [at(&outer, bands - 1, k), at(&outer, bands - 1, k1), apex],
            white,
            true,
        );
    }
    // Recessed slit floor at 0.86 of the radius, flat dark glass.
    for &(ka, kb) in &slit_segs {
        for j in 0..bands - 1 {
            let (a, bb, c, d) = (
                at(&rec, j, ka),
                at(&rec, j, kb),
                at(&rec, j + 1, kb),
                at(&rec, j + 1, ka),
            );
            tri(&mut faces, &mut colours, [a, bb, c], glass, false);
            tri(&mut faces, &mut colours, [a, c, d], glass, false);
        }
        tri(
            &mut faces,
            &mut colours,
            [at(&rec, bands - 1, ka), at(&rec, bands - 1, kb), apex],
            glass,
            false,
        );
    }
    // Side walls along both slit edges, from base to apex.
    let left = slit_segs.first().map_or(0, |s| s.0);
    let right = slit_segs.last().map_or(0, |s| s.1);
    for j in 0..bands - 1 {
        let (ol, rl, ru, ou) = (
            at(&outer, j, left),
            at(&rec, j, left),
            at(&rec, j + 1, left),
            at(&outer, j + 1, left),
        );
        tri(&mut faces, &mut colours, [ol, rl, ru], grey, false);
        tri(&mut faces, &mut colours, [ol, ru, ou], grey, false);
        let (or_, rr, ru2, ou2) = (
            at(&outer, j, right),
            at(&rec, j, right),
            at(&rec, j + 1, right),
            at(&outer, j + 1, right),
        );
        tri(&mut faces, &mut colours, [or_, ru2, rr], grey, false);
        tri(&mut faces, &mut colours, [or_, ou2, ru2], grey, false);
    }
    tri(
        &mut faces,
        &mut colours,
        [at(&outer, bands - 1, left), at(&rec, bands - 1, left), apex],
        grey,
        false,
    );
    tri(
        &mut faces,
        &mut colours,
        [
            at(&outer, bands - 1, right),
            apex,
            at(&rec, bands - 1, right),
        ],
        grey,
        false,
    );
    // Sill across the slit at the base, joining outer arc to recessed arc.
    for &(ka, kb) in &slit_segs {
        let (oa, ob, rb, ra) = (
            at(&outer, 0, ka),
            at(&outer, 0, kb),
            at(&rec, 0, kb),
            at(&rec, 0, ka),
        );
        tri(&mut faces, &mut colours, [oa, ob, rb], grey, false);
        tri(&mut faces, &mut colours, [oa, rb, ra], grey, false);
    }
    // Underside cap over the whole base circle.
    for k in 0..n {
        let k1 = (k + 1) % n;
        tri(
            &mut faces,
            &mut colours,
            [base_c, at(&outer, 0, k1), at(&outer, 0, k)],
            grey,
            false,
        );
    }

    let solid = Solid { verts, faces };
    let mut child = Model::new();
    child.add_painted(solid, colours, Look::Gouraud);
    m.try_add(budget, child);
}

/// The shutter panel lying on the dome behind the apex, grey and slightly proud.
fn shutter(b: Box3, centre_y: f32, top_y: f32, radius: f32, budget: &mut Budget, m: &mut Model) {
    let half = PI * 0.1;
    let thetas = [PI - half, PI, PI + half];
    let phis = [0.75, 0.95, 1.15, 1.35];
    let centre = b.point_at([0.5, centre_y, 0.5]);
    let sub = |p: [f32; 3], q: [f32; 3]| [p[0] - q[0], p[1] - q[1], p[2] - q[2]];
    let mut verts: Vec<[f32; 3]> = Vec::new();
    let grid = |hscale: f32, yscale: f32, verts: &mut Vec<[f32; 3]>| -> Vec<Vec<u32>> {
        let mut g = Vec::new();
        for &phi in &phis {
            let mut row = Vec::new();
            for &t in &thetas {
                let p = dome_point(b, centre_y, top_y, radius, t, phi, hscale, yscale);
                row.push(u32::try_from(verts.len()).unwrap_or(u32::MAX));
                verts.push(p);
            }
            g.push(row);
        }
        g
    };
    let topg = grid(1.04, 1.01, &mut verts);
    let botg = grid(1.015, 1.005, &mut verts);
    let get = |g: &Vec<Vec<u32>>, j: usize, i: usize| {
        g.get(j).and_then(|r| r.get(i)).copied().unwrap_or(0)
    };
    let mut faces: Vec<Face> = Vec::new();
    let mut colours: Vec<[u8; 3]> = Vec::new();
    let grey = swatch::GREY.0;
    let mid = dome_point(b, centre_y, top_y, radius, PI, 1.05, 1.04, 1.01);
    for j in 0..phis.len() - 1 {
        for i in 0..thetas.len() - 1 {
            let tc = dome_point(
                b,
                centre_y,
                top_y,
                radius,
                PI,
                f32::midpoint(phis[j], phis[j + 1]),
                1.04,
                1.01,
            );
            quad_out(
                &verts,
                &mut faces,
                &mut colours,
                [
                    get(&topg, j, i),
                    get(&topg, j, i + 1),
                    get(&topg, j + 1, i + 1),
                    get(&topg, j + 1, i),
                ],
                sub(tc, centre),
                grey,
            );
            quad_out(
                &verts,
                &mut faces,
                &mut colours,
                [
                    get(&botg, j, i),
                    get(&botg, j, i + 1),
                    get(&botg, j + 1, i + 1),
                    get(&botg, j + 1, i),
                ],
                sub(centre, tc),
                grey,
            );
        }
    }
    for i in 0..thetas.len() - 1 {
        let lo = dome_point(b, centre_y, top_y, radius, PI, phis[0], 1.04, 1.01);
        quad_out(
            &verts,
            &mut faces,
            &mut colours,
            [
                get(&topg, 0, i),
                get(&topg, 0, i + 1),
                get(&botg, 0, i + 1),
                get(&botg, 0, i),
            ],
            sub(lo, mid),
            grey,
        );
        let hi = dome_point(
            b,
            centre_y,
            top_y,
            radius,
            PI,
            phis[phis.len() - 1],
            1.04,
            1.01,
        );
        let last = phis.len() - 1;
        quad_out(
            &verts,
            &mut faces,
            &mut colours,
            [
                get(&topg, last, i),
                get(&topg, last, i + 1),
                get(&botg, last, i + 1),
                get(&botg, last, i),
            ],
            sub(hi, mid),
            grey,
        );
    }
    for j in 0..phis.len() - 1 {
        for i in [0, thetas.len() - 1] {
            let edge = dome_point(
                b,
                centre_y,
                top_y,
                radius,
                thetas[i],
                f32::midpoint(phis[j], phis[j + 1]),
                1.04,
                1.01,
            );
            quad_out(
                &verts,
                &mut faces,
                &mut colours,
                [
                    get(&topg, j, i),
                    get(&topg, j + 1, i),
                    get(&botg, j + 1, i),
                    get(&botg, j, i),
                ],
                sub(edge, mid),
                grey,
            );
        }
    }
    let solid = Solid { verts, faces };
    m.try_add_solid(budget, solid, swatch::GREY, Look::Flat);
}

/// The observatory landmark in `b`, spending `budget` piece by piece so the last drop first.
#[expect(clippy::cast_precision_loss, reason = "a few dozen round points")]
pub(super) fn observatory(b: Box3, budget: &mut Budget, m: &mut Model) {
    // 1. Base step, reaching all four sides through its corners.
    add(
        m,
        budget,
        prism12(b, 0.0, 0.05, 0.5, BottomCap::Open),
        swatch::GREY,
    );
    // 2. Drum.
    add(
        m,
        budget,
        prism12(b, 0.05, 0.40, 0.43, BottomCap::Open),
        swatch::WALL,
    );
    // 3. Dome with its recessed slit.
    slit_dome(b, 0.44, 1.0, 0.43, budget, m);
    // 4. Walkway deck.
    add(
        m,
        budget,
        prism12(b, 0.40, 0.44, 0.49, BottomCap::Capped),
        swatch::ROAD,
    );

    // 5. Telescope at 50 degrees through the slit, tip 0.08 of the depth past the outer surface.
    let elev = 50.0f32.to_radians();
    let (sin_e, cos_e) = elev.sin_cos();
    let tip_y: f32 = 0.90;
    let ny = (tip_y - 0.44) / 0.56;
    let surf_z: f32 = 0.5 + 0.43 * (1.0 - ny * ny).max(0.0).sqrt();
    let tip_z: f32 = (surf_z + 0.08).min(0.92);
    let dy = (tip_y - 0.66) * b.height();
    let start_z = (tip_z - dy * cos_e / sin_e / b.length()).clamp(0.5, 0.78);
    let start = b.point_at([0.5, 0.66, start_z]);
    let tip = b.point_at([0.5, tip_y, tip_z]);
    let dir = unit([tip[0] - start[0], tip[1] - start[1], tip[2] - start[2]]);
    let len =
        ((tip[0] - start[0]).powi(2) + (tip[1] - start[1]).powi(2) + (tip[2] - start[2]).powi(2))
            .sqrt();
    let along = |d: f32| {
        [
            start[0] + dir[0] * d,
            start[1] + dir[1] * d,
            start[2] + dir[2] * d,
        ]
    };
    let tube_r = 0.045 * b.width();
    add(m, budget, rod(start, tip, tube_r, 8), swatch::CHROME);
    add(
        m,
        budget,
        rod(along(len * 0.96), along(len * 1.02), tube_r * 0.98, 8),
        swatch::BLACK,
    );
    add(
        m,
        budget,
        rod(along(len * 0.80), along(len * 0.90), tube_r * 1.08, 8),
        swatch::GOLD,
    );

    // 6. Door on the front of the drum, with a sloped awning.
    add_box(
        m,
        budget,
        b,
        [0.45, 0.05, 0.88],
        [0.55, 0.24, 0.95],
        swatch::BLACK,
    );
    let z_a = b.point_at([0.0, 0.0, 0.89])[2];
    let z_b = b.point_at([0.0, 0.0, 0.995])[2];
    let x_a = b.point_at([0.42, 0.0, 0.0])[0];
    let x_b = b.point_at([0.58, 0.0, 0.0])[0];
    let y_a = b.point_at([0.0, 0.305, 0.0])[1];
    let y_b = b.point_at([0.0, 0.255, 0.0])[1];
    add(
        m,
        budget,
        Solid::sloped_slab(
            SlopeAxis::Z,
            [z_a, z_b],
            [x_a, x_b],
            [y_a, y_b],
            0.02 * b.height(),
        ),
        swatch::GREY,
    );

    // 7. Slit rails following both slit edges to the apex.
    let rail_r = 0.007 * b.width();
    for side in [-1.0f32, 1.0] {
        let theta = side * PI * 0.1;
        let mut prev = dome_point(b, 0.44, 1.0, 0.43, theta, 0.0, 1.02, 1.0);
        for j in 1..=6 {
            let p = if j == 6 {
                b.point_at([0.5, 1.0, 0.5])
            } else {
                dome_point(
                    b,
                    0.44,
                    1.0,
                    0.43,
                    theta,
                    j as f32 / 6.0 * FRAC_PI_2,
                    1.02,
                    1.0,
                )
            };
            add(m, budget, rod(prev, p, rail_r, 6), swatch::NAVY_GREY);
            prev = p;
        }
    }

    // 8. Shutter behind the apex.
    shutter(b, 0.44, 1.0, 0.43, budget, m);

    // 9. Windows on the +x, -x and -z sides of the drum.
    add_box(
        m,
        budget,
        b,
        [0.905, 0.18, 0.46],
        [0.945, 0.30, 0.54],
        swatch::GLASS,
    );
    add_box(
        m,
        budget,
        b,
        [0.055, 0.18, 0.46],
        [0.095, 0.30, 0.54],
        swatch::GLASS,
    );
    add_box(
        m,
        budget,
        b,
        [0.46, 0.18, 0.055],
        [0.54, 0.30, 0.095],
        swatch::GLASS,
    );

    // 10. Railing round the walkway.
    let post_r = 0.007 * b.width();
    let mut tops: Vec<[f32; 3]> = Vec::new();
    for k in 0..12 {
        let a = TAU * k as f32 / 12.0;
        let (s, c) = a.sin_cos();
        let foot = b.point_at([0.5 + 0.48 * s, 0.44, 0.5 + 0.48 * c]);
        let head = b.point_at([0.5 + 0.48 * s, 0.52, 0.5 + 0.48 * c]);
        add(m, budget, rod(foot, head, post_r, 6), swatch::CHROME);
        tops.push(head);
    }
    for k in 0..tops.len() {
        let next = tops[(k + 1) % tops.len()];
        add(m, budget, rod(tops[k], next, post_r, 6), swatch::CHROME);
    }
}
