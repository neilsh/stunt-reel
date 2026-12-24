//! The camouflage ridge tent (#3460).

#![expect(
    clippy::indexing_slicing,
    reason = "grid rows and profile points are addressed by fixed loop indices"
)]

use super::Cx;
use crate::prelude::*;
use crate::solid::{facet, facing};

/// One cloth triangle in box shares, with its unjittered copy for the outward normal.
struct Tri {
    pts: [[f32; 3]; 3],
    nominal: [[f32; 3]; 3],
    colour: Colour,
    /// 0 for triangles at a tent end, 1 for the rest; end triangles go in first.
    prio: u8,
}

/// The sagging ridge height at share `t` along the body.
fn ridge_y(t: f32) -> f32 {
    1.0 - 0.07 * (core::f32::consts::PI * t.clamp(0.0, 1.0)).sin()
}

/// Profile point `i` of 0..=14 (left foot, eave, ridge, eave, right foot) at ridge height `ry`.
fn profile(i: usize, ry: f32) -> [f32; 2] {
    let lerp = |a: f32, b: f32, u: f32| a + (b - a) * u;
    match i {
        0..=3 => {
            let u = i as f32 / 3.0;
            [lerp(0.0, 0.07, u), lerp(0.0, 0.45, u)]
        }
        4..=6 => {
            let u = (i - 3) as f32 / 4.0;
            [lerp(0.07, 0.5, u), lerp(0.45, ry, u)]
        }
        7 => [0.5, ry],
        8..=10 => {
            let u = (i - 7) as f32 / 4.0;
            [lerp(0.5, 0.93, u), lerp(ry, 0.45, u)]
        }
        _ => {
            let u = (i - 11) as f32 / 3.0;
            [lerp(0.93, 1.0, u), lerp(0.45, 0.0, u)]
        }
    }
}

/// Whether the share point `p` lies in the door triangle, grown a little.
fn in_door(p: [f32; 2]) -> bool {
    let [x, y] = p;
    (0.0..=0.80).contains(&y)
        && x > 0.5 - 0.19 * (1.0 - y / 0.80)
        && x < 0.5 + 0.19 * (1.0 - y / 0.80)
}

/// A closed triangular prism between the share triangles at `za` and `zb`.
fn door_prism(cx: Cx, mut tri: [[f32; 3]; 3], za: f32, zb: f32) -> Solid {
    let turn = (tri[1][0] - tri[0][0]) * (tri[2][1] - tri[0][1])
        - (tri[1][1] - tri[0][1]) * (tri[2][0] - tri[0][0]);
    if turn < 0.0 {
        tri.swap(1, 2);
    }
    let at = |z: f32| tri.map(|[x, y, _]| cx.p(x, y, z));
    let (a, b) = (at(za), at(zb));
    let mut solid = facing(&a, [0.0, 0.0, 1.0]);
    solid.append(facing(&b, [0.0, 0.0, -1.0]));
    for k in 0..3 {
        let (p, q) = (tri[k], tri[(k + 1) % 3]);
        let out = [q[1] - p[1], -(q[0] - p[0]), 0.0];
        solid.append(facing(&[a[k], a[(k + 1) % 3], b[(k + 1) % 3], b[k]], out));
    }
    solid
}

/// Adds one painted chunk of cloth triangles when the budget pays for it.
fn add_chunk(m: &mut Model, budget: &mut Budget, cx: Cx, tris: &[Tri]) {
    let (mut solid, mut colours) = (Solid::default(), Vec::new());
    for tri in tris {
        let ring: Vec<[f32; 3]> = tri.pts.iter().map(|&s| cx.p(s[0], s[1], s[2])).collect();
        let plain: Vec<[f32; 3]> = tri
            .nominal
            .iter()
            .map(|&s| cx.p(s[0], s[1], s[2]))
            .collect();
        let out = facet([plain[0], plain[1], plain[2]]);
        let piece = facing(&ring, out);
        if piece.tris() > 0 {
            solid.append(piece);
            colours.push(tri.colour.0);
        }
    }
    if colours.is_empty() {
        return;
    }
    let mut child = Model::new();
    child.add_painted(solid, colours, Look::Flat);
    m.try_add(budget, child);
}

/// Adds `solid` in `colour` when the budget pays for it.
fn add(m: &mut Model, budget: &mut Budget, solid: Solid, colour: Colour) {
    m.try_add_solid(budget, solid, colour, Look::Flat);
}

