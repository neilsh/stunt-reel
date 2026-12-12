//! Generators for the flags of issues #2054 and #2343: `flag:<pattern>:<colours>`, simplified
//! colour bands, a pennant and a union of our own on a pole, in a unit box.

use super::signs::{CLOTH_Z, MARK_Z, mark};
use super::{OpenModelMesh, Paint, ROOF_DARK, WALL_TAN, cuboid};

/// The flag patterns, each with the fewest and most colours it takes.
const FLAG_PATTERNS: &[(&str, usize, usize)] = &[
    ("plain", 1, 1),
    ("bands-h", 2, 3),
    ("bands-v", 2, 3),
    ("hoist", 2, 3),
    ("cross", 2, 3),
    ("canton", 3, 3),
    ("disc", 2, 2),
    ("chevron", 3, 3),
    ("diamond", 3, 3),
    ("ensign", 3, 3),
    ("pennant", 1, 1),
    ("triangle", 3, 4),
    ("stripes", 2, 2),
    ("union", 3, 3),
];

/// The flag pole's `x` extent, at the box's min-x side.
const POLE_X: (f32, f32) = (0.0, 0.06);

/// The cloth's lower and upper `y`.
const CLOTH_Y: (f32, f32) = (0.55, 1.0);

/// The flag of `pattern` in `colours`, on a pole at max x, or `None` for an unknown pattern or the
/// wrong number of colours.
pub(super) fn flag(pattern: &str, colours: &[Paint]) -> Option<OpenModelMesh> {
    let &(_, least, most) = FLAG_PATTERNS.iter().find(|(known, ..)| *known == pattern)?;
    if !(least..=most).contains(&colours.len()) {
        return None;
    }
    let mut mesh = OpenModelMesh::default();
    cuboid(
        &mut mesh,
        [POLE_X.0, 0.0, 0.47],
        [POLE_X.1, 1.0, 0.53],
        if pattern == "pennant" {
            WALL_TAN
        } else {
            ROOF_DARK
        },
    );
    let (x0, x1) = (POLE_X.1, 1.0);
    let (y0, y1) = CLOTH_Y;
    let (a, b, c, d) = match *colours {
        [a] => (a, a, a, a),
        [a, b] => (a, b, a, b),
        [a, b, c] => (a, b, c, c),
        [a, b, c, d] => (a, b, c, d),
        _ => return None,
    };
    let last = *colours.last()?;
    let rect = |mesh: &mut OpenModelMesh, a: [f32; 2], b: [f32; 2], z: (f32, f32), paint| {
        cuboid(mesh, [a[0], a[1], z.0], [b[0], b[1], z.1], paint);
    };
    match pattern {
        "plain" => rect(&mut mesh, [x0, y0], [x1, y1], CLOTH_Z, a),
        "bands-h" => {
            for (k, paint) in [(0.0, a), (1.0, b), (2.0, c)] {
                let lo = y1 - (y1 - y0) * (k + 1.0) / 3.0;
                let hi = y1 - (y1 - y0) * k / 3.0;
                rect(&mut mesh, [x0, lo], [x1, hi], CLOTH_Z, paint);
            }
        }
        "bands-v" => {
            for (k, paint) in [(0.0, a), (1.0, b), (2.0, c)] {
                let lo = x0 + (x1 - x0) * k / 3.0;
                let hi = x0 + (x1 - x0) * (k + 1.0) / 3.0;
                rect(&mut mesh, [lo, y0], [hi, y1], CLOTH_Z, paint);
            }
        }
        "hoist" => {
            let split = x0 + (x1 - x0) / 3.0;
            let mid = f32::midpoint(y0, y1);
            rect(&mut mesh, [x0, y0], [split, y1], CLOTH_Z, a);
            rect(&mut mesh, [split, mid], [x1, y1], CLOTH_Z, b);
            rect(&mut mesh, [split, y0], [x1, mid], CLOTH_Z, last);
        }
        "cross" => {
            rect(&mut mesh, [x0, y0], [x1, y1], CLOTH_Z, a);
            let (cx, cy) = (x0 + (x1 - x0) * 0.36, f32::midpoint(y0, y1));
            rect(&mut mesh, [cx - 0.05, y0], [cx + 0.05, y1], MARK_Z, b);
            rect(
                &mut mesh,
                [x0, cy - 0.05],
                [cx - 0.05, cy + 0.05],
                MARK_Z,
                b,
            );
            rect(
                &mut mesh,
                [cx + 0.05, cy - 0.05],
                [x1, cy + 0.05],
                MARK_Z,
                b,
            );
            if colours.len() == 3 {
                let thick = (MARK_Z.0 - 0.01, MARK_Z.1 + 0.01);
                rect(&mut mesh, [cx - 0.025, y0], [cx + 0.025, y1], thick, c);
                rect(
                    &mut mesh,
                    [x0, cy - 0.025],
                    [cx - 0.025, cy + 0.025],
                    thick,
                    c,
                );
                rect(
                    &mut mesh,
                    [cx + 0.025, cy - 0.025],
                    [x1, cy + 0.025],
                    thick,
                    c,
                );
            }
        }
        "canton" => {
            for (k, paint) in [(0.0, b), (1.0, c), (2.0, b), (3.0, c), (4.0, b)] {
                let lo = y1 - (y1 - y0) * (k + 1.0) / 5.0;
                let hi = y1 - (y1 - y0) * k / 5.0;
                rect(&mut mesh, [x0, lo], [x1, hi], CLOTH_Z, paint);
            }
            let corner = [x0 + (x1 - x0) * 0.4, y1 - (y1 - y0) * 0.6];
            rect(&mut mesh, [x0, corner[1]], [corner[0], y1], MARK_Z, a);
        }
        "disc" => {
            rect(&mut mesh, [x0, y0], [x1, y1], CLOTH_Z, a);
            let (cx, cy, half) = (
                f32::midpoint(x0, x1),
                f32::midpoint(y0, y1),
                (y1 - y0) * 0.3,
            );
            rect(
                &mut mesh,
                [cx - half, cy - half],
                [cx + half, cy + half],
                MARK_Z,
                b,
            );
        }
        "chevron" => {
            for (k, paint) in [(0.0, b), (1.0, c), (2.0, b)] {
                let lo = y1 - (y1 - y0) * (k + 1.0) / 3.0;
                let hi = y1 - (y1 - y0) * k / 3.0;
                rect(&mut mesh, [x0, lo], [x1, hi], CLOTH_Z, paint);
            }
            let tip = [x0 + (x1 - x0) * 0.3, f32::midpoint(y0, y1)];
            mark(&mut mesh, &[[x0, y0], tip, [x0, y1]], MARK_Z, a);
        }
        "diamond" => {
            rect(&mut mesh, [x0, y0], [x1, y1], CLOTH_Z, a);
            let (cx, cy) = (f32::midpoint(x0, x1), f32::midpoint(y0, y1));
            let (dx, dy) = ((x1 - x0) * 0.42, (y1 - y0) * 0.4);
            mark(
                &mut mesh,
                &[[cx - dx, cy], [cx, cy - dy], [cx + dx, cy], [cx, cy + dy]],
                MARK_Z,
                b,
            );
            let half = (y1 - y0) * 0.18;
            rect(
                &mut mesh,
                [cx - half, cy - half],
                [cx + half, cy + half],
                (MARK_Z.0 - 0.01, MARK_Z.1 + 0.01),
                c,
            );
        }
        "ensign" => {
            rect(&mut mesh, [x0, y0], [x1, y1], CLOTH_Z, a);
            let corner = [f32::midpoint(x0, x1), f32::midpoint(y0, y1)];
            rect(&mut mesh, [x0, corner[1]], [corner[0], y1], MARK_Z, b);
            let (cx, cy) = (f32::midpoint(x0, corner[0]), f32::midpoint(corner[1], y1));
            let thick = (MARK_Z.0 - 0.01, MARK_Z.1 + 0.01);
            rect(&mut mesh, [cx - 0.04, corner[1]], [cx + 0.04, y1], thick, c);
            rect(&mut mesh, [x0, cy - 0.03], [corner[0], cy + 0.03], thick, c);
        }
        "pennant" => {
            mark(&mut mesh, &[[x0, 0.75], [x1, 0.875], [x0, 1.0]], CLOTH_Z, a);
        }
        "triangle" => {
            let bands = [b, c, d];
            let count = if colours.len() == 3 { 2usize } else { 3usize };
            for (k, &paint) in bands.iter().take(count).enumerate() {
                let lo = y1 - (y1 - y0) * (k as f32 + 1.0) / count as f32;
                let hi = y1 - (y1 - y0) * k as f32 / count as f32;
                rect(&mut mesh, [x0, lo], [x1, hi], CLOTH_Z, paint);
            }
            mark(
                &mut mesh,
                &[
                    [x0, y0],
                    [x0 + 0.4 * (x1 - x0), f32::midpoint(y0, y1)],
                    [x0, y1],
                ],
                MARK_Z,
                a,
            );
        }
        "stripes" => {
            rect(&mut mesh, [x0, y0], [x1, y1], CLOTH_Z, a);
            for (lo, hi) in [(0.12, 0.22), (0.78, 0.88)] {
                rect(
                    &mut mesh,
                    [x0, y0 + (y1 - y0) * lo],
                    [x1, y0 + (y1 - y0) * hi],
                    MARK_Z,
                    b,
                );
            }
            let (cx, cy) = (f32::midpoint(x0, x1), f32::midpoint(y0, y1));
            let r = 0.18 * (y1 - y0);
            mark(
                &mut mesh,
                &[
                    [cx, cy + r],
                    [cx - 0.866 * r, cy - 0.5 * r],
                    [cx + 0.866 * r, cy - 0.5 * r],
                ],
                MARK_Z,
                b,
            );
            mark(
                &mut mesh,
                &[
                    [cx, cy - r],
                    [cx + 0.866 * r, cy + 0.5 * r],
                    [cx - 0.866 * r, cy + 0.5 * r],
                ],
                (MARK_Z.0 - 0.01, MARK_Z.1 + 0.01),
                b,
            );
        }
        "union" => {
            rect(&mut mesh, [x0, y0], [x1, y1], CLOTH_Z, a);
            let (cx, cy) = (f32::midpoint(x0, x1), f32::midpoint(y0, y1));
            let saltire = |w: f32| {
                [
                    [[x0, y0], [x1, y1 - 2.0 * w], [x1, y1], [x0, y0 + 2.0 * w]],
                    [[x0, y1 - 2.0 * w], [x1, y0], [x1, y0 + 2.0 * w], [x0, y1]],
                ]
            };
            let white = 0.06 * (y1 - y0);
            for bar in saltire(white) {
                mark(&mut mesh, &bar, MARK_Z, b);
            }
            let red = 0.03 * (y1 - y0);
            let thick = (MARK_Z.0 - 0.01, MARK_Z.1 + 0.01);
            for bar in saltire(red) {
                mark(&mut mesh, &bar, thick, c);
            }
            let white_cross = (MARK_Z.0 - 0.02, MARK_Z.1 + 0.02);
            rect(&mut mesh, [cx - 0.05, y0], [cx + 0.05, y1], white_cross, b);
            rect(&mut mesh, [x0, cy - 0.05], [x1, cy + 0.05], white_cross, b);
            let red_cross = (MARK_Z.0 - 0.03, MARK_Z.1 + 0.03);
            rect(&mut mesh, [cx - 0.03, y0], [cx + 0.03, y1], red_cross, c);
            rect(&mut mesh, [x0, cy - 0.03], [x1, cy + 0.03], red_cross, c);
        }
        _ => return None,
    }
    // Built with the pole at min x, then mirrored so the cloth flies to -x as the game's do.
    for (corners, _) in &mut mesh.triangles {
        corners.swap(1, 2);
        for c in corners.iter_mut() {
            c[0] = 1.0 - c[0];
        }
    }
    Some(mesh)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::open_model_gen::signs::{BLACK, BLUE, GREEN, NAVY, RED, WHITE, YELLOW, mesh};

    /// Each corner of `mesh` shaded from `paint`'s ramp.
    fn corners_of(mesh: &OpenModelMesh, paint: Paint) -> Vec<[f32; 3]> {
        let shades = paint.base.saturating_add(paint.dim)..=paint.base.saturating_add(paint.bright);
        mesh.triangles
            .iter()
            .filter(|(_, index)| shades.contains(index))
            .flat_map(|(corners, _)| corners.iter().copied())
            .collect()
    }

    #[test]
    fn a_flag_pole_stands_on_the_ground_at_max_x() {
        let mesh = mesh("flag:bands-h:red-white-blue").expect("a known flag");
        let pole = corners_of(&mesh, ROOF_DARK);
        assert!(
            pole.iter().any(|c| c[1].abs() < 1e-6),
            "the pole touches y = 0"
        );
        assert!(
            pole.iter().any(|c| (c[1] - 1.0).abs() < 1e-6),
            "the pole spans the full height"
        );
        assert!(
            pole.iter().all(|c| c[0] >= 1.0 - POLE_X.1),
            "the pole is at max x"
        );
        let cloth = corners_of(&mesh, RED);
        assert!(
            cloth
                .iter()
                .all(|c| c[1] >= CLOTH_Y.0 && c[0] <= 1.0 - POLE_X.1)
        );
        assert!(
            cloth.iter().any(|c| c[0].abs() < 1e-6),
            "the cloth reaches -x"
        );
    }

    #[test]
    fn a_flag_has_each_named_band_colour() {
        let cases: &[(&str, &[Paint])] = &[
            ("flag:bands-v:green-white-red", &[GREEN, WHITE, RED]),
            ("flag:canton:blue-red-white", &[BLUE, RED, WHITE]),
            ("flag:hoist:black-yellow-green", &[BLACK, YELLOW, GREEN]),
            ("flag:chevron:black-blue-yellow", &[BLACK, BLUE, YELLOW]),
            ("flag:diamond:green-yellow-navy", &[GREEN, YELLOW, NAVY]),
            ("flag:ensign:navy-red-white", &[NAVY, RED, WHITE]),
            ("flag:cross:red-white-navy", &[RED, WHITE, NAVY]),
            (
                "flag:triangle:green-red-white-black",
                &[GREEN, RED, WHITE, BLACK],
            ),
            ("flag:triangle:white-navy-red", &[WHITE, NAVY, RED]),
            ("flag:stripes:white-navy", &[WHITE, NAVY]),
            ("flag:union:navy-white-red", &[NAVY, WHITE, RED]),
        ];
        for &(name, colours) in cases {
            let mesh = mesh(name).expect("a known flag");
            for &paint in colours {
                assert!(!corners_of(&mesh, paint).is_empty(), "{name} has {paint:?}");
            }
        }
    }

    #[test]
    fn a_pennant_is_a_triangle_on_a_tan_pole() {
        let mesh = mesh("flag:pennant:red").expect("a known flag");
        let pole = corners_of(&mesh, WALL_TAN);
        assert!(!pole.is_empty(), "the pole is tan");
        assert!(
            pole.iter().any(|c| c[1].abs() < 1e-6),
            "the pole touches y = 0"
        );
        let cloth = corners_of(&mesh, RED);
        assert!(
            cloth.iter().all(|c| c[1] >= 0.75 - 1e-6),
            "the pennant holds the top of the cloth"
        );
        assert!(
            cloth.iter().any(|c| c[0].abs() < 1e-6),
            "the pennant reaches -x"
        );
    }

    #[test]
    fn a_two_colour_cross_is_unchanged_by_the_third_colour() {
        let two = mesh("flag:cross:red-white").expect("a known flag");
        let three = mesh("flag:cross:red-white-navy").expect("a known flag");
        assert!(three.triangles.len() > two.triangles.len());
        assert_eq!(
            three.triangles.get(..two.triangles.len()),
            Some(&two.triangles[..]),
            "the two-colour cross draws first, unchanged"
        );
        assert!(
            !corners_of(&three, NAVY).is_empty(),
            "the third bars are navy"
        );
    }

    #[test]
    fn an_unknown_flag_pattern_or_colour_has_no_mesh() {
        for name in [
            "flag:stars:red-white",
            "flag:plain:purple",
            "flag:plain:red-white",
            "flag:canton:red-white",
            "flag:pennant:red-white",
            "flag:union:navy-white",
            "flag:plain",
            "flags:plain:red",
        ] {
            assert!(mesh(name).is_none(), "{name}");
        }
    }
}