/// Builds the camouflage tent into `m`, in budget order; `guys` adds end poles and lines.
pub(super) fn build(cx: Cx, guys: bool, site: &Site, budget: &mut Budget, m: &mut Model) {
    const NZ: usize = 14;
    const NC: usize = 8;
    let (z0, z1) = if guys { (0.10, 0.88) } else { (0.0, 1.0) };
    let mut rng = site.rng("camo");
    let cloths = [
        (0.34, swatch::OLIVE_DRAB),
        (0.60, swatch::FOLIAGE_DARK),
        (0.86, swatch::FOLIAGE_OLIVE),
        (1.01, swatch::OCHRE.darker(0.30)),
    ];
    let pick = |rng: &mut Rng| {
        let u = rng.unit();
        cloths
            .iter()
            .find(|&&(cut, _)| u < cut)
            .map_or(swatch::OLIVE_DRAB, |&(_, c)| c)
    };
    // The shared wall/roof grid: profile seams and end rows stay exact, interiors jitter.
    let (mut nominal, mut grid) = (Vec::new(), Vec::new());
    for j in 0..=NZ {
        let t = j as f32 / NZ as f32;
        let z = z0 + (z1 - z0) * t;
        let ry = ridge_y(t);
        let mut nrow = Vec::new();
        let mut grow = Vec::new();
        for i in 0..=14usize {
            let [x, y] = profile(i, ry);
            nrow.push([x, y, z]);
            let seam = matches!(i, 0 | 3 | 7 | 11 | 14) || j == 0 || j == NZ;
            let p = if seam {
                [x, y, z]
            } else {
                let [px, py] = profile(i - 1, ry);
                let [qx, qy] = profile(i + 1, ry);
                let (dx, dy) = (qx - px, qy - py);
                let len = (dx * dx + dy * dy).sqrt().max(1e-6);
                let along = rng.range(-0.018, 0.018);
                let lift = rng.range(-0.010, 0.016);
                [
                    (x + dx / len * along - dy / len * lift).clamp(0.002, 0.998),
                    (y + dy / len * along + dx / len * lift).clamp(0.002, 0.998),
                    (z + rng.range(-0.020, 0.020)).clamp(z0 + 0.002, z1 - 0.002),
                ]
            };
            grow.push(p);
        }
        nominal.push(nrow);
        grid.push(grow);
    }
    let mut tris: Vec<Tri> = Vec::new();
    let push =
        |pts: [[f32; 3]; 3], nom: [[f32; 3]; 3], colour: Colour, prio: u8, tris: &mut Vec<Tri>| {
            tris.push(Tri {
                pts,
                nominal: nom,
                colour,
                prio,
            });
        };
    for j in 0..NZ {
        for i in 0..14usize {
            let (a, b, c, d) = (
                grid[j][i],
                grid[j + 1][i],
                grid[j + 1][i + 1],
                grid[j][i + 1],
            );
            let (na, nb, nc, nd) = (
                nominal[j][i],
                nominal[j + 1][i],
                nominal[j + 1][i + 1],
                nominal[j][i + 1],
            );
            let prio = u8::from(!(j == 0 || j == NZ - 1));
            let (c1, c2) = (pick(&mut rng), pick(&mut rng));
            push([a, b, c], [na, nb, nc], c1, prio, &mut tris);
            push([a, c, d], [na, nc, nd], c2, prio, &mut tris);
        }
    }
    // One floor quad closing the body underneath.
    push(
        [grid[0][0], grid[0][14], grid[NZ][14]],
        [grid[0][0], grid[0][14], grid[NZ][14]],
        swatch::DARK_WOOD.darker(0.25),
        1,
        &mut tris,
    );
    push(
        [grid[0][0], grid[NZ][14], grid[NZ][0]],
        [grid[0][0], grid[NZ][14], grid[NZ][0]],
        swatch::DARK_WOOD.darker(0.25),
        1,
        &mut tris,
    );
    // The gables: rows between mirrored profile points, cols across, ridge as a fan point.
    for (front, zend) in [(false, z0), (true, z1)] {
        let mut rows: Vec<Vec<[f32; 3]>> = Vec::new();
        let mut nrows: Vec<Vec<[f32; 3]>> = Vec::new();
        for r in 0..=6usize {
            let lp = profile(r, 1.0);
            let rp = profile(14 - r, 1.0);
            let mut row = Vec::new();
            let mut nrow = Vec::new();
            for c in 0..=NC {
                let u = c as f32 / NC as f32;
                let (x, y) = (lp[0] + (rp[0] - lp[0]) * u, lp[1] + (rp[1] - lp[1]) * u);
                nrow.push([x, y, zend]);
                let edge = c == 0 || c == NC || r == 0;
                let p = if edge {
                    [x, y, zend]
                } else {
                    let mut disp = rng.range(-0.016, 0.014);
                    if front && in_door([x, y]) {
                        disp = -0.020;
                    }
                    let z = (zend + disp).clamp(0.001, 0.999);
                    [
                        (x + rng.range(-0.018, 0.018)).clamp(0.004, 0.996),
                        (y + rng.range(-0.018, 0.018)).clamp(0.004, 0.996),
                        z,
                    ]
                };
                row.push(p);
            }
            rows.push(row);
            nrows.push(nrow);
        }
        let ridge_pt = [0.5, 1.0, zend];
        let rev = |t: [[f32; 3]; 3]| [t[0], t[2], t[1]];
        for r in 0..6usize {
            for c in 0..NC {
                let (a, b, d, e) = (
                    rows[r][c],
                    rows[r][c + 1],
                    rows[r + 1][c + 1],
                    rows[r + 1][c],
                );
                let (na, nb, nd, ne) = (
                    nrows[r][c],
                    nrows[r][c + 1],
                    nrows[r + 1][c + 1],
                    nrows[r + 1][c],
                );
                let (c1, c2) = (pick(&mut rng), pick(&mut rng));
                // The diagonal flips at random, so no two panels break the same way.
                let pair = if rng.chance(0.5) {
                    ([a, b, d], [na, nb, nd], [a, d, e], [na, nd, ne])
                } else {
                    ([a, b, e], [na, nb, ne], [b, d, e], [nb, nd, ne])
                };
                for (p, n, col) in [(pair.0, pair.1, c1), (pair.2, pair.3, c2)] {
                    let (p, n) = if front { (p, n) } else { (rev(p), rev(n)) };
                    push(p, n, col, 0, &mut tris);
                }
            }
        }
        for c in 0..NC {
            let (p, n) = if front {
                (
                    [rows[6][c], rows[6][c + 1], ridge_pt],
                    [nrows[6][c], nrows[6][c + 1], ridge_pt],
                )
            } else {
                (
                    rev([rows[6][c], rows[6][c + 1], ridge_pt]),
                    rev([nrows[6][c], nrows[6][c + 1], ridge_pt]),
                )
            };
            push(p, n, pick(&mut rng), 0, &mut tris);
        }
    }
    tris.sort_by_key(|t| t.prio);
    // End panels first, so a small budget already spans the whole box.
    let chunks: Vec<&[Tri]> = tris.chunks(28).collect();
    let split = chunks.len().min(2);
    for chunk in &chunks[..split] {
        add_chunk(m, budget, cx, chunk);
    }
    // Dark doorway proud of the front gable, with two folded-back flaps.
    let door_z = if guys { z1 + 0.012 } else { 0.999 };
    let door_tri = [
        [0.33, 0.0, door_z],
        [0.67, 0.0, door_z],
        [0.5, 0.74, door_z],
    ];
    add(
        m,
        budget,
        door_prism(cx, door_tri, door_z, door_z - 0.022),
        swatch::BLACK,
    );
    let mut flaps = Solid::default();
    let flap_front = (door_z + 0.006).min(0.998);
    for (base_x, outer_x) in [(0.33f32, 0.10f32), (0.67, 0.90)] {
        let apex = [0.5, 0.74, door_z];
        let base = [base_x, 0.0, door_z];
        let outer = [outer_x, 0.04, (door_z + 0.045).min(0.999)];
        flaps.append(door_prism(
            cx,
            [apex, base, outer],
            flap_front,
            door_z - 0.008,
        ));
    }
    add(m, budget, flaps, swatch::SAND.darker(0.15));
    if guys {
        // End poles just outside the gables; the front one starts near the doorway's apex, leaving
        // the opening clear.
        add(
            m,
            budget,
            cx.bar([0.5, 0.0, z0 - 0.008], [0.5, 1.0, z0 - 0.008], 0.018),
            swatch::DARK_WOOD,
        );
        add(
            m,
            budget,
            cx.bar([0.5, 0.68, z1 + 0.008], [0.5, 1.0, z1 + 0.008], 0.018),
            swatch::DARK_WOOD,
        );
        for (zend, pegz) in [(z0, 0.004), (z1, 0.996)] {
            for x in [0.035f32, 0.965] {
                add(
                    m,
                    budget,
                    cx.bar([0.5, 0.97, zend], [x, 0.045, pegz], 0.005),
                    swatch::SAND.darker(0.35),
                );
                let lo = cx.p(x - 0.012, 0.0, if pegz < 0.5 { 0.0 } else { 0.984 });
                let hi = cx.p(x + 0.012, 0.055, if pegz < 0.5 { 0.016 } else { 1.0 });
                m.try_add_box(budget, lo, hi, swatch::DARK_WOOD);
            }
        }
    }
    for chunk in &chunks[split..] {
        add_chunk(m, budget, cx, chunk);
    }
}

#[cfg(test)]
mod tests {
    use super::super::Tent;
    use crate::colour::swatch;
    use crate::testing::{corners_in, row_mesh};

    #[test]
    fn camo_tent_has_a_dark_doorway_and_many_cloths() {
        let row = "{ kind = \"ridge\", features = [\"camo\", \"guys\"] }";
        let mesh = row_mesh::<Tent>(row, [1.44, 1.20, 1.68], 0, 1100);
        let door = corners_in(&mesh, swatch::BLACK);
        assert!(!door.is_empty(), "no dark doorway");
        assert!(
            door.iter().all(|p| p[2] > 0.3),
            "doorway not at the front: {door:?}"
        );
        let cloths = [
            swatch::OLIVE_DRAB,
            swatch::FOLIAGE_DARK,
            swatch::FOLIAGE_OLIVE,
            swatch::OCHRE.darker(0.30),
        ];
        let seen = cloths
            .iter()
            .filter(|&&c| !corners_in(&mesh, c).is_empty())
            .count();
        assert!(seen >= 3, "only {seen} camouflage colours");
    }
}
